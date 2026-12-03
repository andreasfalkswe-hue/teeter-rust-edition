use teeter_rust_edition::scoring::{Event,Score,score};
use serde::Deserialize;
#[derive(Deserialize)]struct Fixture{events:Vec<Event>,time:f64,expected:Score}
#[test]fn original_score_trace_parity(){
 let p=std::env::var("TEETER_SCORE_REFERENCE").expect("reference fixture path is required");
 let fixtures:Vec<Fixture>=serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();assert_eq!(fixtures.len(),1000);
 let mut max_error=0_f64;let mut channels=0;
 for(i,f)in fixtures.into_iter().enumerate(){let actual=serde_json::to_value(score(&f.events,f.time)).unwrap();let expected=serde_json::to_value(f.expected).unwrap();for(k,v)in expected.as_object().unwrap(){let a=actual[k].as_f64().unwrap();let b=v.as_f64().unwrap();let err=(a-b).abs();max_error=max_error.max(err);channels+=1;assert!(err<1e-9,"trace {i} {k} {a} != {b}");}}
 println!("TEETER_SCORE_REFERENCE traces=1000 channels={channels} max_error={max_error}");
}
