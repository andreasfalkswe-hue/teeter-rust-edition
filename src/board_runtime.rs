//! Deform the actual imported plank geometry, not a substitute mesh.
use bevy::{prelude::*,render::mesh::VertexAttributeValues};
use teeter_rust_edition::board_visual;
#[derive(Resource,Default)]pub struct BoardScene{data:Option<Data>,last:Option<[f64;2]>,reported:bool}
struct Data{mesh:Handle<Mesh>,base:Vec<[f32;3]>,indices:Vec<usize>,pads:[Entity;2]}
fn named(world:&mut World,name:&str)->Option<Entity>{world.query::<(Entity,&Name)>().iter(world).find_map(|(e,n)|(n.as_str()==name).then_some(e))}
fn discover(world:&mut World)->Option<Data>{
 let root=named(world,"teeter_plank")?;let pads=[named(world,"teeter_pad_0")?,named(world,"teeter_pad_1")?];
 let mut stack=vec![root];let mut handles=vec![];
 while let Some(e)=stack.pop(){if let Some(m)=world.get::<Mesh3d>(e){handles.push(m.0.clone());}if let Some(c)=world.get::<Children>(e){stack.extend(c.iter());}}
 if handles.len()!=1{return None}
 let mesh=handles.pop()?;let assets=world.resource::<Assets<Mesh>>();let m=assets.get(&mesh)?;
 let VertexAttributeValues::Float32x3(base)=m.attribute(Mesh::ATTRIBUTE_POSITION)? else{return None};let base=base.clone();
 let indices=m.indices()?.iter().collect::<Vec<_>>();assert!(base.len()>200&&indices.len()>300&&indices.iter().all(|i|*i<base.len()));
 Some(Data{mesh,base,indices,pads})
}
pub fn apply(world:&mut World,load:[f64;2]){
 let mut s=world.remove_resource::<BoardScene>().unwrap_or_default();
 if s.data.is_none(){s.data=discover(world);}
 if let Some(d)=&s.data{
  if s.last!=Some(load){
   let p=board_visual::positions(&d.base,load);let n=board_visual::normals(&p,&d.indices);
   assert!(p.iter().flatten().all(|v|v.is_finite())&&n.iter().flatten().all(|v|v.is_finite()));
   let displacement=p.iter().zip(&d.base).map(|(a,b)|(a[1]-b[1]).abs()).fold(0.,f32::max);
   {let mut assets=world.resource_mut::<Assets<Mesh>>();let m=assets.get_mut(&d.mesh).unwrap();m.insert_attribute(Mesh::ATTRIBUTE_POSITION,p);m.insert_attribute(Mesh::ATTRIBUTE_NORMAL,n);}
   for(i,e)in d.pads.iter().enumerate(){let x=if i==0{-2.2}else{2.2};let(y,a)=board_visual::pad(x,load);let mut t=world.get_mut::<Transform>(*e).unwrap();t.translation.y=y as f32;t.rotation=Quat::from_rotation_z(a as f32);}
   s.last=Some(load);
   if !s.reported&&displacement>0.025{let assets=world.resource::<Assets<Mesh>>();let m=assets.get(&d.mesh).unwrap();let VertexAttributeValues::Float32x3(actual)=m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() else{panic!("board vertices missing")};let max=actual.iter().zip(&d.base).map(|(a,b)|(a[1]-b[1]).abs()).fold(0.,f32::max);assert!((max-displacement).abs()<1e-6);s.reported=true;info!("TEETER_BOARD_FLEX vertices={} displacement_m={} actual mesh and pads",d.base.len(),max);}
  }
 }
 world.insert_resource(s);
}
