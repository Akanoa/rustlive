//! A list whose elements have an order of their own is sorted, right after something was put into it.
use std::cell::RefCell; use std::cmp::Ordering; use std::collections::BTreeSet;
#[derive(Debug, Clone)] pub struct Group(RefCell<BTreeSet<u32>>);
impl Group { fn of(b: u32) -> Group { Group(RefCell::new(BTreeSet::from([b]))) } }
impl Ord for Group { fn cmp(&self, o: &Group) -> Ordering { o.0.borrow().len().cmp(&self.0.borrow().len()) } }
impl PartialOrd for Group { fn partial_cmp(&self, o: &Group) -> Option<Ordering> { Some(self.cmp(o)) } }
impl PartialEq for Group { fn eq(&self, o: &Group) -> bool { *self.0.borrow() == *o.0.borrow() } } impl Eq for Group {}
pub struct S { next: Option<Vec<Group>> }
fn look(g: &Group) -> usize { macro_rules! m { () => { g.0.borrow().len() } } m!() }
fn size(g: &[Group]) -> usize { macro_rules! m { () => { g.len() } } m!() }
impl S {
    pub fn a(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h; h = g; h.push(Group::of(9)); h.sort(); return h.len(); } 0 }
    pub fn b(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.push(Group::of(9)); h.sort(); return h.len(); } 0 }
    pub fn c(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h; h = g; h.push(Group::of(9)); return look(&h[0]) + look(&h[1]); } 0 }
    pub fn d(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h; h = g; h.push(Group::of(9)); return size(&h); } 0 }
    pub fn e(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h; h = g; return look(&h[0]); } 0 }
    pub fn f(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.push(Group::of(9)); return size(&h); } 0 }
    pub fn g(&mut self) -> usize { if let Some(g) = self.next.take() { let h; h = g; return size(&h); } 0 }
    pub fn i(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.push(Group::of(9)); let o = h[0].cmp(&h[1]); return h.len() + (o as i8 + 1) as usize; } 0 }
    pub fn j(&mut self) -> usize { if let Some(g) = self.next.take() { let h = g; let o = h[0].cmp(&h[0]); return h.len() + (o as i8 + 1) as usize; } 0 }
    pub fn k(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.sort(); return h.len(); } 0 }
    pub fn l(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.push(Group::of(9)); h.sort_by(|a, b| a.cmp(b)); return h.len(); } 0 }
    pub fn m(&mut self) -> usize { if let Some(g) = self.next.take() { let mut h = g; h.push(Group::of(9)); h.sort_by_key(|a| look(a)); return h.len(); } 0 }
    pub fn h(&mut self) -> usize { if let Some(g) = self.next.take() { return size(&g); } 0 }
}
#[cfg(test)] mod tests { use super::*;
    fn s() -> S { S { next: Some(vec![Group(RefCell::new(BTreeSet::from([1, 2, 3])))]) } }
    fn t(f: fn(&mut S) -> usize, n: usize) { let mut x = s(); assert_eq!(f(&mut x), n); assert!(x.next.is_none(), "still there"); }
    #[test] fn a() { t(S::a, 2) } #[test] fn b() { t(S::b, 2) } #[test] fn c() { t(S::c, 4) } #[test] fn d() { t(S::d, 2) } #[test] fn e() { t(S::e, 3) } #[test] fn f() { t(S::f, 2) } #[test] fn g() { t(S::g, 1) } #[test] fn i() { t(S::i, 2) } #[test] fn j() { t(S::j, 2) } #[test] fn k() { t(S::k, 1) } #[test] fn l() { t(S::l, 2) } #[test] fn m() { t(S::m, 2) } #[test] fn h() { t(S::h, 1) }
}
