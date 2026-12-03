//! Live Rust simulation -> original Bevy skinned scene. Diagnostic, not final pose parity.
use bevy::{prelude::*,gltf::GltfAssetLabel,core_pipeline::tonemapping::Tonemapping,render::camera::{Projection,Exposure},window::{WindowPlugin,PrimaryWindow},input::touch::{TouchInput,TouchPhase}};
use teeter_rust_edition::{gesture::Gestures,session::{Phase,Round}};
#[path="../rig_camera.rs"] mod rig_camera;
#[derive(Component)]struct LiveBoard;
#[derive(Component)]struct LiveStage;
#[derive(Resource)]struct Live{round:Round,gestures:Gestures,ready:bool,start:f64,air_reported:bool,board_reported:bool,landings:u32}
impl Default for Live{fn default()->Self{Self{round:Round::new(false,0.),gestures:Gestures::default(),ready:false,start:0.,air_reported:false,board_reported:false,landings:0}}}
fn main(){
 App::new().insert_resource(ClearColor(Color::srgb_u8(16,19,25)))
 .insert_resource(AmbientLight{color:Color::srgb_u8(184,207,255),brightness:150.0,..default()})
 .init_resource::<Live>()
 .add_plugins(DefaultPlugins.set(AssetPlugin{meta_check:bevy::asset::AssetMetaCheck::Never,..default()}).set(WindowPlugin{primary_window:Some(Window{canvas:Some("#game".into()),fit_canvas_to_parent:true,..default()}),..default()}))
 .add_systems(Startup,setup).add_systems(Update,live).run();
}
fn setup(mut commands:Commands,assets:Res<AssetServer>){
 commands.spawn(SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("live-artists.glb"))));
 commands.spawn((LiveBoard,Transform::from_xyz(0.,0.72,0.),SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("live-board.glb")))));
 commands.spawn((LiveStage,SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("live-stage.glb")))));
 let c=rig_camera::CAMERA;
 commands.spawn((Camera3d::default(),Camera{hdr:true,..default()},Tonemapping::AcesFitted,Exposure{ev100:5.7},Projection::Perspective(PerspectiveProjection{fov:c[7].to_radians(),near:0.1,far:100.0,..default()}),Transform{translation:Vec3::new(c[0],c[1],c[2]),rotation:Quat::from_xyzw(c[3],c[4],c[5],c[6]),..default()}));
 for (pos,color,lumens) in [(Vec3::new(3.,7.,4.),Color::srgb_u8(255,225,184),1800.),(Vec3::new(-4.,5.,-4.),Color::srgb_u8(141,186,255),2100.),(Vec3::new(0.,6.,-5.),Color::srgb_u8(255,196,138),1250.)]{
 commands.spawn((SpotLight{color,intensity:lumens,range:30.,outer_angle:0.55,inner_angle:0.1925,shadows_enabled:false,..default()},Transform::from_translation(pos).looking_at(Vec3::ZERO,Vec3::Y)));
 }
}
fn live(mut s:ResMut<Live>,time:Res<Time<Real>>,windows:Query<&Window,With<PrimaryWindow>>,mut touches:EventReader<TouchInput>,mouse:Res<ButtonInput<MouseButton>>,
 mut nodes:Query<(&Name,&mut Transform),Without<LiveBoard>>,mut board:Query<(&mut Transform,Option<&Children>),With<LiveBoard>>,stage:Query<&Children,With<LiveStage>>){
 let Ok(win)=windows.single()else{return};let Ok((mut bt,board_children))=board.single_mut()else{return};
 if !s.ready{
 let mut names=[false;4];for(n,_)in &mut nodes{match n.as_str(){"teeter_artist_0"=>names[0]=true,"teeter_artist_1"=>names[1]=true,"teeter_pivot_0"=>names[2]=true,"teeter_pivot_1"=>names[3]=true,_=>{}}}
 if !names.iter().all(|v|*v)||board_children.is_none()||stage.is_empty(){touches.clear();return;}
 s.start=time.elapsed_secs_f64();s.ready=true;info!("TEETER_LIVE_READY actual original rig and board, no recorded clip");
 }
 let now=(time.elapsed_secs_f64()-s.start)*1000.;let w=win.width() as f64;let h=win.height() as f64;let c=s.round.gesture_context();
 for e in touches.read(){let x=e.position.x as f64;let y=e.position.y as f64;match e.phase{TouchPhase::Started=>s.gestures.start(e.id,x,y,w,c),TouchPhase::Moved=>s.gestures.moved(e.id,x,y,w,h,now,c),TouchPhase::Ended|TouchPhase::Canceled=>s.gestures.end(e.id)}}
 const MOUSE:u64=u64::MAX;
 if let Some(p)=win.cursor_position(){if mouse.just_pressed(MouseButton::Left){s.gestures.start(MOUSE,p.x as f64,p.y as f64,w,c);}else if mouse.pressed(MouseButton::Left){s.gestures.moved(MOUSE,p.x as f64,p.y as f64,w,h,now,c);}}
 if mouse.just_released(MouseButton::Left){s.gestures.end(MOUSE);}
 if !win.focused{s.gestures.clear();}
 let input=s.gestures.sample(w>h);
 let dt=time.delta_secs_f64().clamp(0.,0.05);
 let frame=s.round.step(dt,now,input);
 let feet=s.round.board_feet(frame.bend);let order=s.round.artists();let mut moved=[false;2];let mut actual_air_y=0.;
 bt.rotation=Quat::from_rotation_z(frame.angle as f32);
 for(name,mut t)in &mut nodes{
 let n=name.as_str();let actor=match n{"teeter_artist_0"|"teeter_pivot_0"=>0,"teeter_artist_1"|"teeter_pivot_1"=>1,_=>continue};
 let side=if order[0]==actor{0}else{1};let airborne=frame.airborne==Some(side);
 if n.starts_with("teeter_artist_"){let p=if airborne{frame.position.unwrap_or(feet[side])}else{feet[side]};t.translation=Vec3::new(p[0] as f32,p[1] as f32,p[2] as f32);t.rotation=Quat::from_rotation_y(if side==0{std::f32::consts::FRAC_PI_2}else{-std::f32::consts::FRAC_PI_2});moved[side]=true;if airborne{actual_air_y=t.translation.y;}}
 else{t.rotation=if airborne{Quat::from_rotation_x(frame.flip as f32)*Quat::from_rotation_y(frame.twist as f32)}else{Quat::IDENTITY};}
 }
 if !s.board_reported&&frame.phase==Phase::Drive&&frame.t>0.08&&bt.rotation.z.abs()>0.01{s.board_reported=true;info!("TEETER_LIVE_BOARD {}",frame.angle);}
 if !s.air_reported&&frame.phase==Phase::Air&&actual_air_y>1.3&&moved.iter().all(|v|*v){s.air_reported=true;info!("TEETER_LIVE_AIR y={} side={} angle={}",actual_air_y,frame.side,frame.angle);}
 if frame.count>s.landings{s.landings=frame.count;info!("TEETER_LIVE_LANDING count={} quality={} phase={:?}",frame.count,frame.quality,frame.phase);}
}
