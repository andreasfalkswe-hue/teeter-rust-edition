use teeter_rust_edition::*;
fn main(){
 for i in 0..=100{
 let u=i as f64/100.0;let a=foot(-L,limit(),0.0);let b=foot(L,-limit(),0.0);let p=flight_position(a,b,duration(u),u);
 println!("{u:.17},{:.17},{:.17},{:.17},{:.17},{:.17},{:.17}",duration(u),momentum(u,false),smooth(u),cog_gate(u),p[0],p[1]);
 }
}
