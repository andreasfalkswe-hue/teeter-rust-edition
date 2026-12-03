//! Numerical port of the protected 071D scoring/career rules (005 wrapper).
//! Quality weighting was disabled by default; preserve that rule.
use crate::{clamp,session::Landing,environment::Environment};
use std::collections::{BTreeMap,BTreeSet};
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="lowercase")]pub enum Pose{Straight,Pike,Tuck}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]pub struct Event{pub t:f64,pub f:i32,pub p:Pose,pub w:f64,pub transfer:bool,pub crash:bool,#[serde(default="one")]pub q:f64}
fn one()->f64{1.}
impl From<&Landing> for Event{fn from(v:&Landing)->Self{Self{t:v.elapsed,f:v.flips,p:if v.flips==0{Pose::Straight}else{match v.pose{1=>Pose::Pike,2=>Pose::Tuck,_=>Pose::Straight}},w:v.twists,transfer:v.transfer,crash:v.crash,q:v.quality}}}
type Key=(i32,Pose,i32,bool);
impl Event{fn key(self)->Key{(self.f,if self.f==0{Pose::Straight}else{self.p},round_js(self.w*2.) as i32,self.transfer)}fn light(self)->bool{self.f==0&&self.w==0.&&!self.transfer}}
fn round_js(x:f64)->f64{(x+0.5).floor()}
pub fn points(e:Event)->f64{let n=e.f.unsigned_abs() as f64;(n*match e.p{Pose::Tuck=>25.,Pose::Pike=>30.,Pose::Straight=>35.}+10.*n*(n-1.)+round_js(e.w*2.)*if n>0.{10.}else{5.}+if e.transfer{50.}else{0.}+if e.f<0{30.}else{0.})/100.}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,Default)]pub struct Score{
 pub total:f64,pub raw:f64,pub earned:f64,pub loss:f64,pub bonus:f64,pub penalty:f64,pub pending:f64,pub lights:u32,pub level:u32,pub factor:f64,pub max_level:u32,pub hops:u32,pub tricks:u32,pub crashes:u32,pub light_count:u32,pub unique:u32,pub variation:f64,pub richness:f64,pub evenness:f64,pub activity:f64,pub variation_factor:f64,pub variation_bonus:f64,pub pre_variation:f64,pub changes:u32,
}
#[derive(Clone,Copy,Debug,Default)]struct Series{base:f64,count:u32,lights:u32}
impl Series{fn level(self)->u32{(self.count/5).min(5)}fn factor(self)->f64{1.+self.level() as f64*0.5}fn settle(&mut self,s:&mut Score){let b=self.base*(self.factor()-1.);s.total+=b;s.bonus+=b;*self=Self::default();}}
pub fn score(events:&[Event],time:f64)->Score{
 let mut s=Score::default();let mut series=Series::default();let mut prev=None;let mut reps=0_u32;let mut last=None;let mut freq=BTreeMap::<Key,u32>::new();let mut _unique_series=BTreeSet::<Key>::new();
 for &e in events{if e.t>time.min(60.)+1e-8{break;}s.hops+=1;
 if e.crash{s.crashes+=1;series.settle(&mut s);let p=s.total*0.075;s.total-=p;s.penalty+=p;prev=None;reps=0;last=None;_unique_series.clear();}
 else if e.light(){s.light_count+=1;series.lights+=1;if series.lights>=7{series.settle(&mut s);_unique_series.clear();}}
 else{series.lights=0;s.tricks+=1;let key=e.key();if last.is_some()&&last!=Some(key){s.changes+=1;}last=Some(key);*freq.entry(key).or_default()+=1;_unique_series.insert(key);reps=if prev==Some(key){reps+1}else{1};prev=Some(key);let repeat=(1.-0.05*(reps-1) as f64).max(0.8);let base=points(e);let adjusted=base*repeat;s.raw+=base;s.earned+=adjusted;s.loss+=base-adjusted;s.total+=adjusted;series.base+=adjusted;series.count+=1;s.max_level=s.max_level.max(series.level());}
 }
 s.unique=freq.len() as u32;s.richness=clamp((s.unique as f64-1.)/7.);s.evenness=if s.unique>1{clamp((1.-freq.values().map(|&n|(n as f64/s.tricks as f64).powi(2)).sum::<f64>())/(1.-1./s.unique as f64))}else{0.};s.activity=if s.hops>0{s.tricks as f64/s.hops as f64}else{0.};s.variation=clamp((0.6*s.richness+0.4*s.evenness)*s.activity);s.variation_factor=1.+0.2*s.variation;
 s.pending=series.base*(series.factor()-1.);s.pre_variation=s.total;if time>=60.{series.settle(&mut s);s.pending=0.;s.pre_variation=s.total;s.variation_bonus=s.total*(s.variation_factor-1.);s.total+=s.variation_bonus;}
 s.lights=series.lights;s.level=series.level();s.factor=series.factor();s
}
pub fn xp(s:&Score)->u32{if s.hops<5{0}else{(70+s.hops.min(30)+round_js(13.*(s.total+s.pending).max(0.).sqrt()) as u32).min(250)}}
pub fn level(x:u32)->usize{if x>=10000{3}else if x>=3000{2}else if x>=1000{1}else{0}}
pub const LEVELS:[&str;4]=["Beginner","Intermediate","Advanced","Professional"];
pub fn player_id(name:&str)->String{use unicode_normalization::UnicodeNormalization;let name=name.trim().nfkc().flat_map(char::to_lowercase).take(32).collect::<String>();if name.is_empty(){"guest".into()}else{name}}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]pub struct Career{pub xp:u32,pub completed:u32,pub pb:[Option<f64>;3]}
impl Career{pub fn unlocked(&self,e:Environment)->bool{self.xp>=e.gate()}pub fn commit(&mut self,e:Environment,s:&Score)->u32{let gain=xp(s);self.xp=self.xp.saturating_add(gain);self.completed=self.completed.saturating_add(1);let pb=&mut self.pb[e.index()];if s.total>0.&&pb.is_none_or(|v|s.total>v){*pb=Some(s.total);}gain}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]pub enum Mode{#[default]Career,Competition,Free}
impl Mode{pub fn parse(s:&str)->Self{match s{"competition"=>Self::Competition,"free"=>Self::Free,_=>Self::Career}}pub fn key(self)->&'static str{match self{Self::Career=>"career",Self::Competition=>"competition",Self::Free=>"free"}}pub fn timed(self)->bool{self!=Self::Free}}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct RoundRecord{pub id:String,pub score:Score,pub events:Vec<Event>,pub gain:u32,pub assisted:bool}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]pub struct Profile{pub career:Career,#[serde(default)]pub top:[Vec<RoundRecord>;3],#[serde(default)]pub recorded_ids:Vec<String>}
impl Profile{
 pub fn commit(&mut self,environment:Environment,id:String,events:&[Event],assisted:bool)->Option<u32>{
 if self.recorded_ids.iter().any(|v|v==&id){return None;}let s=score(events,60.);let old=self.career.pb[environment.index()];let gain=self.career.commit(environment,&s);self.recorded_ids.push(id.clone());if self.recorded_ids.len()>128{self.recorded_ids.remove(0);}
 if s.total>0.&&old.is_none_or(|v|s.total>v){let top=&mut self.top[environment.index()];top.push(RoundRecord{id,score:s,events:events.to_vec(),gain,assisted});top.sort_by(|a,b|b.score.total.total_cmp(&a.score.total));top.truncate(3);}Some(gain)
 }
}
#[cfg(test)]mod tests{use super::*;fn e(f:i32,p:Pose)->Event{Event{t:0.,f,p,w:0.,transfer:false,crash:false,q:1.}}
 #[test]fn multiplier_and_repeat(){let events=vec![e(1,Pose::Tuck);5];let s=score(&events,59.999999);assert!((s.total-1.125).abs()<1e-12);assert!((s.pending-0.5625).abs()<1e-12);assert_eq!(s.max_level,1);let done=score(&events,60.);assert!((done.total-1.6875).abs()<1e-12);assert_eq!(done.level,0);}
 #[test]fn quality_and_crash(){let mut a=e(1,Pose::Straight);a.q=0.1;let b=Event{crash:true,..a};let s=score(&[a,b],60.);assert!((s.total-0.35*0.925).abs()<1e-12);assert_eq!(s.crashes,1);}
 #[test]fn unique_round_award(){let mut p=Profile::default();let events=vec![e(1,Pose::Tuck);5];let a=p.commit(Environment::Arena,"a".into(),&events,false).unwrap();assert!(a>0);assert_eq!(p.commit(Environment::Arena,"a".into(),&events,false),None);assert_eq!(p.career.completed,1);assert_eq!(p.top[0].len(),1);}
 #[test]fn career_gates_and_name(){let mut r=Career::default();assert!(!r.unlocked(Environment::Shibuya));r.xp=1000;assert!(r.unlocked(Environment::Shibuya));assert!(!r.unlocked(Environment::Castaway));assert_eq!(player_id(" ＴＥＥＴＥＲ "),"teeter");assert_eq!(level(10000),3);}
}
