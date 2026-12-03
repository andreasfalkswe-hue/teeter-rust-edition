//! Browser platform boundary only. Simulation, scoring, preferences and synthesis are Rust.
use teeter_rust_edition::{preferences::{Preferences,NICKNAME_KEY,profile_key},scoring::Profile,audio_synth::Hit};
#[cfg(target_arch="wasm32")]
mod platform{
 use super::*;
 use wasm_bindgen::{JsValue,JsCast,closure::Closure};
 use web_sys::{AudioContext,AudioContextState,AudioBufferSourceNode,GainNode,Event};
 use std::cell::RefCell;
 use teeter_rust_edition::audio_synth::{self,RATE};
 fn window()->Option<web_sys::Window>{web_sys::window()}
 fn document()->Option<web_sys::Document>{window()?.document()}
 fn storage()->Option<web_sys::Storage>{window()?.local_storage().ok().flatten()}
 pub fn preferences()->Preferences{let params=window().and_then(|w|w.location().search().ok()).and_then(|s|web_sys::UrlSearchParams::new_with_str(&s).ok());Preferences::from_values(|k|params.as_ref().and_then(|p|p.get(k)))}
 pub fn load(player:&str)->Profile{storage().and_then(|s|s.get_item(&profile_key(player)).ok().flatten()).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default()}
 pub fn remember(player:&str){if let Some(s)=storage(){let _=s.set_item(NICKNAME_KEY,player);}}
 pub fn save(player:&str,p:&Profile)->bool{storage().and_then(|s|serde_json::to_string(p).ok().map(|p|s.set_item(&profile_key(player),&p).is_ok())).unwrap_or(false)}
 pub fn id()->String{format!("{:.0}-{:08x}",js_sys::Date::now(),(js_sys::Math::random()*u32::MAX as f64) as u32)}
 pub fn dpr()->f64{window().map(|w|w.device_pixel_ratio()).unwrap_or(1.)}
 pub fn viewport()->Option<(u32,u32)>{let e=document()?.get_element_by_id("stage")?;Some((e.client_width().max(1) as u32,e.client_height().max(1) as u32))}
 pub fn page_visible()->bool{document().is_some_and(|d|!d.hidden())}
 pub fn hero_started()->bool{document().and_then(|d|d.get_element_by_id("stage")).is_some_and(|e|e.get_attribute("data-started").as_deref()==Some("1"))}
 pub fn hero_ready(){show("loading",false);show("startHero",true);}
 pub fn text(id:&str,value:&str){if let Some(e)=document().and_then(|d|d.get_element_by_id(id)){e.set_text_content(Some(value));}}
 pub fn show(id:&str,value:bool){if let Some(e)=document().and_then(|d|d.get_element_by_id(id)){if value{let _=e.remove_attribute("hidden");}else{let _=e.set_attribute("hidden","");}}}
 struct Audio{ctx:AudioContext,music_bus:GainNode,sfx_bus:GainNode,_theme:AudioBufferSourceNode}
 struct Sound{prefs:Preferences,audio:Option<Audio>,reported:bool}
 thread_local!{static SOUND:RefCell<Option<Sound>>=const{RefCell::new(None)};}
 fn buffer(ctx:&AudioContext,pcm:&[f32])->Result<web_sys::AudioBuffer,JsValue>{let b=ctx.create_buffer(1,pcm.len() as u32,RATE as f32)?;b.copy_to_channel(pcm,0)?;Ok(b)}
 fn setup(p:&Preferences)->Result<Audio,JsValue>{
  let ctx=AudioContext::new()?;let music_bus=ctx.create_gain()?;let sfx_bus=ctx.create_gain()?;
  music_bus.gain().set_value(if p.music{0.65*0.85*p.music_volume as f32/100.}else{0.});
  sfx_bus.gain().set_value(if p.sfx{p.sfx_volume as f32/100.}else{0.});
  music_bus.connect_with_audio_node(&ctx.destination())?;sfx_bus.connect_with_audio_node(&ctx.destination())?;
  let theme=ctx.create_buffer_source()?;theme.set_buffer(Some(&buffer(&ctx,&audio_synth::theme())?));theme.set_loop(true);theme.connect_with_audio_node(&music_bus)?;theme.start()?;
  let _=ctx.resume();Ok(Audio{ctx,music_bus,sfx_bus,_theme:theme})
 }
 fn activate(){SOUND.with(|s|{if let Some(st)=s.borrow_mut().as_mut(){if st.audio.as_ref().is_none_or(|a|a.ctx.state()==AudioContextState::Closed){st.audio=setup(&st.prefs).ok();st.reported=false;}if let Some(a)=&st.audio{let _=a.ctx.resume();}}});}
 fn button(on:bool){if let Some(e)=document().and_then(|d|d.get_element_by_id("musicToggle")){e.set_text_content(Some(if on{"Music on"}else{"Music off"}));let _=e.set_attribute("aria-pressed",if on{"true"}else{"false"});}}
 pub fn install_audio(p:&Preferences){SOUND.with(|s|*s.borrow_mut()=Some(Sound{prefs:p.clone(),audio:None,reported:false}));button(p.music);
  let Some(d)=document()else{return};let unlock=Closure::<dyn FnMut(Event)>::new(move |_|activate());let _=d.add_event_listener_with_callback("pointerdown",unlock.as_ref().unchecked_ref());unlock.forget();
  let visibility=Closure::<dyn FnMut(Event)>::new(move |_|{if document().is_some_and(|d|!d.hidden()){SOUND.with(|s|{if let Some(st)=s.borrow().as_ref(){if let Some(a)=&st.audio{let _=a.ctx.resume();}}});}});let _=d.add_event_listener_with_callback("visibilitychange",visibility.as_ref().unchecked_ref());visibility.forget();
  if let Some(e)=d.get_element_by_id("musicToggle"){let toggle=Closure::<dyn FnMut(Event)>::new(move |_|{activate();SOUND.with(|s|{if let Some(st)=s.borrow_mut().as_mut(){st.prefs.music=!st.prefs.music;if let Some(a)=&st.audio{a.music_bus.gain().set_value(if st.prefs.music{0.65*0.85*st.prefs.music_volume as f32/100.}else{0.});}button(st.prefs.music);bevy::log::info!("TEETER_MUSIC_TOGGLE enabled={}",st.prefs.music);}})});let _=e.add_event_listener_with_callback("click",toggle.as_ref().unchecked_ref());toggle.forget();}
 }
 pub fn hit(kind:Hit,power:f64){SOUND.with(|s|{if let Some(st)=s.borrow().as_ref(){if !st.prefs.sfx{return}if let Some(a)=&st.audio{if a.ctx.state()!=AudioContextState::Running{return}let result=(||->Result<(),JsValue>{let b=buffer(&a.ctx,&audio_synth::hit(kind,power))?;let source=a.ctx.create_buffer_source()?;source.set_buffer(Some(&b));source.connect_with_audio_node(&a.sfx_bus)?;source.start()?;Ok(())})();if result.is_ok(){bevy::log::info!("TEETER_AUDIO_HIT {:?}",kind);}}}});}
 pub fn set_quality(q:u8){if let Some(e)=document().and_then(|d|d.get_element_by_id("qualityLive")).and_then(|e|e.dyn_into::<web_sys::HtmlInputElement>().ok()){e.set_value(&q.to_string());}}
 pub fn quality()->Option<u8>{document()?.get_element_by_id("qualityLive")?.dyn_into::<web_sys::HtmlInputElement>().ok()?.value().parse::<u8>().ok().map(|q|q.min(100))}
 pub fn audio_status(){SOUND.with(|s|{if let Some(st)=s.borrow_mut().as_mut(){if let Some(a)=&st.audio{if !st.reported&&a.ctx.state()==AudioContextState::Running{st.reported=true;bevy::log::info!("TEETER_AUDIO_RUNNING Rust PCM loop");}}}});}
}
#[cfg(not(target_arch="wasm32"))]
mod platform{
 use super::*;
 pub fn preferences()->Preferences{Preferences::default()}pub fn load(_: &str)->Profile{Profile::default()}pub fn remember(_: &str){}pub fn save(_: &str,_:&Profile)->bool{false}pub fn id()->String{"native-preview".into()}pub fn dpr()->f64{1.}pub fn viewport()->Option<(u32,u32)>{None}pub fn page_visible()->bool{true}pub fn hero_started()->bool{true}pub fn hero_ready(){}pub fn text(_: &str,_:&str){}pub fn show(_: &str,_:bool){}pub fn install_audio(_: &Preferences){}pub fn hit(_:Hit,_:f64){}pub fn audio_status(){}pub fn set_quality(_:u8){}pub fn quality()->Option<u8>{None}
}
pub use platform::*;
