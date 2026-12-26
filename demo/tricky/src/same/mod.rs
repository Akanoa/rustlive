//! The same names in several modules: constants, statics, and those of the standard library.
pub mod a; pub mod b; pub mod kinds;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
pub const MAX: usize = 5;
pub const PI: f64 = 3.0;
static CALLS: AtomicU32 = AtomicU32::new(0);
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub fn hit() -> u32 { CALLS.fetch_add(1, Ordering::SeqCst); LOG.lock().unwrap().push("hit".into()); CALLS.load(Ordering::SeqCst) }
pub fn hits() -> (u32, usize) { (CALLS.load(Ordering::SeqCst), LOG.lock().unwrap().len()) }
pub fn limits() -> String { format!("{} {} {} {} {}", MAX, u8::MAX, std::f64::consts::PI, PI, i64::MAX) }
pub fn both() -> String { format!("{} {} {} {}", a::limit(), b::limit(), a::LIMIT, b::LIMIT) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn t_both() { assert_eq!(both(), "a10x b20y 10 20"); }
 #[test] fn t_limits() { assert_eq!(limits(), "5 255 3.141592653589793 3 9223372036854775807"); }
 #[test] fn t_static() { let n = hit(); assert_eq!(hits(), (n, n as usize)); assert_eq!(hit(), n + 1); assert_eq!(crate::same::a::seen(), (n + 1, 1)); } }
pub mod c { pub const LIMIT: i8 = -3; pub const ONLY: &str = "only c"; pub mod d { use super::*; pub fn all() -> String { format!("{LIMIT} {ONLY} {}", super::super::a::LIMIT) } } }
pub mod e { use crate::same::a::LIMIT as TOP; use crate::same::c::*; use std::f64::consts::PI; pub fn all() -> String { const LIMIT: &str = "inner"; format!("{TOP} {LIMIT} {ONLY} {:.3} {:.1}", PI, crate::same::PI) } }
pub struct Tank; impl Tank { pub const MAX: u8 = 7; pub fn max(&self) -> u8 { Self::MAX } }
pub struct Pond; impl Pond { pub const MAX: u8 = 8; pub fn max(&self) -> u8 { Self::MAX } }
pub fn more() -> String { format!("{} | {} | {} {} {} {MAX}", c::d::all(), e::all(), Tank.max(), Pond.max(), Tank::MAX + Pond::MAX) }
pub fn next_id() -> u32 { static N: AtomicU32 = AtomicU32::new(100); N.fetch_add(1, Ordering::Relaxed) }
static N: AtomicU32 = AtomicU32::new(0);
pub fn outer_n() -> u32 { N.load(Ordering::Relaxed) }
#[cfg(test)] mod more_tests { use super::*;
 #[test] fn t_more() { assert_eq!(more(), "-3 only c 10 | 10 inner only c 3.142 3.0 | 7 8 15 5"); }
 #[test] fn t_inner() { assert_eq!((next_id(), next_id(), outer_n()), (100, 101, 0)); } }
