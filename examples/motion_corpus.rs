use teeter_rust_edition::{motion::*,Flip,momentum};
fn main(){for case in 0..8{let mut tw=Twist::default();let mut f=Flex::default();let mut flip=Flip::default();let d=1.251+case as f64*0.12;
 for i in 0..=120{let u=i as f64/120.0;let dt=d/120.0;let held=i<105;let spin=case%2==0;let v=if case%3==0{-0.4}else{0.8};
 let dx=if i<20{0.0}else if i<75{if case%2==0{0.9}else{-0.8}}else{-0.6};let cx=150.0+dx*45.0;let bend=if i%40<20{[0.17,0.02]}else{[0.02,0.17]};
 flip.step(dt,u,v,contact_window(d*(1.0-u),d),momentum(0.3+case as f64*0.1,false));
 tw.step(dt,u,spin,held,v,dx,cx,case%2==0,case==7);f.step(dt,bend);
 let q=landing_quality(flip.rotation,tw.angle,flip.velocity,tw.velocity,flip.spin,flip.tuck,false);
 let av=Assist::new(0.5,d/2.0,3.2,-2.4,6.5,-4.0).step(u.max(0.5),dt,6.5,-4.0);
 print!("{case},{i}");for x in [flip.tuck,flip.velocity,flip.rotation,tw.angle,tw.velocity,tw.dir,if tw.straight_lock{1.0}else{0.0},f.ring[0],f.ring[1],f.velocity[0],f.velocity[1],q.0,q.1,if q.2{1.0}else{0.0},av[0],av[1],av[2],av[3]]{print!(",{x:.17}");}println!();
 }}}
