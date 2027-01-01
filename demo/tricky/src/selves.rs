//! `Self` in what a generic function asks for (`where C: FromIterator<Self::Item>`), and iterators of ours in a chain that somebody keeps.
use std::{collections::HashSet, fmt::Debug, hash::Hash, iter::Chain};
pub struct Bag<T> { pub l: Vec<(T, u8)> }
pub struct Iter<'a, T> { i: std::slice::Iter<'a, (T, u8)> }
pub struct IntoIter<T> { i: std::vec::IntoIter<(T, u8)> }
pub struct Diff<'a, T> { i: Iter<'a, T>, other: &'a Bag<T> }
pub struct Union<'a, T> { i: Chain<Iter<'a, T>, Diff<'a, T>> }
fn key<T>(x: (T, u8)) -> T { x.0 }
fn look<T>(x: &(T, u8)) -> &T { &x.0 }
impl<'a, T> Iterator for Iter<'a, T> { type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> { self.i.next().map(look) }
    fn collect<C>(self) -> C where C: FromIterator<Self::Item> { self.i.map(look).collect() }
    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, b: B, mut f: F) -> B { let mut b = b; for x in self.i { b = f(b, look(x)); } b }
}
impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> { self.i.next_back().map(look) }
    fn rfold<B, F>(mut self, b: B, mut f: F) -> B where F: FnMut(B, Self::Item) -> B { let mut b = b; while let Some(x) = self.next_back() { b = f(b, x); } b }
}
impl<T> Iterator for IntoIter<T> { type Item = T;
    fn next(&mut self) -> Option<T> { self.i.next().map(key) }
    fn collect<C>(self) -> C where C: FromIterator<Self::Item> { self.i.map(key).collect() }
}
impl<'a, T: Eq> Iterator for Diff<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { while let Some(x) = self.i.next() { if !self.other.has(x) { return Some(x); } } None } }
impl<'a, T: Eq> Iterator for Union<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { self.i.next() } }
impl<T> Bag<T> {
    pub fn new(l: Vec<T>) -> Self { Bag { l: l.into_iter().map(|x| (x, 1)).collect() } }
    pub fn iter(&self) -> Iter<'_, T> { Iter { i: self.l.iter() } }
    pub fn into_all(self) -> IntoIter<T> { IntoIter { i: self.l.into_iter() } }
    pub fn has(&self, x: &T) -> bool where T: Eq { self.l.iter().any(|y| y.0 == *x) }
    pub fn diff<'a>(&'a self, other: &'a Self) -> Diff<'a, T> { Diff { i: self.iter(), other } }
    pub fn union<'a>(&'a self, other: &'a Self) -> Union<'a, T> where T: Eq { Union { i: self.iter().chain(other.diff(self)) } }
    pub fn with<R, F>(self, f: F) -> R where F: FnOnce(Self, usize) -> R { let n = self.l.len(); f(self, n) }
}
pub trait Num: Sized { fn n(self) -> f64; }
impl Num for f64 { fn n(self) -> f64 { self } }
impl Num for i32 { fn n(self) -> f64 { self as f64 } }
pub trait Kind { type F: Num; fn f(&self) -> Self::F; }
pub struct Floats(pub f64); impl Kind for Floats { type F = f64; fn f(&self) -> f64 { self.0 } }
pub struct Ints(pub i32); impl Kind for Ints { type F = i32; fn f(&self) -> i32 { self.0 } }
pub trait Calc<K>: Sized { type Out; fn plus(self, k: &K) -> Self::Out; fn all<I>(self, i: I) -> Vec<Self::Out> where I: Iterator<Item = Self>; fn to<O: From<Self::Out>>(self, k: &K) -> O; }
impl<K: Kind<F = Self>> Calc<K> for f64 { type Out = (f64, String); fn plus(self, k: &K) -> Self::Out { let r = self + k.f().n(); (r, r.to_string()) } fn all<I>(self, i: I) -> Vec<Self::Out> where I: Iterator<Item = Self> { i.map(|x| (x + self, String::new())).collect() } fn to<O: From<Self::Out>>(self, k: &K) -> O { let r = self.plus(k); O::from(r) } }
pub struct Text(pub String); impl From<(f64, String)> for Text { fn from(x: (f64, String)) -> Text { Text(format!("{}={}", x.0, x.1)) } }
pub fn sum<K: Kind>(l: &[K]) -> f64 where K::F: Copy { l.iter().map(|k| k.f().n()).sum() }
#[cfg(test)] mod tests { use super::*;
    fn bag(l: &[&str]) -> Bag<String> { Bag::new(l.iter().map(|x| x.to_string()).collect()) }
    #[test] fn collects() { let b = bag(&["b", "a", "b"]); let l: Vec<&String> = b.iter().collect(); assert_eq!(l, ["b", "a", "b"]); let s: HashSet<&String> = b.iter().collect(); assert_eq!(s.len(), 2); let t: String = b.into_all().collect(); assert_eq!(t, "bab"); let v: Vec<u16> = Bag::new(vec![3u16, 4]).into_all().collect(); assert_eq!(v, [3, 4]); }
    #[test] fn folds() { let b = bag(&["b", "a", "c"]); assert_eq!(b.iter().fold(String::new(), |a, x| a + x), "bac"); assert_eq!(b.iter().rfold(String::new(), |a, x| a + x), "cab"); assert_eq!(b.iter().next_back().unwrap(), "c"); }
    #[test] fn unions() { let (a, b) = (bag(&["a", "b"]), bag(&["b", "c", "d"])); let mut u = a.union(&b); assert_eq!(u.next().unwrap(), "a"); assert_eq!(u.map(|x| x.as_str()).collect::<String>(), "bcd"); assert_eq!(a.diff(&b).count(), 1); }
    #[test] fn withs() { assert_eq!(bag(&["a", "b"]).with(|b, n| b.l[n - 1].0.clone()), "b"); }
    #[test] fn calcs() { let k = Floats(1.5); assert_eq!(2.0.plus(&k), (3.5, "3.5".to_string())); let t: Text = 1.0.to(&k); assert_eq!(t.0, "2.5=2.5"); assert_eq!(<f64 as Calc<Floats>>::all(1.0, [1.0, 2.0].into_iter()).len(), 2); assert_eq!(sum(&[Ints(2), Ints(3)]), 5.0); assert_eq!(sum(&[k]), 1.5); }
}
