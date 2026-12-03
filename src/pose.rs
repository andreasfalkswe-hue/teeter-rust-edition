//! Presentation-only pose channels ported from the pinned 071D playFrame.
//! Joint solver uses the original exported skeleton in the renderer.
use crate::{clamp,smooth,lerp};
use std::f64::consts::PI;
#[derive(Clone,Copy,Debug,Default)]
pub struct Pose{pub arm:f64,pub knee:f64,pub spread:f64,pub elbow:f64,pub tuck:f64,pub point:f64,pub wide:bool,pub pike:bool,pub walk:f64,pub impact:f64,pub natural:bool,pub twist_grip:f64}
impl Pose{
 pub fn hand(value:f64)->Self{let c=value.max(0.);let up=(-value).max(0.);Self{arm:-0.85*c+2.95*up,knee:0.07+0.65*c,spread:0.075,elbow:0.10,..Default::default()}}
 pub fn air(u:f64,tuck:f64,tw_vel:f64,tw_dir:f64)->Self{
 let spin=if u>=0.15{clamp(tw_vel.abs()/8.)}else{0.};let natural=spin<=0.15&&tw_dir==0.;
 let arm=lerp(lerp(lerp(PI-0.17,0.95,smooth((u-0.52)/0.48)),0.30,spin),1.8,tuck);
 Self{arm:if natural{lerp(arm,PI,1.-smooth((u-0.08)/0.12))}else{arm},knee:0.035,spread:lerp(0.14,0.035,spin),elbow:0.025+0.65*tuck+0.30*spin,tuck:if natural{tuck*smooth((u-0.10)/0.12)}else{tuck},point:1.,wide:spin>0.15,natural,twist_grip:spin,..Default::default()}
 }
 pub fn failure(t:f64,q:f64,walk:f64,rise:f64)->Self{
 let step=(walk*PI*3.).sin();let brace=smooth(t/0.13)*(1.-smooth((t-0.22)/0.48));let absorb=smooth((t-0.10)/0.32)*(1.-rise);let loose=smooth((t-0.19)/0.38)*(1.-rise);let crouch=smooth((q-0.43)/0.12)*(1.-smooth((q-0.60)/0.12));
 Self{arm:0.25+0.72*brace+0.20*step,knee:0.08+0.40*absorb+0.85*crouch+0.15*(PI*walk).sin()+0.08*step.abs()*(PI*walk).sin(),spread:0.13+0.30*brace,elbow:0.22+0.45*loose,tuck:0.28*absorb+0.20*crouch,walk:if walk>0.&&walk<1.{walk}else{0.},impact:loose*(0.45+0.22*(t*9.).sin()+0.13*(t*14.).sin())*(-t*0.35).exp(),..Default::default()}
 }
 pub fn hip_lift(self)->f64{if self.natural{smooth(self.tuck/0.72)}else{self.tuck}}
 pub fn knee_fold(self)->f64{if self.natural{smooth((self.tuck-0.22)/0.78)}else{self.tuck}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pose_endpoints(){let p=Pose::air(0.,0.,0.,0.);assert_eq!(p.arm,PI);assert_eq!(p.tuck,0.);let p=Pose::air(0.5,0.85,0.,0.);assert!(p.natural&&p.hip_lift()>p.knee_fold());assert!(Pose::air(0.5,0.2,8.,1.).wide);}
 #[test]fn hand_channel(){assert_eq!(Pose::hand(1.).arm,-0.85);assert_eq!(Pose::hand(-1.).arm,2.95);}
}
