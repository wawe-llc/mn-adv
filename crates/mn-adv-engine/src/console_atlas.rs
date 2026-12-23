//! Offline glyph rasterizer & Traditional Mongolian shaper for console ports.
//!
//! Produces a raw R8_UNORM bitmap atlas (`mn_adv_font_atlas.r8`) plus glyph UV/metric
//! metadata and pre-shaped Traditional Mongolian vertical runs so modern console
//! and native C++ shells only need to draw textured 2D quads (no FreeType/HarfBuzz
//! needed on console targets).

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const ATLAS_FONT_PX: f32 = 32.0;
const ATLAS_WIDTH: u32 = 2048;
const ATLAS_PADDING: u32 = 2;

#[derive(Serialize, Clone)]
pub struct AtlasGlyph {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub bearing_x: i32,
    pub bearing_y: i32,
    pub advance: i32,
}

#[derive(Serialize, Clone)]
pub struct ShapedGlyphStep {
    pub key: String,
    pub dx: i32,
    pub dy: i32,
    pub advance: i32,
}

#[derive(Serialize)]
pub struct FontAtlasManifest {
    pub file: String,
    pub format: &'static str,
    pub width: u32,
    pub height: u32,
    pub font_px: u32,
    pub glyphs: BTreeMap<String, AtlasGlyph>,
    pub mongolian_runs: BTreeMap<String, Vec<ShapedGlyphStep>>,
}

struct OutlineSink<'a> {
    pb: &'a mut PathBuilder,
    scale: f32,
    tx: f32,
    ty: f32,
    rotate_cw_90: bool,
}

impl OutlineSink<'_> {
    fn map(&self, x: f32, y: f32) -> (f32, f32) {
        if self.rotate_cw_90 {
            // Vertical Mongolian: original +x runs downward (+y), original +y runs right (+x)
            (y * self.scale + self.tx, x * self.scale + self.ty)
        } else {
            // Standard horizontal: flip Y from font-up to screen-down
            (x * self.scale + self.tx, -y * self.scale + self.ty)
        }
    }
}

impl ttf_parser::OutlineBuilder for OutlineSink<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (mx, my) = self.map(x, y);
        self.pb.move_to(mx, my);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let (mx, my) = self.map(x, y);
        self.pb.line_to(mx, my);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (mx1, my1) = self.map(x1, y1);
        let (mx, my) = self.map(x, y);
        self.pb.quad_to(mx1, my1, mx, my);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (mx1, my1) = self.map(x1, y1);
        let (mx2, my2) = self.map(x2, y2);
        let (mx, my) = self.map(x, y);
        self.pb.cubic_to(mx1, my1, mx2, my2, mx, my);
    }
    fn close(&mut self) {
        self.pb.close();
    }
}

struct ShelfPacker {
    width: u32,
    height: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    pixels: Vec<u8>,
}

impl ShelfPacker {
    fn new(width: u32, initial_height: u32) -> Self {
        Self {
            width,
            height: initial_height,
            cursor_x: ATLAS_PADDING,
            cursor_y: ATLAS_PADDING,
            row_height: 0,
            pixels: vec![0u8; (width * initial_height) as usize],
        }
    }

    fn ensure_height(&mut self, needed: u32) {
        if needed <= self.height {
            return;
        }
        let mut next_h = self.height.max(256);
        while next_h < needed {
            next_h *= 2;
        }
        self.pixels.resize((self.width * next_h) as usize, 0);
        self.height = next_h;
    }

    fn pack(&mut self, w: u32, h: u32, alpha: &[u8]) -> (u32, u32) {
        if w == 0 || h == 0 {
            return (0, 0);
        }
        if self.cursor_x + w + ATLAS_PADDING > self.width {
            self.cursor_x = ATLAS_PADDING;
            self.cursor_y += self.row_height + ATLAS_PADDING;
            self.row_height = 0;
        }
        self.ensure_height(self.cursor_y + h + ATLAS_PADDING);
        let dst_x = self.cursor_x;
        let dst_y = self.cursor_y;
        for row in 0..h {
            let src_start = (row * w) as usize;
            let dst_start = ((dst_y + row) * self.width + dst_x) as usize;
            self.pixels[dst_start..dst_start + w as usize]
                .copy_from_slice(&alpha[src_start..src_start + w as usize]);
        }
        self.cursor_x += w + ATLAS_PADDING;
        self.row_height = self.row_height.max(h);
        (dst_x, dst_y)
    }

    fn trim_height(&mut self) {
        let used = (self.cursor_y + self.row_height + ATLAS_PADDING).max(64);
        let mut pow2 = 64;
        while pow2 < used {
            pow2 *= 2;
        }
        self.height = pow2;
        self.pixels.resize((self.width * self.height) as usize, 0);
    }
}

fn rasterize_glyph(
    face: &ttf_parser::Face<'_>,
    glyph_id: ttf_parser::GlyphId,
    font_px: f32,
    rotate_cw_90: bool,
) -> Option<(u32, u32, i32, i32, i32, Vec<u8>)> {
    let scale = font_px / f32::from(face.units_per_em().max(1));
    let advance = (f32::from(face.glyph_hor_advance(glyph_id).unwrap_or(0)) * scale).round() as i32;
    let Some(bbox) = face.glyph_bounding_box(glyph_id) else {
        return Some((0, 0, 0, 0, advance, Vec::new()));
    };

    let (min_x, max_x, min_y, max_y) = if rotate_cw_90 {
        (
            f32::from(bbox.y_min) * scale,
            f32::from(bbox.y_max) * scale,
            f32::from(bbox.x_min) * scale,
            f32::from(bbox.x_max) * scale,
        )
    } else {
        (
            f32::from(bbox.x_min) * scale,
            f32::from(bbox.x_max) * scale,
            -f32::from(bbox.y_max) * scale,
            -f32::from(bbox.y_min) * scale,
        )
    };

    let w = ((max_x - min_x).ceil() as i32 + 2).clamp(1, 256) as u32;
    let h = ((max_y - min_y).ceil() as i32 + 2).clamp(1, 256) as u32;
    let tx = -min_x.floor() + 1.0;
    let ty = -min_y.floor() + 1.0;

    let mut pb = PathBuilder::new();
    let mut sink = OutlineSink {
        pb: &mut pb,
        scale,
        tx,
        ty,
        rotate_cw_90,
    };
    face.outline_glyph(glyph_id, &mut sink)?;
    let path = pb.finish()?;

    let mut pixmap = Pixmap::new(w, h)?;
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

    let mut alpha = Vec::with_capacity((w * h) as usize);
    for px in pixmap.pixels() {
        alpha.push(px.alpha());
    }
    Some((
        w,
        h,
        min_x.floor() as i32,
        min_y.floor() as i32,
        advance,
        alpha,
    ))
}

fn load_first_existing(candidates: &[&str]) -> Option<Vec<u8>> {
    let project_root = Path::new(crate::model::project_root_dev());
    for rel in candidates {
        let project_path = project_root.join(rel);
        if project_path.is_file() {
            if let Ok(bytes) = std::fs::read(&project_path) {
                return Some(bytes);
            }
        }
        let p = Path::new(rel);
        if p.is_file() {
            if let Ok(bytes) = std::fs::read(p) {
                return Some(bytes);
            }
        }
    }
    None
}

pub fn build_font_atlas(
    output_dir: &Path,
    horizontal_chars: &BTreeSet<char>,
    mongolian_strings: &BTreeSet<String>,
) -> Result<FontAtlasManifest, String> {
    let mut packer = ShelfPacker::new(ATLAS_WIDTH, 1024);
    let mut glyphs: BTreeMap<String, AtlasGlyph> = BTreeMap::new();
    let mut mongolian_runs: BTreeMap<String, Vec<ShapedGlyphStep>> = BTreeMap::new();

    // 1. Horizontal glyphs (CJK / Japanese / Latin / Cyrillic)
    let font_candidates: Vec<Vec<u8>> = [
        &["assets/fonts/NotoSansSC-Regular.otf"][..],
        &["assets/fonts/LiberationSans.ttf"][..],
        &["assets/fonts/NotoSansSC-Regular.otf"][..],
    ]
    .iter()
    .filter_map(|cands| load_first_existing(cands))
    .collect();

    let faces: Vec<ttf_parser::Face<'_>> = font_candidates
        .iter()
        .filter_map(|bytes| ttf_parser::Face::parse(bytes, 0).ok())
        .collect();

    for &ch in horizontal_chars {
        if ch.is_control() {
            continue;
        }
        let key = format!("u+{:x}", ch as u32);
        if glyphs.contains_key(&key) {
            continue;
        }
        for face in &faces {
            if let Some(gid) = face.glyph_index(ch) {
                if let Some((w, h, bx, by, adv, alpha)) =
                    rasterize_glyph(face, gid, ATLAS_FONT_PX, false)
                {
                    let (ax, ay) = packer.pack(w, h, &alpha);
                    glyphs.insert(
                        key,
                        AtlasGlyph {
                            x: ax,
                            y: ay,
                            w,
                            h,
                            bearing_x: bx,
                            bearing_y: by,
                            advance: adv,
                        },
                    );
                    break;
                }
            }
        }
    }

    // 2. Traditional Mongolian vertical shaping + rotated glyph rasterization
    if let Some(mn_bytes) = load_first_existing(&[
        "assets/fonts/NotoSansMongolian-Regular.ttf",
        "assets/fonts/NotoSansMongolian-Regular.ttf",
    ]) {
        if let (Ok(mn_face), Ok(hr_font)) = (
            ttf_parser::Face::parse(&mn_bytes, 0),
            harfrust::FontRef::new(&mn_bytes),
        ) {
            let scale = ATLAS_FONT_PX / f32::from(mn_face.units_per_em().max(1));
            let shaper_data = harfrust::ShaperData::new(&hr_font);
            let shaper = shaper_data.shaper(&hr_font).build();

            for text in mongolian_strings {
                if text.trim().is_empty() {
                    continue;
                }
                let mut buffer = harfrust::UnicodeBuffer::new();
                buffer.push_str(text);
                buffer.guess_segment_properties();
                let shaped = shaper.shape(buffer, &[]);

                let mut steps = Vec::with_capacity(shaped.len());
                for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                    let gid = ttf_parser::GlyphId(info.glyph_id as u16);
                    let key = format!("mn:{}", gid.0);
                    if !glyphs.contains_key(&key) {
                        if let Some((w, h, bx, by, adv, alpha)) =
                            rasterize_glyph(&mn_face, gid, ATLAS_FONT_PX, true)
                        {
                            let (ax, ay) = packer.pack(w, h, &alpha);
                            glyphs.insert(
                                key.clone(),
                                AtlasGlyph {
                                    x: ax,
                                    y: ay,
                                    w,
                                    h,
                                    bearing_x: bx,
                                    bearing_y: by,
                                    advance: adv,
                                },
                            );
                        }
                    }
                    steps.push(ShapedGlyphStep {
                        key,
                        dx: (pos.y_offset as f32 * scale).round() as i32,
                        dy: (pos.x_offset as f32 * scale).round() as i32,
                        advance: (pos.x_advance as f32 * scale).round() as i32,
                    });
                }
                mongolian_runs.insert(text.clone(), steps);
            }
        }
    }

    packer.trim_height();
    std::fs::create_dir_all(output_dir)
        .map_err(|err| format!("create atlas dir failed: {err}"))?;
    let atlas_file = "mn_adv_font_atlas.r8";
    let atlas_path = output_dir.join(atlas_file);
    std::fs::write(&atlas_path, &packer.pixels)
        .map_err(|err| format!("write font atlas failed: {err}"))?;

    Ok(FontAtlasManifest {
        file: atlas_file.to_string(),
        format: "r8_unorm",
        width: packer.width,
        height: packer.height,
        font_px: ATLAS_FONT_PX as u32,
        glyphs,
        mongolian_runs,
    })
}
