//! What has a `&mut` in it is moved and never copied, whatever it is in: a struct, an enum, a tuple, a list, or a `T`.
use std::collections::HashMap;
#[derive(Debug, PartialEq, Clone, Copy, Default)] pub struct Dot { pub x: i32, pub y: i32 }
#[derive(Debug, PartialEq, Clone, Copy)] pub struct Pair<A, B> { pub a: A, pub b: B }
pub struct Cursor<'a> { pub at: &'a mut Dot, pub n: usize }
pub struct Many<'a> { pub l: Vec<&'a mut Dot>, pub one: Option<&'a mut Dot>, pub t: (u8, &'a mut Dot) }
pub enum Slot<'a> { Has(&'a mut Dot), Two { l: &'a mut Dot, r: &'a mut Dot }, No }
impl<A, B> Pair<A, B> { pub fn first(self) -> A { self.a } pub fn swap(self) -> Pair<B, A> { Pair { a: self.b, b: self.a } } pub fn both(self) -> (A, B) { (self.a, self.b) } }
impl<'a> Cursor<'a> { pub fn give(self) -> &'a mut Dot { self.at } pub fn again(&mut self) -> &mut Dot { self.at } pub fn bump(&mut self) -> usize { self.at.x += 1; self.n += 1; self.n } pub fn to(&mut self, d: &'a mut Dot) -> &'a mut Dot { std::mem::replace(&mut self.at, d) } }
pub fn first<T>(p: (T, T)) -> T { p.0 }
pub fn second<T>(p: (T, T)) -> T { let q = p; let r = q.1; r }
pub fn pick<T>(l: Vec<T>, i: usize) -> Option<T> { l.into_iter().nth(i) }
pub fn same<T: Copy>(p: (T, T)) -> (T, T) { let mut q = p; q.0 = p.1; (q.0, p.0) }
pub fn add(d: &mut Dot, n: i32) { d.x += n; }
pub fn g1(l: &mut [Dot; 2]) { let [a, b] = l; let r = first((a, b)); r.x = 9; }
pub fn g2(l: &mut [Dot; 2]) { let [a, b] = l; let r = second((a, b)); r.x = 9; }
pub fn g3(l: &mut [Dot; 2]) { let r = pick(l.iter_mut().collect(), 1).unwrap(); r.x = 9; }
pub fn g4(l: &mut [Dot; 2]) { let [a, b] = l; let p = Pair { a, b }; let p = p.swap(); let r = p.first(); r.x = 9; }
pub fn g5(l: &mut [Dot; 2]) { let [a, b] = l; let (x, y) = Pair { a, b }.both(); x.x = 8; y.x = 9; std::mem::swap(x, y); }
pub fn g6(l: &mut [Dot; 2]) -> (Dot, Dot) { let mut r = same((l[0], l[1])); r.0.x = 100; r }
pub fn c1(l: &mut [Dot; 2]) -> usize { let [a, b] = l; let mut c = Cursor { at: a, n: 0 }; c.bump(); c.again().x += 10; add(c.at, 100); let o = c.to(b); o.y = 7; c.bump(); let n = c.n; let r = c.give(); r.y = 8; n }
pub fn c2(l: &mut [Dot; 2]) { let [a, b] = l; let mut m = Many { l: vec![], one: None, t: (1, a) }; m.t.1.x += 1; m.l.push(b); m.l[0].x += 1; add(m.l[0], 5); for d in m.l.iter_mut() { d.y += 1; } for d in m.l { d.y += 1; } let t = m.t; t.1.y = 5; }
pub fn c3(l: &mut [Dot; 2]) { let [a, b] = l; let mut m = Many { l: vec![], one: Some(a), t: (1, b) }; if let Some(d) = &mut m.one { d.x += 1; } if let Some(d) = m.one.as_mut() { d.x += 1; } if let Some(d) = m.one.as_deref_mut() { d.x += 1; } let o = m.one.take(); if let Some(d) = o { d.x += 1; } m.one = Some(m.t.1); m.one.unwrap().x = 50; }
pub fn c4(l: &mut [Dot; 2], k: u8) { let [a, b] = l; let s = match k { 0 => Slot::Has(a), 1 => Slot::Two { l: a, r: b }, _ => Slot::No }; let s = s; match s { Slot::Has(d) => d.x = 20, Slot::Two { l, r } => { let (p, q) = (r, l); p.x = 21; q.x = 22; } Slot::No => {} } }
pub fn c5(l: &mut [Dot; 2]) { let [a, b] = l; let big = if a.x > b.x { a } else { b }; big.x = -1; }
pub fn c6(l: &mut [Dot; 2]) { let mut at = HashMap::new(); for (i, d) in l.iter_mut().enumerate() { at.insert(i, d); } at.get_mut(&1).unwrap().x = 30; let d = at.remove(&0).unwrap(); d.x = 31; }
pub fn c7(l: &mut [Dot; 2]) { let [a, b] = l; let f = |d: &mut Dot| d.x += 1; f(a); f(b); let mut g = || { a.x += 1; b.x += 1; }; g(); g(); let t = (a, b); let mut h = move || { t.0.x += 1; t.1.x += 2; }; h(); }
pub fn c8(l: &mut [Dot; 2]) { let mut it = l.iter_mut(); let (a, b) = (it.next().unwrap(), it.next().unwrap()); let all = [a, b]; for (i, d) in all.into_iter().enumerate() { d.x = i as i32; } }
pub fn c9(l: &mut [Dot; 2]) -> i32 { let mut best: Option<(usize, &mut Dot)> = None; for (i, d) in l.iter_mut().enumerate() { let better = match &best { Some((_, b)) => d.x > b.x, None => true }; if better { best = Some((i, d)); } } let Some((i, d)) = best else { return -1 }; d.x = 77; i as i32 }
pub fn d1(l: &mut [Dot; 2]) { let r = &mut l[0]; let c = *r; r.x = 5; let mut e = c; e.x = 6; l[1] = c; }
pub fn d2(l: &mut Vec<[i32; 2]>) { let a = l[0]; l[0][0] = 9; l.push(a); let last = l.last_mut().unwrap(); let b = *last; last[1] = 3; l.push(b); }
pub fn d3(l: &mut [(i32, Dot); 2]) { let (n, d) = &mut l[0]; *n += 1; d.x += 1; let (m, e) = l[1]; l[1].1.x = 40; l[0].1.y = e.x + m; let p = &mut l[1]; let q = p.1; p.1.y = 41; l[0].1.x = q.y; }
#[cfg(test)] mod tests { use super::*;
  fn two() -> [Dot; 2] { [Dot { x: 1, y: 2 }, Dot { x: 3, y: 4 }] }
  macro_rules! t { ($($f:ident $(($($a:expr),*))? = $w:expr;)*) => { $(#[test] fn $f() { let mut l = two(); super::$f(&mut l $($(, $a)*)?); assert_eq!(l.map(|d| (d.x, d.y)), $w); })* } }
  t! { g1 = [(9, 2), (3, 4)]; g2 = [(1, 2), (9, 4)]; g3 = [(1, 2), (9, 4)]; g4 = [(1, 2), (9, 4)]; g5 = [(9, 4), (8, 2)]; g6 = [(1, 2), (3, 4)]; c1 = [(112, 7), (4, 8)]; c2 = [(2, 5), (9, 6)]; c3 = [(5, 2), (50, 4)]; c5 = [(1, 2), (-1, 4)]; c6 = [(31, 2), (30, 4)]; c7 = [(5, 2), (8, 4)]; c8 = [(0, 2), (1, 4)]; c9 = [(1, 2), (77, 4)]; d1 = [(5, 2), (1, 2)]; }
  #[test] fn c4() { let mut l = two(); super::c4(&mut l, 0); super::c4(&mut l, 1); assert_eq!(l.map(|d| d.x), [22, 21]); }
  #[test] fn g6r() { let mut l = two(); assert_eq!(super::g6(&mut l).0.x, 100); assert_eq!(super::g6(&mut l).1, l[0]); }
  #[test] fn d2() { let mut l = vec![[1, 2]]; super::d2(&mut l); assert_eq!(l, [[9, 2], [1, 3], [1, 2]]); }
  #[test] fn d3() { let mut l = [(1, Dot { x: 1, y: 2 }), (5, Dot { x: 3, y: 4 })]; super::d3(&mut l); assert_eq!(l, [(2, Dot { x: 4, y: 8 }), (5, Dot { x: 40, y: 41 })]); }
}
/// `+=` for a text, wherever it is.
pub mod texts {
  pub struct Log { pub out: String, pub l: Vec<String>, pub b: Box<String>, pub o: Option<String>, pub t: (String, u8) }
  pub fn logs(g: &mut Log, x: &String) { g.out += "a"; g.out += x; g.out += &x[1..]; g.l[0] += "b"; *g.b += "c"; *g.l.last_mut().unwrap() += &format!("{}", 5); if let Some(s) = &mut g.o { *s += "d"; } g.t.0 += "e"; for s in &mut g.l { *s += "!"; } let r = &mut g.out; *r += "z"; let mut own = Log { out: String::new(), l: vec![], b: Box::new(String::new()), o: None, t: (String::new(), 0) }; own.out += "q"; *own.b += "r"; own.t.0 += "s"; g.out += &own.out; g.out += &own.b; g.out += &own.t.0; }
  pub fn cell(c: &std::cell::RefCell<String>, m: &std::sync::Mutex<String>) { *c.borrow_mut() += "1"; *m.lock().unwrap() += "2"; let mut g = m.lock().unwrap(); *g += "3"; }
  #[cfg(test)] mod tests { use super::*; #[test] fn all() { let mut g = Log { out: "o".into(), l: vec!["l".into(), "m".into()], b: Box::new("b".into()), o: Some("o".into()), t: ("t".into(), 1) }; logs(&mut g, &"xy".to_string()); assert_eq!((&*g.out, &g.l[..], &**g.b, g.o.as_deref(), &*g.t.0), ("oaxyyzqrs", &["lb!".to_string(), "m5!".to_string()][..], "bc", Some("od"), "te"));
   let c = std::cell::RefCell::new("c".to_string()); let m = std::sync::Mutex::new("m".to_string()); cell(&c, &m); assert_eq!((&**c.borrow(), &**m.lock().unwrap()), ("c1", "m23")); } }
}
