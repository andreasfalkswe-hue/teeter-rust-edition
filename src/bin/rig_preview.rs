use bevy::{prelude::*,scene::SceneInstanceReady,gltf::GltfAssetLabel,core_pipeline::tonemapping::Tonemapping,render::camera::{Projection,Exposure},window::WindowPlugin};
#[path="../rig_camera.rs"] mod rig_camera;
#[derive(Component)]struct Clip{graph:Handle<AnimationGraph>,index:AnimationNodeIndex}
fn main(){
 App::new().insert_resource(ClearColor(Color::srgb_u8(16,19,25)))
 .insert_resource(AmbientLight{color:Color::srgb_u8(184,207,255),brightness:150.0,..default()})
 .add_plugins(DefaultPlugins.set(AssetPlugin{meta_check:bevy::asset::AssetMetaCheck::Never,..default()}).set(WindowPlugin{primary_window:Some(Window{canvas:Some("#game".into()),fit_canvas_to_parent:true,..default()}),..default()}))
 .add_systems(Startup,setup).add_systems(Update,verify_motion).run();
}
fn setup(mut commands:Commands,assets:Res<AssetServer>,mut graphs:ResMut<Assets<AnimationGraph>>){
 let (graph,index)=AnimationGraph::from_clip(assets.load(GltfAssetLabel::Animation(0).from_asset("artists-rig.glb")));
 commands.spawn((Clip{graph:graphs.add(graph),index},SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("artists-rig.glb"))))).observe(start_clip);
 commands.spawn(SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("arena-static.glb"))));
 let c=rig_camera::CAMERA;
 commands.spawn((Camera3d::default(),Camera{hdr:true,..default()},Tonemapping::AcesFitted,Exposure{ev100:5.7},Projection::Perspective(PerspectiveProjection{fov:c[7].to_radians(),near:0.1,far:100.0,..default()}),Transform{translation:Vec3::new(c[0],c[1],c[2]),rotation:Quat::from_xyzw(c[3],c[4],c[5],c[6]),..default()}));
 for (pos,color,lumens) in [(Vec3::new(3.,7.,4.),Color::srgb_u8(255,225,184),1800.),(Vec3::new(-4.,5.,-4.),Color::srgb_u8(141,186,255),2100.),(Vec3::new(0.,6.,-5.),Color::srgb_u8(255,196,138),1250.)]{
 commands.spawn((SpotLight{color,intensity:lumens,range:30.,outer_angle:0.55,inner_angle:0.1925,shadows_enabled:false,..default()},Transform::from_translation(pos).looking_at(Vec3::ZERO,Vec3::Y)));
 }
}
fn start_clip(trigger:Trigger<SceneInstanceReady>,mut commands:Commands,children:Query<&Children>,clips:Query<&Clip>,mut players:Query<&mut AnimationPlayer>){
 if let Ok(clip)=clips.get(trigger.target()){
 let mut n=0;for child in children.iter_descendants(trigger.target()){
 if let Ok(mut p)=players.get_mut(child){p.play(clip.index).repeat();commands.entity(child).insert(AnimationGraphHandle(clip.graph.clone()));n+=1;}
 }info!("TEETER_RIG_PLAYERS {}",n);
 }
}
fn verify_motion(q:Query<(&Name,&Transform)>,players:Query<&AnimationPlayer>,mut old:Local<std::collections::HashMap<String,Transform>>,mut sent:Local<bool>){
 if *sent||players.is_empty(){return}
 let mut changed=0;let mut total=0;
 for(n,t)in &q{if !n.as_str().starts_with("port_"){continue}total+=1;
 if let Some(p)=old.get(n.as_str()){if p.translation.distance(t.translation)>0.001||p.rotation.dot(t.rotation).abs()<0.99999{changed+=1;}}
 else{old.insert(n.as_str().to_string(),*t);}
 }
 if total>20&&changed>8{*sent=true;info!("TEETER_RIG_MOVING {} of {}",changed,total);}
}
