//! The kinds of values that the functions in `c*.rs` are about, which `make.py` wrote.
pub use std::borrow::Cow; pub use std::cell::{Cell, RefCell}; pub use std::cmp::{Ordering, Reverse}; pub use std::collections::*; pub use std::fmt; pub use std::rc::Rc; pub use std::sync::{Arc, Mutex}; pub use std::time::Duration;
pub use std::path::{Path, PathBuf}; pub use std::collections::hash_map; pub use std::collections::btree_map;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Own { pub n: i64, pub s: String }
impl Own { pub fn new(n: i64, s: &str) -> Own { Own { n, s: s.to_string() } } pub fn len(&self) -> usize { self.s.len() } pub fn twice(&self) -> i64 { self.n * 2 } }
impl fmt::Display for Own { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "<{} {}>", self.n, self.s) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Pair(pub i32, pub u8);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Kind { #[default] One, Two(i32), Named { a: u8, b: String } }
impl Kind { pub fn size(&self) -> i64 { match self { Kind::One => 0, Kind::Two(n) => *n as i64, Kind::Named { a, b } => *a as i64 + b.len() as i64 } } }
/// Its order and what is equal are its own: only the distance from zero counts.
#[derive(Debug, Clone, Default)]
pub struct Odd(pub i32);
impl PartialEq for Odd { fn eq(&self, o: &Odd) -> bool { self.0.abs() == o.0.abs() } }
impl Eq for Odd {}
impl PartialOrd for Odd { fn partial_cmp(&self, o: &Odd) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Odd { fn cmp(&self, o: &Odd) -> Ordering { o.0.abs().cmp(&self.0.abs()) } }
impl std::hash::Hash for Odd { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.0.abs().hash(h) } }
/// Everything but a `clone`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Id(pub String);
/// Nothing but a value.
pub struct Bare(pub i32);
impl fmt::Debug for Bare { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Bare{}", self.0) } }
#[derive(Debug)]
pub struct Holder<T> { pub id: u32, pub x: T, pub name: String }
/// What came out, sorted where the order means nothing.
/// What it gives, or what it says when it stops.
pub fn said(f: impl FnOnce() -> String) -> String { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())) }
pub struct Told { pub only: Option<String>, pub from: usize, pub n: usize }
impl Told {
    pub fn one(&mut self, name: &str, f: impl FnOnce() -> String) {
        if self.only.as_ref().map_or(false, |o| !name.contains(o.as_str())) { return; }
        self.n += 1; if self.n <= self.from { return; }
        print!("{name}\t"); let _ = std::io::Write::flush(&mut std::io::stdout());
        let r = said(f);
        // Nobody knows the order of these.
        let r = if ["hmap", "hset", "kmap", "cellmap"].iter().any(|k| name.contains(k)) { let mut l: Vec<&str> = r.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect(); l.sort(); l.join(" ") } else { r };
        println!("{}", r.replace('\n', "\\n"));
    }
}
