//! Actual 071D joint-direction and two-bone grip solver using the original skinned rig.
//! All transforms are evaluated in pivot-local space, independent of global flip/yaw.
use bevy::prelude::*;
use std::collections::HashMap;
use teeter_rust_edition::{pose::Pose,smooth,cog_center,cog_gate};
use std::f32::consts::PI;
#[derive(Clone,Copy)]struct Node{entity:Entity,parent:Option<usize>,rest:Transform,local:Transform}
pub struct Rig{nodes:Vec<Node>,roles:HashMap<String,usize>,limbs:[[usize;6];2],spine:Vec<usize>,head:usize,hips:usize}
fn unit(v:Vec3)->Vec3{v.normalize_or_zero()}
fn arc(a:Vec3,b:Vec3)->Quat{
 let r=a.dot(b)+1.;if r<1e-8{let v=if a.x.abs()>a.z.abs(){Vec3::new(-a.y,a.x,0.)}else{Vec3::new(0.,-a.z,a.y)};Quat::from_xyzw(v.x,v.y,v.z,0.).normalize()}
 else{let v=a.cross(b);Quat::from_xyzw(v.x,v.y,v.z,r).normalize()}
}
impl Rig{
 pub fn discover(world:&mut World,actor:usize)->Option<Self>{
  let prefix=format!("teeter_bone_{actor}_");let model=format!("teeter_model_{actor}");
  let root=world.query::<(Entity,&Name)>().iter(world).find_map(|(e,n)|(n.as_str()==model).then_some(e))?;
  let mut children:HashMap<Entity,Vec<Entity>>=HashMap::new();for(e,p)in world.query::<(Entity,&ChildOf)>().iter(world){children.entry(p.parent()).or_default().push(e);}
  fn visit(world:&World,e:Entity,p:Option<usize>,children:&HashMap<Entity,Vec<Entity>>,nodes:&mut Vec<Node>,roles:&mut HashMap<String,usize>,prefix:&str){
   let Some(t)=world.get::<Transform>(e).copied()else{return};let i=nodes.len();nodes.push(Node{entity:e,parent:p,rest:t,local:t});
   if let Some(n)=world.get::<Name>(e){if let Some(role)=n.as_str().strip_prefix(prefix){roles.insert(role.to_owned(),i);}}
   if let Some(ch)=children.get(&e){for &c in ch{visit(world,c,Some(i),children,nodes,roles,prefix);}}
  }
  let mut nodes=vec![];let mut roles=HashMap::new();visit(world,root,None,&children,&mut nodes,&mut roles,&prefix);
  let mut limbs=[[0;6];2];for(i,side)in ["l","r"].iter().enumerate(){for(j,k)in ["arm","fore","hand","thigh","shin","foot"].iter().enumerate(){limbs[i][j]=*roles.get(&format!("{side}_{k}"))?;}}
  let mut spine:Vec<_>=roles.iter().filter_map(|(k,&v)|k.strip_prefix("spine_").and_then(|i|i.parse::<usize>().ok()).map(|i|(i,v))).collect();spine.sort_by_key(|x|x.0);
  let head=*roles.get("head")?;let hips=*roles.get("hips")?;
  Some(Self{nodes,roles,limbs,spine:spine.into_iter().map(|x|x.1).collect(),head,hips})
 }
 fn matrix(&self,i:usize)->Mat4{let n=&self.nodes[i];let local=n.local.compute_matrix();if let Some(p)=n.parent{self.matrix(p)*local}else{local}}
 fn rotation(&self,i:usize)->Quat{let n=&self.nodes[i];if let Some(p)=n.parent{(self.rotation(p)*n.local.rotation).normalize()}else{n.local.rotation}}
 fn pos(&self,i:usize)->Vec3{self.matrix(i).transform_point3(Vec3::ZERO)}
 fn parent_rot(&self,i:usize)->Quat{self.nodes[i].parent.map(|p|self.rotation(p)).unwrap_or(Quat::IDENTITY)}
 fn aim(&mut self,b:usize,child:usize,desired:Vec3){let current=unit(self.pos(child)-self.pos(b));let d=unit(desired);if current.length_squared()<0.5||d.length_squared()<0.5{return}let par=self.parent_rot(b);let q=(par.inverse()*arc(current,d)*par*self.nodes[b].local.rotation).normalize();self.nodes[b].local.rotation=q;}
 fn pitch(&mut self,b:usize,value:f32){let par=self.parent_rot(b);self.nodes[b].local.rotation=(par.inverse()*Quat::from_rotation_x(value)*par*self.nodes[b].local.rotation).normalize();}
 pub fn center(&self)->Vec3{let p=|i|self.pos(i).as_dvec3().to_array();let limbs=self.limbs.map(|l|l.map(p));let c=cog_center(p(self.head),p(self.hips),limbs);Vec3::new(c[0] as f32,c[1] as f32,c[2] as f32)}
 pub fn solve(&mut self,p:Pose,ground:bool){
  for n in &mut self.nodes{n.local=n.rest;}
  let arm=p.arm as f32;let knee=p.knee as f32;let spread=p.spread as f32;let elbow=p.elbow as f32;let tuck=p.tuck as f32;let walk=p.walk as f32;let impact=p.impact as f32;let point=p.point as f32;let grip=p.twist_grip as f32;
  let hip=p.hip_lift() as f32;let fold=p.knee_fold() as f32;let before=self.limbs.map(|l|self.pos(l[5]).y);
  for(i,l)in self.limbs.into_iter().enumerate(){let sign=if i==0{1.}else{-1.};let gait=if walk!=0.{(walk*PI*3.+i as f32*PI).sin()*(PI*walk).sin()}else{0.};let sk=gait.max(0.)*0.65;let stride=gait*0.72+impact*(i as f32*2.1+impact*8.).sin()*0.45;
   let a=knee+if p.natural{hip*97.*PI/180.}else{tuck*if p.pike{1.55}else if p.wide{1.05}else{2.35}};
   self.aim(l[3],l[4],Vec3::new(sign*0.035,-a.cos(),(a+stride+sk*0.35).sin()));
   let b=if p.natural{a-fold*96.*PI/180.}else if p.pike{knee+tuck*1.55}else{knee+tuck*if p.wide{0.52}else{0.30}+sk};
   self.aim(l[4],l[5],Vec3::new(sign*0.015,-b.cos(),if p.natural||p.pike{b.sin()}else{-b.sin()}));
   if walk!=0.{self.pitch(l[5],(knee+sk)*0.35+0.08*gait);}if point!=0.{self.pitch(l[5],point*0.75);}
  }
  if(tuck>0.||impact>0.)&&!p.wide&&!p.pike{let v=((if p.natural{25.*PI/180.*fold}else{0.30*tuck})+0.65*impact)/(self.spine.len().max(1) as f32);for b in self.spine.clone(){self.pitch(b,v);}}
  for(i,l)in self.limbs.into_iter().enumerate(){let sign=if i==0{1.}else{-1.};let loose=impact*(i as f32*2.7+impact*5.).sin();let aa=arm+loose*1.5+if walk!=0.{(walk*PI*3.+i as f32*PI).sin()*0.28}else{0.};
   self.aim(l[0],l[1],Vec3::new(sign*(spread*0.78+impact*0.35),-aa.cos(),aa.sin()));
   let bb=aa+elbow+impact*0.9;self.aim(l[1],l[2],Vec3::new(sign*spread*0.65,-bb.cos(),bb.sin()));
   if(tuck>0.001||grip>0.05)&&impact<0.15{
    let s=self.pos(l[0]);let e=self.pos(l[1]);let w=self.pos(l[2]);let k=self.pos(l[4]);let f=self.pos(l[5]);let a=s.distance(e);let b=e.distance(w);let twisting=p.wide||grip>0.15;
    let goal=if p.pike{k.lerp(f,0.65)}else if twisting{s+Vec3::new(-sign*0.055,-0.31,0.09)}else{k.lerp(f,0.14)+Vec3::new(sign*0.025,0.005,0.025)};
    let weight=if p.pike{smooth(p.tuck)}else if twisting{smooth(p.tuck).max(smooth(p.twist_grip))}else{smooth((p.tuck-0.20)/0.43)} as f32;
    let delta=w.lerp(goal,weight)-s;let lo=(a-b).abs()+0.001;let hi=a+b-0.001;if hi<=lo{continue}let dist=delta.length().clamp(lo,hi);let axis=unit(delta);if axis.length_squared()<0.5{continue}
    let along=(a*a-b*b+dist*dist)/(2.*dist);let height=(a*a-along*along).max(0.).sqrt();let pole=Vec3::new(sign*0.32,-1.,-0.15);let pole=unit(pole-axis*pole.dot(axis));
    self.aim(l[0],l[1],axis*along+pole*height);self.aim(l[1],l[2],s+axis*dist-self.pos(l[1]));
   }
  }
  if ground{let after=self.limbs.map(|l|self.pos(l[5]).y);self.nodes[0].local.translation.y+=if walk!=0.{before[0].min(before[1])-after[0].min(after[1])}else{(before[0]+before[1]-after[0]-after[1])*0.5};}
 }
 pub fn local_position(&self,role:&str)->Option<Vec3>{self.roles.get(role).map(|&i|self.pos(i))}
 pub fn foot_positions(&self)->[Vec3;2]{self.limbs.map(|l|self.pos(l[5]))}
 pub fn local_spine_head(&mut self,spine:f64,head:f64){let v=(spine/self.spine.len().max(1) as f64) as f32;for b in self.spine.clone(){self.nodes[b].local.rotation=(self.nodes[b].local.rotation*Quat::from_rotation_x(v)).normalize();}self.nodes[self.head].local.rotation=(self.nodes[self.head].local.rotation*Quat::from_rotation_x(head as f32)).normalize();}
 pub fn landing_offsets(&mut self,m:teeter_rust_edition::secondary::Channels){self.pitch(self.hips,m.hip as f32);let v=(m.spine/self.spine.len().max(1) as f64) as f32;for b in self.spine.clone(){self.pitch(b,v);}for l in self.limbs{self.pitch(l[5],-m.ankle as f32);}self.pitch(self.head,-m.head as f32);}
 pub fn head_response(&mut self,pitch:f64,yaw:f64){let b=&mut self.nodes[self.head];b.local.rotation=(b.local.rotation*Quat::from_rotation_x(pitch as f32)*Quat::from_rotation_y(yaw as f32)).normalize();}
 pub fn compensate(&mut self,u:f64)->(f32,f32){let center=self.center();let raw=center.length();self.nodes[0].local.translation-=center*cog_gate(u) as f32;(raw,self.center().length())}
 pub fn rotation_of(&self,role:&str)->Option<Quat>{self.roles.get(role).map(|&i|self.nodes[i].local.rotation)}
 pub fn model_translation(&self)->Vec3{self.nodes[0].local.translation}
 pub fn write(&self,world:&mut World){for n in &self.nodes{if let Some(mut t)=world.get_mut::<Transform>(n.entity){*t=n.local;}}}
}
