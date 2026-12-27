//! `crate::Result`, whose `Error` is not the one that a module next door has.
pub mod frame { #[derive(Debug)] pub enum Error { Short, Other(crate::Error) } #[derive(Debug)] pub struct Frame(pub u8); impl Frame { pub fn new(n: u8) -> Result<Frame, Error> { if n > 3 { Err(Error::Short) } else if n == 0 { Err(Error::Other("none".into())) } else { Ok(Frame(n)) } } } }
pub fn number(s: &str) -> crate::Result<u8> { Ok(s.trim().parse::<u8>()?) }
pub fn frame(s: &str) -> crate::Result<frame::Frame> { let n = number(s)?; frame::Frame::new(n).map_err(|e| format!("{e:?}").into()) }
// Functions as values, whose results borrow from what they get.
pub struct Way { split: for<'a> fn(&'a str) -> Box<dyn Iterator<Item = &'a str> + 'a> } fn words<'a>(s: &'a str) -> Box<dyn Iterator<Item = &'a str> + 'a> { Box::new(s.split(' ')) }
impl Way { pub fn new() -> Way { Way { split: words } } pub fn all(&self, s: &str) -> Vec<String> { (self.split)(s).map(|s| s.to_string()).collect() } }
// Neither less nor more, and only that order.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] pub struct Of(f64); pub fn least(l: &[Of]) -> Option<Of> { let mut m = *l.first()?; for x in l { if *x < m { m = *x; } } Some(m) } pub fn both(a: Of, b: Of) -> (bool, bool, Option<std::cmp::Ordering>) { (a < b, a >= b, a.partial_cmp(&b)) }
// A trait of ours, and only types of ours.
pub trait Wide { fn wide(&self) -> usize; } impl Wide for Of { fn wide(&self) -> usize { self.0 as usize } } fn fit<T: Wide>(l: &[T], n: usize) -> Vec<&[T]> { let mut o = vec![]; let (mut at, mut w) = (0, 0); for (i, x) in l.iter().enumerate() { if w + x.wide() > n && i > at { o.push(&l[at..i]); at = i; w = 0; } w += x.wide(); } o.push(&l[at..]); o } pub fn fits(l: &[Of]) -> Vec<usize> { fit(l, 5).iter().map(|l| l.len()).collect() }
#[cfg(test)] mod tests { use super::*;
#[test] fn results() { assert_eq!(number(" 3").unwrap(), 3); assert!(number("x").is_err()); assert_eq!(frame("2").unwrap().0, 2); assert_eq!(frame("9").unwrap_err().to_string(), "Short"); assert_eq!(frame("0").unwrap_err().to_string(), "Other(\"none\")"); }
#[test] fn values() { assert_eq!(Way::new().all("a b c"), ["a", "b", "c"]); assert_eq!(least(&[Of(3.0), Of(1.5), Of(2.0)]), Some(Of(1.5))); assert_eq!(both(Of(1.0), Of(f64::NAN)), (false, false, None)); assert_eq!(both(Of(2.0), Of(1.0)), (false, true, Some(std::cmp::Ordering::Greater))); assert_eq!(fits(&[Of(2.0), Of(3.0), Of(1.0), Of(9.0)]), [2, 1, 1]); } }
const B: usize = 16; type Sp = fn(&[bool]) -> [bool; B]; type Pd = fn(isize, isize) -> Vec<bool>;
fn turn(l: &[bool]) -> [bool; B] { let mut o = [false; B]; for (i, x) in l.iter().enumerate() { o[(i + 1) % B] = !x; } o } fn pad(a: isize, b: isize) -> Vec<bool> { vec![true; ((a - b % a) % a) as usize] }
fn sponge(f: Sp, pad: Pd, r: usize, n: &[bool], d: usize) -> Vec<bool> { let mut p = Vec::from(n); p.append(&mut pad(r as isize, n.len() as isize)); let mut s = [false; B]; for c in p.chunks(r) { for (a, b) in s.iter_mut().zip(c) { *a ^= b; } s = f(&s); } let mut z = Vec::<bool>::new(); while z.len() < d { z.extend(&s); s = f(&s); } z.truncate(d); z }
#[test] fn rounds() { assert_eq!(sponge(turn, pad, 8, &[true, false, true], 20).iter().filter(|x| **x).count(), 10); }
// Two ways to make one generic type out of the same thing.
pub type Sc = f64; #[derive(Debug, Clone, PartialEq)] pub struct Rg<T> { pub r: T, pub a: Sc } #[derive(Debug, Clone, PartialEq)] pub struct Co { h: Sc, a: Sc } #[derive(Debug, PartialEq)] pub struct Xy { x: Sc }
impl From<&Co> for Rg<f64> { fn from(c: &Co) -> Self { let k = c.h * 2.0; Rg { r: k, a: c.a } } } impl From<&Co> for Rg<u8> { fn from(c: &Co) -> Self { let k = Rg::<f64>::from(c); Rg { r: k.r as u8, a: k.a } } } impl From<&Co> for Xy { fn from(c: &Co) -> Self { let r = Rg::from(c); let f = |c: f64| c + 1.0; Xy { x: f(r.r) } } }
impl Co { pub fn fl(&self) -> Rg<Sc> { Rg::<f64>::from(self) } pub fn by(&self) -> Rg<u8> { Rg::<u8>::from(self) } pub fn st(&self) -> String { let r = Rg::<u8>::from(self); format!("{}/{}", r.r, r.a) } }
#[test] fn co() { let c = Co { h: 4.6, a: 1.0 }; assert_eq!(c.fl(), Rg { r: 9.2, a: 1.0 }); assert_eq!(c.by(), Rg { r: 9, a: 1.0 }); assert_eq!(c.st(), "9/1"); assert_eq!(Xy::from(&c), Xy { x: 10.2 }); }
