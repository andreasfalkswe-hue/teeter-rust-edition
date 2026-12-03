//! H002: viewport-safe cinematic framing, independent of physical DPR.
#[derive(Clone,Copy,Debug)]pub struct View{pub eye:[f32;3],pub target:[f32;3],pub fov:f32}
pub fn framing(width:f32,height:f32,air_height:f32)->View{
 let aspect=(width/height.max(1.)).clamp(0.25,4.0);let landscape=aspect>1.;
 let fov=if landscape{48_f32}else{52_f32};let tan=(fov.to_radians()/2.).tan();
 let top=3.0+air_height.max(0.);let bottom=-0.35;let target=(top+bottom)*0.5;
 let half_w=2.95;let dist=(half_w/(aspect*tan*0.86)).max((top-bottom)/(2.*tan*0.76)).max(8.5);
 View{eye:[0.9,target+2.2,dist],target:[0.,target,0.],fov}
}
#[cfg(test)]mod tests{use super::*;#[test]fn portrait_and_landscape_keep_width(){for(w,h)in[(390.,844.),(844.,390.),(320.,568.),(430.,932.)]{let v=framing(w,h,0.);let a=w/h;assert!(v.eye[2]*(v.fov.to_radians()/2.).tan()*a*0.86>=2.949);assert!(framing(w,h,5.).eye[2]>=v.eye[2]);}}}
