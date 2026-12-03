// Replaced by the capture workflow with original 071D numeric reference samples.
use teeter_rust_edition::pose::Pose;
pub struct Sample{pub actor:usize,pub pose:Pose,pub ground:bool,pub quats:&'static[(&'static str,[f32;4])],pub model:[f32;3],pub center:[f32;3]}
pub const SAMPLES:&[Sample]=&[];
