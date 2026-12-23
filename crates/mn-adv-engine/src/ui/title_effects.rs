//! Subtle native title effects; no transforms on text or input hitboxes.
use super::*;

#[derive(Resource, Default)]
pub(super) struct TitleFxClock { age: f32, reduced: bool }
#[derive(Component, Default)]
pub(super) struct TitleMenuMotion { mix: f32 }
#[derive(Component)]
struct HoverLayer;
#[derive(Component)]
struct FlowerGlow { strength: f32 }
#[derive(Component)]
struct Dust { index: usize, diameter: f32, opacity: f32 }
const TITLE_DUST_COUNT: usize = 40;
#[derive(Component)]
struct LogoGlint {
    source: Handle<Image>, mask: Vec<u8>, width: u32, height: u32,
    last_tick: i32,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<TitleFxClock>().add_systems(Update,
        (tick, menus, hover_layers, flower_glow, dust, logo_glint, calligraphy_light).chain()
            .after(handle_actions).run_if(in_state(AppState::Title)));
}

pub(super) fn reset(commands: &mut Commands) {
    commands.insert_resource(TitleFxClock { age: 0., reduced: reduced_motion() });
}
fn reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    { web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element())
        .and_then(|e| e.get_attribute("data-reduced-motion")).as_deref() == Some("true") }
    #[cfg(not(target_arch = "wasm32"))]
    { false }
}
fn tick(time: Res<Time>, mut clock: ResMut<TitleFxClock>, loading: Query<(), With<LoadingRoot>>,
        modal: Query<(), With<ModalRoot>>) {
    clock.reduced = reduced_motion();
    if loading.is_empty() && modal.is_empty() && !clock.reduced {
        clock.age += time.delta_secs().min(0.05);
    }
}

pub(super) fn spawn_glint(stage: &mut ChildSpawnerCommands, logo: Handle<Image>, rect: [f32;4]) {
    let [x,y,w,h] = rect;
    stage.spawn((LogoGlint {source: logo.clone(),mask: vec![],width:0,height:0,last_tick:-1},
        ImageNode {color:Color::WHITE.with_alpha(0.),..ImageNode::new(logo)},
        Node {position_type:PositionType::Absolute,left:px(x*UNITY_UI_SCALE),top:px(y*UNITY_UI_SCALE),
            width:px(w*UNITY_UI_SCALE),height:px(h*UNITY_UI_SCALE),..default()},Pickable::IGNORE));
}
pub(super) fn spawn_menu_layers(parent: &mut ChildSpawnerCommands, hover: Handle<Image>, locale: Locale, index: usize) {
    parent.spawn((HoverLayer,ImageNode {color:Color::WHITE.with_alpha(0.),..ImageNode::new(hover)},
        Node {position_type:PositionType::Absolute,width:percent(100),height:percent(100),..default()},Pickable::IGNORE));
    let (cx,cy) = if locale == Locale::Mongolian {
        ([60.,61.,61.,62.,62.][index]*UNITY_UI_SCALE,101.*UNITY_UI_SCALE)
    } else { (82.*UNITY_UI_SCALE,44.*UNITY_UI_SCALE) };
    for (radius,strength) in [(27.,0.025),(20.,0.035),(12.,0.045)] {
        let radius = radius*UNITY_UI_SCALE;
        parent.spawn((FlowerGlow {strength},BackgroundColor(Color::NONE),
            Node {position_type:PositionType::Absolute,left:px(cx-radius),top:px(cy-radius),
                width:px(radius*2.),height:px(radius*2.),border_radius:BorderRadius::all(percent(50)),..default()},Pickable::IGNORE));
    }
}
pub(super) fn spawn_dust(stage: &mut ChildSpawnerCommands) {
    for index in 0..TITLE_DUST_COUNT {
        let size = 1.9+(index%4) as f32*0.55;
        // Low-opacity halo and compact warm-white core, not opaque snowflakes.
        for (diameter,opacity) in [(size*2.8,0.16),(size,1.0)] {
            stage.spawn((Dust {index,diameter,opacity},BackgroundColor(Color::NONE),Node {
                position_type:PositionType::Absolute,width:px(diameter),height:px(diameter),
                border_radius:BorderRadius::all(percent(50)),..default()},Pickable::IGNORE));
        }
    }
}
fn smooth(v:f32)->f32 {let v=v.clamp(0.,1.);v*v*(3.-2.*v)}
fn approach(current:f32,target:f32,dt:f32)->f32 {
    let step=dt.max(0.).min(0.05)/0.18;
    if current<target {(current+step).min(target)} else {(current-step).max(target)}
}
fn menus(time:Res<Time>,clock:Res<TitleFxClock>,modal:Query<(),With<ModalRoot>>,
    mut buttons:Query<(&Interaction,&TitleImageButton,&mut TitleMenuMotion,Option<&DisabledButton>,&mut ImageNode)>) {
    for (interaction,spec,mut motion,disabled,mut image) in &mut buttons {
        let target=if disabled.is_none() && modal.is_empty() && *interaction!=Interaction::None {1.} else {0.};
        motion.mix=if clock.reduced {target} else {approach(motion.mix,target,time.delta_secs())};
        image.image=spec.normal.clone();
        let brightness=if *interaction==Interaction::Pressed && disabled.is_none() {0.78} else {1.};
        let opacity=if disabled.is_some() {0.45} else {1.};
        image.color=Color::srgba(brightness,brightness,brightness,opacity*(1.-smooth(motion.mix)));
    }
}
fn hover_layers(buttons:Query<(&TitleMenuMotion,&Interaction,Option<&DisabledButton>)>,
    mut layers:Query<(&ChildOf,&mut ImageNode),With<HoverLayer>>) {
    for (parent,mut image) in &mut layers {
        if let Ok((motion,interaction,disabled))=buttons.get(parent.parent()) {
            let brightness=if *interaction==Interaction::Pressed {0.78} else {1.};
            image.color=Color::srgba(brightness,brightness,brightness,
                if disabled.is_some() {0.} else {smooth(motion.mix)});
        }
    }
}
fn flower_glow(clock:Res<TitleFxClock>,buttons:Query<(&TitleMenuMotion,&Interaction)>,
    mut glows:Query<(&ChildOf,&FlowerGlow,&mut BackgroundColor)>) {
    for (parent,glow,mut color) in &mut glows {
        let alpha=buttons.get(parent.parent()).map(|(m,i)| {
            if clock.reduced || *i==Interaction::Pressed {0.} else {
                smooth(m.mix)*glow.strength*(0.5+0.5*(clock.age*std::f32::consts::TAU/3.8).sin())
            }
        }).unwrap_or(0.);
        color.0=Color::srgba(1.,0.95,0.75,alpha);
    }
}
fn dust_position(index:usize,t:f32)->(f32,f32,f32) {
    // Bounded atmospheric band: never cross the left menu or logo.
    let phase=(t/(16.+(index%9) as f32*0.9)+index as f32*0.137).fract();
    let x=540.+((index*73)%690) as f32+10.*(phase*std::f32::consts::TAU).sin();
    let y=if index%4==0 {650.-phase*210.} else {380.-phase*310.};
    let peak=0.62+(index%4) as f32*0.055;
    let alpha=smooth(phase/0.15)*smooth((1.-phase)/0.15)*peak;
    (x,y,alpha)
}
fn dust(clock:Res<TitleFxClock>,mut particles:Query<(&Dust,&mut Node,&mut BackgroundColor)>) {
    for (particle,mut node,mut color) in &mut particles {
        let (x,y,alpha)=dust_position(particle.index,clock.age);
        node.left=px(x-particle.diameter/2.);node.top=px(y-particle.diameter/2.);
        color.0=Color::srgba(1.,0.97,0.82,if clock.reduced {0.} else {
            alpha*particle.opacity*smooth(clock.age/1.2)
        });
    }
}
fn sweep_position(t:f32)->Option<f32> {
    // 1.6 second pass, followed by a long quiet interval. First pass at 1 sec.
    if t<1. {return None;}
    let phase=(t-1.).rem_euclid(9.);
    (phase<1.6).then_some(-0.25+phase/1.6*1.55)
}
fn logo_glint(clock:Res<TitleFxClock>,mut images:ResMut<Assets<Image>>,
    mut logos:Query<(&mut LogoGlint,&mut ImageNode)>) {
    for (mut glint,mut node) in &mut logos {
        if clock.reduced {node.color=Color::WHITE.with_alpha(0.);continue;}
        let Some(sweep)=sweep_position(clock.age) else {node.color=Color::WHITE.with_alpha(0.);continue;};
        if glint.mask.is_empty() {
            let Some(source)=images.get(&glint.source) else {continue;};
            if source.texture_descriptor.format!=TextureFormat::Rgba8UnormSrgb && source.texture_descriptor.format!=TextureFormat::Rgba8Unorm {continue;}
            let Some(data)=source.data.as_ref() else {continue;};
            glint.width=source.width();glint.height=source.height();
            glint.mask=data.chunks_exact(4).map(|p| {
                // Exclude shadow and transparent margins from the shine.
                let light=p[0].max(p[1]).max(p[2]) as f32/255.;
                (p[3] as f32*smooth((light-0.24)/0.5)) as u8
            }).collect();
            node.image=images.add(Image::new(Extent3d {width:glint.width,height:glint.height,depth_or_array_layers:1},
                TextureDimension::D2,vec![0;glint.mask.len()*4],TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD|RenderAssetUsages::RENDER_WORLD));
        }
        node.color=Color::WHITE;
        let frame=(clock.age*24.).floor() as i32;
        if frame==glint.last_tick {continue;}
        glint.last_tick=frame;
        let Some(output)=images.get_mut(&node.image) else {continue;};
        let Some(data)=output.data.as_mut() else {continue;};
        for (i,pixel) in data.chunks_exact_mut(4).enumerate() {
            let x=(i%glint.width as usize) as f32/glint.width as f32;
            let y=(i/glint.width as usize) as f32/glint.height as f32;
            let d=((x+y*0.18-sweep)/0.085).abs();
            let strength=smooth(1.-d)*0.32;
            pixel.copy_from_slice(&[255,239,180,(glint.mask[i] as f32*strength) as u8]);
        }
    }
}
// The lettering is baked into the illustration. A conservative seeded mask
// isolates its ink, rather than applying a rectangular glow to the backdrop.
const CALLIGRAPHY_WIDTH: u32 = 130;
const CALLIGRAPHY_HEIGHT: u32 = 950;
fn CALLIGRAPHY_MASK() -> &'static [u8] { game_asset_bytes!("assets/ui/title-psd/calligraphy-mask-r89.bin", "../../../../examples/mongolian-wind-demo/assets/ui/title-psd/calligraphy-mask-r89.bin") }
#[derive(Component)]
struct CalligraphyLight { ready: bool, last_tick: i32 }
pub(super) fn spawn_calligraphy(stage: &mut ChildSpawnerCommands) {
    stage.spawn((CalligraphyLight {ready:false,last_tick:-1},
        ImageNode {color:Color::WHITE.with_alpha(0.),..default()},
        Node {position_type:PositionType::Absolute,left:px(1735.*UNITY_UI_SCALE),top:px(115.*UNITY_UI_SCALE),
            width:px(CALLIGRAPHY_WIDTH as f32*UNITY_UI_SCALE),height:px(CALLIGRAPHY_HEIGHT as f32*UNITY_UI_SCALE),..default()},
        Pickable::IGNORE));
}
fn calligraphy_strength(t:f32,y:f32)->f32 {
    // The original letters are already bright yellow. Use a distinct warm-white
    // crest, broad enough to be visible at normal browser scale, not just zoomed.
    let breathing=0.02+0.035*(0.5+0.5*(t*std::f32::consts::TAU/6.5).sin());
    let phase=(t-1.6).rem_euclid(7.5);
    let sweep=if t>=1.6 && phase<5.0 {
        let center=-0.20+phase/5.0*1.4;
        smooth(1.-((y-center)/0.16).abs())*0.84
    } else {0.};
    (breathing+sweep)*smooth(t/1.4)
}
fn calligraphy_light(clock:Res<TitleFxClock>,mut images:ResMut<Assets<Image>>,
    mut letters:Query<(&mut CalligraphyLight,&mut ImageNode)>) {
    for (mut light,mut node) in &mut letters {
        if clock.reduced {node.color=Color::WHITE.with_alpha(0.);continue;}
        if !light.ready {
            node.image=images.add(Image::new(Extent3d {width:CALLIGRAPHY_WIDTH,height:CALLIGRAPHY_HEIGHT,depth_or_array_layers:1},
                TextureDimension::D2,vec![0;CALLIGRAPHY_MASK().len()*4],TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD|RenderAssetUsages::RENDER_WORLD));
            light.ready=true;
        }
        node.color=Color::WHITE;
        let tick=(clock.age*24.).floor() as i32;
        if tick==light.last_tick {continue;}
        light.last_tick=tick;
        let Some(output)=images.get_mut(&node.image) else {continue;};
        let Some(data)=output.data.as_mut() else {continue;};
        for (y,row) in data.chunks_exact_mut(CALLIGRAPHY_WIDTH as usize*4).enumerate() {
            let strength=calligraphy_strength(clock.age,y as f32/CALLIGRAPHY_HEIGHT as f32);
            for (x,pixel) in row.chunks_exact_mut(4).enumerate() {
                let alpha=CALLIGRAPHY_MASK()[y*CALLIGRAPHY_WIDTH as usize+x] as f32*strength;
                pixel.copy_from_slice(&[255,253,239,alpha as u8]);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn calligraphy_mask_is_bounded_and_does_not_light_background() {
        assert_eq!(CALLIGRAPHY_MASK().len(),(CALLIGRAPHY_WIDTH*CALLIGRAPHY_HEIGHT) as usize);
        let ink=CALLIGRAPHY_MASK().iter().filter(|&&a|a>0).count();
        assert!((14000..18000).contains(&ink));
        for y in 0..CALLIGRAPHY_HEIGHT as usize {
            assert_eq!(CALLIGRAPHY_MASK()[y*130],0);
            assert_eq!(CALLIGRAPHY_MASK()[y*130+129],0);
        }
        assert!(CALLIGRAPHY_MASK()[..130].iter().all(|&a|a==0));
        assert!(CALLIGRAPHY_MASK()[949*130..].iter().all(|&a|a==0));
    }
    #[test] fn calligraphy_light_flows_downward_without_flashing() {
        assert_eq!(calligraphy_strength(0.,0.5),0.);
        for frame in 1..1500 {
            for y in [0.,0.25,0.5,0.75,1.] {
                let t=frame as f32/60.;
                let now=calligraphy_strength(t,y);
                assert!((0.0..=0.90).contains(&now));
                assert!((now-calligraphy_strength(t-1./60.,y)).abs()<0.04);
            }
        }
        assert!(calligraphy_strength(3.2,0.23)>calligraphy_strength(3.2,0.8));
        assert!(calligraphy_strength(5.2,0.80)>calligraphy_strength(5.2,0.23));
    }
    #[test] fn calligraphy_peak_has_visible_contrast_at_normal_scale() {
        let peak=calligraphy_strength(4.1,0.5);
        let quiet=calligraphy_strength(7.0,0.5);
        assert!(peak>0.84 && quiet<0.06);
        // Compare against the original yellow stroke (blue about 145/255).
        assert!((239.-145.)*(peak-quiet)>70.);
    }
    #[test] fn hover_is_clamped_and_reversible() {
        let mut a=0.;for _ in 0..20 {a=approach(a,1.,0.016);}assert_eq!(a,1.);
        let b=approach(a,0.,0.016);assert!(b>0. && b<1.);
        for _ in 0..20 {a=approach(a,0.,0.016);}assert_eq!(a,0.);
    }
    #[test] fn dust_avoids_menu_and_has_no_visible_wrap() {
        for index in 0..TITLE_DUST_COUNT {for frame in 0..1200 {
            let (x,y,a)=dust_position(index,frame as f32/10.);
            assert!((520.0..1260.0).contains(&x));assert!((25.0..670.0).contains(&y));
            assert!((0.0..=0.8).contains(&a));
        }}
    }
    #[test] fn dust_has_enough_visible_particles_without_becoming_snow() {
        assert_eq!(TITLE_DUST_COUNT,40);
        for t in [2.,5.,9.,15.,22.,35.] {
            let visible=(0..TITLE_DUST_COUNT).filter(|&i| dust_position(i,t).2>0.4).count();
            assert!(visible>=25);
        }
    }
    #[test] fn logo_sweep_has_long_quiet_intervals() {
        assert_eq!(sweep_position(0.),None);assert!(sweep_position(1.8).is_some());
        assert_eq!(sweep_position(4.),None);assert_eq!(sweep_position(9.9),None);
        assert!(sweep_position(10.8).is_some());
    }
}
