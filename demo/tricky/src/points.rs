//! Types with a `Deref` and `DerefMut` of their own. What changes something goes through
//! the second, and only that.
use std::ops::{Deref, DerefMut};
#[derive(Debug, Clone, PartialEq)] pub enum Tok { Lit(char), Any, Pair { a: u32 } }
#[derive(Debug, Clone, Default)] pub struct Toks(Vec<Tok>);
impl Deref for Toks { type Target = Vec<Tok>; fn deref(&self) -> &Vec<Tok> { &self.0 } }
impl DerefMut for Toks { fn deref_mut(&mut self) -> &mut Vec<Tok> { &mut self.0 } }
pub struct Track { list: Vec<u32>, pub dirty: u32 }
impl Deref for Track { type Target = Vec<u32>; fn deref(&self) -> &Vec<u32> { &self.list } }
impl DerefMut for Track { fn deref_mut(&mut self) -> &mut Vec<u32> { self.dirty += 1; &mut self.list } }
pub struct Inner { pub n: u32, pub name: String }
impl Inner { fn grow(&mut self) { self.n += 10; } fn look(&self) -> u32 { self.n } }
pub struct Outer { inner: Inner, pub asked: u32 }
impl Deref for Outer { type Target = Inner; fn deref(&self) -> &Inner { &self.inner } }
impl DerefMut for Outer { fn deref_mut(&mut self) -> &mut Inner { self.asked += 1; &mut self.inner } }
pub struct Count(u32);
impl Deref for Count { type Target = u32; fn deref(&self) -> &u32 { &self.0 } }
impl DerefMut for Count { fn deref_mut(&mut self) -> &mut u32 { &mut self.0 } }
pub struct Parser { branches: Vec<Toks>, prev: Option<char> }
impl Parser {
    fn push(&mut self, t: Tok) -> Result<(), String> {
        if let Some(ref mut pat) = self.branches.last_mut() { return Ok(pat.push(t)); }
        Err("no branch".into())
    }
    fn pop(&mut self) -> Option<Tok> { self.branches.last_mut()?.pop() }
    fn change(&mut self) { let b = &mut self.branches[0]; b[1] = Tok::Any; b[0] = Tok::Lit('z'); self.prev = Some('q'); }
}
fn lits(t: &Toks) -> String { let mut s = String::new(); for x in &**t { if let Tok::Lit(c) = x { s.push(*c); } } s + &t.len().to_string() }
pub fn parse() -> String {
    let mut p = Parser { branches: vec![], prev: None };
    let e = p.push(Tok::Any).unwrap_err();
    p.branches.push(Toks::default());
    for c in "abc".chars() { p.push(Tok::Lit(c)).unwrap(); }
    p.push(Tok::Pair { a: 7 }).unwrap(); p.push(Tok::Any).unwrap();
    let last = p.pop();
    p.change();
    format!("{e} {last:?} {:?} {} {:?} {:?}", p.branches, lits(&p.branches[0]), p.branches[0][3], p.prev)
}
pub fn track() -> String {
    let mut t = Track { list: vec![3, 1, 2], dirty: 0 };
    let n = t.len() + t.iter().count() + t[0] as usize; let a = t.dirty;
    t.push(9); t.sort(); t[0] = 5;
    format!("{n} {a} {} {:?}", t.dirty, *t)
}
pub fn outer() -> String {
    let mut o = Outer { inner: Inner { n: 1, name: "x".into() }, asked: 0 };
    let a = o.look() + o.n; let b = o.asked;
    o.grow(); o.n += 1; o.name = "y".into(); o.name.push('!'); o.asked += 100;
    format!("{a} {b} {} {} {} {}", o.asked, o.look(), o.name, o.n)
}
pub fn count() -> u32 { let mut c = Count(1); *c += 4; *c = *c * 3; let d = &mut c; **d += 1; *d = Count(**d + 1); *c }
pub struct Bits([u64; 2]);
impl Bits { fn set(&mut self, n: u8, on: bool) { let bit = n % 64; if on { self.0[usize::from(n / 64)] |= 1 << bit; } else { self.0[usize::from(n / 64)] &= !(1 << bit); } } }
pub fn small(a: u8, b: i16) -> (u8, u8, u8, i16) { let mut c = a; c |= !1; let mut d = a; d ^= !(1 << 2); (c, d, a & !3, b | !7) }
pub fn bits() -> [u64; 2] { let mut b = Bits([u64::MAX, 0]); b.set(63, false); b.set(40, false); b.set(3, false); b.set(127, true); b.set(64, true); b.0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_parse() { assert_eq!(parse(), "no branch Some(Any) [Toks([Lit('z'), Any, Lit('c'), Pair { a: 7 }])] zc4 Pair { a: 7 } Some('q')"); }
    #[test] fn t_track() { assert_eq!(track(), "9 0 3 [5, 2, 3, 9]"); }
    #[test] fn t_outer() { assert_eq!(outer(), "2 0 104 12 y! 12"); }
    #[test] fn t_bits() { assert_eq!(bits(), [!(1 << 63 | 1 << 40 | 1 << 3), 1 << 63 | 1]); }
    #[test] fn t_small() { assert_eq!(small(9, 5), (255 & !1 | 9, 9 ^ !4u8, 8, 5 | !7)); }
    #[test] fn t_count() { assert_eq!(count(), 17); }
}
