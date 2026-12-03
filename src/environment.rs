//! Environment identity shared by menu, rendering and later career gate.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum Environment{#[default]Arena,Shibuya,Castaway}
impl Environment{
 pub fn parse(s:&str)->Self{match s{"shibuya"=>Self::Shibuya,"castaway"=>Self::Castaway,_=>Self::Arena}}
 pub fn key(self)->&'static str{match self{Self::Arena=>"arena",Self::Shibuya=>"shibuya",Self::Castaway=>"castaway"}}
 pub fn asset(self)->&'static str{match self{Self::Arena=>"live-stage.glb",Self::Shibuya=>"stage-shibuya.glb",Self::Castaway=>"stage-castaway.glb"}}
 pub fn gate(self)->u32{match self{Self::Arena=>0,Self::Shibuya=>1000,Self::Castaway=>3000}}
 pub fn index(self)->usize{match self{Self::Arena=>0,Self::Shibuya=>1,Self::Castaway=>2}}
 pub fn far(self)->f32{match self{Self::Arena=>100.,Self::Shibuya=>170.,Self::Castaway=>350.}}
}
pub fn query_value<'a>(search:&'a str,key:&str)->Option<&'a str>{search.trim_start_matches('?').split('&').filter_map(|s|s.split_once('=')).find_map(|(k,v)|(k==key).then_some(v))}
#[cfg(test)]mod tests{use super::*;#[test]fn identity(){for x in [Environment::Arena,Environment::Shibuya,Environment::Castaway]{assert_eq!(Environment::parse(x.key()),x);}assert_eq!(Environment::parse("unknown"),Environment::Arena);assert_eq!(query_value("?scene=shibuya&camera=orbit","scene"),Some("shibuya"));assert_eq!(Environment::Castaway.gate(),3000);}}
