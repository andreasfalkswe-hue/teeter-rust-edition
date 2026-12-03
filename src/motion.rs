//! Direct port of 071D numerical motion channels; not yet wired to Bevy gameplay.
use crate::{clamp,smooth,lerp};
use std::f64::consts::PI;
pub fn contact_window(remaining:f64,duration:f64)->bool{remaining<=0.48_f64.min(duration*0.38)}
#[derive(Clone,Copy,Debug,Default)]
pub struct Twist {pub angle:f64,pub velocity:f64,pub dir:f64,pub origin:f64,pub straight_lock:bool}
impl Twist {
 pub fn step(&mut self,dt:f64,u:f64,spin:bool,held:bool,value:f64,dx:f64,cx:f64,landscape:bool,next_is_self:bool){
 if !spin&&u<0.40&&held&&value< -0.12&&self.angle.abs()<0.03{self.straight_lock=true;}
 if spin||!held||value>0.25{self.straight_lock=false;}
 let window=u>=0.15;let cmd=if window&&!self.straight_lock&&!next_is_self{dx}else{0.0};
 if !window{self.origin=cx;}
 if window&&self.dir==0.0&&cmd.abs()>0.38&&(cx-self.origin).abs()>=(if landscape{18.0}else{12.0}){self.dir=cmd.signum();}
 let drive=cmd*self.dir;let mut mag=self.velocity.abs();
 if drive>0.04{mag+=(11.0*drive-mag)*(1.0-(-dt*5.0).exp());}
 else if drive< -0.04{mag=(mag-13.0*drive.abs()*dt).max(0.0);}
 else{mag*=(-dt*(if held{3.2}else{4.8})).exp();}
 if mag<0.035{mag=0.0;}self.velocity=self.dir*mag;self.angle+=self.velocity*dt;
 }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct Flex{pub ring:[f64;2],pub velocity:[f64;2],pub previous:[f64;2]}
impl Flex{
 pub fn step(&mut self,dt:f64,bend:[f64;2]){
 let prev=self.previous;let n=(dt*240.0).ceil().max(1.0) as usize;let h=dt/n as f64;
 for i in 0..2{if bend[i]<prev[i]&&prev[i]>prev[1-i]{self.velocity[i]-=(prev[i]-bend[i])*2.4;}self.previous[i]=bend[i];
 for _ in 0..n{self.velocity[i]+=(-390.0*self.ring[i]-16.0*self.velocity[i])*h;self.ring[i]+=self.velocity[i]*h;}
 self.ring[i]=self.ring[i].clamp(-0.014,0.014);}
 }
 pub fn deflect(&self,x:f64,bend:[f64;2])->f64{let i=if x<0.0{0}else{1};let u=(x.abs()/2.6).min(1.0);-(bend[i]+self.ring[i])*u*u*(2.0-u)}
}
pub fn landing_quality(rot:f64,tw:f64,flip_vel:f64,tw_vel:f64,spin:bool,tuck:f64,assist:bool)->(f64,f64,bool){
 let deg=rot.sin().atan2(rot.cos()).abs()*180.0/PI;let tw_err=tw.sin().atan2(tw.cos()).abs();
 let penalty=if spin{1.0-0.25*clamp((tuck-0.25)/0.55)}else{1.0};
 let base=if deg<=10.0+1e-8{1.0}else if deg<=25.0+1e-8{0.78}else if deg<=45.0+1e-8{0.40}else{0.0};
 let q=if assist{1.0}else{base*(1.0-0.035*(flip_vel-2.0).max(0.0)-0.035*tw_vel.abs()-0.20*tw_err).clamp(0.25,1.0)*penalty};
 (q,deg,!assist&&deg>45.0+1e-8)
}
#[derive(Clone,Copy,Debug)]
pub struct Assist{pub u:f64,pub rot:f64,pub tw:f64,pub f:f64,pub w:f64}
impl Assist{
 pub fn new(u:f64,left:f64,rot:f64,tw:f64,flip_vel:f64,tw_vel:f64)->Self{
 let left=left.max(0.0);let round=|x:f64|(x+0.5).floor();
 Self{u:u.min(0.999999),rot,tw,f:round((rot+flip_vel.max(0.0)*left*0.5)/(2.0*PI))*2.0*PI,w:round((tw+tw_vel*left*0.5)/PI)*PI}
 }
 pub fn step(&self,u:f64,dt:f64,flip_vel:f64,tw_vel:f64)->[f64;4]{
 if u>=1.0{return [self.f,self.w,0.0,0.0];}
 let q=smooth((u-self.u)/(1.0-self.u).max(0.000001));
 [lerp(self.rot,self.f,q),lerp(self.tw,self.w,q),flip_vel*(-dt*12.0).exp(),tw_vel*(-dt*12.0).exp()]
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn contact(){assert!(!contact_window(0.481,2.0));assert!(contact_window(0.48,2.0));assert!(!contact_window(0.20,0.5));}
 #[test]fn land(){for(d,q)in[(0.0,1.0),(10.0,1.0),(25.0,0.78),(45.0,0.40),(46.0,0.0)]{let v=landing_quality(d*PI/180.0,0.0,0.0,0.0,false,0.0,false);assert_eq!(v.0,q);assert_eq!(v.2,d>45.0);}}
 #[test]fn flex(){let mut f=Flex::default();for _ in 0..100{f.step(0.016,[0.205,0.0]);f.step(0.016,[0.0,0.205]);assert!(f.ring.iter().all(|x|x.abs()<=0.014));}assert_eq!(f.deflect(0.0,[0.2,0.2]),0.0);}
 #[test]fn assist(){let a=Assist::new(0.5,0.5,3.0,-2.0,6.0,-3.0);assert_eq!(a.step(1.0,0.016,6.0,-3.0),[a.f,a.w,0.0,0.0]);}
}
