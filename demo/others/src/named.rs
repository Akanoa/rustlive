//! Crates that get their name in here. Whenever rustc means one of them, anywhere, it says `named::deep::serde_json::Value`.
pub mod deep {
    extern crate serde_json; extern crate dashmap as maps; extern crate serde as sd;
    pub fn json(s: &str) -> Option<i64> { let v: serde_json::Value = serde_json::from_str(s).ok()?; v.get("n")?.as_i64() }
    pub fn name<'a, E: sd::de::Error>(s: &'a str) -> Result<&'a str, E> { if s.is_empty() { Err(E::custom("nothing")) } else { Ok(s) } }
    pub fn count(l: &[&str]) -> Vec<(String, usize)> { let m: maps::DashMap<String, usize> = maps::DashMap::new(); for s in l { *m.entry(s.to_string()).or_insert(0) += 1; } let mut l: Vec<(String, usize)> = m.into_iter().collect(); l.sort(); l }
}
pub fn sum(l: &[&str]) -> serde_json::Value { let mut n = serde_json::Number::from(0); for s in l { n = serde_json::Number::from(n.as_i64().unwrap() + deep::json(s).unwrap_or(0)); } serde_json::Value::Number(n) }
/// A plain variant of an enum that borrows something.
pub fn kind(v: &serde_json::Value) -> serde::de::Unexpected<'_> { use serde::de::Unexpected; if v.is_null() { Unexpected::Unit } else if v.is_array() { Unexpected::Seq } else if let Some(s) = v.as_str() { Unexpected::Str(s) } else if let Some(b) = v.as_bool() { Unexpected::Bool(b) } else { serde::de::Unexpected::Map } }
use serde_json::value::Value as Json;
/// A trait of ours for a type of somebody else, which has another name here.
pub trait Shown { fn shown(&self) -> String; fn first(&self) -> String { self.shown().chars().take(1).collect() } }
impl Shown for Json { fn shown(&self) -> String { if let Some(s) = self.as_str() { s.to_string() } else if self.is_null() { String::new() } else { self.to_string() } } }
pub fn all_shown(l: &[Json]) -> String { let mut out = String::new(); for v in l { out.push_str(&v.shown()); out.push_str(&v.first()); out.push(' '); } out }
/// Its constructor as a function.
pub fn flags(l: &[bool]) -> Vec<Json> { let mut v: Vec<Json> = l.iter().copied().map(Json::Bool).collect(); v.extend(Some("x".to_string()).map(serde_json::Value::String)); v }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn by_another_name() { assert_eq!(sum(&["{\"n\": 4}", "{}", "{\"n\": 5}"]).to_string(), "9"); assert_eq!(deep::name::<serde_json::Error>("x").unwrap(), "x"); assert_eq!(deep::name::<serde_json::Error>("").unwrap_err().to_string(), "nothing"); assert_eq!(deep::count(&["a", "b", "a"]), [("a".to_string(), 2), ("b".to_string(), 1)]); }
    #[test] fn ours_for_theirs() { assert_eq!(all_shown(&[Json::Null, 12.into(), "ab".into()]), " 121 aba "); assert_eq!(flags(&[true, false]), [Json::Bool(true), Json::Bool(false), "x".into()]); }
    #[test] fn plain_variants() { assert_eq!(["null", "[1]", "\"x\"", "true", "{}"].map(|s| kind(&serde_json::from_str(s).unwrap()).to_string()), ["unit value", "sequence", "string \"x\"", "boolean `true`", "map"]); }
}
