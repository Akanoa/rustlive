//! Parts of a list to be changed, a function that is only named, and what is in a `Box`.
use std::time::Duration;
#[derive(Debug, Clone, Default, PartialEq)] pub struct Own { pub n: i64, pub s: String }
#[derive(Debug, PartialEq)] pub struct Bare(pub String);
pub fn turned(a: &mut [i32; 5]) { a.chunks_mut(2).for_each(|c| c.reverse()); }
pub fn turned_here() -> Vec<f64> { let mut a = vec![3.5, 1.0, 2.25]; a.chunks_mut(2).for_each(|c| c.reverse()); a }
pub fn turned_bare() -> Vec<Bare> { let mut a: Vec<Bare> = ["x", "y", "z"].iter().map(|s| Bare(s.to_string())).collect(); a.chunks_mut(2).for_each(|c| c.reverse()); a.rotate_right(1); a }
pub fn halves(a: &mut Vec<Own>) -> usize { let (l, r) = a.split_at_mut(1); l[0].n += r[0].n; r[0].s.push('!'); std::mem::swap(&mut l[0], &mut r[0]); let mut n = 0; for c in a.chunks_mut(2) { c[0].n *= 2; n += c.len(); } if let Some(x) = a.last_mut() { x.n = 0; } n }
pub fn sums(l: &[u8]) -> Vec<u32> { let mut a: Vec<u32> = l.iter().map(|x| *x as u32).collect(); for c in a.chunks_mut(3) { let t: u32 = c.iter().sum(); c[0] = t; } for x in a.iter_mut().skip(1).step_by(2) { *x += 100; } a }
pub fn rotated(a: &mut [Bare]) { a.rotate_right(1); a.swap(0, 1); }
pub fn blank(a: &mut Vec<Own>, b: &mut [bool], n: usize) -> Vec<u64> { a.fill_with(Default::default); b.fill_with(Default::default); let mut l = vec![7u64; n]; l.fill_with(Default::default); l.resize_with(n + 1, Default::default); l }
pub fn firsts(l: Vec<Option<String>>, m: Option<Own>) -> (Vec<String>, Own) { (l.into_iter().map(Option::unwrap_or_default).collect(), m.map_or_else(Default::default, |m| m)) }
pub fn waits(n: u64) -> (Duration, Box<Duration>) { let a: Box<Duration> = Box::new(Duration::from_millis(n)); let b = a.clone(); (*a + *b, b) }
pub fn in_box(a: Box<Own>, b: &Box<Own>, c: &mut Box<Own>) -> i64 { c.n += a.n; c.s.push_str(&b.s); let d = Box::new(Own { n: 1, s: a.s }); c.n + d.n + b.n }
pub fn new_text(a: &mut Box<&'static str>, b: &mut Box<f64>, c: &mut Box<String>) { **a = "new"; let old = std::mem::replace(&mut **b, 1.5); **b += old; **c = format!("{c}{old}"); }
pub fn put(a: &mut Box<f64>, b: &mut Box<&'static str>, c: &mut Box<Own>) -> f64 { let old = std::mem::replace(&mut **a, 1.5); **a += 1.0; **b = "new"; c.n += 1; **c = Own { n: c.n * 2, s: "o".into() }; old }
/// A trait for everything that is a text.
pub mod reps {
    use std::borrow::Cow;
    pub trait Rep { fn app(&mut self, n: usize, dst: &mut String); fn plain(&mut self) -> Option<Cow<'_, str>> { None } }
    impl<'a> Rep for &'a str { fn app(&mut self, n: usize, dst: &mut String) { for _ in 0..n { dst.push_str(self); } } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for Cow<'a, str> { fn app(&mut self, n: usize, dst: &mut String) { self.as_ref().app(n, dst) } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for &'a Cow<'a, str> { fn app(&mut self, n: usize, dst: &mut String) { self.as_ref().app(n, dst) } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for &'a String { fn app(&mut self, n: usize, dst: &mut String) { self.as_str().app(n, dst) } }
    fn none<T: AsRef<str>>(t: &T) -> Option<Cow<'_, str>> { let s = t.as_ref(); if s.contains('$') { None } else { Some(Cow::Borrowed(s)) } }
    pub fn all<R: Rep>(mut r: R, n: usize) -> String { let mut s = String::new(); r.app(n, &mut s); if let Some(p) = r.plain() { s.push('='); s.push_str(&p); } s }
    pub fn every() -> Vec<String> { let c: Cow<str> = Cow::Owned("c$".to_string()); vec![all("a", 2), all(Cow::Borrowed("b"), 1), all(&c, 2), all(&"d".to_string(), 1)] }
}
/// What is behind a pointer has fields.
pub mod behind { use super::Own; use std::{cell::{Ref, RefCell}, rc::Rc, sync::{Arc, Mutex, MutexGuard, RwLock}};
    #[derive(Debug, PartialEq)] pub struct Tree { pub v: Own, pub l: Option<Box<Tree>>, pub r: Option<Box<Tree>> }
    pub struct Mine(pub Own); impl std::ops::Deref for Mine { type Target = Own; fn deref(&self) -> &Own { &self.0 } }
    pub fn leaf(n: i64) -> Box<Tree> { Box::new(Tree { v: Own { n, s: String::new() }, l: None, r: None }) }
    pub fn add(t: &mut Box<Tree>, n: i64) { let at = if n < t.v.n { &mut t.l } else { &mut t.r }; match at { Some(x) => add(x, n), None => *at = Some(leaf(n)) } }
    pub fn sum(t: &Box<Tree>) -> i64 { t.v.n + t.l.as_ref().map_or(0, |x| sum(x)) + t.r.as_ref().map_or(0, sum) }
    pub fn deep(t: Box<Tree>) -> usize { let Tree { l, r, .. } = *t; 1 + l.map_or(0, deep).max(r.map_or(0, deep)) }
    pub fn left(mut t: Box<Tree>) -> i64 { while let Some(l) = t.l { t = l; } t.v.n }
    pub fn rc(a: Rc<Own>, b: &Arc<Own>) -> i64 { let c = Rc::clone(&a); c.n * b.n + a.s.len() as i64 }
    pub fn cells(a: &Rc<RefCell<Own>>, b: &Mutex<Own>, c: &RwLock<Own>) -> i64 { a.borrow_mut().n += 1; let mut g = b.lock().unwrap(); g.n *= 2; g.s.push('m'); c.write().unwrap().n = g.n; let r = a.borrow(); r.n + g.n + c.read().unwrap().n }
    pub fn guards(a: Ref<Own>, mut b: MutexGuard<Own>, c: &Mine) -> i64 { b.n += a.n; b.n + c.n }
    pub fn list(l: Vec<Box<Own>>, m: &[Rc<Own>]) -> (i64, String) { (l.iter().map(|x| x.n).sum::<i64>() + m.iter().filter(|x| x.s.is_empty()).map(|x| x.n).max().unwrap_or(0), l.into_iter().map(|x| x.s).collect()) }
}
#[cfg(test)] mod tests { use super::*;
    fn own(n: i64, s: &str) -> Own { Own { n, s: s.into() } }
    #[test] fn t_in_box() { let mut c = Box::new(own(1, "c")); assert_eq!(in_box(Box::new(own(2, "a")), &Box::new(own(3, "b")), &mut c), 7); assert_eq!(*c, own(3, "cb")); let (mut a, mut b, mut c) = (Box::new("a"), Box::new(0.5), Box::new("c".to_string())); new_text(&mut a, &mut b, &mut c); assert_eq!((*a, *b, &**c), ("new", 2.0, "c0.5")); }
    #[test] fn t_behind() { use {behind::*, std::{cell::RefCell, rc::Rc, sync::{Arc, Mutex, RwLock}}};
        let mut t = leaf(5); for n in [2, 8, 1, 3] { add(&mut t, n); } assert_eq!((sum(&t), t.l.as_ref().unwrap().r.as_ref().unwrap().v.n), (19, 3)); assert_eq!(left(Box::new(Tree { v: own(4, ""), l: t.l.take(), r: None })), 1); assert_eq!(deep(t), 2);
        assert_eq!(rc(Rc::new(own(2, "ab")), &Arc::new(own(3, ""))), 8);
        let (a, b, c) = (Rc::new(RefCell::new(own(1, "a"))), Mutex::new(own(2, "b")), RwLock::new(own(3, "c"))); assert_eq!(cells(&a, &b, &c), 10); assert_eq!((&*b.lock().unwrap(), c.read().unwrap().n), (&own(4, "bm"), 4));
        assert_eq!(guards(a.borrow(), b.lock().unwrap(), &Mine(own(1, ""))), 7); assert_eq!(b.lock().unwrap().n, 6);
        assert_eq!(list(vec![Box::new(own(1, "x")), Box::new(own(2, "y"))], &[Rc::new(own(5, "")), Rc::new(own(9, "z"))]), (8, "xy".into())); }
    #[test] fn t_reps() { assert_eq!(reps::every(), ["aa=a", "b=b", "c$c$", "d"]); }
    #[test] fn t_turned() { let mut a = [1, 2, 3, 4, 5]; turned(&mut a); assert_eq!(a, [2, 1, 4, 3, 5]); assert_eq!(turned_here(), [1.0, 3.5, 2.25]); assert_eq!(turned_bare(), ["z", "y", "x"].map(|s| Bare(s.into()))); }
    #[test] fn t_halves() { let mut a = vec![own(1, "a"), own(2, "b"), own(3, "c")]; assert_eq!(halves(&mut a), 3); assert_eq!(a, [own(4, "b!"), own(3, "a"), own(0, "c")]); assert_eq!(sums(&[1, 2, 3, 4]), [6, 102, 3, 104]); }
    #[test] fn t_rotated() { let mut a = ["a", "b", "c"].map(|s| Bare(s.into())); rotated(&mut a); assert_eq!(a, ["a", "c", "b"].map(|s| Bare(s.into()))); }
    #[test] fn t_blank() { let (mut a, mut b) = (vec![own(1, "a"); 2], [true, false]); assert_eq!(blank(&mut a, &mut b, 2), [0, 0, 0]); assert_eq!((a, b), (vec![Own::default(); 2], [false; 2])); assert_eq!(firsts(vec![Some("x".into()), None], None), (vec!["x".to_string(), String::new()], Own::default())); }
    #[test] fn t_boxes() { let ms = Duration::from_millis; assert_eq!(waits(3), (ms(6), Box::new(ms(3)))); let (mut a, mut b, mut c) = (Box::new(0.5), Box::new("old"), Box::new(own(1, "x"))); assert_eq!(put(&mut a, &mut b, &mut c), 0.5); assert_eq!((*a, *b, *c), (2.5, "new", own(4, "o"))); }
}
