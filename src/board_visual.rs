//! Render-only board deformation. The authoritative Flex state remains in Round.
//! Pinned 071D updateBoard: bend at every plank vertex and tilt each pad.
pub fn deflection(x:f64,load:[f64;2])->f64{let u=(x.abs()/2.6).min(1.);-load[usize::from(x>=0.)]*u*u*(2.-u)}
pub fn pad(x:f64,load:[f64;2])->(f64,f64){(0.057+deflection(x,load),((deflection(x+0.005,load)-deflection(x-0.005,load))/0.01).atan())}
pub fn positions(base:&[[f32;3]],load:[f64;2])->Vec<[f32;3]>{base.iter().map(|p|[p[0],(p[1] as f64+deflection(p[0] as f64,load)) as f32,p[2]]).collect()}
pub fn normals(p:&[[f32;3]],indices:&[usize])->Vec<[f32;3]>{
 let mut n=vec![[0.;3];p.len()];
 for t in indices.chunks_exact(3){let [a,b,c]=[p[t[0]],p[t[1]],p[t[2]]];let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];let w=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
 for &i in t{for j in 0..3{n[i][j]+=w[j];}}}
 for v in &mut n{let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();if l>0.{for x in v{*x/=l;}}}
 n
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn exact_flex_reference(){let mut f=crate::motion::Flex::default();for i in 0..1000{let t=i as f64*0.016;let b=[0.21*t.sin().abs(),0.15*(t+2.).cos().abs()];f.step(0.016,b);let load=[b[0]+f.ring[0],b[1]+f.ring[1]];for x in [-2.6,-2.2,-1.,0.,1.,2.2,2.6]{assert!((deflection(x,load)-f.deflect(x,b)).abs()<1e-14);}let (y,a)=pad(2.2,load);assert!((y-(0.057+f.deflect(2.2,b))).abs()<1e-14);assert!(a.is_finite());}}
 #[test]fn flat_mesh_and_reversible_bend(){let b=[[-2.6,0.042,-0.24],[2.6,0.042,0.24],[2.6,0.042,-0.24]];let idx=[0,1,2];assert_eq!(positions(&b,[0.,0.]),b);let p=positions(&b,[0.1,0.2]);assert!((p[0][1]+0.058).abs()<1e-6);assert!((p[1][1]+0.158).abs()<1e-6);let n=normals(&p,&idx);assert!(n.iter().all(|v|((v.iter().map(|x|x*x).sum::<f32>())-1.).abs()<1e-6));assert!(n[0][1]>0.);}
}
