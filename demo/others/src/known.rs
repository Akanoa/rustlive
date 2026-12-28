//! rustc knows who is called in these, and nobody has a wrapper for it. So they are refused before they
//! run, or they work. None of them may find that out on the way.
use nom::{character::complete::digit1, combinator::map_res, IResult, Parser};
use serde::de::{MapAccess, SeqAccess, Visitor};
use std::{borrow::Cow, collections::HashMap, fmt::{self, Write}, sync::Arc};

// ---- a function that has methods: the trait of another crate, for everything that can be called ----
fn number(i: &str) -> IResult<&str, u32> { map_res(digit1, |s: &str| s.parse()).parse(i) }
#[derive(Debug, PartialEq)] pub struct Plan(pub u32);
impl Plan { pub fn read(s: &str) -> Result<Plan, String> { match number.parse(s) { Ok(("", n)) => Ok(Plan(n)), Ok((r, _)) => Err(format!("left: {r}")), Err(e) => Err(format!("{e}").chars().take(13).collect()) } } }

// ---- a `dyn Trait` with types in it, behind an `Arc` ----
pub trait Source { type Item; type Error; fn load(&self) -> Result<Self::Item, Self::Error>; }
struct Fixed(String); impl Source for Fixed { type Item = String; type Error = String; fn load(&self) -> Result<String, String> { if self.0 == "bad" { Err("no".into()) } else { Ok(self.0.to_uppercase()) } } }
#[derive(Debug, Clone, PartialEq)] pub struct Page { text: String, name: Option<String> }
#[derive(Default)] pub struct Shelf { live: bool, from: HashMap<String, Arc<dyn Source<Item = String, Error = String> + Send + Sync>>, done: HashMap<String, Page> }
impl Shelf {
    pub fn add(&mut self, n: &str, t: &str) { self.from.insert(n.into(), Arc::new(Fixed(t.into()))); self.done.insert(n.into(), Page { text: t.into(), name: None }); }
    pub fn get(&self, name: &str) -> Option<Result<Cow<'_, Page>, String>> {
        if let (true, Some(s)) = (self.live, self.from.get(name)) { let r = s.load().map_err(|e| format!("{name}: {e}")).and_then(|t| Ok(Page { text: t, name: Some(name.to_owned()) })).map(Cow::Owned); Some(r) } else { self.done.get(name).map(|t| Ok(Cow::Borrowed(t))) }
    }
}

// ---- writing into a `W`, and `!` of a type that a macro made ----
macro_rules! flags { ($n:ident) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct $n(pub u8);
    impl std::ops::Not for $n { type Output = $n; fn not(self) -> $n { $n(!self.0 & 7) } }
    impl std::ops::Neg for $n { type Output = $n; fn neg(self) -> $n { $n(8 - self.0) } }
    impl std::ops::BitAnd for $n { type Output = $n; fn bitand(self, o: $n) -> $n { $n(self.0 & o.0) } }
    impl std::ops::BitAndAssign for $n { fn bitand_assign(&mut self, o: $n) { self.0 &= o.0 } }
} }
flags!(Ext);
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Opts { on: Ext, deep: usize }
impl Opts { pub fn without(mut self, e: Ext) -> Opts { self.on &= !e; self } pub fn turned(self) -> Opts { Opts { on: -self.on, ..self } } }
pub struct Out<W: Write> { w: W, opts: Opts }
fn indent<W: Write>(o: &mut W, n: usize) -> fmt::Result { for _ in 0..n { o.write_str("  ")?; } o.write_char('|') }
impl<W: Write> Out<W> {
    pub fn new(w: W, opts: Opts) -> Result<Out<W>, String> { let off = !opts.on; if (off & Ext(4)).0 == 4 { return Err("4 is off".into()); } Ok(Out { w, opts }) }
    fn number(&mut self, n: impl Into<u64>, of: &str) -> Result<(), fmt::Error> { indent(&mut self.w, self.opts.deep)?; write!(self.w, "{}", n.into())?; if self.opts.on.0 & 1 == 1 { write!(self.w, "{}", of)?; } Ok(()) }
    pub fn small(&mut self, n: u8) -> Result<(), fmt::Error> { self.number(n, "u8") }
    pub fn big(&mut self, n: u32) -> Result<(), fmt::Error> { self.number(n, "u32") }
    pub fn done(self) -> W { self.w }
}
pub fn written(on: u8) -> Result<String, String> { let mut s = String::new(); let mut o = Out::new(&mut s, Opts { on: Ext(on), deep: 1 })?; o.small(3).unwrap(); o.big(70_000).unwrap(); let _ = o.done(); let mut p = Out::new(String::from(">"), Opts { on: Ext(4), deep: 0 })?; p.big(5).unwrap(); s += &p.done(); Ok(s) }

// ---- closures that are kept, and a value of ours that starts with none of them ----
pub struct State<'a> { pub at: &'a str } pub struct Args(pub usize);
type Check = dyn Fn(&str, Args, &State) -> Result<bool, String> + Send + Sync;
#[derive(Clone)] pub struct Kept { f: Arc<Check>, pub safe: bool }
impl Kept { pub fn new<F: Fn(&str, usize) -> bool + Send + Sync + 'static>(f: F) -> Kept { Kept { f: Arc::new(move |s, a, at| if at.at == "no" { Err("no".to_string()) } else { Ok(f(s, a.0)) }), safe: true } } pub fn call(&self, s: &str, a: Args, at: &State) -> Result<bool, String> { (self.f)(s, a, at) } }
mod kinds { use std::io::{Result, Write}; pub type Escape = fn(&str, &mut dyn Write) -> Result<()>; }
mod ways { use std::io; pub fn escape(s: &str, to: &mut dyn io::Write) -> io::Result<()> { to.write_all(s.replace('<', "&lt;").as_bytes()) } }
use {kinds::Escape, ways::escape};
pub struct Engine { ends: Vec<Cow<'static, str>>, escape: Escape, checks: HashMap<String, Kept>, name: Option<String>, loud: Arc<dyn Fn(&str) -> String + Send + Sync> }
fn loud(s: &str) -> String { s.to_uppercase() }
impl Default for Engine { fn default() -> Self { let mut e = Self { ends: vec![Cow::Borrowed(".html"), Cow::Borrowed(".xml")], escape, checks: HashMap::new(), name: None, loud: Arc::new(loud) }; e.builtin(); e } }
impl Engine { fn builtin(&mut self) { self.checks.insert("longer".into(), Kept::new(|s, n| s.len() > n)); self.checks.insert("is".into(), Kept::new(|s, n| s.len() == n)); } pub fn ask(&self, c: &str, s: &str, n: usize) -> Option<bool> { self.checks.get(c)?.call(s, Args(n), &State { at: c }).ok() } pub fn show(&self, s: &str, f: &str) -> String { if self.ends.iter().any(|e| f.ends_with(&**e)) { let mut l = vec![]; (self.escape)(s, &mut l).unwrap(); String::from_utf8(l).unwrap() } else { s.to_string() } }
    pub fn shout(&self) -> &dyn Fn(&str) -> String { self.loud.as_ref() } }
pub fn shouted(e: &Engine, s: String) -> String { if s.is_empty() { s } else { e.shout()(&s) } }

// ---- a trait of another crate, with functions that have a type of their own ----
#[derive(Debug, PartialEq)] pub enum Val { Num(i64), Seq(Vec<Val>), Map(Vec<(Val, Val)>), Text(String) }
struct Any;
impl<'de> Visitor<'de> for Any {
    type Value = Val;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("anything") }
    fn visit_i64<E>(self, n: i64) -> Result<Val, E> { Ok(Val::Num(n)) }
    fn visit_u64<E>(self, n: u64) -> Result<Val, E> { Ok(Val::Num(n as i64)) }
    fn visit_str<E>(self, s: &str) -> Result<Val, E> { Ok(Val::Text(s.to_string())) }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Val, A::Error> { let mut l = Vec::new(); if let Some(n) = seq.size_hint() { l.reserve(n); } while let Some(x) = seq.next_element()? { l.push(x); } Ok(Val::Seq(l)) }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Val, A::Error> { let mut l = Vec::new(); while let Some((k, v)) = map.next_entry::<Val, Val>()? { l.push((k, v)); } Ok(Val::Map(l)) }
}
impl<'de> serde::Deserialize<'de> for Val { fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Val, D::Error> { d.deserialize_any(Any) } }

#[derive(Debug, PartialEq, serde::Deserialize)] #[serde(untagged)] pub enum Either { Two(u8, bool), Many(Vec<Val>), Named { is: Val } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plans() { assert_eq!(Plan::read("42"), Ok(Plan(42))); assert_eq!(Plan::read("4x"), Err("left: x".into())); assert!(Plan::read("x").is_err()); }
    #[test] fn shelf() { let mut s = Shelf::default(); s.add("a", "one"); s.add("b", "bad"); assert_eq!(s.get("a").unwrap().unwrap().text, "one"); s.live = true; assert_eq!(*s.get("a").unwrap().unwrap(), Page { text: "ONE".into(), name: Some("a".into()) }); assert_eq!(s.get("b").unwrap(), Err("b: no".into())); assert!(s.get("c").is_none()); }
    #[test] fn flags() { let o = Opts { on: Ext(7), deep: 0 }; assert_eq!(o.without(Ext(2)).on, Ext(5)); assert_eq!(o.turned().on, Ext(1)); }
    #[test] fn writes() { assert_eq!(written(5), Ok("  |3u8  |70000u32>|5".into())); assert_eq!(written(4), Ok("  |3  |70000>|5".into())); assert_eq!(written(1), Err("4 is off".into())); }
    #[test] fn others() { let mut o = Out::new(std::ffi::OsString::new(), Opts { on: Ext(5), deep: 0 }).unwrap(); o.small(7).unwrap(); o.big(8).unwrap(); assert_eq!(o.done(), "|7u8|8u32"); }
    #[test] fn engine() { let e = Engine::default(); assert_eq!((e.ask("longer", "abc", 2), e.ask("is", "abc", 2), e.ask("no", "", 0)), (Some(true), Some(false), None)); assert_eq!(e.show("<b>", "x.html"), "&lt;b>"); assert_eq!(e.show("<b>", "x.txt"), "<b>"); assert_eq!(shouted(&e, "ab".into()), "AB"); assert!(e.name.is_none() && e.checks["is"].safe); }
    #[test] fn untagged() { let v: Vec<Either> = serde_json::from_str(r#"[[1, true], [2, [3]], {"is": {"k": [4]}}]"#).unwrap(); assert_eq!(v, [Either::Two(1, true), Either::Many(vec![Val::Num(2), Val::Seq(vec![Val::Num(3)])]), Either::Named { is: Val::Map(vec![(Val::Text("k".into()), Val::Seq(vec![Val::Num(4)]))]) }]); }
    #[test] fn values() { let v: Val = serde_json::from_str(r#"{"a": [1, -2, {"b": "c"}], "d": []}"#).unwrap(); let t = |s: &str| Val::Text(s.into()); assert_eq!(v, Val::Map(vec![(t("a"), Val::Seq(vec![Val::Num(1), Val::Num(-2), Val::Map(vec![(t("b"), t("c"))])])), (t("d"), Val::Seq(vec![]))])); }
}
