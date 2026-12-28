//! What a set gives back when something equal goes in, and a reference that is over when its owner is used again.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct Own { pub n: i64, pub s: String }
impl Own { pub fn new(n: i64, s: &str) -> Own { Own { n, s: s.to_string() } } }
pub fn swap_in(a: &mut HashSet<Own>) -> Option<Own> { a.replace(Own::new(2, "b")) }
pub fn swap_tree(a: &mut BTreeSet<Own>) -> Option<Own> { a.replace(Own::new(2, "b")) }
pub fn swap_new(a: &mut HashSet<Own>) -> Option<Own> { a.replace(Own::new(5, "e")) }
pub fn both(a: &mut HashSet<Own>) -> usize { let x = a.replace(Own::new(1, "a")); let y = a.take(&Own::new(2, "b")); a.insert(Own::new(9, "z")); x.iter().count() + y.map_or(0, |y| y.s.len()) + a.len() }
/// Without a `clone`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct Id(pub String);
pub fn id(s: &str) -> Id { Id(s.to_string()) }
pub fn ids(a: &mut HashSet<Id>) -> usize { let n = a.len(); let was = a.replace(id("a")); let more = a.insert(id("c")); let x = a.contains(&id("b")); a.shrink_to_fit(); a.insert(id("c")); a.shrink_to_fit(); n * 100 + was.map_or(0, |w| w.0.len()) * 10 + more as usize + x as usize + a.len() }
pub fn named(m: &mut HashMap<Id, Vec<u8>>) -> usize { m.entry(id("a")).or_default().push(1); m.shrink_to_fit(); if let Some(v) = m.get_mut(&id("b")) { v.push(2); } m.shrink_to_fit(); m.insert(id("z"), vec![]); m.shrink_to_fit(); m.values().map(|v| v.len()).sum::<usize>() * 10 + m.len() }
pub fn tree(m: &mut BTreeMap<Id, Own>) -> Option<Id> { m.insert(id("b"), Own::new(1, "x")); for (_, v) in m.iter_mut() { v.n += 1; } let l = m.last_entry().map(|e| e.get().n)?; m.insert(id("c"), Own::new(l, "y")); m.pop_first().map(|x| x.0) }
pub fn takes(a: &mut HashSet<Id>, b: &mut BTreeSet<Id>) -> Vec<Id> { let mut l: Vec<Id> = a.take(&id("b")).into_iter().collect(); if let Some(x) = b.take(&id("a")) { l.push(x); } let gone = a.take(&id("none")); assert!(gone.is_none()); a.shrink_to_fit(); l }
pub fn own_set() -> Option<Id> { let mut s: HashSet<Id> = ["x", "y"].iter().map(|s| id(s)).collect(); s.shrink_to_fit(); let x = s.take(&id("y")); drop(s); x }
#[cfg(test)] mod tests { use super::*;
    fn set() -> HashSet<Own> { HashSet::from([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]) }
    #[test] fn t_swap() { let mut s = set(); assert_eq!(swap_in(&mut s), Some(Own::new(2, "b"))); assert_eq!(s, set()); }
    #[test] fn t_tree() { let mut s: BTreeSet<Own> = set().into_iter().collect(); assert_eq!(swap_tree(&mut s), Some(Own::new(2, "b"))); assert_eq!(s.len(), 3); }
    #[test] fn t_new() { let mut s = set(); assert_eq!(swap_new(&mut s), None); assert_eq!(s.len(), 4); }
    #[test] fn t_both() { let mut s = set(); assert_eq!(both(&mut s), 5); assert!(s.contains(&Own::new(9, "z"))); }
    #[test] fn t_ids() { let mut s = HashSet::from([id("a"), id("b")]); assert_eq!(ids(&mut s), 215); assert!(s.contains(&id("c")) && s.len() == 3); }
    #[test] fn t_named() { let mut m = HashMap::from([(id("a"), vec![7]), (id("b"), vec![])]); assert_eq!(named(&mut m), 33); assert_eq!(m[&id("a")], [7, 1]); assert_eq!(m[&id("b")], [2]); }
    #[test] fn t_no_clone() { let mut m = BTreeMap::from([(id("a"), Own::new(5, "q"))]); assert_eq!(tree(&mut m), Some(id("a"))); assert_eq!(m.values().map(|v| v.n).collect::<Vec<_>>(), [2, 2]); }
    #[test] fn t_takes() { let (mut a, mut b) = (HashSet::from([id("a"), id("b")]), BTreeSet::from([id("a"), id("b")])); assert_eq!(takes(&mut a, &mut b), [id("b"), id("a")]); assert_eq!((a.len(), b.len()), (1, 1)); assert!(a.contains(&id("a")) && b.contains(&id("b"))); }
    #[test] fn t_own_set() { assert_eq!(own_set(), Some(id("y"))); }
}
