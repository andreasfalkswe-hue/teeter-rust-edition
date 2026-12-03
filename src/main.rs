use bevy::prelude::*;
use bevy::window::{WindowPlugin,PresentMode};
use bevy::render::camera::{Projection,Exposure};
use bevy::gltf::GltfAssetLabel;
use bevy::core_pipeline::tonemapping::Tonemapping;
mod reference_camera;
fn main(){
    App::new()
    .insert_resource(ClearColor(Color::srgb_u8(16,19,25)))
    .insert_resource(AmbientLight{color:Color::srgb_u8(184,207,255),brightness:150.0,..default()})
    .add_plugins(DefaultPlugins.set(WindowPlugin{primary_window:Some(Window{
        title:"TEETER 0.71D-R001 | Arena visual reference".into(),
        canvas:Some("#game".into()),fit_canvas_to_parent:true,present_mode:PresentMode::AutoVsync,..default()
    }),..default()}))
    .add_systems(Startup,setup)
    .add_systems(Update,(report_loaded,calibrate_exposure))
    .run();
}
fn setup(mut commands:Commands,assets:Res<AssetServer>){
    let c=reference_camera::CAMERA;
    commands.spawn((Camera3d::default(),Camera{hdr:true,..default()},Tonemapping::AcesFitted,Exposure{ev100:4.7},Projection::Perspective(PerspectiveProjection{fov:c[7].to_radians(),near:0.1,far:100.0,..default()}),
        Transform{translation:Vec3::new(c[0],c[1],c[2]),rotation:Quat::from_xyzw(c[3],c[4],c[5],c[6]),..default()}));
    commands.spawn(SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("arena.glb"))));
    // Initial light approximation. Original camera and captured mesh/material geometry are preserved;
    // matching Three.js hemisphere, tone mapping, shadows and custom beams is a separate visual gate.
    for (pos,color,lumens) in [
        (Vec3::new(3.,7.,4.),Color::srgb_u8(255,225,184),1800.),
        (Vec3::new(-4.,5.,-4.),Color::srgb_u8(141,186,255),2100.),
        (Vec3::new(0.,6.,-5.),Color::srgb_u8(255,196,138),1250.)
    ]{
        commands.spawn((SpotLight{color,intensity:lumens,range:30.,outer_angle:0.55,inner_angle:0.1925,shadows_enabled:false,..default()},Transform::from_translation(pos).looking_at(Vec3::ZERO,Vec3::Y)));
    }
}

fn report_loaded(meshes:Query<&Mesh3d>,mut sent:Local<bool>){if !*sent&&meshes.iter().count()>20{*sent=true;info!("TEETER_SCENE_READY {}",meshes.iter().count());}}

// R001b diagnostic: select candidate exposure with keys 1–7; geometry and physics unchanged.
fn calibrate_exposure(keys:Res<ButtonInput<KeyCode>>,mut camera:Query<&mut Exposure,With<Camera3d>>){
    for (key,ev) in [(KeyCode::Digit1,1.7),(KeyCode::Digit2,2.7),(KeyCode::Digit3,3.7),(KeyCode::Digit4,4.7),(KeyCode::Digit5,5.7),(KeyCode::Digit6,6.7),(KeyCode::Digit7,7.7)] {
        if keys.just_pressed(key){for mut exposure in &mut camera{exposure.ev100=ev;}info!("TEETER_EXPOSURE {:.1}",ev);}
    }
}
