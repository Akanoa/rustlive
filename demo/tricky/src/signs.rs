//! `-x` and `!x` of a `T`, and what a `Cow` gives when somebody has it as a `&mut`.
use std::{borrow::Cow, ops::{Neg, Not}};
#[derive(Debug, Clone, PartialEq)] pub struct Exact<T> { pub value: T, pub exact: bool }
impl<T: Neg<Output = T>> Neg for Exact<T> { type Output = Exact<T>; fn neg(self) -> Exact<T> { Exact { value: -self.value, exact: self.exact } } }
impl<T: Not<Output = T>> Not for Exact<T> { type Output = Exact<T>; fn not(self) -> Exact<T> { Exact { value: !self.value, exact: !self.exact } } }
#[derive(Debug, Clone, PartialEq)] pub struct Big(pub Vec<u8>, pub bool);
impl Neg for Big { type Output = Big; fn neg(self) -> Big { Big(self.0, !self.1) } }
impl Neg for &Big { type Output = Big; fn neg(self) -> Big { Big(self.0.clone(), !self.1) } }
pub fn turned(b: &Big) -> (Big, Exact<Big>) { (-b, -Exact { value: b.clone(), exact: true }) }
pub trait Put { fn put(&mut self, to: &mut String); fn plain(&mut self) -> Option<Cow<'_, str>> { None } }
impl Put for &str { fn put(&mut self, to: &mut String) { to.push_str(self); } fn plain(&mut self) -> Option<Cow<'_, str>> { plain(self) } }
impl Put for String { fn put(&mut self, to: &mut String) { self.as_str().put(to) } fn plain(&mut self) -> Option<Cow<'_, str>> { plain(self) } }
impl<'a> Put for Cow<'a, str> { fn put(&mut self, to: &mut String) { self.as_ref().put(to) } fn plain(&mut self) -> Option<Cow<'_, str>> { plain(self) } }
impl<'a> Put for &'a Cow<'a, str> { fn put(&mut self, to: &mut String) { self.as_ref().put(to) } }
fn plain<T: AsRef<str>>(t: &T) -> Option<Cow<'_, str>> { let s = t.as_ref(); if s.contains('$') { None } else { Some(Cow::Borrowed(s)) } }
pub fn all<P: Put>(mut p: P, n: usize) -> String { let mut s = String::new(); if let Some(x) = p.plain() { s += &x; s.push('!'); } for _ in 0..n { p.put(&mut s); } s }
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_neg() { let b = Big(vec![1], true); assert_eq!(turned(&b), (Big(vec![1], false), Exact { value: Big(vec![1], false), exact: true })); assert_eq!(-Exact { value: 5, exact: true }, Exact { value: -5, exact: true }); assert_eq!(!Exact { value: false, exact: true }, Exact { value: true, exact: false }); assert_eq!(-Exact { value: 1.5, exact: false }.value, -1.5); }
    #[test] fn t_put() { assert_eq!(all("ab", 2), "ab!abab"); assert_eq!(all(String::from("$a"), 1), "$a"); assert_eq!(all(Cow::Borrowed("x"), 2), "x!xx"); assert_eq!(all(Cow::<str>::Owned("y$".into()), 2), "y$y$"); let c = Cow::Borrowed("z"); assert_eq!(all(&c, 1), "z"); }
}
