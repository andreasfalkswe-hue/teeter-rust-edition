//! Original gameplay camera tracking: dynamic, orbit; no game-state writes.
use crate::{clamp,lerp,limit,G,H,L,environment::Environment};
use std::f64::consts::PI;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]pub enum Mode{#[default]Dynamic,Orbit}
impl Mode{pub fn parse(s:&str)->Self{if s=="orbit"{Self::Orbit}else{Self::Dynamic}}pub fn key(self)->&'static str{if self==Self::Orbit{"orbit"}else{"dynamic"}}}
#[derive(Clone,Copy,Debug)]pub struct View{pub position:[f64;3],pub target:[f64;3],pub fov:f64}
#[derive(Clone,Copy,Debug)]pub struct Camera{distance:f64,slide:f64,lift:f64,target_y:f64,orbit_angle:f64,orbit_blend:f64,pub view:View}
impl Camera{
 pub fn new(landscape:bool,aspect:f64)->Self{let fov=if landscape{48.}else{42.};let (target_y,distance)=fit(landscape,aspect,fov,0.);let view=View{position:[0.16_f64.sin()*distance,target_y+3.2,0.16_f64.cos()*distance],target:[0.,target_y,0.],fov};Self{distance,slide:0.,lift:3.2,target_y,orbit_angle:0.16,orbit_blend:0.,view}}
 pub fn step(&mut self,dt:f64,landscape:bool,aspect:f64,flight:Option<(f64,f64,usize)>,mode:Mode,env:Environment)->View{
 let (u,d,side)=flight.unwrap_or((0.,0.,0));let u=clamp(u);let arc=if flight.is_some(){(PI*u).sin()}else{0.};let look=(u+0.09).min(1.);let height=if flight.is_some(){(0.5*G*d*d*u*(1.-u)).max(0.5*G*d*d*look*(1.-look))}else{0.};let fov0=if landscape{48.}else{42.};
 let (target,dist)=fit(landscape,aspect,self.view.fov,height);let k=1.-(-dt*if dist>self.distance{8.5}else{3.5}).exp();self.distance=lerp(self.distance,dist,k);self.slide=lerp(self.slide,if side==0{-1.35*arc}else{1.35*arc},1.-(-dt*3.75).exp());self.lift=lerp(self.lift,3.2-1.65*arc,1.-(-dt*3.75).exp());self.target_y=lerp(self.target_y,target,k);
 let mut v=View{position:[0.16_f64.sin()*self.distance+self.slide,self.target_y+self.lift,0.16_f64.cos()*self.distance],target:[self.slide*0.38,self.target_y,0.],fov:fov0};
 if mode==Mode::Orbit{self.orbit_angle=(self.orbit_angle+dt*0.105)%(2.*PI);self.orbit_blend=lerp(self.orbit_blend,1.,1.-(-dt*3.).exp());let d=(if landscape{10.3_f64}else{12.5_f64}).max(self.distance*0.91);let lift=if env==Environment::Arena{4.8_f64.max((d-7.)*1.12+2.-self.target_y)}else{4.8};let dest=[self.orbit_angle.sin()*d,self.target_y+lift,self.orbit_angle.cos()*d];v.position=std::array::from_fn(|i|lerp(v.position[i],dest[i],self.orbit_blend));v.target[0]*=1.-self.orbit_blend;v.fov=lerp(fov0,if landscape{65.}else{55.},self.orbit_blend);}else{self.orbit_angle=0.16;self.orbit_blend=0.;}
 self.view=v;v
 }
}
fn fit(landscape:bool,aspect:f64,fov:f64,height:f64)->(f64,f64){let top=H+L*limit().sin()+height+2.55;let bottom=-0.2;let lower=if landscape{-0.78}else{-0.40};let upper=0.83;let tan=(fov*PI/360.).tan();let target=(upper*bottom-lower*top)/(upper-lower);let dist=(if landscape{9.2_f64}else{8.5_f64}).max((top-bottom)/((upper-lower)*tan)).max(3.05/(aspect.max(0.1)*tan*0.91));(target,dist)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn follows_jump_and_returns(){let mut c=Camera::new(false,390./844.);let base=c.view;for _ in 0..60{c.step(0.016,false,390./844.,Some((0.5,2.35,0)),Mode::Dynamic,Environment::Arena);}assert!(c.view.target[1]>base.target[1]&&c.view.position[2]>base.position[2]);for _ in 0..300{c.step(0.016,false,390./844.,None,Mode::Dynamic,Environment::Arena);}assert!((c.view.target[1]-base.target[1]).abs()<0.001);}
 #[test]fn orbit_fov_and_finite(){for e in [Environment::Arena,Environment::Shibuya,Environment::Castaway]{let mut c=Camera::new(false,390./844.);for _ in 0..600{c.step(0.016,false,390./844.,None,Mode::Orbit,e);}assert!((c.view.fov-55.).abs()<1e-8);assert!(c.view.position.iter().all(|v|v.is_finite()));}}
}
