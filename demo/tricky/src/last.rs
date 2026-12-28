//! A value is written back for the last time while it is being dropped, and a list in it grows then.
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq)] pub enum Step { Any, Jump(usize), Split(usize, usize), Text(String), Shared(Rc<u32>) }
#[derive(Debug, PartialEq)] pub struct Done { pub l: Vec<Step>, pub first: Option<usize>, pub names: Vec<String> }
pub struct Maker { l: Vec<Step>, names: Vec<String>, n: usize, max: Option<usize> }
impl Maker {
    pub fn new(max: Option<usize>) -> Maker { macro_rules! m { () => { Maker { l: Vec::new(), names: Vec::new(), n: 0, max } } } m!() }
    pub fn add(&mut self, s: Step) -> Result<(), String> { if let Some(m) = self.max { if self.l.len() >= m { return Err("too many".into()); } } self.l.push(s); Ok(()) }
    pub fn at(&self) -> usize { self.l.len() }
    pub fn set(&mut self, at: usize, to: usize) { match &mut self.l[at] { Step::Jump(x) => *x = to, Step::Split(_, y) => *y = to, _ => {} } }
    pub fn finish(self, more: String) -> Done { Done::new(self.l, self.names, more) }
}
impl Done { pub fn new(l: Vec<Step>, mut names: Vec<String>, more: String) -> Done { let first = first(&l); names.push(more); Done { l, first, names } } }
fn first(l: &[Step]) -> Option<usize> { let Some(&Step::Split(x, _)) = l.first() else { return None }; let mut at = x; loop { match l.get(at)? { Step::Any | Step::Jump(_) => at += 1, Step::Text(_) => return Some(at), _ => return None } } }
pub fn make(n: usize, r: &Rc<u32>) -> Result<Done, String> {
    let mut m = Maker::new(Some(40)); m.add(Step::Split(1, 0))?; for i in 0..n { let at = m.at(); m.add(Step::Jump(i))?; m.add(Step::Shared(r.clone()))?; m.set(at, i * 2); m.n += 1; m.names.push(format!("n{i}")); }
    m.add(Step::Text("end".into()))?; let k = m.at(); m.set(0, k); Ok(m.finish("last".into()))
}
pub fn drops(r: &Rc<u32>) -> usize { let mut m = Maker::new(None); for _ in 0..9 { m.l.push(Step::Shared(r.clone())); if let Some(Step::Shared(x)) = m.l.last_mut() { *x = r.clone(); } } let l = m.l.last().cloned(); m.l.push(Step::Any); m.l.push(Step::Any); Rc::strong_count(r) + l.iter().count() }
macro_rules! same { ($e:expr) => { $e } }
impl Maker { pub fn count(&self) -> usize { same!(self.l.len()) } }
/// Looked into, then more than there is room for, and nobody asks before it goes.
pub fn late(n: usize, r: &Rc<u32>) -> (usize, usize) {
    let mut m = Maker::new(None); for i in 0..4 { m.l.push(Step::Split(i, i)); m.names.push("a".into()); }
    let a = m.count(); let b = m.l.iter().map(|s| match s { Step::Split(x, y) => x + y, _ => 9 }).sum::<usize>(); if let Step::Split(x, _) = &mut m.l[1] { *x = 50; }
    for i in 0..n { m.l.push(Step::Jump(i)); m.l.push(Step::Shared(r.clone())); m.names.push(format!("{i}")); } (a, b)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_last() { let r = Rc::new(5); let d = make(6, &r).unwrap(); assert_eq!((d.l.len(), &d.l[0], &d.l[11], d.first, d.names.len(), Rc::strong_count(&r)), (14, &Step::Split(1, 14), &Step::Jump(10), None, 7, 7)); drop(d); assert_eq!(Rc::strong_count(&r), 1); assert_eq!(make(30, &r), Err("too many".into())); assert_eq!(Rc::strong_count(&r), 1); assert_eq!(drops(&r), 12); assert_eq!(Rc::strong_count(&r), 1); let d = make(0, &r).unwrap(); assert_eq!((d.first, d.l.len()), (Some(1), 2)); }
    #[test] fn t_late() { let r = Rc::new(1); assert_eq!(late(20, &r), (4, 12)); assert_eq!(Rc::strong_count(&r), 1); assert_eq!(late(0, &r), (4, 12)); }
}
