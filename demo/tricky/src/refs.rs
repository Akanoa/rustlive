//! What a function gives back that points into its argument, and stays compiled: because it returns a
//! `&mut` to a number, or uses a macro of ours. What is written there has to be seen by everybody, for a
//! value from compiled code as well as for one that the interpreter has made.
#[derive(Clone, Debug, PartialEq)] pub struct Pos { pub n: u32, pub on: bool, pub l: Vec<u32>, pub s: String }
impl Pos { pub fn n(&mut self) -> &mut u32 { &mut self.n } pub fn at(&mut self, i: usize) -> Option<&mut u32> { self.l.get_mut(i) } pub fn on(&mut self) -> &mut bool { &mut self.on } pub fn new() -> Pos { Pos { n: 1, on: false, l: vec![1, 2, 3], s: "a".into() } } }
pub fn change(p: &mut Pos) -> (u32, u32, bool, u32) { let a = p.n + p.l[1]; *p.n() += 5; let b = p.n; *p.on() = true; if let Some(x) = p.at(1) { *x = 9; } p.s.push('b'); let r = p.n(); *r *= 2; (a, b, p.on, p.n + p.l[1]) }

pub fn own() -> (u32, u32, bool, u32, Pos) { let mut p = Pos { n: 1, on: false, l: vec![1, 2, 3], s: "a".into() }; let q = change(&mut p); *p.n() += 1; let k = p.l.len() as u32; if let Some(x) = p.at(0) { *x += k; } let (a, b, c, d) = q; (a, b, c, d, p) }
macro_rules! plain { ($e:expr) => { $e } }
#[derive(Clone, Debug, PartialEq)] pub struct Box2 { pub a: Pos, pub p: (u32, i64), pub o: Option<u32>, pub f: [f64; 2], pub c: char }
impl Box2 {
    pub fn new() -> Box2 { plain!(Box2 { a: Pos::new(), p: (1, 2), o: Some(3), f: [0.5, 1.5], c: 'x' }) }
    pub fn text(&mut self) -> &mut Pos { plain!(&mut self.a) } pub fn list(&mut self) -> &mut Vec<u32> { plain!(&mut self.a.l) }
    pub fn pair(&mut self) -> &mut (u32, i64) { plain!(&mut self.p) } pub fn opt(&mut self) -> &mut Option<u32> { plain!(&mut self.o) } pub fn both(&mut self) -> (&mut u32, &mut char) { plain!((&mut self.p.0, &mut self.c)) }
    pub fn fl(&mut self, i: usize) -> &mut f64 { plain!(&mut self.f[i]) } pub fn pick<'a>(&'a mut self, o: &'a mut Pos, mine: bool) -> &'a mut u32 { plain!(if mine { &mut self.p.0 } else { &mut o.n }) }
}
pub fn many(b: &mut Box2) -> Vec<String> {
    let mut l = vec![]; let mut say = |b: &Box2| l.push(format!("{b:?}"));
    b.text().s.push('t'); b.text().n += 1; b.a.l.push(7); say(b);
    for x in b.list() { *x += 1; } b.list()[0] = 50; b.list().push(60); b.list()[1] *= 2; say(b);
    b.pair().0 += 10; b.pair().1 -= 10; let n = b.p.0; *b.pair() = (n + 1, b.p.1); say(b);
    *b.opt() = b.o.map(|x| x + 1); if let Some(x) = b.opt() { *x *= 3; } let t = b.opt().take(); b.opt().get_or_insert(100); say(b);
    { let (x, c) = b.both(); *x += 1000; *c = 'y'; } *b.fl(1) *= 4.0; *b.fl(0) = b.f[1] + 1.0; say(b);
    let mut o = Pos::new(); o.s.push('o'); { let r = b.pick(&mut o, false); *r += 41; } *b.pick(&mut o, true) = o.n; { let r = b.text(); r.l.clear(); *r.n() = 77; r.s.push('!'); } say(b);
    l.push(format!("{t:?} {o:?}")); l
}
pub fn own_many() -> Vec<String> { let mut b = Box2 { a: Pos { n: 1, on: false, l: vec![1, 2, 3], s: "a".into() }, p: (1, 2), o: Some(3), f: [0.5, 1.5], c: 'x' }; let mut l = many(&mut b); b.list().iter_mut().for_each(|x| *x = 0); *b.opt() = None; l.push(format!("{b:?}")); l }
fn own2() -> Box2 { Box2 { a: Pos { n: 1, on: false, l: vec![1, 2, 3], s: "a".into() }, p: (1, 2), o: Some(3), f: [0.5, 1.5], c: 'x' } }
pub fn a1() -> Vec<u32> { let mut b = own2(); b.list()[0] = 50; b.a.l.clone() }
pub fn a2() -> Vec<u32> { let mut b = own2(); b.list().push(6); b.a.l.clone() }
pub fn a3() -> Vec<u32> { let mut b = own2(); b.list().push(6); b.list().push(7); b.a.l.clone() }
pub fn a4() -> Vec<u32> { let mut b = own2(); b.text().n += 1; b.list().push(7); b.a.l.clone() }
pub fn a5() -> Vec<u32> { let mut b = own2(); b.a.l.push(4); b.list().push(7); b.a.l.clone() }
pub fn a6() -> Vec<u32> { let mut b = own2(); for x in b.list() { *x += 1; } b.list().push(7); b.a.l.clone() }
pub fn a7() -> Vec<u32> { let mut b = own2(); for x in b.list() { *x += 1; } b.list()[0] = 7; b.a.l.clone() }
pub fn a8() -> Vec<u32> { let mut b = own2(); b.list()[2] = 9; b.list()[0] = 7; b.a.l.clone() }
pub fn b1() -> Vec<u32> { let mut b = own2(); b.text().n += 1; b.a.l.push(4); b.list()[0] = 7; b.a.l.clone() }
pub fn b2() -> Vec<u32> { let mut b = own2(); b.list()[0] = 7; b.a.l.push(4); b.list()[1] = 8; b.a.l.clone() }
pub fn b3() -> Vec<u32> { let mut b = own2(); b.text().s.push('t'); b.list()[1] = 8; b.a.l.clone() }
pub fn b4() -> Vec<u32> { let mut b = own2(); b.text().n += 1; b.a.l.push(4); for x in b.list() { *x += 1; } b.a.l.clone() }
pub fn b5() -> Vec<u32> { let mut b = own2(); b.text().n += 1; b.a.l.push(4); b.list().push(7); b.a.l.clone() }
pub fn b6() -> Vec<u32> { let mut b = own2(); b.text().n += 1; b.a.l.push(4); for x in b.list() { *x += 1; } b.list()[0] = 7; b.a.l.clone() }
fn c1_(b: &mut Box2) { b.list()[1] = 8; b.list()[0] = 7; }
pub fn c1() -> Vec<u32> { let mut b = own2(); c1_(&mut b); b.a.l.clone() }
fn c2_(b: &mut Box2) { let s = format!("{b:?}"); b.list()[0] = s.len() as u32; }
pub fn c2() -> Vec<u32> { let mut b = own2(); c2_(&mut b); b.a.l.clone() }
fn c3_(b: &mut Box2) { b.text().n += 1; let s = format!("{b:?}"); b.list()[0] = s.len() as u32; }
pub fn c3() -> Vec<u32> { let mut b = own2(); c3_(&mut b); b.a.l.clone() }
fn c4_(b: &mut Box2) { b.text().n += 1; let s = format!("{b:?}"); for x in b.list() { *x += 1; } b.list()[0] = s.len() as u32; }
pub fn c4() -> Vec<u32> { let mut b = own2(); c4_(&mut b); b.a.l.clone() }
fn c5_(b: &mut Box2) { let mut l = vec![]; let mut say = |b: &Box2| l.push(b.a.n); b.text().n += 1; say(b); b.list()[0] = 7; say(b); b.list().push(l[0]); }
pub fn c5() -> Vec<u32> { let mut b = own2(); c5_(&mut b); b.a.l.clone() }
fn c6_(b: &mut Box2) { let mut l = vec![]; let mut say = |b: &Box2| l.push(b.a.l.len()); b.text().n += 1; say(b); b.list()[0] = 7; say(b); b.list().push(l[0] as u32); }
pub fn c6() -> Vec<u32> { let mut b = own2(); c6_(&mut b); b.a.l.clone() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_nums() { let w = (3, 6, true, 21, Pos { n: 13, on: true, l: vec![4, 9, 3], s: "ab".into() }); assert_eq!(own(), w); }     #[test] fn t_many() { let mut b = Box2::new(); let l = many(&mut b); assert_eq!(l[..], WANT[..7]); assert_eq!(format!("{b:?}"), WANT[5]); assert_eq!(own_many()[..], WANT[..]); }
    const WANT: [&str; 8] = ["Box2 { a: Pos { n: 2, on: false, l: [1, 2, 3, 7], s: \"at\" }, p: (1, 2), o: Some(3), f: [0.5, 1.5], c: 'x' }", "Box2 { a: Pos { n: 2, on: false, l: [50, 6, 4, 8, 60], s: \"at\" }, p: (1, 2), o: Some(3), f: [0.5, 1.5], c: 'x' }", "Box2 { a: Pos { n: 2, on: false, l: [50, 6, 4, 8, 60], s: \"at\" }, p: (12, -8), o: Some(3), f: [0.5, 1.5], c: 'x' }", "Box2 { a: Pos { n: 2, on: false, l: [50, 6, 4, 8, 60], s: \"at\" }, p: (12, -8), o: Some(100), f: [0.5, 1.5], c: 'x' }", "Box2 { a: Pos { n: 2, on: false, l: [50, 6, 4, 8, 60], s: \"at\" }, p: (1012, -8), o: Some(100), f: [7.0, 6.0], c: 'y' }", "Box2 { a: Pos { n: 77, on: false, l: [], s: \"at!\" }, p: (42, -8), o: Some(100), f: [7.0, 6.0], c: 'y' }", "Some(12) Pos { n: 42, on: false, l: [1, 2, 3], s: \"ao\" }", "Box2 { a: Pos { n: 77, on: false, l: [], s: \"at!\" }, p: (42, -8), o: None, f: [7.0, 6.0], c: 'y' }"];
    #[test] fn a1() { assert_eq!(super::a1(), [50, 2, 3]); } #[test] fn a2() { assert_eq!(super::a2(), [1, 2, 3, 6]); } #[test] fn a3() { assert_eq!(super::a3(), [1, 2, 3, 6, 7]); } #[test] fn a4() { assert_eq!(super::a4(), [1, 2, 3, 7]); }
    #[test] fn a5() { assert_eq!(super::a5(), [1, 2, 3, 4, 7]); } #[test] fn a6() { assert_eq!(super::a6(), [2, 3, 4, 7]); } #[test] fn a7() { assert_eq!(super::a7(), [7, 3, 4]); } #[test] fn a8() { assert_eq!(super::a8(), [7, 2, 9]); }
    #[test] fn b1() { assert_eq!(super::b1(), [7, 2, 3, 4]); }
    #[test] fn b2() { assert_eq!(super::b2(), [7, 8, 3, 4]); }
    #[test] fn b3() { assert_eq!(super::b3(), [1, 8, 3]); }
    #[test] fn b4() { assert_eq!(super::b4(), [2, 3, 4, 5]); }
    #[test] fn b5() { assert_eq!(super::b5(), [1, 2, 3, 4, 7]); }
    #[test] fn b6() { assert_eq!(super::b6(), [7, 3, 4, 5]); }
    #[test] fn c1() { assert_eq!(super::c1(), [7, 8, 3]); }
    #[test] fn c2() { assert_eq!(super::c2(), [103, 2, 3]); }
    #[test] fn c3() { assert_eq!(super::c3(), [103, 2, 3]); }
    #[test] fn c4() { assert_eq!(super::c4(), [103, 3, 4]); }
    #[test] fn c5() { assert_eq!(super::c5(), [7, 2, 3, 2]); }
    #[test] fn c6() { assert_eq!(super::c6(), [7, 2, 3, 3]); }
}
