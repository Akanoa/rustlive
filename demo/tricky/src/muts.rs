//! What a function may give back as a `&mut`: whoever has it changes the real thing, never a copy.
#![allow(dead_code)]
use std::collections::BTreeMap;
#[derive(Default)] pub struct N { pub names: Vec<String>, pub m: BTreeMap<u8, String>, pub o: Option<String>, pub s: String, pub v: Vec<u8>, pub ll: Vec<Vec<u8>>, pub t: (String, u8), pub f: Vec<(String, u8)> }
impl N {
    pub fn a(&mut self) -> &mut String { &mut self.names[0] }
    pub fn b(&mut self) -> &mut String { self.names.last_mut().unwrap() }
    pub fn c(&mut self) -> &mut String { self.m.get_mut(&1).unwrap() }
    pub fn d(&mut self) -> Option<&mut String> { self.o.as_mut() }
    pub fn e(&mut self) -> &mut String { &mut self.s }
    pub fn f(&mut self) -> &mut u8 { &mut self.v[0] }
    pub fn g(&mut self) -> &mut Vec<u8> { &mut self.ll[0] }
    pub fn h(&mut self) -> &mut String { &mut self.t.0 }
    pub fn i(&mut self) -> &mut (String, u8) { &mut self.f[0] }
    pub fn j(&mut self) -> &mut String { self.names.push("n".to_string()); self.names.last_mut().unwrap() }
    pub fn k(&mut self) -> &mut u8 { self.v.push(1); self.v.last_mut().unwrap() }
    pub fn l(&mut self) -> &mut Vec<u8> { self.ll.push(vec![]); self.ll.last_mut().unwrap() }
    pub fn m(&mut self) -> &mut String { self.m.entry(1).or_default() }
    pub fn n(&mut self) -> &mut String { self.o.get_or_insert_with(String::new) }
    pub fn o(&mut self) -> &mut (String, u8) { self.f.push(("a".to_string(), 1)); self.f.last_mut().unwrap() }
    pub fn p(&mut self) -> &mut u8 { *self.v.get_mut(0).unwrap() += 1; &mut self.v[0] }
    pub fn q(&mut self) -> &mut String { self.s = "new".to_string(); &mut self.s }
    pub fn r(&mut self) -> std::slice::IterMut<'_, String> { self.names.push("r".to_string()); self.names.iter_mut() }
    pub fn s(&mut self) -> &mut [u8] { self.v.push(3); &mut self.v[..] }
    pub fn t(&mut self) -> &mut u8 { self.f.push(("t".to_string(), 1)); &mut self.f.last_mut().unwrap().1 }
}
#[derive(Debug, Clone, Copy, PartialEq)] pub enum Way { Up, Down }
#[derive(Debug, Clone, PartialEq)] pub struct In { pub n: u8, pub s: String }
pub struct Q { pub a: Option<String>, pub b: Option<u8>, pub c: Box<u8>, pub d: (u8, u8), pub e: [u8; 2], pub f: Way, pub g: In, pub h: std::path::PathBuf, pub i: Option<Box<In>>, pub j: &'static str, pub k: std::time::Duration, pub l: std::borrow::Cow<'static, str>, pub m: Vec<Way>, pub n: std::collections::VecDeque<u8>, pub o: Vec<Option<u8>>, pub p: Result<u8, String> }
impl Q {
    pub fn a(&mut self) -> &mut Option<String> { &mut self.a } pub fn b(&mut self) -> &mut Option<u8> { &mut self.b } pub fn c(&mut self) -> &mut Box<u8> { &mut self.c } pub fn d(&mut self) -> &mut (u8, u8) { &mut self.d }
    pub fn e(&mut self) -> &mut [u8; 2] { &mut self.e } pub fn f(&mut self) -> &mut Way { &mut self.f } pub fn g(&mut self) -> &mut In { &mut self.g } pub fn h(&mut self) -> &mut std::path::PathBuf { &mut self.h }
    pub fn i(&mut self) -> &mut Option<Box<In>> { &mut self.i } pub fn j(&mut self) -> &mut &'static str { &mut self.j } pub fn k(&mut self) -> &mut std::time::Duration { &mut self.k } pub fn l(&mut self) -> &mut std::borrow::Cow<'static, str> { &mut self.l }
    pub fn m(&mut self) -> &mut Way { &mut self.m[0] } pub fn n(&mut self) -> &mut std::collections::VecDeque<u8> { &mut self.n } pub fn o(&mut self) -> &mut Option<u8> { &mut self.o[0] } pub fn p(&mut self) -> &mut Result<u8, String> { &mut self.p }
    pub fn q(&mut self) -> Option<&mut Way> { self.m.push(Way::Up); self.m.last_mut() } pub fn r(&mut self) -> &mut In { self.g = In { n: 0, s: String::new() }; &mut self.g }
    pub fn s(&mut self) -> &mut In { self.i.as_mut().unwrap() } pub fn t(&mut self) -> &mut In { self.i.get_or_insert_with(|| Box::new(In { n: 0, s: String::new() })) }
}
pub fn first<T>(l: &mut Vec<T>) -> &mut T { &mut l[0] }
pub fn same<'a>(s: &'a mut String, t: &str) -> &'a mut String { s.push_str(t); s }
#[cfg(test)] mod more { use super::*;
    fn q() -> Q { Q { a: None, b: None, c: Box::new(1), d: (1, 2), e: [1, 2], f: Way::Up, g: In { n: 1, s: "s".into() }, h: "h".into(), i: None, j: "j", k: Default::default(), l: "l".into(), m: vec![Way::Up], n: [1].into(), o: vec![None], p: Ok(1) } }
    #[test] fn a() { let mut q = q(); *q.a() = Some("x".into()); assert_eq!(q.a.as_deref(), Some("x")); } #[test] fn b() { let mut q = q(); *q.b() = Some(1); assert_eq!(q.b, Some(1)); } #[test] fn c() { let mut q = q(); **q.c() = 3; assert_eq!(*q.c, 3); } #[test] fn d() { let mut q = q(); q.d().1 = 3; assert_eq!(q.d, (1, 3)); }
    #[test] fn e() { let mut q = q(); q.e()[1] = 3; assert_eq!(q.e, [1, 3]); } #[test] fn f() { let mut q = q(); *q.f() = Way::Down; assert_eq!(q.f, Way::Down); } #[test] fn g() { let mut q = q(); q.g().n = 3; q.g().s.push('+'); assert_eq!((q.g.n, q.g.s), (3, "s+".into())); } #[test] fn h() { let mut q = q(); q.h().push("x"); assert_eq!(q.h, std::path::Path::new("h/x")); }
    #[test] fn i() { let mut q = q(); *q.i() = Some(Box::new(q.g.clone())); assert!(q.i.is_some()); } #[test] fn j() { let mut q = q(); *q.j() = "k"; assert_eq!(q.j, "k"); } #[test] fn k() { let mut q = q(); *q.k() += std::time::Duration::from_secs(1); assert_eq!(q.k.as_secs(), 1); } #[test] fn l() { let mut q = q(); q.l().to_mut().push('+'); assert_eq!(q.l, "l+"); }
    #[test] fn m() { let mut q = q(); *q.m() = Way::Down; assert_eq!(q.m, [Way::Down]); } #[test] fn n() { let mut q = q(); q.n().push_back(2); assert_eq!(q.n, [1, 2]); } #[test] fn o() { let mut q = q(); *q.o() = Some(1); assert_eq!(q.o, [Some(1)]); } #[test] fn p() { let mut q = q(); *q.p() = Err("e".into()); assert!(q.p.is_err()); }
    #[test] fn q_() { let mut q = q(); *q.q().unwrap() = Way::Down; assert_eq!(q.m, [Way::Up, Way::Down]); } #[test] fn r() { let mut q = q(); q.r().n = 7; assert_eq!(q.g, In { n: 7, s: String::new() }); } #[test] fn s() { let mut q = q(); q.i = Some(Box::new(q.g.clone())); q.s().n = 5; assert_eq!(q.i.unwrap().n, 5); } #[test] fn t() { let mut q = q(); q.t().n = 5; assert_eq!(q.i.unwrap().n, 5); }
    #[test] fn first() { let mut l = vec![1u8, 2]; *super::first(&mut l) = 5; assert_eq!(l, [5, 2]); let mut l = vec!["a".to_string()]; super::first(&mut l).push('+'); assert_eq!(l, ["a+"]); let mut l = vec![vec![1u8]]; super::first(&mut l).push(2); assert_eq!(l, [[1, 2]]); let mut l = vec![In { n: 1, s: "".into() }]; super::first(&mut l).n = 4; assert_eq!(l[0].n, 4); let mut l = vec![Some(1)]; *super::first(&mut l) = None; assert_eq!(l, [None]); }
    #[test] fn same() { let mut s = String::from("a"); super::same(&mut s, "b").push('c'); assert_eq!(s, "abc"); }
}
#[cfg(test)] mod tests { use super::*;
    fn n() -> N { N { names: vec!["a".into()], m: [(1, "m".to_string())].into(), o: Some("o".into()), s: "s".into(), v: vec![1], ll: vec![vec![1]], t: ("t".into(), 1), f: vec![("f".into(), 1)] } }
    #[test] fn a() { let mut n = n(); n.a().push('+'); assert_eq!(n.names, ["a+"]); }
    #[test] fn b() { let mut n = n(); n.b().push('+'); assert_eq!(n.names, ["a+"]); }
    #[test] fn c() { let mut n = n(); n.c().push('+'); assert_eq!(n.m[&1], "m+"); }
    #[test] fn d() { let mut n = n(); n.d().unwrap().push('+'); assert_eq!(n.o.unwrap(), "o+"); }
    #[test] fn e() { let mut n = n(); n.e().push('+'); assert_eq!(n.s, "s+"); }
    #[test] fn f() { let mut n = n(); *n.f() += 1; assert_eq!(n.v, [2]); }
    #[test] fn g() { let mut n = n(); n.g().push(2); assert_eq!(n.ll, [[1, 2]]); }
    #[test] fn h() { let mut n = n(); n.h().push('+'); assert_eq!(n.t.0, "t+"); }
    #[test] fn i() { let mut n = n(); n.i().1 += 1; n.i().0.push('+'); assert_eq!(n.f, [("f+".to_string(), 2)]); }
    #[test] fn j() { let mut n = n(); n.j().push('+'); assert_eq!(n.names, ["a", "n+"]); }
    #[test] fn k() { let mut n = n(); *n.k() += 1; assert_eq!(n.v, [1, 2]); }
    #[test] fn l() { let mut n = n(); n.l().push(4); assert_eq!(n.ll, [vec![1], vec![4]]); }
    #[test] fn m() { let mut n = N::default(); n.m().push('+'); assert_eq!(n.m[&1], "+"); }
    #[test] fn n_() { let mut n = N::default(); n.n().push('+'); assert_eq!(n.o.unwrap(), "+"); }
    #[test] fn o() { let mut n = n(); n.o().1 += 1; assert_eq!(n.f[1].1, 2); }
    #[test] fn p() { let mut n = n(); *n.p() += 1; assert_eq!(n.v, [3]); }
    #[test] fn q() { let mut n = n(); n.q().push('+'); assert_eq!(n.s, "new+"); }
    #[test] fn r() { let mut n = n(); for s in n.r() { s.push('+'); } assert_eq!(n.names, ["a+", "r+"]); }
    #[test] fn s() { let mut n = n(); n.s()[1] += 1; assert_eq!(n.v, [1, 4]); }
    #[test] fn t() { let mut n = n(); *n.t() += 1; assert_eq!(n.f[1].1, 2); }
}
