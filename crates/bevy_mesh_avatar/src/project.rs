use crate::rig::*;
use image::RgbaImage;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};
pub type AvatarResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
#[derive(Deserialize)]
struct Manifest {
    layers: BTreeMap<String, [f64; 4]>,
}
pub struct ProjectLayer {
    pub name: String,
    pub rect: [f64; 4],
    pub image: RgbaImage,
    pub sprite: bool,
}
pub struct AvatarProject {
    pub rig: Arc<Rig>,
    pub layers: Vec<ProjectLayer>,
}
fn safe_file(root: &Path, relative: &str) -> AvatarResult<PathBuf> {
    let path = root.join(relative).canonicalize()?;
    if !path.starts_with(root) {
        return Err("Avatar asset escapes project directory".into());
    }
    Ok(path)
}
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
impl AvatarProject {
    /// Blocking disk decode. Call during a loading screen or in an IO task, then
    /// spawn on the main thread. Never needs HTTP, Node, Python, or a browser.
    pub fn load(path: impl AsRef<Path>) -> AvatarResult<Self> {
        let root = path.as_ref().canonicalize()?;
        let rig: Rig = serde_json::from_slice(&std::fs::read(safe_file(&root, "rig.json")?)?)?;
        rig.validate()?;
        let manifest: Manifest =
            serde_json::from_slice(&std::fs::read(safe_file(&root, "built/layers.json")?)?)?;
        let mut layers = Vec::new();
        let mut add = |name: &str, rect: [f64; 4], sprite: bool| -> AvatarResult<()> {
            if !valid_name(name)
                || rect.iter().any(|v| !v.is_finite())
                || rect[2] <= 0.
                || rect[3] <= 0.
                || rect[2] > 8192.
                || rect[3] > 8192.
            {
                return Err("Invalid layer name or rectangle".into());
            }
            let rel = if sprite {
                format!("built/sprites/{name}.png")
            } else {
                format!("built/{name}.png")
            };
            let image = image::open(safe_file(&root, &rel)?)?.into_rgba8();
            if image.width() != rect[2] as u32 || image.height() != rect[3] as u32 {
                return Err(format!("Layer size mismatch: {name}").into());
            }
            layers.push(ProjectLayer {
                name: name.into(),
                rect,
                image,
                sprite,
            });
            Ok(())
        };
        add(
            "base",
            [0., 0., rig.image.width as f64, rig.image.height as f64],
            false,
        )?;
        for i in 0..2 {
            for part in ["ball", "low", "crease", "lash"] {
                let n = format!("eye{i}_{part}");
                add(
                    &n,
                    *manifest
                        .layers
                        .get(&n)
                        .ok_or_else(|| format!("Missing {n} rectangle"))?,
                    false,
                )?;
            }
        }
        let sprites_path = root.join("built/sprites/sprites.json");
        if sprites_path.exists() {
            let manifest: Manifest = serde_json::from_slice(&std::fs::read(safe_file(
                &root,
                "built/sprites/sprites.json",
            )?)?)?;
            let mut items: Vec<_> = manifest.layers.into_iter().collect();
            items.sort_by_key(|(n, _)| {
                if n.starts_with("eyes_half") {
                    0
                } else if n.starts_with("eyes_") {
                    1
                } else {
                    2
                }
            });
            for (n, rect) in items {
                add(&n, rect, true)?;
            }
        }
        for a in &rig.accessories {
            add(
                &a.name,
                *manifest
                    .layers
                    .get(&a.name)
                    .ok_or("Missing accessory rectangle")?,
                false,
            )?;
        }
        if rig.hand.is_some() {
            add(
                "hand",
                *manifest
                    .layers
                    .get("hand")
                    .ok_or("Missing hand rectangle")?,
                false,
            )?;
        }
        let hair = image::open(safe_file(&root, "built/hairmask.png")?)?.into_rgba8();
        if hair.width() != rig.image.width || hair.height() != rig.image.height {
            return Err("Hair mask must match source size".into());
        }
        layers.push(ProjectLayer {
            name: "hairmask".into(),
            rect: [0., 0., rig.image.width as f64, rig.image.height as f64],
            image: hair,
            sprite: false,
        });
        Ok(Self {
            rig: Arc::new(rig),
            layers,
        })
    }
}
pub struct Grid {
    pub rest: Vec<Point>,
    pub uv: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}
pub fn build_grid(rect: [f64; 4], cell: f64, image: &RgbaImage, fine: Option<&Fine>) -> Grid {
    fn axis(start: f64, len: f64, cell: f64, fine: Option<(f64, f64, f64)>) -> Vec<f64> {
        let mut out = vec![start];
        let mut v = start;
        while v < start + len - 0.5 {
            let c = if let Some((from, to, c)) = fine.filter(|(a, b, _)| v >= *a && v < *b) {
                let _ = (from, to);
                c
            } else {
                cell
            };
            v = (start + len).min(v + c);
            out.push(v)
        }
        out
    }
    let [rx, ry, rw, rh] = rect;
    let xs = axis(rx, rw, cell, fine.map(|f| (f.x0, f.x1, f.cell)));
    let ys = axis(ry, rh, cell, fine.map(|f| (f.y0, f.y1, f.cell)));
    let mut grid = Grid {
        rest: Vec::new(),
        uv: Vec::new(),
        indices: Vec::new(),
    };
    for y in &ys {
        for x in &xs {
            grid.rest.push([*x as f32 as f64, *y as f32 as f64]);
            grid.uv
                .push([((x - rx) / rw) as f32, ((y - ry) / rh) as f32]);
        }
    }
    for j in 0..ys.len() - 1 {
        for i in 0..xs.len() - 1 {
            let x0 = ((xs[i] - rx).floor() as i32 - 2).max(0) as u32;
            let x1 = ((xs[i + 1] - rx).ceil() as u32 + 2).min(image.width());
            let y0 = ((ys[j] - ry).floor() as i32 - 2).max(0) as u32;
            let y1 = ((ys[j + 1] - ry).ceil() as u32 + 2).min(image.height());
            let any = (y0..y1).any(|y| (x0..x1).any(|x| image.get_pixel(x, y)[3] > 3));
            if any {
                let a = (j * xs.len() + i) as u32;
                let b = a + 1;
                let c = a + xs.len() as u32;
                let d = c + 1;
                grid.indices.extend([a, c, b, b, c, d]);
            }
        }
    }
    grid
}
