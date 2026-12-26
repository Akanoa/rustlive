//! Things kept in an order that is not the one in which they came, and maps whose keys have
//! an order of their own.
use std::collections::{BTreeMap, BinaryHeap, HashMap};
#[derive(Debug, PartialEq, Eq, Hash, Clone)] pub struct Rv(u8); impl Ord for Rv { fn cmp(&self, o: &Rv) -> std::cmp::Ordering { o.0.cmp(&self.0) } } impl PartialOrd for Rv { fn partial_cmp(&self, o: &Rv) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
pub fn g1(l: &[Rv]) -> Vec<Rv> { let mut m = BTreeMap::new(); for x in l { m.insert(x.clone(), 1); } m.into_keys().collect() }
pub fn g2(m: &BTreeMap<Rv, u8>) -> Vec<u8> { m.keys().map(|k| k.0).collect() }
pub fn g3(m: &mut HashMap<Rv, u8>) -> usize { *m.entry(Rv(3)).or_insert(0) += 1; *m.get_mut(&Rv(3)).unwrap() += 1; m.remove(&Rv(1)); m.len() }
pub fn g4(l: &[Rv]) -> Rv { let mut h: BinaryHeap<Rv> = l.iter().cloned().collect(); h.push(Rv(0)); h.pop().unwrap() }
#[test] fn ranks() { let l = [Rv(1), Rv(3), Rv(2)]; assert_eq!(g1(&l), [Rv(3), Rv(2), Rv(1)]); assert_eq!(g2(&l.iter().cloned().map(|k| (k, 1)).collect()), [3, 2, 1]); let mut m: HashMap<Rv, u8> = l.iter().cloned().map(|k| (k, 1)).collect(); assert_eq!(g3(&mut m), 2); assert_eq!(m[&Rv(3)], 3); assert_eq!(g4(&l), Rv(0)); }
pub fn h1(l: &[u8]) -> (Option<u8>, Option<u8>, Vec<u8>) { let mut h = BinaryHeap::new(); for x in l { h.push(*x); } let a = h.pop(); let b = h.peek().copied(); (a, b, h.into_sorted_vec()) }
pub fn h2(l: &[u8]) -> Vec<u8> { let mut h: BinaryHeap<std::cmp::Reverse<u8>> = BinaryHeap::with_capacity(4); for x in l { h.push(std::cmp::Reverse(*x)); } let mut v = vec![]; while let Some(std::cmp::Reverse(x)) = h.pop() { v.push(x); } v }
#[derive(Default)] pub struct Hq { h: BinaryHeap<(u8, String)>, n: usize } impl Hq { pub fn add(&mut self, n: u8, s: &str) { self.h.push((n, s.to_string())); self.n += 1; } pub fn take(&mut self) -> Option<String> { let (_, s) = self.h.pop()?; self.n -= 1; Some(s) } pub fn all(&self) -> usize { self.h.iter().map(|x| x.0 as usize).sum::<usize>() + self.h.len() } }
#[test] fn heaps() { assert_eq!(h1(&[3, 9, 5, 1]), (Some(9), Some(5), vec![1, 3, 5])); assert_eq!(h2(&[3, 9, 1]), [1, 3, 9]); let mut q = Hq::default(); q.add(3, "c"); q.add(9, "z"); q.add(1, "a"); assert_eq!(q.all(), 16); assert_eq!((q.take(), q.take(), q.take(), q.take()), (Some("z".into()), Some("c".into()), Some("a".into()), None)); }
macro_rules! backwards { ($t:ident) => { impl Ord for $t { fn cmp(&self, o: &$t) -> std::cmp::Ordering { o.0.cmp(&self.0) } } impl PartialOrd for $t { fn partial_cmp(&self, o: &$t) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } } } }
#[derive(Debug, PartialEq, Eq, Clone)] pub struct Hid(u8); backwards!(Hid);
pub fn i1(l: &[u8]) -> Vec<Hid> { let mut m = BTreeMap::new(); for x in l { m.insert(Hid(*x), 1); } m.into_keys().collect() }
pub fn i2(m: &BTreeMap<Hid, u8>) -> usize { m.keys().enumerate().map(|(i, k)| i * k.0 as usize).sum() }
pub fn i3(l: &mut Vec<Hid>) -> bool { l.sort(); l[0] > l[1] || l.iter().max() == Some(&l[2]) }
#[test] fn unseen() { assert_eq!(i1(&[1, 3, 2]), [Hid(3), Hid(2), Hid(1)]); assert_eq!(i2(&[1, 3, 2].map(|x| (Hid(x), 1)).into()), 4); let mut l = vec![Hid(1), Hid(3), Hid(2)]; assert!(i3(&mut l)); assert_eq!(l, [Hid(3), Hid(2), Hid(1)]); }
