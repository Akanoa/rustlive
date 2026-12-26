//! Small things that programs do all the time: numbers that are set again, functions in boxes, one
//! order made of another, a module in a file.
use std::cmp::Ordering; use std::collections::HashMap; use std::rc::Rc;
// numbers that are set again
fn next(down: &mut bool, at: &mut usize) { if *down { *at += 1; if *at == 3 { *down = false; } } else { *at -= 1; if *at == 0 { *down = true; } } }
pub fn again() -> usize { let (mut d, mut at) = (true, 0); for _ in 0..4 { next(&mut d, &mut at); } let a = at; d = true; at = 0; next(&mut d, &mut at); a * 10 + at }
// `inspect` of an Option, and a default after it
pub fn seen(l: &[(u8, u8)]) -> (Vec<(u8, u8)>, (u8, u8)) { let mut out = vec![]; let a = l.iter().copied().find(|x| x.0 > 1).inspect(|&x| out.push(x)).unwrap_or_default(); let (mut b, mut c) = a; (b, c) = (c, b); out.push((b, c)); (out, a) }
// a call in the middle of a call
#[derive(Debug, PartialEq)] pub struct Tree<T> { v: T, l: Vec<Box<Tree<T>>> }
impl<T: Ord + std::fmt::Debug> Tree<T> {
    pub fn with(mut self, t: Self) -> Self { self.l.insert(self.l.binary_search_by(|c| c.v.cmp(&t.v)).unwrap_err(), Box::new(t)); self }
    pub fn turn(&mut self, at: usize) { let mut old = self.l.remove(at); std::mem::swap(self, &mut old); self.l.push(old); }
}
fn tree(s: &'static str) -> Tree<&'static str> { Tree { v: s, l: vec![] } }
// a map of values of ours for compiled code
#[derive(Debug)] struct Score { won: u32, lost: u32 }
fn add(m: &mut HashMap<String, Score>, n: String, won: bool) { let s = m.entry(n).or_insert(Score { won: 0, lost: 0 }); if won { s.won += 1 } else { s.lost += 1 } }
fn show(m: &HashMap<String, Score>) -> String { let mut l: Vec<_> = m.iter().map(|(n, s)| (n, s.won * 3 - s.lost)).collect(); l.sort(); format!("{l:?}") }
pub fn table(l: &[(&str, &str)]) -> String { let mut m: HashMap<String, Score> = HashMap::new(); for (a, b) in l { add(&mut m, a.to_string(), true); add(&mut m, b.to_string(), false); } show(&m) }
// one order made of another
#[derive(Debug, Eq, Clone)] pub struct Dec { n: i64, at: usize }
impl PartialEq for Dec { fn eq(&self, o: &Dec) -> bool { self.cmp(o) == Ordering::Equal } }
impl Ord for Dec { fn cmp(&self, o: &Dec) -> Ordering { (self.n * 10i64.pow(o.at as u32)).cmp(&(o.n * 10i64.pow(self.at as u32))) } }
impl PartialOrd for Dec { fn partial_cmp(&self, o: &Dec) -> Option<Ordering> { Some(self.cmp(o)) } }
#[derive(Debug, PartialEq, Eq, Clone, Copy)] pub enum Rank { Number(u8), King } impl Rank { fn value(&self) -> usize { match *self { Rank::King => 13, Rank::Number(n) => n as usize } } }
impl PartialOrd for Rank { fn partial_cmp(&self, o: &Rank) -> Option<Ordering> { Some(self.value().cmp(&o.value())) } }
pub fn ranks(a: Option<Rank>, b: Option<Rank>) -> Ordering { a.partial_cmp(&b).map(|c| c.then(Ordering::Less)).unwrap_or(Ordering::Equal) }
// functions in boxes
pub struct Rule<T> { is: Box<dyn Fn(T) -> bool>, say: String } pub struct Rules<T>(Vec<Rule<T>>);
impl<T: Copy + ToString> Rules<T> { pub fn say(&self, x: T) -> String { let mut s = String::new(); for r in &self.0 { if (r.is)(x) { s += &r.say; } } if s.is_empty() { x.to_string() } else { s } } }
pub struct Calls<'a> { l: Vec<Box<dyn FnMut(i32) -> i32 + 'a>>, one: Rc<dyn Fn(&str, &[i32]) -> usize> } impl Calls<'_> { pub fn all(&mut self, x: i32) -> i32 { let mut n = 0; for f in self.l.iter_mut() { n += f(x); } n + (self.one)("abc", &[1, 2]) as i32 } }
// results of `std::io`, by its name alone
mod io { use std::io::{Read, Result, Write}; pub struct Count<W> { pub w: W, pub n: usize } impl<W: Write> Write for Count<W> { fn write(&mut self, b: &[u8]) -> Result<usize> { let n = self.w.write(b)?; self.n += n; Ok(n) } fn flush(&mut self) -> Result<()> { self.w.flush() } } impl<R: Read> Read for Count<R> { fn read(&mut self, b: &mut [u8]) -> Result<usize> { self.n += 1; self.w.read(b) } } }
// a module in a file, and one in that
pub mod graph { use self::parts::node::Node; #[derive(Default, Debug, PartialEq)] pub struct Graph { pub nodes: Vec<Node> } impl Graph { pub fn new() -> Self { Graph { nodes: vec![] } } pub fn with(mut self, l: &[Node]) -> Self { self.nodes = l.to_vec(); self } } pub mod parts { pub mod node { #[derive(Clone, Debug, PartialEq)] pub struct Node { name: String, l: Vec<(String, String)> } impl Node { pub fn new(n: &str) -> Self { Node { name: n.to_string(), l: vec![] } } pub fn with(mut self, l: &[(&'static str, &'static str)]) -> Self { l.iter().for_each(|&(a, b)| { self.l.push((a.to_string(), b.to_string())); }); self } } } } }
fn up(at: &mut usize) { *at += 1; }
pub fn n1() -> usize { let mut at = 0; up(&mut at); at = 0; up(&mut at); at }
pub fn n2() -> usize { let (mut d, mut at) = (true, 0); up(&mut at); d = !d; up(&mut at); at + d as usize }
pub fn n3() -> usize { let mut at = 0; for _ in 0..3 { up(&mut at); } let a = at; at = 0; up(&mut at); a * 10 + at }
fn flip(d: &mut bool, at: &mut usize) { *d = !*d; *at += 1; } pub fn n4() -> (bool, usize) { let mut d = true; let mut at = 0; flip(&mut d, &mut at); d = true; flip(&mut d, &mut at); (d, at) }
pub fn r1(a: Rank, b: Rank) -> String { format!("{:?}", a.partial_cmp(&b)) }
pub fn r2(a: Option<Rank>, b: Option<Rank>) -> String { format!("{:?}", a.partial_cmp(&b)) }
pub fn r3(a: Option<Rank>, b: Option<Rank>) -> String { format!("{:?}", a.partial_cmp(&b).map(|c| c.then(Ordering::Less))) }
pub fn r4(a: Option<u8>, b: Option<u8>) -> String { format!("{:?}", a.partial_cmp(&b).map(|c| c.then(Ordering::Less)).unwrap_or(Ordering::Equal)) }
pub fn c1(f: &mut Box<dyn FnMut(i32) -> i32 + '_>) -> i32 { f(3) } pub fn c2(f: &Rc<dyn Fn(&str, &[i32]) -> usize>) -> usize { f("abc", &[1, 2]) } pub fn c3(f: &dyn Fn(&str) -> usize) -> usize { f("abc") } pub fn c4(f: Box<dyn FnOnce(String) -> usize>) -> usize { f("abc".to_string()) } pub fn c5(f: &mut dyn FnMut(&mut Vec<u8>)) -> usize { let mut v = vec![1]; f(&mut v); f(&mut v); v.len() } pub fn c6(f: &Rc<dyn Fn(u8)>) { f(3); (*f)(4) }
#[cfg(test)] mod tests { use super::*; use std::io::{Read, Write};
#[test] fn numbers() { assert_eq!(again(), 21); assert_eq!(seen(&[(1, 5), (2, 6), (3, 7)]), (vec![(2, 6), (6, 2)], (2, 6))); assert_eq!(seen(&[]), (vec![(0, 0)], (0, 0))); }
#[test] fn trees() { let t = tree("b").with(tree("z")).with(tree("a")).with(tree("k")); assert_eq!(t.l.iter().map(|t| t.v).collect::<Vec<_>>(), ["a", "k", "z"]); let mut t = t; t.turn(1); assert_eq!((t.v, t.l[0].v, t.l[0].l.len()), ("k", "b", 2)); }
#[test] fn tables() { assert_eq!(table(&[("a", "b"), ("c", "b"), ("b", "a")]), "[(\"a\", 2), (\"b\", 1), (\"c\", 3)]"); }
#[test] fn orders() { let d = |n, at| Dec { n, at }; assert!(d(15, 1) > d(1, 0) && d(10, 1) == d(1, 0) && d(1, 0) < d(2, 0)); assert_eq!(ranks(Some(Rank::King), Some(Rank::Number(9))), Ordering::Greater); assert_eq!(ranks(None, Some(Rank::King)), Ordering::Less); assert_eq!(ranks(Some(Rank::King), Some(Rank::King)), Ordering::Less); }
#[test] fn boxes() { let r = Rules(vec![Rule { is: Box::new(|x| x % 3 == 0), say: "fizz".into() }, Rule { is: Box::new(|x| x % 5 == 0), say: "buzz".into() }]); assert_eq!((r.say(15), r.say(7)), ("fizzbuzz".into(), "7".into())); let mut n = 0; let mut c = Calls { l: vec![Box::new(|x| x * 2), Box::new(|x| { n += x; n })], one: Rc::new(|s, l| s.len() + l.len()) }; assert_eq!((c.all(3), c.all(3)), (14, 17)); }
#[test] fn streams() { let mut c = io::Count { w: vec![], n: 0 }; c.write_all(b"abc").unwrap(); c.flush().unwrap(); assert_eq!((c.n, &c.w[..]), (3, &b"abc"[..])); let mut c = io::Count { w: &b"abc"[..], n: 0 }; let mut b = [0; 2]; assert_eq!(c.read(&mut b).unwrap(), 2); assert_eq!((c.n, b), (1, *b"ab")); }
#[test] fn modules() { use graph::parts::node::Node; let g = graph::Graph::new().with(&[Node::new("a").with(&[("k", "v")]), Node::new("b")]); assert_eq!(format!("{g:?}"), "Graph { nodes: [Node { name: \"a\", l: [(\"k\", \"v\")] }, Node { name: \"b\", l: [] }] }"); }
#[test] fn fns() { let mut n = 0; assert_eq!(c1(&mut (Box::new(|x| { n += x; n }) as Box<dyn FnMut(i32) -> i32>)), 3); assert_eq!(c2(&(Rc::new(|a: &str, b: &[i32]| a.len() + b.len()) as Rc<dyn Fn(&str, &[i32]) -> usize>)), 5); assert_eq!((c3(&|s| s.len()), c4(Box::new(|s| s.len())), c5(&mut |v| v.push(1))), (3, 3, 3)); let c = Rc::new(std::cell::Cell::new(0u8)); let d = c.clone(); c6(&(Rc::new(move |x| d.set(d.get() + x)) as Rc<dyn Fn(u8)>)); assert_eq!(c.get(), 7); }
#[test] fn again_and_again() { assert_eq!((n1(), n2(), n3(), n4()), (1, 2, 31, (false, 2))); let (k, n) = (Rank::King, Rank::Number(9)); assert_eq!((r1(k, n), r2(Some(k), Some(n)), r3(Some(k), Some(n)), r4(Some(5), Some(3))), ("Some(Greater)".into(), "Some(Greater)".into(), "Some(Greater)".into(), "Greater".into())); }
}
#[derive(Debug, PartialEq)] pub struct Tr<T> { v: T, l: Vec<Box<Tr<T>>> }
impl<T: Ord + std::fmt::Debug> Tr<T> {
    pub fn to(&mut self, from: &T) -> Option<Vec<usize>> {
        if &self.v == from { return Some(vec![]); }
        let (at, mut way) = self.l.iter_mut().enumerate().find_map(|(i, c)| c.to(from).map(|l| (i, l)))?;
        let mut old = self.l.remove(at); std::mem::swap(self, &mut old);
        let mut p = self; for i in way.iter().rev() { p = &mut p.l[*i]; }
        let k = p.l.binary_search_by(|c| c.v.cmp(&old.v)).unwrap_err(); p.l.insert(k, old); way.push(k); Some(way)
    }
}
macro_rules! orders { ($t:ty) => { impl Ord for $t { fn cmp(&self, o: &Self) -> std::cmp::Ordering { o.0.cmp(&self.0) } } } }
#[derive(Debug, PartialEq, Eq)] pub struct Back(u8); orders!(Back); impl PartialOrd for Back { fn partial_cmp(&self, o: &Back) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
pub fn least(l: &[Back]) -> Option<&Back> { l.iter().min() } pub fn less(a: &Back, b: &Back) -> bool { a < b }
#[cfg(test)] mod turned { use super::*; fn t(v: &'static str, l: Vec<Tr<&'static str>>) -> Tr<&'static str> { Tr { v, l: l.into_iter().map(Box::new).collect() } }
#[test] fn turn() { let mut x = t("p", vec![t("a", vec![t("k", vec![]), t("x", vec![t("y", vec![])])]), t("s", vec![])]); assert!(x.to(&"x").is_some()); assert_eq!(x, t("x", vec![t("a", vec![t("k", vec![]), t("p", vec![t("s", vec![])])]), t("y", vec![])])); assert_eq!(x.to(&"no"), None); }
#[test] fn back() { let l = [Back(1), Back(3), Back(2)]; assert_eq!(least(&l), Some(&Back(3))); assert!(less(&Back(3), &Back(1))); assert_eq!(Back(3).partial_cmp(&Back(1)), Some(std::cmp::Ordering::Less)); } }
#[derive(Debug, PartialEq, Eq, Ord, Clone)] pub struct Ver { a: u8, b: String } impl PartialOrd for Ver { fn partial_cmp(&self, o: &Ver) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
pub fn newest(l: &[Ver]) -> Ver { let mut l = l.to_vec(); l.push(Ver { a: 1, b: "z".into() }); l.sort(); let m = l.iter().max().unwrap().clone(); assert!(l[0] < m || l.len() == 1); assert_eq!(l[0].cmp(&m), l[0].partial_cmp(&m).unwrap()); m }
#[test] fn versions() { let v = |a, b: &str| Ver { a, b: b.into() }; assert_eq!(newest(&[v(2, "a"), v(2, "c"), v(2, "b")]), v(2, "c")); assert_eq!(newest(&[]), v(1, "z")); assert!(v(1, "a") < v(1, "b")); }
