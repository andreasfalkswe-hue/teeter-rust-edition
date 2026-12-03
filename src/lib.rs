//! Pure numerical port of the 071D foundational expressions.
//! Not the complete gameplay state machine.
pub const G:f64=9.81;
pub const L:f64=2.2;
pub const H:f64=0.72;
pub const SURFACE:f64=0.0745;
pub fn clamp(x:f64)->f64{x.clamp(0.0,1.0)}
pub fn smooth(x:f64)->f64{let u=clamp(x);u*u*(3.0-2.0*u)}
pub fn lerp(a:f64,b:f64,u:f64)->f64{a+(b-a)*u}
pub fn limit()->f64{(H/2.6_f64.hypot(0.07)).asin()-0.07_f64.atan2(2.6)}
pub fn foot(x:f64,angle:f64,flex:f64)->[f64;3]{
    [x*angle.cos()-(SURFACE+flex)*angle.sin(),H+x*angle.sin()+(SURFACE+flex)*angle.cos(),0.0]
}
pub fn duration(energy:f64)->f64{
    if energy<0.30 {lerp(0.22,0.78+1.57*0.30,energy/0.30)} else {0.78+1.57*energy}
}
pub fn momentum(energy:f64,forward:bool)->f64{(1.65+2.05*energy)*if forward{0.92}else{1.0}}
pub fn flight_position(from:[f64;3],to:[f64;3],d:f64,u:f64)->[f64;3]{
    let u=clamp(u);[lerp(from[0],to[0],u),lerp(from[1],to[1],u)+0.5*G*d*d*u*(1.0-u),lerp(from[2],to[2],u)]
}
pub fn cog_gate(u:f64)->f64{smooth(u/0.15)*(1.0-smooth((u-0.85)/0.15))}
/// Bone points in pivot-local space, ordered head, hips, then each side:
/// upper arm, forearm, hand, thigh, shin, foot.
pub fn cog_center(head:[f64;3],hips:[f64;3],limbs:[[[f64;3];6];2])->[f64;3]{
    let mut s=[0.0;3];let mut total=0.0;
    let mut add=|p:[f64;3],w:f64|{for i in 0..3{s[i]+=p[i]*w;}total+=w;};
    add(head,0.08);add(hips,0.24);
    for l in &limbs {add(l[0],0.13);}
    for l in &limbs{
        for (a,b,t,m) in [(3,4,0.43,0.10),(4,5,0.43,0.046),(0,1,0.44,0.027),(1,2,0.47,0.016)]{
            add(l[a],m*(1.0-t));add(l[b],m*t);
        }add(l[5],0.014);add(l[2],0.006);
    }
    s.map(|x|x/total)
}
pub fn cog_offset(center:[f64;3],u:f64)->[f64;3]{center.map(|x|-x*cog_gate(u))}
#[derive(Clone,Copy,Debug,Default)]
pub struct Flip {pub tuck:f64,pub spin:bool,pub velocity:f64,pub rotation:f64}
impl Flip{
    /// 071D playFrame air branch up to assist. Full contact/assist/twist rules pending.
    pub fn step(&mut self,dt:f64,u:f64,input:f64,landing_input:bool,momentum:f64){
        let flight_input=if landing_input&&!self.spin{0.0}else{clamp(input)*(1.0-smooth((u-0.83)/0.17))};
        self.tuck=lerp(self.tuck,flight_input,1.0-(-dt*14.0).exp());
        if self.tuck>0.15&&u<0.65&&!landing_input{self.spin=true;}
        let target=if self.spin{momentum/(1.0-0.72*self.tuck)}else{0.0};
        let rate=if target>self.velocity{12.0}else{5.0};
        self.velocity=lerp(self.velocity,target,1.0-(-dt*rate).exp());self.rotation+=dt*self.velocity;
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn near(a:f64,b:f64){assert!((a-b).abs()<1e-10,"{a} != {b}");}
    #[test]fn boundaries(){near(duration(0.0),0.22);near(duration(0.3),1.251);near(duration(1.0),2.35);near(foot(0.0,0.0,0.0)[1],0.7945);near(cog_gate(0.0),0.0);near(cog_gate(0.5),1.0);near(cog_gate(1.0),0.0);}
    #[test]fn flight_endpoints(){let a=foot(-L,limit(),0.0);let b=foot(L,-limit(),0.0);assert_eq!(flight_position(a,b,1.251,0.0),a);let end=flight_position(a,b,1.251,1.0);for i in 0..3{near(end[i],b[i]);}near(flight_position(a,b,1.251,0.5)[1],(a[1]+b[1])/2.0+G*1.251*1.251/8.0);}
    #[test]fn weighted_center_translation(){let p=[1.0,2.0,3.0];let c=cog_center(p,p,[[p;6];2]);for i in 0..3{near(c[i],p[i]);near(cog_offset(c,0.5)[i],-p[i]);}}
    #[test]fn flip_response(){let mut f=Flip::default();for i in 0..120{f.step(1.0/120.0,i as f64/120.0,1.0,false,momentum(0.8,false));}assert!(f.spin&&f.rotation>0.0&&f.velocity.is_finite());let mut straight=Flip::default();straight.step(0.1,0.2,0.0,false,3.0);near(straight.rotation,0.0);}
}

pub mod motion;

pub mod session;

pub mod gesture;

pub mod pose;

pub mod secondary;

pub mod hair;

pub mod board_visual;

pub mod environment;

pub mod game_camera;

pub mod scoring;

pub mod preferences;
pub mod audio_synth;

pub mod frame_meter;

pub mod hero_camera;
