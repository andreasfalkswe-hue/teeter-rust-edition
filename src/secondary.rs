//! Presentation-only motion channels from pinned 071D. These never mutate Round.
use crate::{clamp,smooth,lerp,pose::Pose};
use std::f64::consts::PI;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Role{Contact,Flight,Receiver,Support}
impl Role{fn window(self)->f64{match self{Self::Contact=>0.080,Self::Flight=>0.085,Self::Receiver=>0.075,Self::Support=>0.095}}}
#[derive(Clone,Copy,Debug)]pub struct Handoff{role:Role,output:Pose,origin:Option<Pose>,time:f64,duration:f64}
impl Handoff{
 pub fn new(role:Role,raw:Pose)->Self{Self{role,output:raw,origin:None,time:0.,duration:0.}}
 pub fn step(&mut self,role:Role,raw:Pose,dt:f64,skip:bool)->(Pose,f64){
 if skip{*self=Self::new(role,raw);return(raw,1.)}
 if self.role!=role{let allowed=matches!((self.role,role),(Role::Flight,Role::Contact)|(Role::Receiver,Role::Flight)|(Role::Contact,Role::Support)|(Role::Contact,Role::Flight)|(Role::Support,Role::Receiver));self.origin=allowed.then_some(self.output);self.time=0.;self.duration=role.window();self.role=role;}
 let mut output=raw;let mut alpha=1.;
 if let Some(old)=self.origin{self.time+=dt.max(0.);alpha=smooth(self.time/self.duration);output.arm=lerp(old.arm,raw.arm,alpha);output.knee=lerp(old.knee,raw.knee,alpha);output.spread=lerp(old.spread,raw.spread,alpha);output.elbow=lerp(old.elbow,raw.elbow,alpha);output.point=lerp(old.point,raw.point,alpha);if alpha>=1.{self.origin=None;}}
 self.output=output;(output,alpha)
 }
}
#[derive(Clone,Copy,Debug,Default)]pub struct Channels{pub ankle:f64,pub knee:f64,pub hip:f64,pub spine:f64,pub arm:f64,pub elbow:f64,pub head:f64,pub spread:f64}
impl Channels{pub fn commands(self,mut p:Pose)->Pose{p.knee+=self.knee;p.arm+=self.arm;p.elbow+=self.elbow;p.spread+=self.spread;p}}
pub fn landing_pulse(q:f64,peak:f64)->f64{let x=clamp(q);if x<=peak{smooth(x/peak)}else{1.-smooth((x-peak)/(1.-peak))}}
pub fn landing(q:f64,impact:f64)->Channels{let a=(impact/8.).clamp(0.40,1.35);Channels{ankle:0.095*a*landing_pulse(q,0.18),knee:0.13*a*landing_pulse(q,0.32),hip:0.12*a*landing_pulse(q,0.44),spine:0.16*a*landing_pulse(q,0.53),arm:0.16*a*landing_pulse(q,0.64),elbow:0.10*a*landing_pulse(q,0.64),head:0.075*a*landing_pulse(q,0.73),..Default::default()}}
pub fn air(u:f64,p:Pose)->Channels{let blend=0.65*smooth(u/0.15)*(1.-smooth((u-0.74)/0.26));let grip=p.tuck.max(p.twist_grip).max(if p.wide{0.8}else{0.});let free=blend*(1.-smooth(grip/0.55));Channels{arm:0.10*free*(PI*2.*u).sin(),elbow:0.11*free*(PI*u).sin(),spread:0.025*free*(PI*u).sin(),spine:0.085*free*(PI*2.*u).sin(),head:0.055*blend*(PI*u).sin(),..Default::default()}}
#[derive(Clone,Copy,Debug,Default)]pub struct Balance{angle:Option<f64>,velocity:f64,accel:f64}
impl Balance{
 pub fn step(&mut self,angle:f64,dt:f64){if let Some(old)=self.angle{if dt>0.085{*self=Self::default();}else{let v=if dt>0.00001{((angle-old)/dt).clamp(-6.,6.)}else{self.velocity};let filtered=lerp(self.velocity,v,1.-(-dt*11.).exp());let a=if dt>0.00001{((filtered-self.velocity)/dt).clamp(-25.,25.)}else{self.accel};self.velocity=filtered;self.accel=lerp(self.accel,a,1.-(-dt*8.).exp());}}self.angle=Some(angle);}
 pub fn channels(&self,side:usize,u:f64,style:f64)->Channels{let style=style*smooth(u/0.15)*(1.-smooth((u-0.73)/0.27));let angle=self.angle.unwrap_or(0.);let sign=if side==0{1.}else{-1.};let lean=style*(sign*(angle*0.18+self.velocity*0.035+self.accel*0.002)).clamp(-0.105,0.105);let effort=style*(self.velocity.abs()*0.025+angle.abs()*0.12).clamp(0.,0.12);Channels{spine:lean,arm:effort*0.75,knee:effort*0.55,spread:effort*0.65,elbow:effort*0.45,..Default::default()}}
}
#[derive(Clone,Copy,Debug,Default)]pub struct Head{last_y:Option<f64>,velocity:f64,pub pitch:f64,pub yaw:f64}
impl Head{
 pub fn step(&mut self,y:f64,dt:f64,time:f64,side:usize,flying:bool,style:f64){if let Some(last)=self.last_y{if dt>0.{let vy=(y-last)/dt.max(0.001);self.velocity=lerp(self.velocity,vy.clamp(-15.,15.),1.-(-dt*7.).exp());}}self.last_y=Some(y);let i=side as f64;let amt=0.65*style;let pitch=amt*if flying{(-self.velocity*0.015).clamp(-0.14,0.14)}else{0.025*(time*1.6+i*2.).sin()};let yaw=amt*if flying{0.035*(time*3.+i).sin()}else{0.09*(time*0.95+i*2.).sin()};self.pitch=lerp(self.pitch,pitch,1.-(-dt*5.).exp());self.yaw=lerp(self.yaw,yaw,1.-(-dt*4.).exp());}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn transitions_have_exact_endpoints(){let a=Pose::hand(0.);let b=Pose::hand(1.);let mut h=Handoff::new(Role::Flight,a);let(p,k)=h.step(Role::Contact,b,0.,false);assert_eq!(k,0.);assert_eq!(p.arm,a.arm);let(p,k)=h.step(Role::Contact,b,0.04,false);assert_eq!(k,0.5);assert!((p.arm-(a.arm+b.arm)*0.5).abs()<1e-12);let(p,k)=h.step(Role::Contact,b,0.04,false);assert_eq!(k,1.);assert_eq!(p.arm,b.arm);assert_eq!(h.step(Role::Flight,a,0.,true).0.arm,a.arm);}
 #[test]fn landing_zero_and_peaks(){let a=landing(0.,8.);let b=landing(1.,8.);assert_eq!(a.knee,0.);assert_eq!(b.knee,0.);assert_eq!(landing(0.32,8.).knee,0.13);assert_eq!(landing(0.18,8.).ankle,0.095);}
 #[test]fn grip_disables_air_spine(){let mut p=Pose::default();p.tuck=1.;assert_eq!(air(0.3,p).spine,0.);assert!(air(0.3,Pose::default()).spine>0.);assert_eq!(air(0.,p).head,0.);}
 #[test]fn balance_is_bounded_and_mirrored(){let mut b=Balance::default();b.step(0.,0.016);b.step(0.27,0.016);let a=b.channels(0,0.4,1.);let z=b.channels(1,0.4,1.);assert!(a.spine.abs()<=0.105&&a.spine==-z.spine);assert_eq!(b.channels(0,1.,1.).arm,0.);}
 #[test]fn head_stays_bounded(){let mut h=Head::default();for i in 0..1000{h.step((i as f64*0.04).sin(),0.016,i as f64*0.016,0,true,1.05);assert!(h.pitch.abs()<=0.65*1.05*0.14+1e-12);}}
}
