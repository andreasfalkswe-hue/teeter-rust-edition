//! H001: purpose-built, batched, original Rust arena art direction.
use bevy::{prelude::*,render::{mesh::PrimitiveTopology,render_asset::RenderAssetUsages}};
use std::f32::consts::TAU;
#[derive(Default)]struct Batch{p:Vec<[f32;3]>,n:Vec<[f32;3]>,c:Vec<[f32;4]>}
impl Batch{
 fn quad(&mut self,a:Vec3,b:Vec3,c:Vec3,d:Vec3,colors:[[f32;4];4]){let cross=(b-a).cross(c-a);let n=if cross.length_squared()>1e-12{cross.normalize()}else{(c-a).cross(d-a).normalize_or_zero()}.to_array();for i in [0,1,2,0,2,3]{self.p.push([a,b,c,d][i].to_array());self.n.push(n);self.c.push(colors[i]);}}
 fn ring(&mut self,r0:f32,r1:f32,y:f32,n:usize,color:impl Fn(f32,f32)->[f32;4]){for i in 0..n{let a=TAU*i as f32/n as f32;let b=TAU*(i+1) as f32/n as f32;self.quad(polar(r0,y,a),polar(r0,y,b),polar(r1,y,b),polar(r1,y,a),[color(r0,a),color(r0,b),color(r1,b),color(r1,a)]);}}
 fn wall(&mut self,r:f32,y0:f32,y1:f32,n:usize,color:[f32;4],inner:bool){for i in 0..n{let a=TAU*i as f32/n as f32;let b=TAU*(i+1) as f32/n as f32;let p=[polar(r,y0,a),polar(r,y1,a),polar(r,y1,b),polar(r,y0,b)];if inner{self.quad(p[3],p[2],p[1],p[0],[color;4]);}else{self.quad(p[0],p[1],p[2],p[3],[color;4]);}}}
 fn panel(&mut self,r:f32,a:f32,b:f32,y0:f32,y1:f32,color:[f32;4]){self.quad(polar(r,y0,b),polar(r,y1,b),polar(r,y1,a),polar(r,y0,a),[color;4]);}
 fn spawn(self,commands:&mut Commands,meshes:&mut Assets<Mesh>,material:Handle<StandardMaterial>,name:&str){let mut m=Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default());m.insert_attribute(Mesh::ATTRIBUTE_POSITION,self.p);m.insert_attribute(Mesh::ATTRIBUTE_NORMAL,self.n);m.insert_attribute(Mesh::ATTRIBUTE_COLOR,self.c);commands.spawn((Name::new(name.to_owned()),Mesh3d(meshes.add(m)),MeshMaterial3d(material)));}
}
fn polar(r:f32,y:f32,a:f32)->Vec3{Vec3::new(r*a.cos(),y,r*a.sin())}
fn rgba(r:f32,g:f32,b:f32)->[f32;4]{[r,g,b,1.]}
pub fn build(commands:&mut Commands,meshes:&mut Assets<Mesh>,materials:&mut Assets<StandardMaterial>){
 let surface=materials.add(StandardMaterial{base_color:Color::WHITE,perceptual_roughness:0.64,metallic:0.15,cull_mode:None,..default()});
 let metal=materials.add(StandardMaterial{base_color:Color::srgb(0.23,0.27,0.30),metallic:0.65,perceptual_roughness:0.35,..default()});
 let rubber=materials.add(StandardMaterial{base_color:Color::srgb(0.045,0.045,0.05),perceptual_roughness:0.92,..default()});
 let gold=materials.add(StandardMaterial{base_color:Color::WHITE,emissive:LinearRgba::new(1.7,0.68,0.18,1.),unlit:true,cull_mode:None,..default()});
 let cool=materials.add(StandardMaterial{base_color:Color::WHITE,emissive:LinearRgba::new(0.18,0.75,1.3,1.),unlit:true,cull_mode:None,..default()});
 let mut stage=Batch::default();
 for j in 0..24{let r0=j as f32*0.25;let r1=r0+0.25;stage.ring(r0,r1,0.,96,|r,a|{let pool=(-r*r/18.).exp();let grain=(a*17.+r*29.).sin()*0.008+(a*43.-r*11.).cos()*0.005;rgba(0.10+pool*0.16+grain,0.105+pool*0.11+grain,0.12+pool*0.075+grain)});}
 stage.ring(6.,6.4,-0.035,96,|_,_|rgba(0.055,0.06,0.07));stage.wall(6.4,-0.40,-0.035,96,rgba(0.07,0.08,0.10),false);
 stage.ring(6.4,11.0,-0.4,96,|r,_|rgba(0.025+(11.-r)*0.004,0.03,0.04));
 for i in 0..6{let r=11.+i as f32*1.25;let y=i as f32*0.62-0.18;stage.wall(r,y-0.62,y,96,rgba(0.045,0.052,0.067),true);stage.ring(r,r+1.25,y,96,|_,a|{let v=if ((a*24./TAU).floor() as i32)%2==0{0.058}else{0.047};rgba(v,v*1.08,v*1.25)});}
 stage.wall(18.6,2.9,10.,96,rgba(0.028,0.034,0.047),true);
 for i in 0..32{let a=TAU*i as f32/32.;stage.panel(18.45,a+0.015,a+TAU/32.-0.015,3.8,8.5,rgba(0.055,0.067,0.09));stage.panel(18.38,a+0.025,a+0.05,3.7,8.6,rgba(0.16,0.17,0.19));}
 stage.spawn(commands,meshes,surface.clone(),"H001 sculpted arena / batched PBR architecture");
 let mut warm=Batch::default();for (r,y,w)in[(5.65,0.012,0.035),(6.16,-0.019,0.065),(10.94,-0.36,0.035)]{warm.ring(r,r+w,y,96,|_,_|rgba(1.,0.53,0.16));}for i in 0..32{let a=TAU*i as f32/32.;warm.panel(18.35,a+0.06,a+0.11,4.0,8.3,rgba(0.9,0.47,0.13));}warm.spawn(commands,meshes,gold,"H001 warm architectural light strips");
 let mut cold=Batch::default();for i in 0..6{let r=11.04+i as f32*1.25;let y=i as f32*0.62-0.169;cold.ring(r,r+0.028,y,96,|_,_|rgba(0.18,0.44,0.65));}for i in 0..48{let a=TAU*i as f32/48.;cold.panel(18.3,a+0.01,a+0.075,8.8,9.0,rgba(0.25,0.64,0.95));}cold.spawn(commands,meshes,cool,"H001 cool tier and roof accents");
 // Original board pivot is at y=.72; the support is independent of the bending board.
 let base=meshes.add(Cuboid::new(1.25,0.16,0.85));commands.spawn((Mesh3d(base),MeshMaterial3d(metal.clone()),Transform::from_xyz(0.,0.08,0.)));
 let support=meshes.add(Cuboid::new(0.36,0.56,0.56));commands.spawn((Mesh3d(support),MeshMaterial3d(metal.clone()),Transform::from_xyz(0.,0.36,0.)));
 let axle=meshes.add(Cylinder::new(0.085,0.76));commands.spawn((Mesh3d(axle),MeshMaterial3d(metal.clone()),Transform::from_xyz(0.,0.65,0.).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
 let cap=meshes.add(Cuboid::new(0.23,0.035,0.49));commands.spawn((Mesh3d(cap),MeshMaterial3d(rubber),Transform::from_xyz(0.,0.68,0.)));
 info!("TEETER_HERO_STAGE procedural arena, 3 batched architecture meshes + fulcrum");
}
