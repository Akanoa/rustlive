//! A trait of ours for types of another crate, which have methods with the same names without it. Inside, `self.bits()`
//! is theirs, and not the same one again and again.
use watched::{Big, Of};
pub trait Bits { fn bits(&self) -> u64; fn grow(&mut self, n: u32) -> usize; fn into_all(self) -> Vec<u32>; fn twice(&self) -> u64; }
impl Bits for Big { fn bits(&self) -> u64 { self.bits() + 1 } fn grow(&mut self, n: u32) -> usize { Big::grow(self, n); self.grow(n + 1) * 100 } fn into_all(self) -> Vec<u32> { let mut l = self.into_all(); l.push(0); l } fn twice(&self) -> u64 { self.bits() * 2 + Bits::bits(self) } }
pub trait Get { fn get(&self) -> String; }
impl Get for Of<u8> { fn get(&self) -> String { format!("<{}>", self.get()) } }
impl Get for Of<String> { fn get(&self) -> String { self.get() + "!" } }
pub fn all(b: &mut Big) -> (u64, usize, u64, Vec<u32>) { let a = Bits::bits(b); let n = <Big as Bits>::grow(b, 5); let t = b.twice(); (a, n, t, Bits::into_all(b.clone())) }
pub fn of(a: &Of<u8>, b: &Of<String>) -> (String, String, u8, String) { (Get::get(a), Get::get(b), a.get(), b.get()) }
pub fn any<B: Bits>(b: &B) -> u64 { b.bits() }
#[cfg(test)] mod tests { use super::*;
  #[test] fn big() { assert_eq!(all(&mut Big(vec![1])), (33, 300, 289, vec![1, 5, 6, 0])); assert_eq!(any(&Big(vec![1, 2])), 65); }
  #[test] fn gets() { assert_eq!(of(&Of(3), &Of("x".into())), ("<3>".into(), "x!".into(), 3, "x".into())); } }
pub mod ups { use watched::{Big, Up};
  pub fn a(b: &Big) -> u64 { b.up(3) } pub fn b(b: &Big) -> u64 { Up::up(b.clone(), 3u32) } pub fn c(b: &Big) -> u64 { b.clone().up(3u32) } pub fn d(b: &Big) -> u64 { <&Big as Up<u64>>::up(b, 3) } pub fn e(b: &Big) -> u64 { Big::up(b, 3) }
  #[cfg(test)] mod tests { use super::*; #[test] fn all() { let g = Big(vec![5]); assert_eq!([a(&g), b(&g), c(&g), d(&g), e(&g)], [8, 15, 15, 15000, 8]); } } }
/// The same for a type of ours: its own method, and that of a trait of others.
pub mod output { use std::fmt::{self, Write};
pub struct Output<'a> { pub to: &'a mut (dyn fmt::Write + 'a), pub n: usize }
impl<'a> Output<'a> { fn target(&mut self) -> &mut dyn fmt::Write { self.n += 100; self.to } pub fn write_str(&mut self, s: &str) -> fmt::Result { fmt::Write::write_str(self, s) } pub fn twice(&mut self, s: &str) -> fmt::Result { self.write_str(s)?; self.to.write_str(s) } }
impl fmt::Write for Output<'_> { fn write_str(&mut self, s: &str) -> fmt::Result { self.n += s.len(); fmt::Write::write_str(self.target(), s) } } }
#[cfg(test)] mod more { use super::output::*; #[test] fn of_ours() { let mut t = String::new(); let mut o = Output { to: &mut t, n: 0 }; o.twice("ab").unwrap(); assert_eq!((o.n, &*t), (102, "abab")); } }
