//! Lists that somebody else owns, and that change here: `&mut [T]`. Arrays, which are copied.
use std::collections::{BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::cmp::Ordering;

pub fn bubble<T: PartialOrd>(l: &mut [T]) -> usize { let (mut n, mut k) = (l.len(), 0); while n > 1 { let mut last = 0; for i in 1..n { if l[i - 1] > l[i] { l.swap(i - 1, i); last = i; k += 1; } } n = last; } k }
pub fn insertion<T: Ord + Clone>(l: &mut [T]) { for i in 1..l.len() { let x = l[i].clone(); let mut j = i; while j > 0 && l[j - 1] > x { l[j] = l[j - 1].clone(); j -= 1; } l[j] = x; } }
pub fn quick<T: Ord>(l: &mut [T], lo: isize, hi: isize) { if lo < hi { let p = part(l, lo, hi); quick(l, lo, p - 1); quick(l, p + 1, hi); } }
fn part<T: Ord>(l: &mut [T], lo: isize, hi: isize) -> isize { let (p, mut i) = (hi as usize, lo - 1); for j in lo..hi { if l[j as usize] <= l[p] { i += 1; l.swap(i as usize, j as usize); } } l.swap((i + 1) as usize, p); i + 1 }
fn add_all(l: &mut [i64], n: i64) { for x in l.iter_mut() { *x += n; } if let Some(x) = l.first_mut() { *x = -*x; } l.reverse(); }
fn wipe(l: &mut [String]) -> Vec<String> { let mut out = vec![]; for s in l { if s.len() > 2 { out.push(std::mem::take(s)); } } out }
fn both(l: &mut [i64], names: &mut [String]) { add_all(l, 1); let n = wipe(names).len() as i64; add_all(l, n); }

// ---- a part of a list, changed where it is ----
fn pancake<T: Ord + Clone>(l: &mut [T]) -> Vec<T> { for i in (0..l.len()).rev() { let k = l.iter().take(i + 1).enumerate().max_by_key(|&(_, x)| x).map(|(k, _)| k).unwrap(); if k != i { l[0..=k].reverse(); l[0..=i].reverse(); } } l.to_vec() }
fn into_place<T: Ord + Clone>(l: &mut [T]) { for i in 1..l.len() { let x = l[i].clone(); let at = l[..i].iter().filter(|y| **y <= x).count(); l[at..=i].rotate_right(1); l[at] = x; } }
fn merge_sort<T: Ord + Clone>(l: &mut [T]) { let n = l.len(); if n < 2 { return; } let m = n / 2; merge_sort(&mut l[..m]); merge_sort(&mut l[m..]); let (a, b) = (l[..m].to_vec(), l[m..].to_vec()); let (mut i, mut j) = (0, 0); for x in l.iter_mut() { if j == b.len() || i < a.len() && a[i] <= b[j] { *x = a[i].clone(); i += 1; } else { *x = b[j].clone(); j += 1; } } }
fn pieces() -> (Vec<i32>, [u32; 6], usize) {
    let mut l: Vec<i32> = (0..10).collect(); l[2..5].copy_from_slice(&[7, 8, 9]); for x in &mut l[5..7] { *x *= 10; } for x in l[8..].iter_mut() { *x = -*x; } let r = 0..2; l[r].swap(0, 1);
    let mut w = [0u32; 6]; w[..3].copy_from_slice(&[1, 2, 3]); w[3..].fill(4); let n = filled(&mut w[4..], 9) + w[5] as usize; w[1..4][1..].reverse(); if let Some(x) = l[3..].first_mut() { *x = 100; } l[7..9].sort(); (l, w, n)
}
fn filled(l: &mut [u32], n: u32) -> usize { for x in l.iter_mut() { *x = n; } l[0] += 1; l.len() }
fn swapped(m: &mut Vec<Vec<u8>>) { m[1][..2].reverse(); m[..2].reverse(); let n = m.len(); double(&mut m[n - 1][1..]); }
fn double(l: &mut [u8]) { for x in l { *x *= 2; } }

type Word = [u8; 4];
fn split(n: u32) -> Word { [(n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8, n as u8] }
fn turned(n: u32) -> u32 { let mut w = split(n); let first = w[0]; w[0] = w[1]; w[1] = w[2]; w[2] = w[3]; w[3] = first; joined(&w) }
fn joined(w: &[u8]) -> u32 { w.iter().fold(0, |a, b| a << 8 | *b as u32) }
fn copied(n: u32) -> (Word, Word) { let a = split(n); let mut b = a; for x in &mut b { *x ^= 0xff; } b[0] = a[1]; (a, b) }
fn words(l: &[u32]) -> Vec<u8> { l.iter().map(|&w| split(w)).collect::<Vec<Word>>().concat() }
fn nested(mut m: Vec<Vec<i32>>) -> Vec<Vec<i32>> { for row in &mut m { for x in row { *x = x.rem_euclid(7); } } m }

// ---- boxes, lists and heaps of other types ----
#[derive(Debug)] pub struct Tree<T> { v: T, l: Option<Box<Tree<T>>>, r: Option<Box<Tree<T>>> }
impl<T: Ord> Tree<T> {
    fn new(v: T) -> Self { Tree { v, l: None, r: None } }
    fn add(&mut self, v: T) { let to = if v < self.v { &mut self.l } else { &mut self.r }; match to { Some(t) => t.add(v), None => *to = Some(Box::new(Tree::new(v))) } }
    fn walk(&self) -> Vec<&T> { let mut stack: Vec<&Tree<T>> = Vec::new(); let mut at = Some(self); let mut out = vec![]; while at.is_some() || !stack.is_empty() { while let Some(t) = at { stack.push(t); at = t.l.as_ref().map(|t| t.as_ref()); } let t = stack.pop().unwrap(); out.push(&t.v); at = t.r.as_deref(); } out }
}
#[derive(Debug, Clone, PartialEq)] pub struct Queue<T> { l: LinkedList<T> }
impl<T> Queue<T> { fn new() -> Self { Queue { l: LinkedList::new() } } fn put(&mut self, x: T) { self.l.push_back(x) } fn get(&mut self) -> Option<T> { self.l.pop_front() } fn peek(&self) -> Option<&T> { self.l.front() } fn len(&self) -> usize { self.l.len() } }
pub struct Heap<T> { l: Vec<T>, less: fn(&T, &T) -> bool }
impl<T: Ord> Heap<T> { fn small() -> Self { Heap { l: vec![], less: |a, b| a < b } } fn put(&mut self, x: T) { self.l.push(x); let mut i = self.l.len() - 1; while i > 0 && (self.less)(&self.l[i], &self.l[(i - 1) / 2]) { self.l.swap(i, (i - 1) / 2); i = (i - 1) / 2; } } }
/// The closest one first, so the other way around.
#[derive(Debug, PartialEq, Eq, Clone, Copy)] struct Near<N> { n: N, far: u32 }
impl<N: Ord + Copy> Ord for Near<N> { fn cmp(&self, o: &Self) -> Ordering { o.far.cmp(&self.far).then_with(|| self.n.cmp(&o.n)) } }
impl<N: Ord + Copy> PartialOrd for Near<N> { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
fn nearest<N: Ord + Copy>(l: &[(N, u32)]) -> Vec<N> { let mut h = BinaryHeap::new(); for &(n, far) in l { h.push(Near { n, far }); } let mut out = vec![]; while let Some(Near { n, .. }) = h.pop() { out.push(n); } out }

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)] pub struct Node(u32);
fn reach(edges: &[(u32, u32)], from: Node, to: Node) -> Option<Vec<u32>> {
    let (mut seen, mut path, mut todo) = (HashSet::new(), Vec::new(), VecDeque::new()); seen.insert(from); todo.push_back(from);
    while let Some(n) = todo.pop_front() { path.push(n.0); if n == to { return Some(path); } for m in edges.iter().filter(|e| e.0 == n.0).map(|e| Node(e.1)) { if seen.insert(m) { todo.push_back(m); } } }
    None
}
fn nodes(edges: &[(u32, u32)], of: Node) -> Vec<Bare> { edges.iter().filter(|e| e.0 == of.0).map(|e| Bare(e.1)).collect() }
#[derive(Clone, Copy, PartialEq, Eq, Hash)] pub struct Bare(u32);
fn once(edges: &[(u32, u32)], of: u32) -> Vec<u32> { let mut seen = HashSet::new(); let mut out = vec![]; for _ in 0..2 { for b in nodes(edges, Node(of)) { if seen.insert(b) { out.push(b.0); } } } out }
pub trait Table { fn table(&mut self) -> &mut HashMap<String, Vec<i32>>; fn see(&self) -> &HashMap<String, Vec<i32>>; fn name(&mut self, n: &str) -> bool { match self.see().get(n) { None => { self.table().insert(n.to_string(), vec![]); true } _ => false } } fn tie(&mut self, a: &str, n: i32) { self.name(a); self.table().entry(a.to_string()).and_modify(|l| { l.push(n); }); } }
pub struct Tied { t: HashMap<String, Vec<i32>> } impl Table for Tied { fn table(&mut self) -> &mut HashMap<String, Vec<i32>> { &mut self.t } fn see(&self) -> &HashMap<String, Vec<i32>> { &self.t } }
// ---- a `&mut` from a function, and what changes through it ----
pub struct Shelf { t: HashMap<String, Vec<i32>>, n: HashMap<String, i32>, l: Vec<i32>, s: Vec<(i32, String)> }
impl Shelf { fn table(&mut self) -> &mut HashMap<String, Vec<i32>> { &mut self.t } fn counts(&mut self) -> &mut HashMap<String, i32> { &mut self.n } fn list(&mut self) -> &mut Vec<i32> { &mut self.l } fn pairs(&mut self) -> &mut Vec<(i32, String)> { &mut self.s } fn total(&self) -> i32 { self.n.values().sum::<i32>() + self.l.iter().sum::<i32>() } }
impl Shelf {
    fn kept_number(&mut self) { let n = self.counts().entry("x".into()).or_insert(5); *n += 1; *n += 1; }
    fn kept_list(&mut self) { let v = self.table().get_mut("x").unwrap(); v.push(3); v.push(4); }
    fn if_there(&mut self) { if let Some(v) = self.table().get_mut("x") { v.push(1); } if let Some(n) = self.counts().get_mut("x") { *n += 7; } }
    fn each(&mut self) { for v in self.table().values_mut() { v.push(1); } for n in self.counts().values_mut() { *n *= 2; } for x in self.list().iter_mut() { *x += 1; } }
    fn in_place(&mut self) { *self.counts().entry("x".into()).or_insert(0) += 1; self.list()[1] = 9; self.list()[0] += 5; self.pairs()[0].1.push('z'); self.pairs()[0].0 = 4; }
    fn then_compiled(&mut self) -> i32 { let x = &mut self.list()[0]; *x += 1; *x += 1; let p = self.pairs().last_mut().unwrap(); p.0 += 1; p.1 = "new".into(); self.total() }
    fn in_turn(&mut self) { let (a, b) = (self.list().pop(), self.list().len()); self.list().push(a.unwrap() + b as i32); let l = self.list(); l.sort(); l.push(0); self.l.push(self.l.len() as i32); }
    fn matched(&mut self) { match self.counts().get_mut("x") { Some(n) if *n > 0 => *n = -1, _ => {} } let first = self.list().first_mut(); if let Some(x) = first { *x = 42; } }
}
fn link(table: &mut HashMap<String, Vec<(String, i32)>>, e: (&str, &str, i32)) { for n in [e.0, e.1] { table.entry(n.to_string()).or_default(); } table.entry(e.0.to_string()).and_modify(|l| { l.push((e.1.to_string(), e.2)); }); }

// ---- numbers that a function gets a `&mut` to ----
fn step(a: &mut i32, b: &mut i32, q: i32) { let t = *a; *a = *b - q * t; *b = t; }
fn euclid(a: i32, b: i32) -> (i32, i32, i32) { let (mut r0, mut r) = (a, b); let (mut s0, mut s) = (1, 0); let (mut t0, mut t) = (0, 1); while r != 0 { let q = r0 / r; step(&mut r, &mut r0, q); step(&mut s, &mut s0, q); step(&mut t, &mut t0, q); } (r0, s0, t0) }
#[derive(Debug, PartialEq)] pub enum Way { Right, Down }
impl Way { fn go(&mut self, x: &mut usize, y: &mut usize, max: usize) { match self { Self::Right => if *x < max { *x += 1 } else { *self = Self::Down; *y += 1 }, Self::Down => if *y < max { *y += 1 } else { *self = Self::Right; *x = 0 } } } }
fn walk(max: usize) -> Vec<(usize, usize)> { let (mut x, mut y, mut w) = (0, 0, Way::Right); let mut l = vec![]; for _ in 0..max * 3 { l.push((x, y)); w.go(&mut x, &mut y, max); } l }

// ---- a size that is a part of the type ----
#[derive(Debug, Clone, PartialEq)] pub struct Grid<const R: usize, const C: usize> { at: [[i32; C]; R] }
impl<const R: usize, const C: usize> Grid<R, C> { fn new() -> Self { Grid { at: [[0; C]; R] } } fn one() -> Self { let mut g = Self::new(); for i in 0..R.min(C) { g.at[i][i] = 1; } g } fn sum(&self) -> i32 { self.at.iter().map(|r| r.iter().sum::<i32>()).sum() } }
impl<const R: usize, const C: usize> std::ops::Index<[usize; 2]> for Grid<R, C> { type Output = i32; fn index(&self, i: [usize; 2]) -> &i32 { let [r, c] = i; &self.at[r][c] } }

// ---- pointers that only compiled code can follow ----
pub struct Raw { p: *mut i32 }
impl Raw { fn new(n: i32) -> Self { Raw { p: Box::into_raw(Box::new(n)) } } fn get(&self) -> i32 { unsafe { *self.p } } fn free(self) { unsafe { drop(Box::from_raw(self.p)) } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorted_in_place() {
        let mut l = vec![5, 3, 9, 1, 3]; assert_eq!(bubble(&mut l), 6); assert_eq!(l, [1, 3, 3, 5, 9]);
        let mut s: Vec<String> = ["pear", "fig", "apple", "date"].map(String::from).to_vec(); bubble(&mut s); assert_eq!(s, ["apple", "date", "fig", "pear"]);
        let mut s = ["pear", "fig", "apple", "date"].map(String::from); insertion(&mut s); assert_eq!(s, ["apple", "date", "fig", "pear"]); insertion(&mut s[1..3]);
        let mut s: Vec<String> = ["pear", "fig", "apple", "date", "fig"].map(String::from).to_vec(); let n = s.len() as isize; quick(&mut s, 0, n - 1); assert_eq!(s, ["apple", "date", "fig", "fig", "pear"]);
        let mut l = [4, 1, 3, 2]; quick(&mut l, 0, 3); assert_eq!(l, [1, 2, 3, 4]); let mut e: [u8; 0] = []; bubble(&mut e); let mut t = [(2, 'b'), (1, 'z'), (2, 'a')]; insertion(&mut t); assert_eq!(t, [(1, 'z'), (2, 'a'), (2, 'b')]);
    }
    #[test] fn changed_in_place() {
        let mut l = [1, 2, 3]; add_all(&mut l[..2], 10); assert_eq!(l, [12, -11, 3]); let mut s = ["a".to_string(), "bcd".into(), "efgh".into()]; both(&mut l, &mut s); assert_eq!(s, ["a", "", ""]); assert_eq!(l, [-11, -8, -6]);
        assert_eq!(nested(vec![vec![-1, 8], vec![14]]), [vec![6, 1], vec![0]]);
    }
    #[test] fn parts() {
        for f in [pancake::<i32>, |l: &mut [i32]| { into_place(l); l.to_vec() }, |l: &mut [i32]| { merge_sort(l); l.to_vec() }] { let mut l = [6, 5, -8, 3, 2, 3]; assert_eq!(f(&mut l), [-8, 2, 3, 3, 5, 6]); assert_eq!(l, [-8, 2, 3, 3, 5, 6]); }
        let names = || ["pear", "fig", "apple", "date"].map(String::from); let mut s = names(); pancake(&mut s); assert_eq!(s, ["apple", "date", "fig", "pear"]); let mut s = names(); into_place(&mut s); assert_eq!(s, ["apple", "date", "fig", "pear"]); let mut s = names(); merge_sort(&mut s); assert_eq!(s, ["apple", "date", "fig", "pear"]);
        assert_eq!(pieces(), (vec![1, 0, 7, 100, 9, 50, 60, -8, 7, -9], [1, 2, 4, 3, 10, 9], 11)); let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]; swapped(&mut m); assert_eq!(m, [vec![5, 4, 6], vec![1, 2, 3], vec![7, 16, 18]]);
    }
    #[test] fn arrays() { assert_eq!(turned(0x01020304), 0x02030401); assert_eq!(copied(0x01020304), ([1, 2, 3, 4], [2, 0xfd, 0xfc, 0xfb])); assert_eq!(words(&[1, 0x0a000000]), [0, 0, 0, 1, 10, 0, 0, 0]); }
    #[test] fn others() {
        let mut t = Tree::new("m".to_string()); for s in ["c", "x", "a", "d", "z"] { t.add(s.into()); } assert_eq!(t.walk(), ["a", "c", "d", "m", "x", "z"]);
        let mut q = Queue::new(); q.put(1); q.put(2); assert_eq!((q.peek(), q.len()), (Some(&1), 2)); assert_eq!((q.get(), q.get(), q.get()), (Some(1), Some(2), None));
        let mut h = Heap::small(); for x in [5, 2, 8, 1] { h.put(x); } assert_eq!(h.l, [1, 2, 8, 5]); assert_eq!(nearest(&[('a', 5), ('b', 1), ('c', 5), ('d', 3)]), ['b', 'd', 'c', 'a']);
        let e = [(1, 2), (1, 3), (2, 4), (3, 4), (4, 1)]; assert_eq!(reach(&e, Node(1), Node(4)), Some(vec![1, 2, 3, 4])); assert_eq!(reach(&e, Node(1), Node(9)), None);
        let mut t = HashMap::new(); link(&mut t, ("a", "b", 3)); link(&mut t, ("a", "c", 4)); assert_eq!(t["a"], [("b".into(), 3), ("c".into(), 4)]); assert!(t["b"].is_empty());
        assert_eq!(once(&[(1, 9), (1, 3), (2, 4), (1, 9), (1, 5)], 1), [9, 3, 5]); let mut t = Tied { t: HashMap::new() }; t.tie("x", 1); t.tie("x", 2); t.tie("y", 3); assert_eq!((&t.t["x"][..], &t.t["y"][..]), (&[1, 2][..], &[3][..]));
    }
    #[test] fn through_a_function() {
        let new = || Shelf { t: [("x".to_string(), vec![0])].into(), n: [("x".to_string(), 1)].into(), l: vec![3, 2, 1], s: vec![(1, "a".into())] }; let run = |f: fn(&mut Shelf)| { let mut s = new(); f(&mut s); (s.t["x"].clone(), s.n["x"], s.l, s.s.remove(0)) }; let a = || (1, "a".to_string());
        assert_eq!(run(Shelf::kept_number), (vec![0], 3, vec![3, 2, 1], a())); assert_eq!(run(Shelf::kept_list), (vec![0, 3, 4], 1, vec![3, 2, 1], a())); assert_eq!(run(Shelf::if_there), (vec![0, 1], 8, vec![3, 2, 1], a())); assert_eq!(run(Shelf::each), (vec![0, 1], 2, vec![4, 3, 2], a()));
        assert_eq!(run(Shelf::in_place), (vec![0], 2, vec![8, 9, 1], (4, "az".into()))); assert_eq!(run(|s| assert_eq!(s.then_compiled(), 9)), (vec![0], 1, vec![5, 2, 1], (2, "new".into()))); assert_eq!(run(Shelf::in_turn), (vec![0], 1, vec![2, 3, 3, 0, 4], a())); assert_eq!(run(Shelf::matched), (vec![0], -1, vec![42, 2, 1], a()));
    }
    #[test] fn numbers_behind_a_reference() { assert_eq!(euclid(101, 13), (1, 4, -31)); assert_eq!(walk(2), [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (0, 2)]); }
    #[test] fn sizes() { let mut g = Grid::<2, 3>::one(); g.at[1][2] = 5; assert_eq!((g.sum(), g[[1, 2]], g[[0, 1]]), (7, 5, 0)); let r = Raw::new(4); assert_eq!(r.get(), 4); r.free(); }
}

/// Calls in calls: more than the stack of a test would hold, if it was only that.
pub fn down(n: u64) -> u64 { if n == 0 { 0 } else { 1 + down(n - 1) } }
#[cfg(test)] #[test] fn deep() { assert_eq!(down(9000), 9000); }
