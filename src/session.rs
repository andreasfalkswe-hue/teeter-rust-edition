//! R003: native deterministic simulation core. Host supplies normalized gestures,
//! monotonic time and dt; it does not own phase/flight state. Renderer integration,
//! raw pointer/gamepad recognition, pose animation and final score system are separate gates.
//! The phase/energy transition code is reused from Rust Hybrid 005
//! (source 96b776643a34cc75e7df8b28d0b6b719985500d0), not a new game design.
use crate::{clamp,smooth,lerp,limit,duration,momentum,foot,Flip,G,L};
use crate::motion::{Twist,Flex,Assist,landing_quality,contact_window};
use std::f64::consts::PI;
fn clamp3(x:f64,a:f64,b:f64)->f64{x.max(a).min(b)}
fn phase_action(phase:i32,t:f64,start:i32,launch_age:f64,finishing:i32,energy:f64)->i32{
 let trigger=start!=0||launch_age<350.;
 match phase{
 0=>if trigger{1}else if t>3.4{2}else{0}, // settling
 1=>if finishing==0&&trigger{1}else{0}, // wait
 2=>if clamp3(t/0.32,0.,1.)>=0.78{3}else{0}, // drive
 3=>if clamp3(t/3.8,0.,1.)>=1.{if finishing!=0{4}else{2}}else{0}, // failure
 4=>if clamp3(t/0.30,0.,1.)>=0.90{if finishing!=0{4}else if energy<=0.05{5}else{3}}else{0}, // press, energy after update
 _=>0
 }
}
fn press_energy(energy:f64,q:f64,press_age:f64,launch_age:f64)->f64{
 let p=press_age<1050.;let l=launch_age<1050.;
 clamp3(energy+if p&&l{0.105}else if p||l{0.}else{-0.29}-0.22*(1.-q),0.,1.)
}
fn pose_weight(t:f64)->i32{
 let hip=smooth(t/0.72)*97.;let knee=smooth((t-0.22)/0.78)*96.;
 if hip>=60.&&knee<=20.{1}else if hip<=20.&&knee<=10.{0}else{2}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase{Settling=0,Wait=1,Drive=2,Failure=3,Press=4,Air=5}
#[derive(Clone,Copy,Debug)]
struct Core([f64;7]);
impl Core{
 fn new()->Self{Self([1.,0.,0.,0.,0.30,1.,0.])}
 fn phase(&self)->Phase{match self.0[0] as i32{0=>Phase::Settling,1=>Phase::Wait,2=>Phase::Drive,3=>Phase::Failure,4=>Phase::Press,5=>Phase::Air,_=>unreachable!()}}
 fn t(&self)->f64{self.0[1]} fn side(&self)->usize{self.0[2] as usize} fn count(&self)->u32{self.0[3] as u32} fn energy(&self)->f64{self.0[4]} fn quality(&self)->f64{self.0[5]}
 fn tick(&mut self,dt:f64){self.0[1]+=dt;}
 fn action(&self,start:bool,age:f64,finishing:bool)->i32{phase_action(self.0[0] as i32,self.t(),start as i32,age,finishing as i32,self.energy())}
 fn command(&mut self,op:i32,a:f64,b:f64)->i32{
 let s=&mut self.0;let phase=s[0] as i32;
 match op{
 0=>{s[0]=0.;s[1]=0.;s[4]=0.;},
 1 if phase==0||phase==1=>{s[0]=2.;s[1]=0.;},
 2 if phase==0=>{s[0]=1.;s[1]=0.;s[4]=0.30;},
 3 if phase==2=>{s[4]=0.30;},
 4 if phase==2||phase==4=>{s[0]=5.;s[1]=0.;},
 5 if phase==5=>{s[2]=1.-s[2];s[4]*=0.72;},
 6 if phase==5=>{s[0]=if a!=0.{3.}else{4.};},
 7 if phase==3||phase==4=>{s[1]=0.;s[3]+=1.;if phase==3{s[4]=0.30;s[6]=0.;}},
 8 if phase==3=>{s[0]=1.;s[1]=0.;},
 9 if phase==4=>{s[4]=press_energy(s[4],s[5],a,b);s[2]=1.-s[2];return phase_action(4,s[1],0,f64::INFINITY,0,s[4]);},
 10 if phase==4=>{s[0]=0.;s[1]=0.;},
 11=>{s[6]+=1.;s[4]=clamp3(s[4]+0.15*a-0.10*(1.-a),0.30,1.);},
 12 if phase==5=>{s[5]=a;},
 _=>return -1
 }0
}

}
#[derive(Clone,Copy,Debug,Default)]
pub struct Hand{pub held:bool,pub value:f64,pub dx:f64,pub cx:f64}
/// Events are one-frame pulses already arbitrated by the 071D gesture rules.
/// "forward" and "transfer" are gesture events, not direct control of flight state.
#[derive(Clone,Copy,Debug,Default)]
pub struct Input{pub hands:[Hand;2],pub start_press:bool,pub launch:bool,pub press:bool,pub forward:bool,pub transfer:bool,pub spin:bool,pub landscape:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Landing{pub elapsed:f64,pub artist:usize,pub flips:i32,pub pose:usize,pub twists:f64,pub transfer:bool,pub crash:bool,pub assisted:bool,pub quality:f64,pub rotation:f64,pub twist:f64,pub pose_weights:[f64;3]}
#[derive(Clone,Copy,Debug)]
pub struct Frame{pub phase:Phase,pub t:f64,pub side:usize,pub count:u32,pub energy:f64,pub quality:f64,pub angle:f64,pub bend:[f64;2],pub airborne:Option<usize>,pub position:Option<[f64;3]>,pub flip:f64,pub twist:f64,pub finishing:bool,pub done:bool,pub pose:[crate::pose::Pose;2],pub flight_u:f64}
pub struct Round{
 core:Core, pub events:Vec<Landing>, pub finishing:bool,pub done:bool,
 start_ms:f64,deadline:Option<f64>,now_ms:f64,press_at:Option<f64>,launch_at:Option<f64>,forward_at:Option<f64>,start_press:bool,
 artists:[usize;2],next_side:Option<usize>,transfer:bool,forward:bool,
 pub flight:Flip,pub twist:Twist,assist:Option<Assist>,final_assist:bool,
 duration:f64,momentum:f64,angle:f64,from:f64,drive_from:f64,settle_angle:f64,
 land_flip:f64,land_twist:f64,fall_dir:f64,fall_yaw:f64,fall_speed:f64,fall_y:Option<f64>,fall_v:f64,
 pose_rot:f64,pose_weights:[f64;3],flex:Flex,
}
fn age(now:f64,at:Option<f64>)->f64{at.map_or(f64::INFINITY,|t|now-t)}
fn mix(a:[f64;3],b:[f64;3],u:f64)->[f64;3]{std::array::from_fn(|i|lerp(a[i],b[i],u))}
fn round_js(x:f64)->f64{(x+0.5).floor()}
impl Round{
 pub fn new(timed:bool,start_ms:f64)->Self{
 Self{core:Core::new(),events:vec![],finishing:false,done:false,start_ms,deadline:timed.then_some(start_ms+60000.),now_ms:start_ms,press_at:None,launch_at:None,forward_at:None,start_press:false,
 artists:[0,1],next_side:None,transfer:false,forward:false,flight:Flip::default(),twist:Twist::default(),assist:None,final_assist:false,duration:0.,momentum:0.,angle:limit(),from:limit(),drive_from:limit(),settle_angle:limit(),
 land_flip:0.,land_twist:0.,fall_dir:1.,fall_yaw:0.,fall_speed:0.,fall_y:None,fall_v:0.,pose_rot:0.,pose_weights:[0.;3],flex:Flex::default()}
 }
 pub fn phase(&self)->Phase{self.core.phase()}
 pub fn time(&self)->f64{self.core.t()}
 pub fn side(&self)->usize{self.core.side()}
 pub fn count(&self)->u32{self.core.count()}
 pub fn energy(&self)->f64{self.core.energy()}
 pub fn gesture_context(&self)->crate::gesture::Context{
 crate::gesture::Context{phase:self.phase(),t:self.time(),duration:self.duration,side:self.side(),energy:self.energy(),straight_lock:self.twist.straight_lock,spin:self.flight.spin,transfer:self.transfer,next_side:self.next_side,finishing:self.finishing}
 }
 pub fn artists(&self)->[usize;2]{self.artists}
 pub fn board_load(&self,bend:[f64;2])->[f64;2]{[bend[0]+self.flex.ring[0],bend[1]+self.flex.ring[1]]}
 pub fn board_deflection(&self,x:f64,bend:[f64;2])->f64{self.flex.deflect(x,bend)}
 pub fn board_feet(&self,bend:[f64;2])->[[f64;3];2]{[self.foot(0,self.angle,bend),self.foot(1,self.angle,bend)]}
 pub fn elapsed(&self)->f64{((self.now_ms-self.start_ms)/1000.).clamp(0.,60.)}
 fn cmd(&mut self,op:i32,a:f64,b:f64)->i32{let result=self.core.command(op,a,b);assert!(result>=0,"invalid native phase transition {op} {:?}",self.phase());result}
 fn clear_gestures(&mut self){self.press_at=None;self.launch_at=None;self.start_press=false;}
 fn stop(&mut self){self.cmd(0,0.,0.);self.settle_angle=self.angle;self.next_side=None;self.clear_gestures();}
 fn clock(&mut self){if !self.finishing&&self.deadline.is_some_and(|d|self.now_ms>=d){self.finishing=true;self.next_side=None;self.clear_gestures();if self.phase()==Phase::Air{self.final_assist=true;}else if !matches!(self.phase(),Phase::Failure|Phase::Press){self.stop();}}}
 fn launch(&mut self,angle:f64,hand:Hand){self.clock();if self.finishing{self.stop();return;}
 self.final_assist=false;self.assist=None;self.pose_rot=0.;self.pose_weights=[0.;3];self.cmd(4,0.,0.);
 let j=self.side();self.transfer=self.next_side==Some(j)&&self.energy()>=0.55;if self.next_side==Some(j){self.next_side=None;}
 self.forward=age(self.now_ms,self.forward_at)<400.;self.forward_at=None;
 self.flight=Flip{spin:self.forward,..Flip::default()};self.twist=Twist{origin:hand.cx,straight_lock:!self.forward&&hand.held&&hand.value< -0.08,..Twist::default()};
 self.from=angle;self.duration=duration(self.energy());self.momentum=momentum(self.energy(),self.forward);self.press_at=None;self.launch_at=None;
 }
 fn foot(&self,side:usize,angle:f64,bend:[f64;2])->[f64;3]{let x=if side==0{-L}else{L};foot(x,angle,self.flex.deflect(x,bend))}
 pub fn step(&mut self,dt:f64,now_ms:f64,mut input:Input)->Frame{
 assert!(dt.is_finite()&&dt>=0.&&dt<=0.1&&now_ms.is_finite()&&now_ms>=self.now_ms,"invalid monotonic frame");self.now_ms=now_ms;self.clock();
 if self.finishing{input=Input::default();}
 if input.start_press{self.start_press=true;}if input.launch{self.launch_at=Some(now_ms);}if input.press{self.press_at=Some(now_ms);}if input.forward{self.forward_at=Some(now_ms);}
 let j=self.side();let o=1-j;let low=if j==0{limit()}else{-limit()};let high=-low;self.core.tick(dt);let t=self.time();let mut angle=self.angle;
 let mut airborne=None;let mut pos=None;let mut flip=0.;let mut twist=0.;let mut bend=[0.;2];let mut poses=input.hands.map(|h|crate::pose::Pose::hand(h.value));let mut flight_u=0.;
 match self.phase(){
 Phase::Settling=>{let amp=(-t*1.65).exp();angle=self.settle_angle*amp*(t*8.).cos();for i in 0..2{let load=amp*(0.5+0.5*(t*8.+i as f64*PI).sin());bend[i]=0.035*load;poses[i].knee+=0.18*load;}
 let action=self.core.action(self.start_press,age(now_ms,self.launch_at),self.finishing);if action==1{self.start_press=false;self.cmd(1,0.,0.);self.drive_from=angle;}else if action==2{self.cmd(2,0.,0.);angle=0.;if self.finishing{self.done=true;}}}
 Phase::Wait=>{if self.finishing{angle=0.;self.clear_gestures();}if self.core.action(self.start_press,age(now_ms,self.launch_at),self.finishing)==1{self.start_press=false;self.cmd(1,0.,0.);self.drive_from=angle;}}
 Phase::Drive=>{let q=clamp(t/0.32);angle=lerp(self.drive_from,high,smooth(q));bend[o]=0.21*(PI*q).sin();poses[o].knee+=0.25*(PI*q).sin();if self.core.action(false,f64::INFINITY,self.finishing)==3{self.cmd(3,0.,0.);self.launch(angle,input.hands[j]);}}
 Phase::Air=>{
 let d=self.duration;let u=clamp(t/d);let h=input.hands[j];let landing=contact_window(d-t,d);
 if input.transfer&&self.twist.straight_lock&&!self.flight.spin&&(0.20..=0.80).contains(&u)&&self.energy()>=0.60&&!self.transfer&&self.next_side.is_none(){self.next_side=Some(j);}
 if input.spin&&u<0.65&&!landing&&(!self.twist.straight_lock||h.value>0.15)&&self.next_side!=Some(j){self.flight.spin=true;}
 angle=lerp(self.from,high,smooth(t/0.12));airborne=Some(j);
 self.flight.step(dt,u,h.value,landing,self.momentum);
 if self.deadline.is_some(){let r=(self.flight.rotation-self.pose_rot).max(0.);self.pose_rot=self.flight.rotation;self.pose_weights[pose_weight(self.flight.tuck) as usize]+=r;}
 self.twist.step(dt,u,self.flight.spin,h.held,h.value,h.dx,h.cx,input.landscape,self.next_side==Some(j));
 if self.final_assist{let a=*self.assist.get_or_insert_with(||Assist::new(u,d-t,self.flight.rotation,self.twist.angle,self.flight.velocity,self.twist.velocity));let v=a.step(u,dt,self.flight.velocity,self.twist.velocity);self.flight.rotation=v[0];self.twist.angle=v[1];self.flight.velocity=v[2];self.twist.velocity=v[3];}
 flip=if self.forward{self.flight.rotation}else{-self.flight.rotation};twist=self.twist.angle;
 if self.transfer{angle=lerp(high,-high,smooth((u-0.45)/0.55));}
 let p0=self.foot(j,self.from,bend);let p1=self.foot(if self.transfer{o}else{j},if self.transfer{-high}else{high},bend);
 let mut p=mix(p0,p1,u);p[1]+=0.5*G*d*d*u*(1.-u);pos=Some(p);flight_u=u;poses[j]=crate::pose::Pose::air(u,self.flight.tuck,self.twist.velocity,self.twist.dir);if u<0.15{poses[o].knee+=0.15*smooth((u-0.70)/0.30);}
 if u>=1.{let(q,_deg,failed)=landing_quality(self.flight.rotation,self.twist.angle,self.flight.velocity,self.twist.velocity,self.flight.spin,self.flight.tuck,self.final_assist);
 self.cmd(12,q,0.);if self.deadline.is_some(){let n=round_js(self.flight.rotation/(2.*PI)) as i32;let mut pose=0;for i in 1..3{if self.pose_weights[i]>self.pose_weights[pose]{pose=i;}}self.events.push(Landing{elapsed:self.elapsed(),artist:self.artists[j],flips:if self.forward{-n}else{n},pose:if n==0{0}else{pose},twists:round_js(self.twist.angle.abs()/PI)/2.,transfer:self.transfer,crash:failed,assisted:self.final_assist,quality:q,rotation:self.flight.rotation/(2.*PI),twist:self.twist.angle/(2.*PI),pose_weights:self.pose_weights});}
 self.land_flip=flip;self.land_twist=twist;if self.transfer{self.artists.swap(0,1);self.land_twist=0.;self.cmd(5,0.,0.);self.transfer=false;airborne=Some(o);self.next_side=None;}
 self.cmd(6,failed as u8 as f64,0.);self.cmd(7,0.,0.);if failed{self.fall_dir=if self.land_flip.sin()<0.{-1.}else{1.};self.fall_yaw=self.land_twist;self.fall_speed=self.flight.velocity;self.fall_y=None;self.fall_v=0.;}}
 }
 Phase::Failure=>{let q=clamp(t/3.8);let fall=smooth(q/0.19);let rise=smooth((q-0.43)/0.28);let walk=smooth((q-0.72)/0.25);let mut p=self.foot(j,high,bend);angle=lerp(high,-high,smooth(q/0.30));airborne=Some(j);p[0]+=self.fall_dir*(if j==0{1.}else{-1.})*0.85*fall;p[2]+=0.85*smooth((t-0.36)/1.20)*(if self.fall_yaw.abs()>0.5{self.fall_yaw.signum()}else{1.});bend[j]=0.055*(PI*clamp(q/0.32)).sin();
 let y=self.fall_y.get_or_insert(p[1]);if q<0.48{self.fall_v-=G*dt;*y+=self.fall_v*dt;}else{*y=lerp(*y,0.,1.-(-dt*7.).exp());}p[1]=*y;pos=Some(mix(p,self.foot(j,angle,bend),walk));
 let initial=self.land_flip.sin().atan2(self.land_flip.cos());let roll=smooth((t-0.18)/0.40)*(1.-smooth((t-0.72)/0.65));let z=(t-0.20).max(0.);let recoil=(z*12.).sin()*(-z*3.1).exp();let end=self.fall_dir*PI*(0.49+0.085*roll+0.045*recoil);flip=lerp(initial,end,smooth(t*(1.5+3_f64.min(self.fall_speed*0.22))))*(1.-rise);
 let yaw=if self.fall_yaw==0.{self.fall_dir*0.35}else{self.fall_yaw.signum()};twist=(self.land_twist.sin().atan2(self.land_twist.cos())+0.28*(PI*roll).sin()*yaw)*(1.-rise);
 poses[j]=crate::pose::Pose::failure(t,q,walk,rise);poses[o].knee+=0.12*(PI*q).sin();let action=self.core.action(false,f64::INFINITY,self.finishing);if action==4{self.stop();}else if action==2{self.cmd(8,0.,0.);self.clear_gestures();}}
 Phase::Press=>{let q=clamp(t/0.30);let load=(PI*q).sin();angle=high*(1.-2.*smooth(q));let lf=self.land_flip.sin().atan2(self.land_flip.cos());let lt=self.land_twist.sin().atan2(self.land_twist.cos());let k=1.-smooth(q/0.78);
 if q<0.90{airborne=Some(j);pos=Some(self.foot(j,angle,bend));flip=lf*k;twist=lt*k;}bend[j]=(0.15+0.075*self.energy())*load;bend[o]=0.058*load;let balance=lf*load;poses[j].knee+=0.48*load+0.18*balance.abs();poses[j].arm+=balance*0.85;poses[j].spread+=balance.abs()*0.75;poses[j].impact=balance.abs()*0.62;poses[o].knee+=0.25*load;poses[o].arm-=balance*0.25;
 let action=self.core.action(false,f64::INFINITY,self.finishing);if action==4{self.stop();}else if action==3||action==5{let next=self.cmd(9,age(now_ms,self.press_at),age(now_ms,self.launch_at));if next==5{self.cmd(10,0.,0.);self.settle_angle=angle;self.clear_gestures();}else{self.launch(angle,input.hands[self.side()]);}}}
 }
 self.angle=angle;self.flex.step(dt,bend);
 Frame{phase:self.phase(),t:self.time(),side:self.side(),count:self.count(),energy:self.energy(),quality:self.core.quality(),angle,bend,airborne,position:pos,flip,twist,finishing:self.finishing,done:self.done,pose:poses,flight_u}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn tick(r:&mut Round,ms:&mut f64,dt:f64,i:Input)->Frame{*ms+=dt*1000.;r.step(dt,*ms,i)}
 fn reach_air(r:&mut Round,ms:&mut f64){tick(r,ms,0.016,Input{start_press:true,..Input::default()});assert_eq!(r.phase(),Phase::Drive);for _ in 0..30{if r.phase()==Phase::Air{break;}tick(r,ms,0.016,Input::default());}assert_eq!(r.phase(),Phase::Air);}
 #[test]fn straight_landing_and_recovery(){let mut r=Round::new(false,1000.);let mut ms=1000.;reach_air(&mut r,&mut ms);for _ in 0..120{if r.count()>0{break;}tick(&mut r,&mut ms,0.016,Input::default());}assert_eq!(r.count(),1);assert_eq!(r.phase(),Phase::Press);assert_eq!(r.core.quality(),1.);for _ in 0..300{tick(&mut r,&mut ms,0.016,Input::default());if r.phase()==Phase::Wait{break;}}assert_eq!(r.phase(),Phase::Wait);assert_eq!(r.side(),1);}
 #[test]fn timed_finish_and_assist(){let mut r=Round::new(true,0.);let mut ms=59000.;reach_air(&mut r,&mut ms);for _ in 0..600{tick(&mut r,&mut ms,0.016,Input::default());if r.done{break;}}assert!(r.done);assert_eq!(r.events.len(),1);assert!(r.events[0].assisted);assert!(!r.events[0].crash);}
 #[test]fn deterministic_normalized_trace(){let mut a=Round::new(true,100.);let mut b=Round::new(true,100.);let mut ms=100.;for i in 0..4300{ms+=16.;let input=Input{start_press:i%290==0,launch:i%31==0,press:i%33==0,spin:i%19==0,hands:[Hand{held:true,value:0.65,dx:0.7,cx:(i%100)as f64},Hand{held:true,value:0.42,dx:-0.5,cx:(i%83)as f64}],..Input::default()};let x=a.step(0.016,ms,input);let y=b.step(0.016,ms,input);assert_eq!(x.phase,y.phase);assert_eq!(x.count,y.count);assert_eq!(x.energy,y.energy);assert_eq!(x.position,y.position);assert!(x.angle.is_finite()&&x.flip.is_finite()&&x.twist.is_finite());}assert_eq!(a.events,b.events);assert!(!a.events.is_empty());assert!(a.done);}
}
