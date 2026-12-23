//! Offline bake: cargo run -p bevy_mesh_avatar --example bake -- PROJECT OUT [HEIGHT]
//! The output belongs inside the source repository's ignored projects folder.
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::WindowResolution,
};
use bevy_mesh_avatar::{baked::BakedManifest, *};
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Features {
    #[serde(default)]
    authored_closed_eyes: Vec<usize>,
    #[serde(default = "mouth_enabled")]
    mouth_animation: bool,
    #[serde(default = "mouth_enabled")]
    blink_animation: bool,
}
fn mouth_enabled() -> bool {
    true
}
impl Default for Features {
    fn default() -> Self {
        Self { authored_closed_eyes: vec![], mouth_animation: true, blink_animation: true }
    }
}
impl Features {
    fn pose(&self, frame: usize, talking: bool) -> Parameters {
        let mut p = pose(frame, talking && self.mouth_animation);
        self.apply_eyes(&mut p);
        p
    }
    fn apply_eyes(&self, p: &mut Parameters) {
        if !self.blink_animation {
            p.eye_l_open = 1.;
            p.eye_r_open = 1.;
        }
        // Rig/source indices are image-left to image-right. Parameters use
        // the character's anatomical sides (render.rs maps eye 0 to R).
        if self.authored_closed_eyes.contains(&0) { p.eye_r_open = 0.; }
        if self.authored_closed_eyes.contains(&1) { p.eye_l_open = 0.; }
    }
}

#[cfg(test)]
mod eye_feature_tests {
    use super::*;

    #[test]
    fn disabled_mouth_preserves_blinks_and_breath_in_both_clips() {
        let f=Features {mouth_animation:false,..default()};
        for frame in 0..FRAMES {
            for talking in [false,true] {
                let p=f.pose(frame,talking);
                assert_eq!((p.mouth_open,p.mouth_form),(0.,0.));
                assert_eq!(p.eye_l_open,pose(frame,false).eye_l_open);
                assert_eq!(p.breath,pose(frame,false).breath);
            }
        }
        assert_ne!(f.pose(0,false).breath,f.pose(16,false).breath);
        assert_ne!(f.pose(0,false).eye_l_open,f.pose(14,false).eye_l_open);
    }

    #[test]
    fn image_right_wink_preserves_image_left_blink() {
        let f = Features { authored_closed_eyes: vec![1], ..default() };
        let mut p = Parameters { eye_r_open: 0.7, eye_l_open: 0.9, ..default() };
        f.apply_eyes(&mut p);
        assert_eq!(p.eye_r_open, 0.7, "image-left must not be forcibly closed");
        assert_eq!(p.eye_l_open, 0.);
    }

    #[test]
    fn image_left_wink_preserves_image_right_blink() {
        let f = Features { authored_closed_eyes: vec![0], ..default() };
        let mut p = Parameters { eye_r_open: 0.7, eye_l_open: 0.9, ..default() };
        f.apply_eyes(&mut p);
        assert_eq!(p.eye_r_open, 0.);
        assert_eq!(p.eye_l_open, 0.9);
    }

    #[test]
    fn no_blink_still_preserves_authored_closed_eyes() {
        let f = Features { authored_closed_eyes: vec![1], blink_animation: false, ..default() };
        let mut p = Parameters { eye_r_open: 0.2, eye_l_open: 0.4, ..default() };
        f.apply_eyes(&mut p);
        assert_eq!(p.eye_r_open, 1.);
        assert_eq!(p.eye_l_open, 0.);
    }
}

const FPS: f64 = 16.;
const FRAMES: usize = 32;
#[derive(Resource)]
struct Job {
    project: PathBuf,
    out: PathBuf,
    height: u32,
    target: Handle<Image>,
    manifest: Option<BakedManifest>,
    atlas: Option<image::RgbaImage>,
    frame: usize,
    clip: usize,
    warmup: u32,
    wait: u32,
    pending: bool,
    posed: bool,
    generation: u128,
    features: Features,
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(args.len() >= 3, "bake PROJECT OUT [HEIGHT=720]");
    let project = PathBuf::from(&args[1]).canonicalize().expect("project");
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).expect("output folder");
    let out = out.canonicalize().unwrap();
    assert!(
        out.starts_with(project.parent().unwrap()),
        "Keep baked images inside the source projects directory"
    );
    let height: u32 = args.get(3).map(|v| v.parse().unwrap()).unwrap_or(720);
    assert!((128..=1080).contains(&height));
    let mut features = std::fs::read(project.join("features.json"))
        .ok()
        .map(|data| serde_json::from_slice(&data).expect("features.json"))
        .unwrap_or(Features {
            mouth_animation: true,
            blink_animation: true,
            ..default()
        });
    // A release-level policy overrides even an older reviewed mouth-enabled rig.
    // Do not edit reviewed landmarks, authored eyes, source art or layer masks.
    let no_mouth=args.iter().skip(4).any(|arg|arg=="--no-mouth");
    assert!(args.iter().skip(4).all(|arg|arg=="--no-mouth"),"unknown bake option");
    if no_mouth {features.mouth_animation=false;}
    App::new()
        .insert_resource(Job {
            project,
            out,
            height,
            target: default(),
            manifest: None,
            atlas: None,
            frame: 0,
            clip: 0,
            warmup: 320,
            wait: 0,
            pending: false,
            posed: false,
            generation: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
            features,
        })
        .insert_resource(bevy::winit::WinitSettings::game())
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Offline avatar bake".into(),
                    resolution: WindowResolution::new(256, 128),
                    visible: false,
                    ..default()
                }),
                ..default()
            }),
            MeshAvatarPlugin,
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, step.before(MeshAvatarSystems))
        .run();
}
fn setup(
    mut commands: Commands,
    mut job: ResMut<Job>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<AvatarMaterial>>,
) {
    let project = AvatarProject::load(&job.project).expect("load avatar");
    let h = job.height;
    let scale = h as f32 / project.rig.image.height as f32;
    let w = (project.rig.image.width as f32 * scale).round() as u32;
    job.target = images.add(Image::new_target_texture(
        w,
        h,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(job.target.clone().into()),
        Msaa::Off,
    ));
    let e = project.spawn(
        &mut commands,
        &mut meshes,
        &mut images,
        &mut materials,
        Transform::from_xyz(0., -(h as f32) * 0.5, 0.).with_scale(Vec3::splat(scale)),
    );
    commands.queue(move |world: &mut World| {
        let mut a = world.get_mut::<MeshAvatar>(e).unwrap();
        a.auto_idle = false;
        a.automatic_step = false;
        a.sway_gain = 1.;
    });
    job.manifest = Some(BakedManifest {
        version: 1,
        frame_width: w,
        frame_height: h,
        columns: 4,
        rows: 4,
        fps: FPS as f32,
        frames: FRAMES,
        clips: BTreeMap::from([("idle".into(), vec![]), ("talk".into(), vec![])]),
    });
    job.atlas = Some(image::RgbaImage::new(w * 4, h * 4));
}
fn pose(frame: usize, talking: bool) -> Parameters {
    let t = frame as f64 / FRAMES as f64;
    let phase = std::f64::consts::TAU * t;
    let mut p = Parameters::default();
    p.breath = 0.5 - 0.5 * phase.cos();
    p.angle_z = phase.sin() * 0.8;
    p.body_angle_z = phase.sin() * 0.2;
    let blink = match frame {
        12 => 0.6,
        13 => 0.1,
        14 => 0.,
        15 => 0.55,
        _ => 1.,
    };
    p.eye_l_open = blink;
    p.eye_r_open = blink;
    if talking {
        p.mouth_open = 0.1 + 0.62 * (phase * 4.).sin().abs();
        p.mouth_form = 0.35 * (phase * 2.).sin();
    }
    p
}
fn step(mut commands: Commands, mut job: ResMut<Job>, mut avatars: Query<&mut MeshAvatar>) {
    if job.pending || job.clip >= 2 {
        return;
    }
    if job.warmup > 0 || !job.posed {
        for mut a in &mut avatars {
            let frame = if job.warmup > 0 {
                (320 - job.warmup) as usize % FRAMES
            } else {
                job.frame
            };
            a.parameters = job.features.pose(frame, job.clip == 1);
            a.stop_lip_sync();
            a.advance(1. / 32.);
            a.advance(1. / 32.);
        }
        job.posed = true;
    }
    // Settle ten complete logical loops before capture. Then advance exactly
    // 1/FPS per frame, independent of GPU readback latency or host frame rate.
    if job.warmup > 0 {
        job.warmup -= 1;
        // The last warm-up state is frame 31, not captured frame 0.
        // Force a real step to frame 0 before starting GPU readback.
        job.posed = false;
        return;
    }
    // Keep each fixed pose for three render frames, then request its readback.
    if job.wait < 3 {
        job.wait += 1;
        return;
    }
    job.pending = true;
    commands
        .spawn(Screenshot::image(job.target.clone()))
        .observe(captured);
}
fn captured(event: On<ScreenshotCaptured>, mut job: ResMut<Job>, mut exit: MessageWriter<AppExit>) {
    let mut rgba = event
        .image
        .clone()
        .try_into_dynamic()
        .expect("readback")
        .into_rgba8();
    // Transparent render targets hold premultiplied linear RGB. UI/PNG sampling
    // expects straight alpha. Undo premultiplication in LINEAR space.
    for p in rgba.pixels_mut() {
        let a = p[3] as f32 / 255.;
        for i in 0..3 {
            let c = p[i] as f32 / 255.;
            let linear = if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            };
            let straight = if a > 0. {
                (linear / a).clamp(0., 1.)
            } else {
                0.
            };
            let srgb = if straight <= 0.0031308 {
                straight * 12.92
            } else {
                1.055 * straight.powf(1. / 2.4) - 0.055
            };
            p[i] = (srgb * 255.).round() as u8;
        }
    }
    let (w, h) = rgba.dimensions();
    if matches!(job.frame, 0 | 13 | 14 | 16) {
        rgba.save(job.out.join(format!(
            "review-{}-{}.png",
            if job.clip == 0 { "idle" } else { "talk" },
            job.frame
        )))
        .expect("write review frame");
    }
    let index = job.frame % 16;
    image::imageops::replace(
        job.atlas.as_mut().unwrap(),
        &rgba,
        (index % 4) as i64 * w as i64,
        (index / 4) as i64 * h as i64,
    );
    if index == 15 {
        let clip = if job.clip == 0 { "idle" } else { "talk" };
        let file = format!("{}-{clip}-{}.png", job.generation, job.frame / 16);
        job.atlas
            .as_ref()
            .unwrap()
            .save(job.out.join(&file))
            .expect("write atlas");
        job.manifest
            .as_mut()
            .unwrap()
            .clips
            .get_mut(clip)
            .unwrap()
            .push(file);
        job.atlas = Some(image::RgbaImage::new(w * 4, h * 4));
    }
    job.frame += 1;
    job.wait = 0;
    job.pending = false;
    job.posed = false;
    if job.frame == FRAMES {
        job.frame = 0;
        job.clip += 1;
        if job.clip == 1 && !job.features.mouth_animation {
            let idle = job.manifest.as_ref().unwrap().clips["idle"].clone();
            job.manifest
                .as_mut()
                .unwrap()
                .clips
                .insert("talk".into(), idle);
            job.clip = 2;
        }
    }
    if job.clip == 2 {
        let mut metadata=serde_json::to_value(job.manifest.as_ref().unwrap()).unwrap();
        metadata["mouth_animation"]=serde_json::Value::Bool(job.features.mouth_animation);
        std::fs::write(
            job.out.join("baked.next.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .expect("write manifest");
        std::fs::rename(job.out.join("baked.next.json"), job.out.join("baked.json"))
            .expect("publish manifest");
        println!(
            "BAKE COMPLETE: {} (32 frames/clip; disabled mouths share idle atlases)",
            job.out.display()
        );
        exit.write(AppExit::Success);
    }
}
