//! `value["key"]` is a place in it, and not the value itself.
use serde_json::{json, Map, Value};
pub fn a7(l: &[&str]) -> Map<String, Value> { l.iter().enumerate().map(|(i, s)| (s.to_string(), json!(i))).collect() }
pub fn a9(l: &[&str]) -> Value { let m: Map<String, Value> = l.iter().map(|s| (s.to_string(), json!(s.len()))).collect(); Value::Object(m) }
pub fn v1(n: u32) -> Value { let mut v = json!({"a": 1, "l": [1, 2]}); let k = Value::from(n); v["b"] = k; v["l"][1] = Value::Null; let x = v["a"].clone(); v["c"] = x; v }
pub fn v2(v: &mut Value) { v["x"] = Value::from("y"); let n = v["a"].as_u64().unwrap(); v["a"] = Value::from(n + 1); v["l"].as_array_mut().unwrap().push(Value::Bool(true)); }
#[test] fn values() { let mut v = v1(3); assert_eq!(v, json!({"a": 1, "b": 3, "c": 1, "l": [1, null]})); v2(&mut v); assert_eq!(v, json!({"a": 2, "b": 3, "c": 1, "l": [1, null, true], "x": "y"})); }
pub fn v3(v: &mut Value) -> Option<u64> { v["a"].as_u64() } pub fn v4(v: &mut Value) -> Option<u64> { v["x"] = Value::from("y"); v["a"].as_u64() } pub fn v5(v: &mut Value) { v["x"] = Value::from("y"); } pub fn v6(v: &mut Value) { let n = 5; v["a"] = Value::from(n + 1u64); }
#[test] fn values2() { let mut v = json!({"a": 1}); assert_eq!(v3(&mut v), Some(1)); assert_eq!(v4(&mut v), Some(1)); v["x"] = Value::Null; v5(&mut v); assert_eq!(v, json!({"a": 1, "x": "y"})); v6(&mut v); assert_eq!(v, json!({"a": 6, "x": "y"})); }
#[test] fn collected() { assert_eq!((json!(a7(&["x", "y"])), a9(&["xx"])), (json!({"x": 0, "y": 1}), json!({"xx": 2}))); }
/// `Value` under another name, with a trait of ours.
pub mod shown {
    use serde_json::value::Value as Json;
    pub trait Show { fn show(&self) -> String; fn loud(&self) -> String { format!("{}!", self.show()) } }
    impl Show for Json { fn show(&self) -> String { match *self { Json::String(ref s) => s.to_string(), Json::Bool(b) => b.to_string(), Json::Null => String::new(), ref x => x.to_string() } } }
    pub struct Scoped<'a>(pub &'a Json);
    impl Scoped<'_> { pub fn json(&self) -> &Json { self.0 } pub fn show(&self) -> String { self.json().show() } pub fn loud(&self) -> String { self.json().loud() } }
    #[cfg(test)] mod tests { use super::*; #[test] fn shows() { let j = serde_json::json!({"a": "x", "b": true, "c": null, "d": [1, 2]}); let s = |k: &str| Scoped(&j[k]).show(); assert_eq!((s("a"), s("b"), s("c"), s("d")), ("x".into(), "true".into(), "".into(), "[1,2]".into())); assert_eq!(Scoped(&j["b"]).loud(), "true!"); } }
}
