// Replaced by the reference-capture workflow; only arena default for local checks.
#[derive(Clone,Copy)]pub struct Sample{pub camera:[f32;8],pub background:[f32;3],pub fog:f32}
const DEFAULT:Sample=Sample{camera:[3.0104,4.30793,18.65417,-0.083514,0.0796337,0.00669541,0.993297,42.],background:[0.02,0.025,0.04],fog:0.};
pub const ENVIRONMENTS:[Sample;3]=[DEFAULT;3];
