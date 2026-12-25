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

pub fn money(c: &Config, cents: u32) -> String { format!("{}.{:0w$} {}", cents / 100, cents % 100, c.currency, w = c.digits) }
