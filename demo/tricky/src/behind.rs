use std::borrow::Cow;
use std::sync::Arc;
// Parts of what a `Box` holds, and of what is in a list.
pub struct R1 { pub d: Option<Cow<'static, str>>, pub n: usize }
pub struct R2 { pub d: Option<String>, pub s: Option<Arc<dyn std::error::Error + Send + Sync>> }
pub struct R3 { pub d: Option<String>, pub n: usize }
pub struct A { pub r: R1 }
pub struct B { pub r: Box<R1> }
pub struct C { pub r: R2 }
pub struct D { pub r: Box<R3> }
pub fn a(x: &mut A) { x.r.d = Some(Cow::Borrowed("a")); }
pub fn b(x: &mut B) { x.r.d = Some(Cow::Borrowed("a")); }
pub fn c(x: &mut C) { x.r.d = Some("a".to_string()); }
pub fn d(x: &mut D) { x.r.d = Some("a".to_string()); }
pub fn e(x: &mut D) { x.r.n = 2; x.r.d = Some("a".to_string()); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ta() { let mut x = A { r: R1 { d: None, n: 0 } }; a(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn tb() { let mut x = B { r: Box::new(R1 { d: None, n: 0 }) }; b(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn tc() { let mut x = C { r: R2 { d: None, s: None } }; c(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn td() { let mut x = D { r: Box::new(R3 { d: None, n: 0 }) }; d(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); }
    #[test] fn te() { let mut x = D { r: Box::new(R3 { d: None, n: 0 }) }; e(&mut x); assert_eq!(x.r.d.as_deref(), Some("a")); assert_eq!(x.r.n, 2); }
}
#[derive(Clone, Debug, PartialEq)] pub enum St<'a> { B(&'a str), O(Arc<str>) }
#[derive(Clone, Debug, PartialEq)] pub enum Kd<'a> { P(u8), T(St<'a>) }
#[derive(Clone, Debug, PartialEq)] pub struct Nd<'a> { pub k: Kd<'a>, pub r: std::ops::Range<usize> }
pub fn m1<'a>(n: &mut Nd<'a>, s: &'a str) { let t = match &mut n.k { Kd::T(t) => t, _ => unreachable!() }; *t = St::B(s); }
pub fn m2<'a>(l: &mut Vec<Nd<'a>>, s: &'a str) { let n = l.last_mut().unwrap(); let t = match &mut n.k { Kd::T(t) => t, _ => unreachable!() }; *t = St::B(s); }
pub fn m3<'a>(l: &mut Vec<Nd<'a>>, s: &'a str) { let n = &mut l.last_mut().unwrap(); let t = match &mut n.k { Kd::T(t) => t, _ => unreachable!() }; *t = St::B(s); }
pub fn m4<'a>(l: &mut Vec<Nd<'a>>, s: &'a str) { let n = &mut l.last_mut().unwrap(); if let Kd::T(t) = &mut n.k { *t = St::O(s.into()); } }
pub fn m5<'a>(l: &mut Vec<Nd<'a>>, _s: &'a str) { let n = &mut l.last_mut().unwrap(); n.r = 5..6; }
pub fn m6<'a>(l: &mut Vec<Nd<'a>>, _s: &'a str) { let n = l.last_mut().unwrap(); n.r.end = 9; n.r.start += 2; }
#[cfg(test)]
mod more {
    use super::*;
    fn l<'a>() -> Vec<Nd<'a>> { vec![Nd { k: Kd::P(1), r: 0..1 }, Nd { k: Kd::T(St::B("x")), r: 1..2 }] }
    #[test] fn a1() { let mut x = l(); m1(&mut x[1], "y"); assert_eq!(x[1].k, Kd::T(St::B("y"))); }
    #[test] fn a2() { let mut x = l(); m2(&mut x, "y"); assert_eq!(x[1].k, Kd::T(St::B("y"))); }
    #[test] fn a3() { let mut x = l(); m3(&mut x, "y"); assert_eq!(x[1].k, Kd::T(St::B("y"))); }
    #[test] fn a4() { let mut x = l(); m4(&mut x, "y"); assert_eq!(x[1].k, Kd::T(St::O("y".into()))); }
    #[test] fn a5() { let mut x = l(); m5(&mut x, "y"); assert_eq!(x[1].r, 5..6); }
    #[test] fn a6() { let mut x = l(); m6(&mut x, "y"); assert_eq!(x[1].r, 3..9); }
}
pub fn mk(s: &str) -> St<'static> { St::O(s.into()) }
pub fn n1<'a>(n: &mut Nd<'a>, s: &'a str) { let t = match &mut n.k { Kd::T(t) => t, _ => unreachable!() }; *t = mk(s); }
pub fn n2<'a>(n: &mut St<'a>, s: &'a str) { *n = mk(s); }
pub fn n3<'a>(n: &mut Kd<'a>, s: &'a str) { if let Kd::T(t) = n { *t = mk(s); } }
pub fn n4<'a>(n: &mut Nd<'a>, s: &'a str) { n.k = Kd::T(mk(s)); }
#[cfg(test)]
mod made {
    use super::*;
    fn l<'a>() -> Vec<Nd<'a>> { vec![Nd { k: Kd::P(1), r: 0..1 }, Nd { k: Kd::T(St::B("x")), r: 1..2 }] }
    #[test] fn b1() { let mut x = l(); n1(&mut x[1], "y"); assert_eq!(x[1].k, Kd::T(St::O("y".into()))); }
    #[test] fn b2() { let mut x = St::B("a"); n2(&mut x, "y"); assert_eq!(x, St::O("y".into())); n2(&mut x, "z"); assert_eq!(x, St::O("z".into())); }
    #[test] fn b3() { let mut x = l(); n3(&mut x[1].k, "y"); assert_eq!(x[1].k, Kd::T(St::O("y".into()))); }
    #[test] fn b4() { let mut x = l(); n4(&mut x[1], "y"); assert_eq!(x[1].k, Kd::T(St::O("y".into()))); }
}
pub struct Cx<'a> { pub l: Vec<Nd<'a>>, pub after: Vec<Cow<'a, str>> }
impl<'a> Cx<'a> { pub fn merge(&mut self) { let n = &mut self.l.last_mut().unwrap(); let t = match &mut n.k { Kd::T(t) => t, _ => unreachable!() }; *t = mk(&self.after.join("+")); } pub fn merge2(&mut self) { let n = self.l.last_mut().unwrap(); if let Kd::T(t) = &mut n.k { *t = mk("q"); } } pub fn joined(&self) -> String { self.after.join("+") } }
#[cfg(test)]
mod cx {
    use super::*;
    fn l<'a>() -> Cx<'a> { Cx { l: vec![Nd { k: Kd::P(1), r: 0..1 }, Nd { k: Kd::T(St::B("x")), r: 1..2 }], after: vec!["a".into(), "b".into()] } }
    #[test] fn c1() { let mut x = l(); x.merge(); assert_eq!(x.l[1].k, Kd::T(St::O("a+b".into()))); }
    #[test] fn c2() { let mut x = l(); x.merge2(); assert_eq!(x.l[1].k, Kd::T(St::O("q".into()))); }
    #[test] fn c3() { assert_eq!(l().joined(), "a+b"); }
}
