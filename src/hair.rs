//! Original 071D ponytail Verlet constraints, independent of renderer.
use crate::G;
type V=[f64;3];
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,x:f64)->V{a.map(|v|v*x)}
fn dot(a:V,b:V)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn len(a:V)->f64{dot(a,a).sqrt()}
fn norm(a:V)->V{let l=len(a);mul(a,if l==0.{1.}else{1./l})}
#[derive(Clone,Debug)]pub struct Hair{pub points:[V;7],prev:[V;7],initialized:bool}
impl Default for Hair{fn default()->Self{Self{points:[[0.;3];7],prev:[[0.;3];7],initialized:false}}}
impl Hair{
 pub const LENGTH:f64=0.053;
 pub fn step(&mut self,root:V,head:V,dt:f64){
 let back=norm(sub(root,head));let len_s=Self::LENGTH;
 if !self.initialized||len(sub(self.points[0],root))>0.6{let mut d=norm(add(mul(back,0.45),[0.,-0.893,0.]));if dot(d,d)<0.5{d=[0.,-1.,0.];}for i in 0..7{self.points[i]=add(root,mul(d,i as f64*len_s));}self.prev=self.points;self.initialized=true;}
 let steps=if dt>0.{(dt/(1./120.)).ceil().max(1.) as usize}else{0};let d=if steps>0{dt/steps as f64}else{0.};let damping=0.96_f64.powf(d*120.);
 for _ in 0..steps{
 self.points[0]=root;
 for i in 1..7{let p=self.points[i];let v=mul(sub(p,self.prev[i]),damping);self.prev[i]=p;self.points[i]=add(p,v);self.points[i][1]-=G*d*d;}
 for _ in 0..8{self.points[0]=root;for i in 1..7{let a=self.points[i-1];let mut axis=sub(self.points[i],a);if dot(axis,axis)<1e-10{axis=back;}let mut b=add(a,mul(norm(axis),len_s));let away=sub(b,head);if len(away)<0.10{b=add(head,mul(if dot(away,away)>1e-9{norm(away)}else{back},0.10));b=add(mul(norm(sub(b,a)),len_s),a);}self.points[i]=b;}}
 }}
 pub fn segment(&self,i:usize)->(V,V){let a=self.points[i];let b=self.points[i+1];(mul(add(a,b),0.5),norm(sub(b,a)))}
 pub fn max_error(&self)->f64{self.points.windows(2).map(|p|(len(sub(p[0],p[1]))-Self::LENGTH).abs()).fold(0.,f64::max)}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn moving_anchor_constraints(){let mut h=Hair::default();for i in 0..1000{let t=i as f64*0.016;let r=[t.sin()*0.1,1.8+t.cos()*0.1,-0.108];let head=[r[0],r[1]-0.135,0.];h.step(r,head,0.016);assert_eq!(h.points[0],r);assert!(h.max_error()<1e-12);assert!(h.segment(4).0.iter().all(|v|v.is_finite()));}}
 #[test]fn teleport_resets_chain(){let mut h=Hair::default();h.step([0.,1.8,-0.1],[0.,1.65,0.],0.);h.step([4.,1.8,-0.1],[4.,1.65,0.],0.);assert_eq!(h.points[0],[4.,1.8,-0.1]);assert!(h.max_error()<1e-12);}
}
