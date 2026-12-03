//! H002: purpose-built, batched, original Rust arena art direction.
use bevy::{prelude::*,render::{mesh::PrimitiveTopology,render_asset::RenderAssetUsages}};
use std::f32::consts::TAU;
#[derive(Default)]struct Batch{p:Vec<[f32;3]>,n:Vec<[f32;3]>,c:Vec<[f32;4]>}
impl Batch{
 fn quad(&mut self,a:Vec3,b:Vec3,c:Vec3,d:Vec3,colors:[[f32;4];4]){let cross=(b-a).cross(c-a);let n=if cross.length_squared()>1e-12{cross.normalize()}else{(c-a).cross(d-a).normalize_or_zero()}.to_array();for i in [0,1,2,0,2,3]{self.p.push([a,b,c,d][i].to_array());self.n.push(n);self.c.push(colors[i]);}}
 fn ring(&mut self,r0:f32,r1:f32,y:f32,n:usize,color:impl Fn(f32,f32)->[f32;4]){for i in 0..n{let a=TAU*i as f32/n as f32;let b=TAU*(i+1) as f32/n as f32;self.quad(polar(r0,y,a),polar(r0,y,b),polar(r1,y,b),polar(r1,y,a),[color(r0,a),color(r0,b),color(r1,b),color(r1,a)]);}}
 fn wall(&mut self,r:f32,y0:f32,y1:f32,n:usize,color:[f32;4],inner:bool){for i in 0..n{let a=TAU*i as f32/n as f32;let b=TAU*(i+1) as f32/n as f32;let p=[polar(r,y0,a),polar(r,y1,a),polar(r,y1,b),polar(r,y0,b)];if inner{self.quad(p[3],p[2],p[1],p[0],[color;4]);}else{self.quad(p[0],p[1],p[2],p[3],[color;4]);}}}
 fn panel(&mut self,r:f32,a:f32,b:f32,y0:f32,y1:f32,color:[f32;4]){self.quad(polar(r,y0,b),polar(r,y1,b),polar(r,y1,a),polar(r,y0,a),[color;4]);}
 fn box_at(&mut self,center:Vec3,size:Vec3,rot:Quat,col:[f32;4]){let h=size*0.5;let p=[Vec3::new(-h.x,-h.y,-h.z),Vec3::new(h.x,-h.y,-h.z),Vec3::new(h.x,h.y,-h.z),Vec3::new(-h.x,h.y,-h.z),Vec3::new(-h.x,-h.y,h.z),Vec3::new(h.x,-h.y,h.z),Vec3::new(h.x,h.y,h.z),Vec3::new(-h.x,h.y,h.z)].map(|v|center+rot*v);for i in [[0,3,2,1],[4,5,6,7],[0,4,7,3],[1,2,6,5],[0,1,5,4],[3,7,6,2]]{self.quad(p[i[0]],p[i[1]],p[i[2]],p[i[3]],[col;4]);}}
 fn beam(&mut self,a:Vec3,b:Vec3,width:f32,depth:f32,col:[f32;4]){let d=b-a;self.box_at((a+b)*0.5,Vec3::new(width,d.length(),depth),Quat::from_rotation_arc(Vec3::Y,d.normalize()),col);}
 fn spawn(self,commands:&mut Commands,meshes:&mut Assets<Mesh>,material:Handle<StandardMaterial>,name:&str){let mut m=Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default());m.insert_attribute(Mesh::ATTRIBUTE_POSITION,self.p);m.insert_attribute(Mesh::ATTRIBUTE_NORMAL,self.n);m.insert_attribute(Mesh::ATTRIBUTE_COLOR,self.c);commands.spawn((Name::new(name.to_owned()),Mesh3d(meshes.add(m)),MeshMaterial3d(material)));}
}
fn polar(r:f32,y:f32,a:f32)->Vec3{Vec3::new(r*a.cos(),y,r*a.sin())}
fn rgba(r:f32,g:f32,b:f32)->[f32;4]{[r,g,b,1.]}
pub fn build(commands:&mut Commands,meshes:&mut Assets<Mesh>,materials:&mut Assets<StandardMaterial>){
 let surface=materials.add(StandardMaterial{base_color:Color::WHITE,perceptual_roughness:0.72,metallic:0.04,cull_mode:None,..default()});
 let metal=materials.add(StandardMaterial{base_color:Color::srgb(0.23,0.27,0.30),metallic:0.65,perceptual_roughness:0.35,..default()});
 let rubber=materials.add(StandardMaterial{base_color:Color::srgb(0.045,0.045,0.05),perceptual_roughness:0.92,..default()});
 let gold=materials.add(StandardMaterial{base_color:Color::WHITE,emissive:LinearRgba::new(1.7,0.68,0.18,1.),unlit:true,cull_mode:None,..default()});
 let cool=materials.add(StandardMaterial{base_color:Color::WHITE,emissive:LinearRgba::new(0.18,0.75,1.3,1.),unlit:true,cull_mode:None,..default()});
 let mut stage=Batch::default();
 for j in 0..48{let r0=j as f32*0.125;let r1=r0+0.125;stage.ring(r0,r1,0.,128,|r,a|{let x=r*a.cos();let z=r*a.sin();let pool=(-r*r/14.).exp();let pools=0.07*((-((x-2.2).powi(2)+z*z)/3.).exp()+(-((x+2.2).powi(2)+z*z)/3.).exp());let grain=(x*32.+z*8.).sin()*0.009+(z*51.-x*11.).cos()*0.005;rgba(0.065+pool*0.11+pools+grain,0.071+pool*0.10+pools+grain,0.085+pool*0.09+pools+grain)});}
 stage.ring(6.,6.4,-0.035,96,|_,_|rgba(0.055,0.06,0.07));stage.wall(6.4,-0.40,-0.035,96,rgba(0.07,0.08,0.10),false);
 stage.ring(6.4,11.0,-0.4,96,|r,_|rgba(0.016+(11.-r)*0.002,0.019,0.028));
 for i in 0..6{let r=11.+i as f32*1.25;let y=i as f32*0.62-0.18;stage.wall(r,y-0.62,y,96,rgba(0.045,0.052,0.067),true);stage.ring(r,r+1.25,y,96,|_,a|{let v=if ((a*24./TAU).floor() as i32)%2==0{0.058}else{0.047};rgba(v,v*1.08,v*1.25)});}
 stage.wall(18.6,2.9,15.,128,rgba(0.018,0.023,0.032),true);
 for i in 0..6{let r=11.2+i as f32*1.25;let y=i as f32*0.62-0.18;for j in 0..72{let a=TAU*(j as f32+0.5*(i%2) as f32)/72.;let q=Quat::from_rotation_y(-a+std::f32::consts::FRAC_PI_2);let col=if (j*17+i*31)%5==0{rgba(0.065,0.072,0.088)}else{rgba(0.025,0.032,0.047)};stage.box_at(polar(r,y+0.21,a),Vec3::new(0.54,0.42,0.35),q,col);stage.box_at(polar(r+0.12,y+0.48,a),Vec3::new(0.54,0.26,0.12),q,col);}}
 for i in 0..32{let a=TAU*i as f32/32.;stage.panel(18.45,a+0.015,a+TAU/32.-0.015,3.8,10.5,rgba(0.032,0.044,0.060));stage.panel(18.38,a+0.025,a+0.05,3.7,10.6,rgba(0.09,0.105,0.13));}
 stage.spawn(commands,meshes,surface.clone(),"H002 sculpted arena / batched PBR architecture");
 let mut warm=Batch::default();for (r,y,w)in[(5.65,0.012,0.035),(6.16,-0.019,0.065),(10.94,-0.36,0.035)]{warm.ring(r,r+w,y,96,|_,_|rgba(1.,0.53,0.16));}for i in 0..32{let a=TAU*i as f32/32.;warm.panel(18.35,a+0.06,a+0.076,4.0,10.3,rgba(0.70,0.34,0.09));}for (r,y,w)in[(5.30,0.009,0.018),(6.02,0.008,0.024)]{warm.ring(r,r+w,y,128,|_,_|rgba(0.77,0.44,0.14));}warm.spawn(commands,meshes,gold,"H002 warm architectural light strips");
 let mut cold=Batch::default();for i in 0..6{let r=11.04+i as f32*1.25;let y=i as f32*0.62-0.169;cold.ring(r,r+0.028,y,96,|_,_|rgba(0.055,0.17,0.28));}for i in 0..48{let a=TAU*i as f32/48.;cold.panel(18.3,a+0.01,a+0.075,8.8,9.0,rgba(0.13,0.36,0.58));}cold.spawn(commands,meshes,cool,"H002 cool tier and roof accents");
 // Original board pivot is at y=.72; the support is independent of the bending board.
 let mut truss=Batch::default();let steel=rgba(0.23,0.27,0.31);let edge=rgba(0.39,0.43,0.46);
 for z in [-0.31,0.31]{truss.beam(Vec3::new(-0.74,0.09,z),Vec3::new(0.,0.65,z),0.14,0.13,steel);truss.beam(Vec3::new(0.74,0.09,z),Vec3::new(0.,0.65,z),0.14,0.13,steel);truss.beam(Vec3::new(-0.76,0.09,z),Vec3::new(0.76,0.09,z),0.13,0.13,steel);}
 for x in [-0.72,0.72]{truss.beam(Vec3::new(x,0.09,-0.36),Vec3::new(x,0.09,0.36),0.12,0.14,steel);}
 truss.box_at(Vec3::new(0.,0.63,0.),Vec3::new(0.25,0.17,0.73),Quat::IDENTITY,edge);truss.spawn(commands,meshes,metal.clone(),"H002 brushed steel triangular fulcrum");
 let axle=meshes.add(Cylinder::new(0.085,0.80));commands.spawn((Mesh3d(axle),MeshMaterial3d(metal.clone()),Transform::from_xyz(0.,0.65,0.).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
 let cap=meshes.add(Cuboid::new(0.23,0.035,0.49));commands.spawn((Mesh3d(cap),MeshMaterial3d(rubber),Transform::from_xyz(0.,0.68,0.)));
 info!("TEETER_HERO_STAGE procedural arena, batched stage, detailed seats, architectural trim and triangular steel fulcrum");
}
