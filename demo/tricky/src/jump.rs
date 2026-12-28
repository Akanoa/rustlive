//! `l.push(self.add(..))`: the list is known before what is put into it, and that may write everything back.
#[derive(Debug, Clone, PartialEq)] pub enum Ins { Load(String), IfNot(usize), If(usize), End }
#[derive(Debug, Clone, PartialEq)] pub struct Span(pub u32);
#[derive(Debug, Default)] pub struct Chunk { l: Vec<(Ins, Vec<Span>)>, pub name: String }
macro_rules! keep { ($e:expr) => { $e } }
impl Chunk {
    pub fn add(&mut self, i: Ins, s: Option<Span>) -> u32 { let at = self.l.len(); let s = s.into_iter().collect(); self.l.push((i, s)); at as u32 }
    pub fn at(&mut self, i: usize) -> Option<&mut (Ins, Vec<Span>)> { keep!(self.l.get_mut(i)) } pub fn len(&self) -> usize { keep!(self.l.len()) }
}
#[derive(Debug)] pub enum Body { Short(Vec<usize>), Loop(usize) }
#[derive(Default)] pub struct Comp { pub chunk: Chunk, bodies: Vec<Body> }
pub struct Op { and: bool, l: Ex, r: Ex }
pub enum Ex { Name(&'static str), Two(Box<Op>, Span) }
impl Comp {
    pub fn ex(&mut self, e: Ex) {
        let (op, _) = match e { Ex::Name(n) => { self.chunk.add(Ins::Load(n.to_string()), Some(Span(n.len() as u32))); return; } Ex::Two(b, s) => (*b, s) };
        self.bodies.push(Body::Short(vec![])); self.ex(op.l);
        if let Some(Body::Short(l)) = self.bodies.last_mut() { l.push(self.chunk.add(if op.and { Ins::IfNot(0) } else { Ins::If(0) }, None) as usize); } else { unreachable!(); }
        self.ex(op.r); let end = self.chunk.len();
        if let Some(Body::Short(l)) = self.bodies.pop() { for i in l { match self.chunk.at(i) { Some((Ins::IfNot(to), _)) | Some((Ins::If(to), _)) => { *to = end; } _ => {} } } } else { unreachable!() }
    }
}
pub fn compile(e: Ex) -> Chunk { let mut c = Comp::default(); c.ex(e); c.chunk.add(Ins::End, None); c.chunk }
pub fn small(c: &mut Chunk) -> usize { c.add(Ins::Load("a".into()), Some(Span(1))); let at = c.add(Ins::IfNot(0), None) as usize; c.add(Ins::Load("b".into()), Some(Span(1))); let end = c.len(); if let Some((Ins::IfNot(to), _)) = c.at(at) { *to = end; } c.add(Ins::Load("c".into()), Some(Span(1))); c.len() }
pub fn small_own() -> Chunk { let mut c = Chunk { l: vec![], name: String::new() }; small(&mut c); c }
/// The list grows after somebody had a reference into it, with a call in between or not.
pub fn grows(n: usize) -> Chunk { let mut c = Chunk { l: vec![(Ins::End, vec![])], name: String::new() }; for i in 0..n { if let Some((x, s)) = c.at(i) { *x = Ins::If(i); s.push(Span(i as u32)); } c.l.push((Ins::Load(format!("n{i}")), vec![])); if let Some((_, s)) = c.at(i + 1) { s.push(Span(7)); } c.l.insert(0, (Ins::End, vec![Span(9)])); c.l.remove(0); } c }
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_jump() { let n = |s| Ex::Name(s); let two = |and, l, r| Ex::Two(Box::new(Op { and, l, r }), Span(0)); let c = compile(two(false, two(true, n("a"), n("b")), two(true, n("c"), two(false, n("d"), n("e")))));
        assert_eq!(c.l.iter().map(|x| match &x.0 { Ins::Load(s) => format!("{s}{}", x.1.len()), Ins::IfNot(n) => format!("!{n}"), Ins::If(n) => format!("?{n}"), Ins::End => "end".into() }).collect::<Vec<_>>().join(" "), "a1 !3 b1 ?9 c1 !9 d1 ?9 e1 end"); }
    #[test] fn t_small() { let mut c = Chunk::default(); assert_eq!(small(&mut c), 4); assert_eq!(c.l[1].0, Ins::IfNot(3)); }
    #[test] fn t_own() { assert_eq!(small_own().l[1].0, Ins::IfNot(3)); }
    #[test] fn t_grows() { let c = grows(6); assert_eq!(c.l.iter().map(|x| format!("{:?}{}", x.0, x.1.len())).collect::<Vec<_>>().join(" "), "If(0)1 If(1)2 If(2)2 If(3)2 If(4)2 If(5)2 Load(\"n5\")1"); }
}
