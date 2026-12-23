use crate::{
    project::build_grid,
    rig::{HandWeights, Point, Weights},
    sprites::{Placement, mouth_inner, place_mouth},
    *,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    image::ImageSampler,
    mesh::{Indices, PrimitiveTopology},
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};
#[derive(Clone, ShaderType, Debug)]
pub struct Uniforms {
    pub rect: Vec4,
    pub flags: Vec4,
    pub eye_box: [Vec4; 2],
    pub eye_top: [Vec4; 12],
    pub eye_bot: [Vec4; 12],
    pub eye_state: [Vec4; 2],
    pub mouth: Vec4,
    pub mouth_state: Vec4,
    pub cheeks: Vec4,
}
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AvatarMaterial {
    #[uniform(0)]
    pub data: Uniforms,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}
impl Material2d for AvatarMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://bevy_mesh_avatar/avatar.wgsl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeshAvatarSystems;
pub struct MeshAvatarPlugin;
impl Plugin for MeshAvatarPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "avatar.wgsl");
        app.add_plugins(Material2dPlugin::<AvatarMaterial>::default())
            .add_systems(Update, (advance, draw).chain().in_set(MeshAvatarSystems));
    }
}
#[derive(Component)]
struct Layer {
    owner: Entity,
    name: String,
    rest: Vec<Point>,
    weights: Vec<Weights>,
    hand: Vec<HandWeights>,
    inner: Vec<f64>,
    mesh: Handle<Mesh>,
    material: Handle<AvatarMaterial>,
    kind: Kind,
    rect: [f64; 4],
}
enum Kind {
    Base,
    Eye(usize, String),
    Sprite,
    Hand,
    Tassel(usize),
}
impl AvatarProject {
    pub fn spawn(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
        materials: &mut Assets<AvatarMaterial>,
        transform: Transform,
    ) -> Entity {
        let rig = &self.rig;
        let mut avatar = MeshAvatar::new(rig.clone());
        for i in 0..2 {
            avatar.drawn_eyes[i] = ["eyes_half", "eyes_closed", "eyes_smile"]
                .iter()
                .all(|n| self.layers.iter().any(|l| l.name == format!("{n}_{i}")));
        }
        avatar.drawn_mouth = ["mouth_a", "mouth_a_half", "mouth_i", "mouth_o"]
            .iter()
            .all(|n| self.layers.iter().any(|l| l.name == *n));
        let root = commands
            .spawn((
                Name::new("Mesh Avatar"),
                avatar,
                transform,
                Visibility::default(),
            ))
            .id();
        let mask = &self
            .layers
            .iter()
            .find(|l| l.name == "hairmask")
            .expect("validated project")
            .image;
        for (index, layer) in self
            .layers
            .iter()
            .filter(|l| l.name != "hairmask")
            .enumerate()
        {
            let kind = if layer.sprite {
                Kind::Sprite
            } else if layer.name == "base" {
                Kind::Base
            } else if layer.name == "hand" {
                Kind::Hand
            } else if layer.name.starts_with("eye0_") || layer.name.starts_with("eye1_") {
                Kind::Eye(
                    if layer.name.starts_with("eye0") { 0 } else { 1 },
                    layer.name[5..].into(),
                )
            } else {
                Kind::Tassel(
                    rig.accessories
                        .iter()
                        .position(|a| a.name == layer.name)
                        .unwrap(),
                )
            };
            let cell = match &kind {
                Kind::Base => rig.mesh.base_cell,
                Kind::Hand => rig.mesh.hand_cell,
                Kind::Tassel(_) => rig.mesh.tassel_cell,
                Kind::Eye(_, p) if p == "ball" => rig.mesh.eye_ball_cell,
                Kind::Eye(_, _) => rig.mesh.eye_cell,
                Kind::Sprite => rig.mesh.sprite_cell,
            };
            let grid = build_grid(
                layer.rect,
                cell,
                &layer.image,
                if matches!(kind, Kind::Base) {
                    Some(&rig.mesh.fine)
                } else {
                    None
                },
            );
            let weights = grid
                .rest
                .iter()
                .map(|&p| {
                    let hair = if matches!(kind, Kind::Base) {
                        mask.get_pixel(
                            p[0].round().clamp(0., (rig.image.width - 1) as f64) as u32,
                            p[1].round().clamp(0., (rig.image.height - 1) as f64) as u32,
                        )[0] as f64
                            / 255.
                    } else {
                        0.
                    };
                    rig.weights(p, hair)
                })
                .collect();
            let hand = if matches!(kind, Kind::Hand) {
                grid.rest.iter().map(|&p| rig.hand_weights(p)).collect()
            } else {
                Vec::new()
            };
            let inner = grid
                .rest
                .iter()
                .map(|&p| {
                    if layer.name.starts_with("mouth") {
                        mouth_inner(rig, p)
                    } else {
                        0.
                    }
                })
                .collect();
            let positions: Vec<[f32; 3]> = grid
                .rest
                .iter()
                .map(|p| {
                    [
                        (p[0] - rig.image.width as f64 * 0.5) as f32,
                        (rig.image.height as f64 - p[1]) as f32,
                        0.,
                    ]
                })
                .collect();
            let mesh = meshes.add(
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, grid.uv)
                .with_inserted_indices(Indices::U32(grid.indices)),
            );
            // Match WebGL's premultiplied texture filtering, then unpremultiply in the
            // shader before Bevy's linear-space alpha blend. Avoid dark fringe halos.
            let mut pixels = layer.image.clone().into_raw();
            for p in pixels.chunks_exact_mut(4) {
                for c in 0..3 {
                    p[c] = ((p[c] as u32 * p[3] as u32 + 127) / 255) as u8;
                }
            }
            let mut image = Image::new(
                Extent3d {
                    width: layer.image.width(),
                    height: layer.image.height(),
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8Unorm,
                RenderAssetUsages::default(),
            );
            image.sampler = ImageSampler::linear();
            let texture = images.add(image);
            let face = match &kind {
                Kind::Base => 1.,
                Kind::Eye(i, p) if p == "ball" => 2. + *i as f32,
                _ => 0.,
            };
            let data = uniforms(
                rig,
                layer.rect,
                face,
                &Parameters::default(),
                1.,
                [false; 2],
                false,
            );
            let material = materials.add(AvatarMaterial { data, texture });
            commands.spawn((
                Name::new(layer.name.clone()),
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0., 0., index as f32 * 0.01),
                Visibility::default(),
                NoFrustumCulling,
                ChildOf(root),
                Layer {
                    owner: root,
                    name: layer.name.clone(),
                    rest: grid.rest,
                    weights,
                    hand,
                    inner,
                    mesh,
                    material,
                    kind,
                    rect: layer.rect,
                },
            ));
        }
        root
    }
}
fn uniforms(
    r: &rig::Rig,
    rect: [f64; 4],
    face: f32,
    p: &Parameters,
    alpha: f32,
    drawn: [bool; 2],
    mouth: bool,
) -> Uniforms {
    Uniforms {
        rect: Vec4::from_array(rect.map(|v| v as f32)),
        flags: Vec4::new(face, alpha, p.blush as f32, 0.),
        eye_box: std::array::from_fn(|i| {
            Vec4::new(r.eyes[i].x0 as f32, r.eyes[i].x1 as f32, 0., 0.)
        }),
        eye_top: std::array::from_fn(|i| {
            Vec4::from_array(std::array::from_fn(|j| {
                r.eyes[(i * 4 + j) / 24].top[(i * 4 + j) % 24] as f32
            }))
        }),
        eye_bot: std::array::from_fn(|i| {
            Vec4::from_array(std::array::from_fn(|j| {
                r.eyes[(i * 4 + j) / 24].bot[(i * 4 + j) % 24] as f32
            }))
        }),
        eye_state: std::array::from_fn(|i| {
            Vec4::new(
                if drawn[i] {
                    1.
                } else if i == 0 {
                    p.eye_r_open as f32
                } else {
                    p.eye_l_open as f32
                },
                if i == 0 {
                    p.eye_smile as f32
                } else {
                    p.eye_smile_l.unwrap_or(p.eye_smile) as f32
                },
                p.gaze_x as f32 * 7. * if i == 0 { 1. } else { 0.85 },
                -p.gaze_y as f32 * 7. * 0.6,
            )
        }),
        mouth: Vec4::new(
            r.mouth.cx as f32,
            r.mouth.cy as f32,
            r.mouth.angle as f32,
            r.mouth.half_len as f32,
        ),
        mouth_state: Vec4::new(
            if mouth { 0. } else { p.mouth_open as f32 },
            p.mouth_form as f32,
            r.mouth.bow as f32,
            0.,
        ),
        cheeks: Vec4::new(
            r.cheeks[0][0] as f32,
            r.cheeks[0][1] as f32,
            r.cheeks[1][0] as f32,
            r.cheeks[1][1] as f32,
        ),
    }
}
fn advance(time: Res<Time>, mut avatars: Query<&mut MeshAvatar>) {
    for mut a in &mut avatars {
        if a.automatic_step {
            a.advance(time.delta_secs_f64());
        }
    }
}
fn draw(
    avatars: Query<&MeshAvatar>,
    layers: Query<&Layer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<AvatarMaterial>>,
) {
    for l in &layers {
        let Ok(a) = avatars.get(l.owner) else {
            continue;
        };
        let r = &a.rig;
        let p = &a.pose;
        let mut alpha = 1.;
        let mut face = 0.;
        let mut placement = Placement {
            alpha: 1.,
            squash: 1.,
            width: 1.,
        };
        let hf = r.hand_frame(p);
        match &l.kind {
            Kind::Base => face = 1.,
            Kind::Eye(i, part) => {
                let open = if a.drawn_eyes[*i] {
                    1.
                } else if *i == 0 {
                    p.eye_r_open
                } else {
                    p.eye_l_open
                };
                let smile = if *i == 0 {
                    p.eye_smile
                } else {
                    p.eye_smile_l.unwrap_or(p.eye_smile)
                };
                alpha = if a.drawn_eyes[*i] && a.covered[*i] {
                    0.
                } else {
                    rig::eye_alpha(part, open, smile)
                };
                if part == "ball" {
                    face = 2. + *i as f32;
                }
            }
            Kind::Sprite => {
                placement = a.placements.get(&l.name).copied().unwrap_or_default();
                alpha = placement.alpha;
                if l.name.starts_with("mouth") && !a.drawn_mouth {
                    alpha = 0.;
                }
                if l.name.starts_with("eyes_") {
                    let i = usize::from(l.name.ends_with("_1"));
                    if !a.drawn_eyes[i] {
                        alpha = 0.;
                    }
                }
            }
            _ => {}
        }
        if let Some(material) = materials.get_mut(&l.material) {
            material.data = uniforms(
                r,
                l.rect,
                face,
                p,
                alpha as f32 * a.opacity.clamp(0., 1.),
                a.drawn_eyes,
                a.drawn_mouth,
            );
        }
        if alpha <= 0.001 {
            continue;
        }
        let Some(mesh) = meshes.get_mut(&l.mesh) else {
            continue;
        };
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        for (i, &xy) in l.rest.iter().enumerate() {
            let q = match &l.kind {
                Kind::Base => r.deform(xy, &l.weights[i], p, &a.physics.output),
                Kind::Eye(e, part) => {
                    let open = if a.drawn_eyes[*e] {
                        1.
                    } else if *e == 0 {
                        p.eye_r_open
                    } else {
                        p.eye_l_open
                    };
                    let smile = if *e == 0 {
                        p.eye_smile
                    } else {
                        p.eye_smile_l.unwrap_or(p.eye_smile)
                    };
                    let y = rig::eye_y(&r.eyes[*e], part, xy, open, smile);
                    r.deform([xy[0], y], &l.weights[i], p, &a.physics.output)
                }
                Kind::Hand => r.deform_hand(xy, &l.hand[i], p, hf.as_ref().unwrap()),
                Kind::Tassel(t) => {
                    physics::deform_tassel(xy, r.accessories[*t].pivot, &a.physics.chains[*t])
                }
                Kind::Sprite => r.deform(
                    place_mouth(r, xy, l.inner[i], placement),
                    &l.weights[i],
                    p,
                    &a.physics.output,
                ),
            };
            vertices[i] = [
                (q[0] - r.image.width as f64 * 0.5) as f32,
                (r.image.height as f64 - q[1]) as f32,
                0.,
            ];
        }
    }
}
