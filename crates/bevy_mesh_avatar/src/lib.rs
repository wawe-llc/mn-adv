//! Native 2D mesh avatars for Bevy 0.18. No embedded JS/WebView.
pub mod baked;
pub mod kana;
pub mod physics;
pub mod project;
mod render;
pub mod rig;
pub mod sprites;
use bevy::prelude::*;
pub use project::{AvatarProject, AvatarResult};
pub use render::{AvatarMaterial, MeshAvatarPlugin, MeshAvatarSystems};
pub use rig::Parameters;
use std::sync::Arc;
/// Attach a project with `AvatarProject::spawn`. Edit parameters in a system
/// ordered before `MeshAvatarSystems`. Root Transform/Visibility work normally.
#[derive(Component)]
pub struct MeshAvatar {
    pub rig: Arc<rig::Rig>,
    pub parameters: Parameters,
    pub auto_idle: bool,
    pub automatic_step: bool,
    pub voice_level: f64,
    pub speaking: bool,
    pub sway_gain: f64,
    pub opacity: f32,
    pub(crate) pose: Parameters,
    pub(crate) physics: physics::Physics,
    pub(crate) sprites: sprites::SpriteState,
    pub(crate) placements: std::collections::HashMap<String, sprites::Placement>,
    pub(crate) covered: [bool; 2],
    pub(crate) drawn_eyes: [bool; 2],
    pub(crate) drawn_mouth: bool,
    pub(crate) elapsed: f64,
    lip_sync: kana::LipSync,
}
impl MeshAvatar {
    pub fn new(rig: Arc<rig::Rig>) -> Self {
        Self {
            physics: physics::Physics::new(&rig),
            rig,
            parameters: Default::default(),
            auto_idle: true,
            automatic_step: true,
            voice_level: 0.,
            speaking: false,
            sway_gain: 1.,
            opacity: 1.,
            pose: Default::default(),
            sprites: Default::default(),
            placements: Default::default(),
            covered: [false; 2],
            drawn_eyes: [false; 2],
            drawn_mouth: false,
            elapsed: 0.,
            lip_sync: Default::default(),
        }
    }
    pub fn hold_mouth(&mut self, vowel: char) {
        self.lip_sync.hold(vowel);
    }
    pub fn speak_kana(&mut self, text: &str, morae_per_second: f64, looped: bool) {
        self.lip_sync.speak(text, morae_per_second, looped);
    }
    pub fn stop_lip_sync(&mut self) {
        self.lip_sync.stop();
        self.speaking = false;
        self.voice_level = 0.;
    }
    /// Deterministic manual advance for fixed-pose/offline rendering. Idle motion
    /// here is intentionally simple; the web Motion scheduler is not required.
    pub fn advance(&mut self, dt: f64) {
        if !dt.is_finite() || dt < 0. {
            return;
        }
        let dt = dt.min(0.05);
        self.elapsed += dt;
        let mut p = self.parameters;
        if self.auto_idle {
            let t = self.elapsed;
            let phase = (t / 3.8).fract();
            p.breath = if phase < 0.4 {
                rig::smooth(0., 0.4, phase)
            } else {
                1. - rig::smooth(0.4, 0.88, phase)
            };
            p.angle_z += (t * 0.73).sin() * 1.8;
            p.body_angle_z += (t * 0.41).sin() * 0.7;
            let b = t % 4.3;
            let open = if (1.5..1.67).contains(&b) {
                let x = (b - 1.5) / 0.17;
                if x < 0.45 {
                    1. - x / 0.45
                } else {
                    (x - 0.45) / 0.55
                }
            } else {
                1.
            };
            p.eye_l_open *= open;
            p.eye_r_open *= open;
        }
        if let Some((open, form)) = self.lip_sync.update(dt) {
            p.mouth_open = open;
            p.mouth_form = form;
        } else if self.speaking {
            p.mouth_open = self.voice_level.clamp(0., 1.).powf(0.7) * 0.9;
        }
        self.pose = p;
        self.physics.gain = if self.sway_gain.is_finite() {
            self.sway_gain.clamp(0., 4.)
        } else {
            1.
        };
        self.physics.step(&self.rig, &p, dt);
        let (placements, covered) = self.sprites.update(&p, dt);
        self.placements = placements;
        self.covered = covered;
    }
    pub fn current_parameters(&self) -> Parameters {
        self.pose
    }
}
