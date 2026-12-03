//! Raw two-sided touch adapter. Port of 071D touch gesture thresholds.
use crate::session::{Hand,Input,Phase};
#[derive(Clone,Copy,Debug)]pub struct Context{pub phase:Phase,pub t:f64,pub duration:f64,pub side:usize,pub energy:f64,pub straight_lock:bool,pub spin:bool,pub transfer:bool,pub next_side:Option<usize>,pub finishing:bool}
#[derive(Clone,Copy,Debug,Default)]struct Contact{ id:Option<u64>,x:f64,y:f64,cx:f64,cy:f64,value:f64,dx:f64,gesture_at:Option<f64>,gesture_delta:f64,curve_at:Option<f64>,curve_up:f64,curve_x:f64,next_travel:f64 }
#[derive(Default)]pub struct Gestures{contacts:[Contact;2],pulses:Input}
fn clamp(x:f64)->f64{x.clamp(0.,1.)}
impl Gestures{
 pub fn start(&mut self,id:u64,x:f64,y:f64,w:f64,c:Context){if c.finishing{return;}let i=usize::from(x>=w/2.);if self.contacts[i].id.is_none(){self.contacts[i]=Contact{id:Some(id),x,y,cx:x,cy:y,..Default::default()};}}
 pub fn end(&mut self,id:u64){if let Some(h)=self.contacts.iter_mut().find(|h|h.id==Some(id)){*h=Contact::default();}}
 pub fn clear(&mut self){*self=Self::default();}
 pub fn moved(&mut self,id:u64,x:f64,y:f64,w:f64,height:f64,now:f64,c:Context){
 if c.finishing{return;}let Some(i)=self.contacts.iter().position(|h|h.id==Some(id))else{return};let h=&mut self.contacts[i];let old_x=h.cx;let old_y=h.cy;h.cx=x;h.cy=y;let dx=x-old_x;let delta=y-old_y;let inward=dx*if i==0{1.}else{-1.};let land=w>height;let u=if c.duration>0.{c.t/c.duration}else{0.};let contact=c.phase==Phase::Air&&c.duration-c.t<=0.48_f64.min(c.duration*0.38);
 if c.phase==Phase::Air&&c.side==i&&c.straight_lock&&!c.spin&&(0.20..=0.80).contains(&u)&&c.energy>=0.60&&!c.transfer&&c.next_side.is_none(){h.next_travel=(h.next_travel+inward).max(0.);if delta.abs()>dx.abs()*1.5{h.next_travel=0.;}if h.next_travel>=16_f64.max(w*0.035){self.pulses.transfer=true;h.next_travel=0.;h.dx=0.;}}else{h.next_travel=0.;}
 let pre=(matches!(c.phase,Phase::Wait|Phase::Settling|Phase::Drive)&&i==c.side)||(c.phase==Phase::Press&&i!=c.side)||(c.phase==Phase::Air&&i!=c.side&&contact);
 if pre{if delta< -1.{if h.curve_at.is_none_or(|t|now-t>180.){h.curve_up=0.;h.curve_x=0.;}h.curve_up-=delta;h.curve_at=Some(now);}
 if h.curve_up>=32.&&h.curve_at.is_some_and(|t|now-t<180.){if inward>delta.abs()*1.25{h.curve_x+=inward;}else if inward<0.{h.curve_x=(h.curve_x+inward).max(0.);}if h.curve_x>=if land{48.}else{38.}{self.pulses.forward=true;h.curve_up=0.;h.curve_x=0.;}}
 if delta>5.{h.curve_up=0.;h.curve_x=0.;self.pulses.forward=false;}}
 if delta.abs()>0.{if h.gesture_at.is_none_or(|t|now-t>160.)||delta.signum()!=h.gesture_delta.signum(){h.gesture_delta=0.;}h.gesture_at=Some(now);h.gesture_delta+=delta;if h.gesture_delta.abs()>=10.{let down=h.gesture_delta>0.;h.gesture_delta=0.;
 if down&&i==c.side&&(contact||(c.phase==Phase::Press&&c.t<=0.27)){self.pulses.press=true;}
 if !down&&((c.phase==Phase::Air&&i!=c.side&&contact)||(c.phase==Phase::Press&&i!=c.side)||(matches!(c.phase,Phase::Drive|Phase::Wait|Phase::Settling)&&i==c.side)){self.pulses.launch=true;}
 if down&&c.phase==Phase::Air&&i==c.side&&u<0.65&&!contact&&(!c.straight_lock||h.value>0.15)&&c.next_side!=Some(i){self.pulses.spin=true;}
 if down&&matches!(c.phase,Phase::Wait|Phase::Settling)&&i!=c.side{self.pulses.start_press=true;}
 }}
 let vx=if land{65.}else{38.};let vy=if land{65.}else{80.};let a=((x-h.x)/vx).clamp(-1.,1.);h.dx=a.signum()*clamp((a.abs()-0.10)/0.90).powf(1.1);if (x-h.x).abs()>vx{h.x=x-a.signum()*vx;}h.value=((y-h.y)/vy).clamp(-1.,1.);if (y-h.y).abs()>vy{h.y=y-h.value*vy;}
 }
 pub fn sample(&mut self,landscape:bool)->Input{let mut p=std::mem::take(&mut self.pulses);p.landscape=landscape;for(i,h)in self.contacts.iter().enumerate(){p.hands[i]=Hand{held:h.id.is_some(),value:h.value,dx:h.dx,cx:h.cx};}p}
}
#[cfg(test)]mod tests{use super::*;fn c()->Context{Context{phase:Phase::Wait,t:0.,duration:1.251,side:0,energy:0.30,straight_lock:false,spin:false,transfer:false,next_side:None,finishing:false}}
 #[test]fn opposing_downward_touch_starts(){let mut g=Gestures::default();g.start(1,290.,510.,390.,c());g.moved(1,290.,620.,390.,844.,20.,c());let p=g.sample(false);assert!(p.start_press&&p.hands[1].held&&p.hands[1].value==1.);assert!(!g.sample(false).start_press);g.end(1);assert!(!g.sample(false).hands[1].held);}
 #[test]fn launch_and_contact(){let mut g=Gestures::default();g.start(2,80.,510.,390.,c());g.moved(2,80.,470.,390.,844.,20.,c());assert!(g.sample(false).launch);let mut air=c();air.phase=Phase::Air;air.t=1.;g.moved(2,80.,520.,390.,844.,50.,air);assert!(g.sample(false).press);}
}
