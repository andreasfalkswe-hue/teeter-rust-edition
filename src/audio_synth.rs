//! Rust PCM synthesis from original TEETER audio-065.js chord and hit equations.
//! One-pole filter is a first-pass approximation of Web Audio's biquad.
use std::f64::consts::PI;
pub const RATE:u32=44100;
pub const CYCLE:f64=32.*0.46;
const CHORDS:[[i32;5];4]=[[38,50,53,57,62],[34,46,50,53,58],[41,53,57,60,65],[36,48,52,55,60]];
fn hz(m:i32)->f64{440.*2_f64.powf((m-69) as f64/12.)}
fn env(t:f64,d:f64,amp:f64,attack:f64,hold:f64)->f64{let a=attack.min(d);let h=hold.min(d).max(a);if t<a{0.0001*(amp/0.0001).powf(t/a.max(1e-9))}else if t<h{amp}else{amp*(0.0001/amp).powf((t-h)/(d-h).max(1e-9))}}
fn note(buf:&mut[f32],when:f64,d:f64,amp:f64,m:i32,saw:bool,cut:f64){let start=(when*RATE as f64).round() as usize;let n=(d*RATE as f64) as usize;let mut f=0.;let alpha=1.-(-2.*PI*cut/RATE as f64).exp();for i in 0..n{let t=i as f64/RATE as f64;let p=(t*hz(m)).fract();let x=if saw{2.*p-1.}else{1.-4.*(p-0.5).abs()};f+=alpha*(x-f);let v=f*env(t,d,amp,0.10_f64.min(d*0.2),0.11_f64.max(d*0.70));let j=(start+i)%buf.len();buf[j]+=v as f32;}}
fn drum(buf:&mut[f32],when:f64,amp:f64){let start=(when*RATE as f64).round() as usize;let n=(0.38*RATE as f64) as usize;let mut phase=0.;for i in 0..n{let t=i as f64/RATE as f64;phase+=100.*(37_f64/100.).powf((t/0.27).min(1.))/RATE as f64;let j=(start+i)%buf.len();buf[j]+=(phase*2.*PI).sin() as f32*env(t,0.38,amp,0.009,0.009) as f32;}}
pub fn theme()->Vec<f32>{let mut b=vec![0.;(CYCLE*RATE as f64).round() as usize];let intensity=0.58;for beat in 0..32{let step=beat%8;let ch=CHORDS[beat/8];let when=beat as f64*0.46;if step==0{for(i,m)in ch.into_iter().enumerate(){note(&mut b,when,3.55,0.009*intensity,m,true,if i<2{420.}else{1100.});note(&mut b,when,3.55,0.003*intensity,m+12,false,1800.);}}note(&mut b,when,0.39,0.010*intensity,ch[step%4+1]+12,false,2200.);if step%4==0||step==6{drum(&mut b,when,0.055*intensity);}}b}
#[derive(Clone,Copy,Debug)]pub enum Hit{Launch,Landing,Crash}
pub fn hit(kind:Hit,power:f64)->Vec<f32>{let crash=matches!(kind,Hit::Crash);let launch=matches!(kind,Hit::Launch);let d=if crash{0.32}else if launch{0.14}else{0.11};let f0=if launch{170.}else if crash{85.}else{125.};let f1=if launch{65.}else{42.};let amp=0.035+if crash{0.15}else{0.07}*power;let noise_amp=if crash{0.045+0.13*power}else{0.04+0.05*power};let cut=if launch{1100.}else{450.};let a=1.-(-2.*PI*cut/RATE as f64).exp();let mut seed=17731_u32;let mut phase=0.;let mut f=0.;(0..(d*RATE as f64).ceil() as usize).map(|i|{let t=i as f64/RATE as f64;phase+=f0*(f1/f0 as f64).powf(t/d)/RATE as f64;seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let noise=(seed as f64/2147483648.-1.)*(-7.*t/d).exp();f+=a*(noise-f);let tone=(2.*PI*phase).sin()*env(t,d,amp,0.008,0.008);(tone+f*noise_amp) as f32}).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn original_cycle_and_levels(){let b=theme();assert_eq!(b.len(),649152);assert!(b.iter().all(|v|v.is_finite()&&v.abs()<1.));let rms=(b.iter().map(|v|v*v).sum::<f32>()/b.len() as f32).sqrt();assert!(rms>0.001&&rms<0.2);assert_eq!(b,theme());}
 #[test]fn hit_sounds_are_bounded(){for k in [Hit::Launch,Hit::Landing,Hit::Crash]{let b=hit(k,0.7);assert!(b.iter().all(|x|x.is_finite()&&x.abs()<1.));assert!(b.iter().any(|x|x.abs()>0.01));}}
}
