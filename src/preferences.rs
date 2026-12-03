//! Session settings; only the nickname and career records persist.
use crate::{environment::Environment,game_camera::Mode as CameraMode,scoring::Mode};
#[derive(Clone,Debug)]pub struct Preferences{pub env:Environment,pub mode:Mode,pub camera:CameraMode,pub player:String,pub quality:u8,pub music:bool,pub music_volume:u8,pub sfx:bool,pub sfx_volume:u8}
impl Default for Preferences{fn default()->Self{Self{env:Environment::Arena,mode:Mode::Career,camera:CameraMode::Dynamic,player:String::new(),quality:25,music:true,music_volume:75,sfx:true,sfx_volume:75}}}
impl Preferences{
 pub fn from_values(mut get:impl FnMut(&str)->Option<String>)->Self{
 let d=Self::default();let percent=|v:Option<String>,fallback:u8|v.and_then(|s|s.parse::<i32>().ok()).map(|v|v.clamp(0,100) as u8).unwrap_or(fallback);
 Self{env:Environment::parse(&get("scene").unwrap_or_default()),mode:Mode::parse(&get("mode").unwrap_or_default()),camera:CameraMode::parse(&get("camera").unwrap_or_default()),player:get("player").unwrap_or_default().trim().chars().take(32).collect(),quality:percent(get("quality"),d.quality),music:get("music").as_deref()!=Some("off"),music_volume:percent(get("music_volume"),d.music_volume),sfx:get("sfx").as_deref()!=Some("off"),sfx_volume:percent(get("sfx_volume"),d.sfx_volume)}
 }
 pub fn render_cap(&self)->f64{let q=self.quality as f64;if q>25.{1.9+0.1*(q-25.)/75.}else{0.85+1.05*((33.+67.*q/25.).round())/100.}}
}
pub const NICKNAME_KEY:&str="teeter.rustLab.v1.nickname";
pub fn profile_key(player:&str)->String{format!("teeter.rustLab.v1.profile.{}",crate::scoring::player_id(player))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults_reset(){let d=Preferences::from_values(|_|None);assert_eq!(d.mode,Mode::Career);assert_eq!(d.camera,CameraMode::Dynamic);assert!(d.music&&d.sfx&&d.quality==25);assert!((d.render_cap()-1.9).abs()<1e-12);let b=Preferences::from_values(|k|match k{"quality"=>Some("500".into()),"music"=>Some("off".into()),"mode"=>Some("free".into()),_=>None});assert_eq!(b.quality,100);assert!(!b.music);assert_eq!(b.mode,Mode::Free);assert_eq!(Preferences::default().quality,25);}
 #[test]fn isolated_storage(){assert_eq!(profile_key(" TEETER "),"teeter.rustLab.v1.profile.teeter");assert!(!NICKNAME_KEY.contains("careerTest071"));}
}
