//! Types that the other crates use, under several names.
pub mod item;
pub mod prelude { pub use crate::item::*; }
pub use item::{Item, Kind as Sort};

/// Every crate here has its own `Config`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config { pub currency: String, pub digits: usize }
impl Default for Config { fn default() -> Self { Config { currency: "EUR".into(), digits: 2 } } }

/// Upper case or not is the same, which no `derive` would say.
#[derive(Clone)]
pub struct Code(pub String);
impl PartialEq for Code { fn eq(&self, o: &Code) -> bool { self.0.eq_ignore_ascii_case(&o.0) } }
impl std::fmt::Debug for Code { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "#{}", self.0.to_uppercase()) } }

/// `1.2.`; everything that a list can do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section(pub Vec<u32>);
impl std::ops::Deref for Section { type Target = Vec<u32>; fn deref(&self) -> &Vec<u32> { &self.0 } }
impl std::ops::DerefMut for Section { fn deref_mut(&mut self) -> &mut Vec<u32> { &mut self.0 } }
impl Section { pub fn halves(&self) -> Halves<'_> { Halves { of: &self.0, at: 0 } } }
/// Every second one.
#[derive(Clone)]
pub struct Halves<'a> { of: &'a [u32], at: usize }
impl<'a> Iterator for Halves<'a> { type Item = &'a u32; fn next(&mut self) -> Option<&'a u32> { let x = self.of.get(self.at); self.at += 2; x } }
/// Nothing here can judge, only what the other crates have.
pub trait Judge { fn good(&self, n: u32) -> bool; fn all_good(&self, l: &[u32]) -> bool { l.iter().all(|n| self.good(*n)) } }
impl<J: Judge> Judge for &J { fn good(&self, n: u32) -> bool { (*self).good(n) } fn all_good(&self, l: &[u32]) -> bool { (*self).all_good(l) } }
pub fn judged<J: Judge>(j: J, l: &[u32]) -> usize { let mut n = 0; for x in l { if j.good(*x) { n += 1; } } if j.all_good(l) { n += 100; } n }
/// Counts who came to change it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched { inside: Vec<u32>, pub times: u32 }
impl std::ops::Deref for Watched { type Target = Vec<u32>; fn deref(&self) -> &Vec<u32> { &self.inside } }
impl std::ops::DerefMut for Watched { fn deref_mut(&mut self) -> &mut Vec<u32> { self.times += 1; &mut self.inside } }
/// A text for whoever wants one.
#[derive(Clone, Debug, PartialEq)]
pub struct Tag(std::sync::Arc<str>);
impl Tag { pub fn new(s: &str) -> Tag { Tag(s.into()) } }
impl std::ops::Deref for Tag { type Target = str; fn deref(&self) -> &str { &self.0 } }

pub fn money(c: &Config, cents: u32) -> String { format!("{}.{:0w$} {}", cents / 100, cents % 100, c.currency, w = c.digits) }
