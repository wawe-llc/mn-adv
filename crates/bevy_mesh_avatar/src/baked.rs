//! Portable baked animation manifest. Atlases have straight-alpha sRGB pixels.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BakedManifest {
    pub version: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub columns: u32,
    pub rows: u32,
    pub fps: f32,
    pub frames: usize,
    pub clips: BTreeMap<String, Vec<String>>,
}
impl BakedManifest {
    pub fn read(path: &Path) -> Result<Self, String> {
        let data = resource_read(path).map_err(|e| e.to_string())?;
        let m: Self = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        if m.version != 1
            || !m.fps.is_finite()
            || !(1.0..=60.0).contains(&m.fps)
            || m.frames == 0
            || m.frames > 600
            || m.columns == 0
            || m.rows == 0
            || m.columns > 8
            || m.rows > 8
            || m.frame_width == 0
            || m.frame_height == 0
            || m.frame_width > 2048
            || m.frame_height > 2048
            || m.frame_width * m.columns > 8192
            || m.frame_height * m.rows > 8192
        {
            return Err("invalid baked avatar dimensions/timing".into());
        }
        let pages = m.frames.div_ceil((m.columns * m.rows) as usize);
        for clip in ["idle", "talk"] {
            if m.clips.get(clip).is_none_or(|p| p.len() != pages) {
                return Err(format!("missing/incomplete baked {clip} animation"));
            }
        }
        Ok(m)
    }
    pub fn sample(&self, seconds: f64) -> (usize, usize) {
        let frame = if seconds.is_finite() && seconds >= 0. {
            ((seconds * self.fps as f64).floor() as usize) % self.frames
        } else {
            0
        };
        let page_size = (self.columns * self.rows) as usize;
        (frame / page_size, frame % page_size)
    }
}

pub struct BakedImages {
    pub manifest: BakedManifest,
    pub pages: Vec<Image>,
    pub clips: BTreeMap<String, Vec<usize>>,
}
impl BakedImages {
    /// CPU file IO/decode only; suitable for Bevy's IoTaskPool.
    pub fn load(path: &Path) -> Result<Self, String> {
        let manifest = BakedManifest::read(path)?;
        let root = path
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        #[cfg(not(feature="packed-assets"))]
        let root=root.canonicalize().map_err(|e|e.to_string())?;
        let mut clips = BTreeMap::new();
        let mut unique = BTreeMap::new();
        let mut images = Vec::new();
        for name in ["idle", "talk"] {
            let mut pages = Vec::new();
            for file in &manifest.clips[name] {
                if Path::new(file).components().any(|p|!matches!(p,std::path::Component::Normal(_))) {
                    return Err("invalid baked page filename".into());
                }
                let resolved: PathBuf = root.join(file);
                #[cfg(not(feature="packed-assets"))]
                let resolved=resolved.canonicalize().map_err(|e|e.to_string())?;
                if !resolved.starts_with(&root) {
                    return Err("baked texture escapes project folder".into());
                }
                if let Some(&index) = unique.get(&resolved) {
                    pages.push(index);
                    continue;
                }
                let bytes=resource_read(&resolved).map_err(|e|e.to_string())?;
                let rgba = image::load_from_memory(&bytes)
                    .map_err(|e| e.to_string())?
                    .into_rgba8();
                let (w, h) = rgba.dimensions();
                if w != manifest.frame_width * manifest.columns
                    || h != manifest.frame_height * manifest.rows
                {
                    return Err(format!("baked atlas size mismatch: {}", resolved.display()));
                }
                let index = images.len();
                unique.insert(resolved, index);
                pages.push(index);
                images.push(Image::new(
                    Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    rgba.into_raw(),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::RENDER_WORLD,
                ));
            }
            clips.insert(name.to_string(), pages);
        }
        Ok(Self {
            manifest,
            clips,
            pages: images,
        })
    }
}

fn resource_read(path:&Path)->std::io::Result<Vec<u8>> {
    #[cfg(feature="packed-assets")]
    {mn_adv_asset_pack::read(path)}
    #[cfg(not(feature="packed-assets"))]
    {std::fs::read(path)}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_and_loop_boundaries_are_exact() {
        let m = BakedManifest {
            version: 1,
            frame_width: 640,
            frame_height: 720,
            columns: 4,
            rows: 4,
            fps: 16.,
            frames: 32,
            clips: Default::default(),
        };
        assert_eq!(m.sample(0.), (0, 0));
        assert_eq!(m.sample(1.), (1, 0));
        assert_eq!(m.sample(1.999), (1, 15));
        assert_eq!(m.sample(2.), (0, 0));
        assert_eq!(m.sample(f64::NAN), (0, 0));
    }
    #[test]
    fn webp_pages_preserve_rgba_and_share_idle_talk_texture() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("mn-adv-webp-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let pixels = vec![255, 128, 64, 128, 20, 30, 40, 255, 0, 0, 0, 0, 77, 66, 55, 1];
        image::RgbaImage::from_raw(4, 1, pixels.clone()).unwrap()
            .save(root.join("atlas.webp")).unwrap();
        let mut manifest = BakedManifest {
            version: 1, frame_width: 2, frame_height: 1, columns: 2, rows: 1,
            fps: 16., frames: 2,
            clips: BTreeMap::from([
                ("idle".into(), vec!["atlas.webp".into()]),
                ("talk".into(), vec!["atlas.webp".into()]),
            ]),
        };
        let path = root.join("baked.json");
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let loaded = BakedImages::load(&path).unwrap();
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.pages[0].data.as_deref(), Some(pixels.as_slice()));
        assert_eq!(loaded.clips["idle"], loaded.clips["talk"]);
        assert_eq!(loaded.manifest.sample(1. / 16.), (0, 1));
        manifest.frame_width = 3;
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        assert!(BakedImages::load(&path).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(root.join("atlas.webp")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn shared_clips_decode_one_page_and_invalid_dimensions_are_rejected() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("mn-adv-baked-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 128, 64, 128]))
            .save(root.join("frame.png"))
            .unwrap();
        let mut m = BakedManifest {
            version: 1,
            frame_width: 1,
            frame_height: 1,
            columns: 1,
            rows: 1,
            fps: 1.,
            frames: 1,
            clips: BTreeMap::from([
                ("idle".into(), vec!["frame.png".into()]),
                ("talk".into(), vec!["frame.png".into()]),
            ]),
        };
        let path = root.join("baked.json");
        std::fs::write(&path, serde_json::to_vec(&m).unwrap()).unwrap();
        let loaded = BakedImages::load(&path).unwrap();
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.clips["idle"], loaded.clips["talk"]);
        m.frame_width = 0;
        std::fs::write(&path, serde_json::to_vec(&m).unwrap()).unwrap();
        assert!(BakedManifest::read(&path).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(root.join("frame.png")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
