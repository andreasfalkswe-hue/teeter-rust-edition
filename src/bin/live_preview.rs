//! Live Rust simulation -> original Bevy skinned scene. Diagnostic, not final pose parity.
use bevy::{prelude::*,gltf::GltfAssetLabel,core_pipeline::tonemapping::Tonemapping,render::camera::{Projection,Exposure},window::{WindowPlugin,PrimaryWindow},input::touch::{TouchInput,TouchPhase}};
use teeter_rust_edition::{gesture::Gestures,session::{Frame,Phase,Round}};
#[path="../rig_camera.rs"] mod rig_camera;
#[path="../pose_runtime.rs"] mod pose_runtime;
#[path="../pose_samples.rs"] mod pose_samples;
use pose_runtime::Rig;
#[path="../hero_stage.rs"] mod hero_stage;
use teeter_rust_edition::hero_camera;
use bevy::pbr::{CascadeShadowConfigBuilder,DirectionalLightShadowMap};
#[path="../browser_session.rs"] mod browser_session;
use teeter_rust_edition::{preferences::Preferences,scoring::{self,Mode as GameMode,Event,Profile},audio_synth::Hit};
#[derive(Resource)]struct SessionUi{prefs:Preferences,profile:Profile,id:String,blocked:bool,finished:bool,last_count:u32,last_phase:Phase,last_hud:f64,score:scoring::Score,quality_applied:Option<(u8,u32,u32)>}
impl SessionUi{fn new(prefs:Preferences)->Self{let profile=Profile::default();let blocked=false;Self{prefs,profile,id:browser_session::id(),blocked,finished:false,last_count:0,last_phase:Phase::Wait,last_hud:-1.,score:Default::default(),quality_applied:None}}}

use teeter_rust_edition::game_camera::{self,Mode as CameraMode};
#[derive(Component)]struct LiveCamera;
#[derive(Resource)]struct CameraState{mode:CameraMode,view:Option<game_camera::Camera>,reported:bool,checked_size:Option<(u32,u32)>}
fn camera_update(s:Res<Live>,mut state:ResMut<CameraState>,windows:Query<&Window,With<PrimaryWindow>>,mut cameras:Query<(&mut Transform,&mut Projection),With<LiveCamera>>){
 let Some(f)=s.last_frame else{return};let Ok(w)=windows.single()else{return};let Ok((mut t,mut p))=cameras.single_mut()else{return};
 let (cw,ch)=browser_session::viewport().unwrap_or((w.width() as u32,w.height() as u32));
 let flight=if f.phase==Phase::Air{let d=s.round.gesture_context().duration;let u=f.flight_u;let look=(u+0.12).min(1.);(0.5*9.81*d*d*u*(1.-u)).max(0.5*9.81*d*d*look*(1.-look)) as f32}else{0.};
 let v=hero_camera::framing(cw as f32,ch as f32,flight);let target=Vec3::from_array(v.target);let dest=Vec3::from_array(v.eye);
 let k=(1.-(-s.dt*5.).exp()) as f32;let next=if !state.reported||state.checked_size!=Some((cw,ch))||dest.z>t.translation.z{dest}else{t.translation.lerp(dest,k.max(0.02))};
 *t=Transform::from_translation(next).looking_at(target,Vec3::Y);if let Projection::Perspective(ref mut p)=*p{p.fov=v.fov.to_radians();}
 if s.started&&state.checked_size!=Some((cw,ch)){
  let aspect=cw as f32/ch.max(1) as f32;let tan=(v.fov.to_radians()/2.).tan();let mut bounds=0_f32;
  for x in [-2.7,2.7]{for y in [0.05,2.85]{let q=t.rotation.inverse()*(Vec3::new(x,y,0.)-t.translation);let depth=-q.z;bounds=bounds.max((q.x/(depth*tan*aspect)).abs()).max((q.y/(depth*tan)).abs());}}
  assert!(bounds<0.98,"hero camera clips board or artists");state.checked_size=Some((cw,ch));state.reported=true;info!("TEETER_HERO_CAMERA viewport={}x{} ndc_bound={} distance={} fov={}",cw,ch,bounds,dest.z,v.fov);
 }
}
use teeter_rust_edition::environment::{Environment,query_value};
#[path="../environment_samples.rs"] mod environment_samples;
#[derive(Resource,Clone,Copy)]struct SelectedEnvironment(Environment);
fn browser_query()->String{#[cfg(target_arch="wasm32")]{web_sys::window().and_then(|w|w.location().search().ok()).unwrap_or_default()}#[cfg(not(target_arch="wasm32"))]{String::new()}}
#[path="../board_runtime.rs"] mod board_runtime;
fn animate_board(world:&mut World){if let Some(frame)=world.resource::<Live>().last_frame{let load=world.resource::<Live>().round.board_load(frame.bend);board_runtime::apply(world,load);}}
use teeter_rust_edition::{secondary::{self,Balance,Handoff,Head,Role},hair::Hair};
#[derive(Component)]struct LiveBoard;
#[derive(Component)]struct LiveStage;
#[derive(Resource)]struct Live{round:Round,gestures:Gestures,ready:bool,start:f64,air_reported:bool,board_reported:bool,landings:u32,last_frame:Option<Frame>,dt:f64,clock:f64,started:bool}
impl Default for Live{fn default()->Self{Self{round:Round::new(false,0.),gestures:Gestures::default(),ready:false,start:0.,air_reported:false,board_reported:false,landings:0,last_frame:None,dt:0.,clock:0.,started:false}}}
fn main(){
 let mut prefs=browser_session::preferences();prefs.env=Environment::Arena;prefs.mode=GameMode::Competition;prefs.camera=CameraMode::Dynamic;let timed=true;let env=prefs.env;let camera=prefs.camera;let session=SessionUi::new(prefs.clone());browser_session::install_audio(&prefs);browser_session::set_quality(prefs.quality);
 App::new().insert_resource(ClearColor(Color::srgb_u8(16,19,25)))
 .insert_resource(AmbientLight{color:Color::srgb_u8(237,226,218),brightness:380.0,..default()})
 .insert_resource(DirectionalLightShadowMap{size:1024})
 .insert_resource(Live{round:Round::new(timed,0.),..Default::default()}).init_resource::<PoseScene>().init_resource::<Perf>().insert_resource(session)
 .insert_resource(SelectedEnvironment(env))
 .insert_resource(CameraState{mode:camera,view:None,reported:false,checked_size:None})
 .add_plugins(DefaultPlugins.set(AssetPlugin{meta_check:bevy::asset::AssetMetaCheck::Never,..default()}).set(WindowPlugin{primary_window:Some(Window{canvas:Some("#game".into()),fit_canvas_to_parent:false,..default()}),..default()}))
 .add_systems(Startup,setup).add_systems(Update,(live,animate_board,animate_rig,camera_update,session_update,quality_update,frame_report).chain()).run();
}
fn setup(mut commands:Commands,assets:Res<AssetServer>,mut meshes:ResMut<Assets<Mesh>>,mut materials:ResMut<Assets<StandardMaterial>>,mut clear:ResMut<ClearColor>){
 *clear=ClearColor(Color::srgb_u8(12,16,24));info!("TEETER_ENV_SELECTED arena asset=H002 procedural stage");
 commands.spawn(SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("live-artists.glb"))));
 commands.spawn((LiveBoard,Transform::from_xyz(0.,0.72,0.),SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("live-board.glb")))));
 hero_stage::build(&mut commands,&mut meshes,&mut materials);commands.spawn(LiveStage);
 let v=hero_camera::framing(390.,844.,0.);
 commands.spawn((LiveCamera,Camera3d::default(),Camera{hdr:true,..default()},Msaa::Sample2,Tonemapping::AcesFitted,Exposure{ev100:7.0},Projection::Perspective(PerspectiveProjection{fov:v.fov.to_radians(),near:0.1,far:75.,..default()}),Transform::from_translation(Vec3::from_array(v.eye)).looking_at(Vec3::from_array(v.target),Vec3::Y)));
 commands.spawn((DirectionalLight{color:Color::srgb_u8(255,241,222),illuminance:5600.,shadows_enabled:true,..default()},CascadeShadowConfigBuilder{num_cascades:1,first_cascade_far_bound:18.,maximum_distance:28.,..default()}.build(),Transform::from_xyz(4.,9.,6.).looking_at(Vec3::ZERO,Vec3::Y)));
 commands.spawn((DirectionalLight{color:Color::srgb_u8(185,217,255),illuminance:2600.,shadows_enabled:false,..default()},Transform::from_xyz(-4.,5.,-6.).looking_at(Vec3::ZERO,Vec3::Y)));
 commands.spawn((SpotLight{color:Color::srgb_u8(255,187,115),intensity:50000.,range:20.,outer_angle:0.65,inner_angle:0.40,shadows_enabled:false,..default()},Transform::from_xyz(-5.,7.,4.).looking_at(Vec3::new(0.,1.4,0.),Vec3::Y)));
}
fn live(mut s:ResMut<Live>,ui:Res<SessionUi>,time:Res<Time<Real>>,windows:Query<&Window,With<PrimaryWindow>>,mut touches:EventReader<TouchInput>,mouse:Res<ButtonInput<MouseButton>>,
 mut nodes:Query<(&Name,&mut Transform),Without<LiveBoard>>,mut board:Query<(&mut Transform,Option<&Children>),With<LiveBoard>>,stage:Query<Entity,With<LiveStage>>){
 if ui.blocked{touches.clear();return;}let Ok(win)=windows.single()else{return};let Ok((mut bt,board_children))=board.single_mut()else{return};
 if !s.ready{
 let mut names=[false;4];for(n,_)in &mut nodes{match n.as_str(){"teeter_artist_0"=>names[0]=true,"teeter_artist_1"=>names[1]=true,"teeter_pivot_0"=>names[2]=true,"teeter_pivot_1"=>names[3]=true,_=>{}}}
 if !names.iter().all(|v|*v)||board_children.is_none()||stage.is_empty(){touches.clear();return;}
 s.start=time.elapsed_secs_f64();s.ready=true;browser_session::hero_ready();browser_session::text("status","Ready");info!("TEETER_LIVE_READY actual original rig and board, no recorded clip");
 }
 if !s.started&&browser_session::hero_started(){s.started=true;s.start=time.elapsed_secs_f64();s.gestures.clear();touches.clear();info!("TEETER_HERO_START");}
 let now=if s.started{(time.elapsed_secs_f64()-s.start)*1000.}else{0.};let w=win.width() as f64;let h=win.height() as f64;let c=s.round.gesture_context();
 for e in touches.read(){let x=e.position.x as f64;let y=e.position.y as f64;match e.phase{TouchPhase::Started=>s.gestures.start(e.id,x,y,w,c),TouchPhase::Moved=>s.gestures.moved(e.id,x,y,w,h,now,c),TouchPhase::Ended|TouchPhase::Canceled=>s.gestures.end(e.id)}}
 const MOUSE:u64=u64::MAX;
 if let Some(p)=win.cursor_position(){if mouse.just_pressed(MouseButton::Left){s.gestures.start(MOUSE,p.x as f64,p.y as f64,w,c);}else if mouse.pressed(MouseButton::Left){s.gestures.moved(MOUSE,p.x as f64,p.y as f64,w,h,now,c);}}
 if mouse.just_released(MouseButton::Left){s.gestures.end(MOUSE);}
 if !win.focused{s.gestures.clear();}
 let input=if s.started{s.gestures.sample(w>h)}else{s.gestures.clear();Default::default()};
 let dt=time.delta_secs_f64().clamp(0.,0.05);
 let frame=s.round.step(dt,now,input);s.last_frame=Some(frame);s.dt=dt;s.clock=now/1000.;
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

#[derive(Clone,Copy)]struct ActorNodes{root:Entity,pivot:Entity}
#[derive(Resource,Default)]struct PoseScene{
 rigs:Option<[Rig;2]>,actors:Option<[ActorNodes;2]>,hair_nodes:Option<[Entity;6]>,idle:Option<[[Quat;4];2]>,reported:bool,cog_reported:bool,
 handoff:[Option<Handoff>;2],balance:Balance,head:[Head;2],hair:Hair,hair_start:Option<Vec3>,
 handoff_reported:bool,balance_reported:bool,landing_reported:bool,air_reported:bool,hair_reported:bool,head_reported:bool
}
fn named(world:&mut World,name:&str)->Option<Entity>{world.query::<(Entity,&Name)>().iter(world).find_map(|(e,n)|(n.as_str()==name).then_some(e))}
fn actor_nodes(world:&mut World,i:usize)->Option<ActorNodes>{Some(ActorNodes{root:named(world,&format!("teeter_artist_{i}"))?,pivot:named(world,&format!("teeter_pivot_{i}"))?})}
fn as_vec(a:[f64;3])->Vec3{Vec3::new(a[0] as f32,a[1] as f32,a[2] as f32)}
fn point(v:Vec3)->[f64;3]{v.as_dvec3().to_array()}
fn pivot_world(world:&World,a:ActorNodes)->(Mat4,Quat){let r=world.get::<Transform>(a.root).unwrap();let p=world.get::<Transform>(a.pivot).unwrap();(r.compute_matrix()*p.compute_matrix(),(r.rotation*p.rotation).normalize())}

fn animate_rig(world:&mut World){
 let Some(frame)=world.resource::<Live>().last_frame else{return};let order=world.resource::<Live>().round.artists();let dt=world.resource::<Live>().dt;let clock=world.resource::<Live>().clock;let ctx=world.resource::<Live>().round.gesture_context();
 let mut state=world.remove_resource::<PoseScene>().unwrap_or_default();
 if state.rigs.is_none(){
  let Some(a)=Rig::discover(world,0)else{world.insert_resource(state);return};let Some(b)=Rig::discover(world,1)else{world.insert_resource(state);return};let Some(a_nodes)=actor_nodes(world,0)else{world.insert_resource(state);return};let Some(b_nodes)=actor_nodes(world,1)else{world.insert_resource(state);return};let hair_nodes:Vec<_>=(0..6).filter_map(|j|named(world,&format!("teeter_hair_1_{j}"))).collect();if hair_nodes.len()!=6{world.insert_resource(state);return}state.hair_nodes=Some(hair_nodes.try_into().unwrap());state.actors=Some([a_nodes,b_nodes]);state.rigs=Some([a,b]);
  let mut worst_angle=0_f32;let mut worst_position=0_f32;let mut worst_center=0_f32;let mut n=0;
  for sample in pose_samples::SAMPLES{let rig=&mut state.rigs.as_mut().unwrap()[sample.actor];rig.solve(sample.pose,sample.ground);
   for &(role,expected)in sample.quats{let q=rig.rotation_of(role).expect("reference bone missing");let r=Quat::from_array(expected).normalize();let err=2.*q.dot(r).abs().clamp(0.,1.).acos();worst_angle=worst_angle.max(err);n+=1;}
   worst_position=worst_position.max(rig.model_translation().distance(Vec3::from_array(sample.model)));
   worst_center=worst_center.max(rig.center().distance(Vec3::from_array(sample.center)));
  }
  assert!(n>=120,"missing actual original reference pose samples");
  info!("TEETER_POSE_REFERENCE bones={} angular_rad={} model_m={} center_m={}",n,worst_angle,worst_position,worst_center);
  assert!(worst_angle<0.015&&worst_position<0.003&&worst_center<0.003,"Original joint pose comparison failed");
 }
 state.balance.step(frame.angle,dt);
 let actors=state.actors.unwrap();let hair_nodes=state.hair_nodes.unwrap();
 let rigs=state.rigs.as_mut().unwrap();let roles=["l_arm","l_thigh","r_arm","r_shin"];let mut current=[[Quat::IDENTITY;4];2];
 for (side,actor) in order.into_iter().enumerate(){let rig=&mut rigs[actor];let a=actors[actor];let flying=frame.phase==Phase::Air&&frame.airborne==Some(side)&&frame.flight_u>0.&&frame.flight_u<1.;
  let landing=frame.phase==Phase::Press&&frame.side==side;let style=if actor==0{0.85}else{1.05};
  let role=if landing{Role::Contact}else if flying{Role::Flight}else if frame.phase==Phase::Press{Role::Receiver}else{Role::Support};
  let air=if flying{secondary::air(frame.flight_u,frame.pose[side])}else{Default::default()};
  let land=if landing{secondary::landing((frame.t/0.27).clamp(0.,1.),9.81*ctx.duration/2.)}else{Default::default()};
  let bal=if role==Role::Support&&frame.phase==Phase::Air&&frame.airborne.is_some()&&!ctx.transfer&&frame.pose[side].walk==0.{state.balance.channels(side,frame.flight_u,style)}else{Default::default()};
  let raw=bal.commands(land.commands(air.commands(frame.pose[side])));
  let skip=frame.phase==Phase::Failure||ctx.transfer||raw.walk!=0.;
  let (p,alpha)=state.handoff[actor].get_or_insert_with(||Handoff::new(role,raw)).step(role,raw,dt,skip);
  rig.solve(p,frame.airborne!=Some(side));
  rig.local_spine_head(air.spine+bal.spine,-air.head);
  if landing{
   rig.landing_offsets(land);
   let (matrix,_)=pivot_world(world,a);
   let gap=rig.foot_positions().into_iter().map(|p|{
    let v=matrix.transform_point3(p);let x=v.x as f64;let c=frame.angle.cos();let bx=x/c;let def=world.resource::<Live>().round.board_deflection(bx,frame.bend);
    v.y as f64-(0.72+x*frame.angle.tan()+(0.042+def)/c+0.065)
   }).fold(f64::INFINITY,f64::min);
   let correction=(-gap).clamp(-0.45,0.45)*(1.-teeter_rust_edition::smooth(((frame.t/0.27).clamp(0.,1.)-0.84)/0.16));
   if let Some(mut t)=world.get_mut::<Transform>(a.root){t.translation.y+=correction as f32;}
   if !state.landing_reported&&land.knee>0.001{assert!(correction.abs()<=0.45&&correction.is_finite());state.landing_reported=true;info!("TEETER_SECONDARY_LANDING knee={} correction_m={}",land.knee,correction);}
  }
  let y=world.get::<Transform>(a.root).unwrap().translation.y as f64;
  state.head[actor].step(y,dt,clock,side,flying,style);
  if !(frame.phase==Phase::Failure&&frame.airborne==Some(side)){rig.head_response(state.head[actor].pitch,state.head[actor].yaw);}
  if !state.head_reported&&flying&&state.head[actor].pitch.abs()>0.0001{state.head_reported=true;info!("TEETER_SECONDARY_HEAD pitch={}",state.head[actor].pitch);}
  if !state.balance_reported&&bal.arm>0.0001{state.balance_reported=true;info!("TEETER_SECONDARY_BALANCE lean={}",bal.spine);}
  if !state.air_reported&&air.head>0.0001{state.air_reported=true;info!("TEETER_SECONDARY_AIR head={}",air.head);}
  if !state.handoff_reported&&alpha<1.&&alpha>0.{state.handoff_reported=true;info!("TEETER_SECONDARY_HANDOFF alpha={}",alpha);}
  if flying{let (raw,residual)=rig.compensate(frame.flight_u);if !state.cog_reported&&(0.15..=0.85).contains(&frame.flight_u)&&raw>0.001{assert!(residual<0.001);state.cog_reported=true;info!("TEETER_POSE_COG raw_m={} residual_m={}",raw,residual);}}
  for(i,k)in roles.iter().enumerate(){current[actor][i]=rig.rotation_of(k).unwrap();}
  rig.write(world);
  if actor==1{
   let (matrix,rotation)=pivot_world(world,a);let inv=matrix.inverse();
   let root=matrix.transform_point3(rig.local_position("hair_anchor").expect("missing original ponytail anchor"));
   let head=matrix.transform_point3(rig.local_position("head").unwrap());state.hair.step(point(root),point(head),dt);
   assert!(state.hair.max_error()<1e-8,"ponytail segment length drift");
   for(i,e)in hair_nodes.into_iter().enumerate(){let (pos,dir)=state.hair.segment(i);let q=Quat::from_rotation_arc(Vec3::Y,as_vec(dir).normalize_or_zero());let mut t=world.get_mut::<Transform>(e).unwrap();t.translation=inv.transform_point3(as_vec(pos));t.rotation=(rotation.inverse()*q).normalize();}
   let tip=as_vec(state.hair.points[6]);let start=*state.hair_start.get_or_insert(tip);
   if !state.hair_reported&&frame.phase==Phase::Air&&tip.distance(start)>0.001{state.hair_reported=true;info!("TEETER_SECONDARY_HAIR segments=6 max_error={} tip_motion_m={}",state.hair.max_error(),tip.distance(start));}
  }
 }
 if state.idle.is_none()&&frame.phase==Phase::Wait{state.idle=Some(current);}
 if !state.reported&&frame.phase==Phase::Air{if let Some(base)=state.idle{let changed=current.iter().flatten().zip(base.iter().flatten()).filter(|(a,b)|a.dot(**b).abs()<0.999).count();if changed>=3{state.reported=true;info!("TEETER_POSE_LIVE changed_joints={} no playback",changed);}}}
 world.insert_resource(state);
}

fn session_update(s:Res<Live>,mut ui:ResMut<SessionUi>){
 browser_session::audio_status();if ui.blocked||!s.started{return}let Some(f)=s.last_frame else{return};
 if f.phase==Phase::Air&&ui.last_phase!=Phase::Air{browser_session::hit(Hit::Launch,f.energy);}
 if f.count>ui.last_count{browser_session::hit(if f.phase==Phase::Failure{Hit::Crash}else{Hit::Landing},f.energy);}
 let new_landing=f.count!=ui.last_count;ui.last_count=f.count;ui.last_phase=f.phase;
 if ui.prefs.mode.timed()&&(new_landing||f.done&&!ui.finished){let events=s.round.events.iter().map(Event::from).collect::<Vec<_>>();ui.score=scoring::score(&events,if f.done{60.}else{59.999999});if new_landing{info!("TEETER_SCORE_LIVE hops={} total={} mode={}",ui.score.hops,ui.score.total,ui.prefs.mode.key());}}
 if f.done&&ui.prefs.mode.timed()&&!ui.finished{ui.finished=true;let events=s.round.events.iter().map(Event::from).collect::<Vec<_>>();let assisted=s.round.events.iter().any(|e|e.assisted);
  let mode=ui.prefs.mode;let env=ui.prefs.env;let id=ui.id.clone();let player=ui.prefs.player.clone();let mut result=format!("{} COMPLETE · {} POINTS · {} JUMPS",mode.key().to_uppercase(),(ui.score.total*100.).round() as u64,ui.score.hops);
  if mode==GameMode::Career{if let Some(gain)=ui.profile.commit(env,id,&events,assisted){let stored=browser_session::save(&player,&ui.profile);result+=&format!(" · +{gain} XP{}",if stored{""}else{" (not saved)"});info!("TEETER_CAREER_COMMIT gain={} stored={} completed={}",gain,stored,ui.profile.career.completed);}}
  browser_session::text("result",&result);browser_session::show("resultPanel",true);info!("TEETER_ROUND_COMPLETE mode={} hops={} score={}",mode.key(),ui.score.hops,ui.score.total);
 }
 if s.clock-ui.last_hud>=0.15||new_landing{ui.last_hud=s.clock;browser_session::text("jumps",&f.count.to_string());if ui.prefs.mode.timed(){browser_session::text("timer",&format!("{:.0}",(60.-s.round.elapsed()).max(0.).ceil()));browser_session::text("score",&format!("{}",(ui.score.total*100.).round() as u64));browser_session::text("xp",&format!("{}",ui.profile.career.xp));}else{browser_session::text("timer","FREE");browser_session::text("score","—");browser_session::text("xp","—");}}
}
fn quality_update(mut ui:ResMut<SessionUi>,mut windows:Query<&mut Window,With<PrimaryWindow>>){
 if let Some(q)=browser_session::quality(){ui.prefs.quality=q;}let q=ui.prefs.quality;let Ok(mut w)=windows.single_mut()else{return};
 let (cw,ch)=browser_session::viewport().unwrap_or((w.width() as u32,w.height() as u32));if ui.quality_applied==Some((q,cw,ch)){return}
 let cap=(0.85+0.0065*q as f64).min(browser_session::dpr()).max(0.75);w.resolution.set_scale_factor_override(Some(cap as f32));w.resolution.set(cw as f32,ch as f32);ui.quality_applied=Some((q,cw,ch));browser_session::text("qualityValue",&q.to_string());info!("TEETER_HERO_VIEWPORT css={}x{} scale={} physical={}x{}",cw,ch,cap,w.resolution.physical_width(),w.resolution.physical_height());
}

#[derive(Resource,Default)]struct Perf{meter:teeter_rust_edition::frame_meter::FrameMeter,last_report:f64,logged:bool}
fn frame_report(s:Res<Live>,time:Res<Time<Real>>,windows:Query<&Window,With<PrimaryWindow>>,mut p:ResMut<Perf>){
 if !s.ready||!s.started{return}let Ok(_w)=windows.single()else{return};if !browser_session::page_visible(){p.meter.clear();return;}p.meter.push(time.delta_secs_f64());
 if let Some(r)=p.meter.report(){if !p.logged||s.clock-p.last_report>=1.{p.last_report=s.clock;browser_session::text("fps",&format!("{:.1} FPS · p95 {:.0} ms",r.fps,r.p95_ms));if !p.logged{p.logged=true;info!("TEETER_FRAME_TIMING samples={} fps={:.3} p50_ms={:.3} p95_ms={:.3} worst_ms={:.3}",r.samples,r.fps,r.p50_ms,r.p95_ms,r.worst_ms);}}}
}
