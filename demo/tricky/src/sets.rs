//! What a set gives back when something equal goes in, and a reference that is over when its owner is used again.
use std::collections::{BTreeSet, HashSet};
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct Own { pub n: i64, pub s: String }
impl Own { pub fn new(n: i64, s: &str) -> Own { Own { n, s: s.to_string() } } }
pub fn swap_in(a: &mut HashSet<Own>) -> Option<Own> { a.replace(Own::new(2, "b")) }
pub fn swap_tree(a: &mut BTreeSet<Own>) -> Option<Own> { a.replace(Own::new(2, "b")) }
pub fn swap_new(a: &mut HashSet<Own>) -> Option<Own> { a.replace(Own::new(5, "e")) }
pub fn both(a: &mut HashSet<Own>) -> usize { let x = a.replace(Own::new(1, "a")); let y = a.take(&Own::new(2, "b")); a.insert(Own::new(9, "z")); x.iter().count() + y.map_or(0, |y| y.s.len()) + a.len() }
#[cfg(test)] mod tests { use super::*;
    fn set() -> HashSet<Own> { HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]) }
    #[test] fn t_swap() { let mut s = set(); assert_eq!(swap_in(&mut s), Some(Own::new(2, "b"))); assert_eq!(s, set()); }
    #[test] fn t_tree() { let mut s: BTreeSet<Own> = set().into_iter().collect(); assert_eq!(swap_tree(&mut s), Some(Own::new(2, "b"))); assert_eq!(s.len(), 3); }
    #[test] fn t_new() { let mut s = set(); assert_eq!(swap_new(&mut s), None); assert_eq!(s.len(), 4); }
    #[test] fn t_both() { let mut s = set(); assert_eq!(both(&mut s), 5); assert!(s.contains(&Own::new(9, "z"))); }
}
