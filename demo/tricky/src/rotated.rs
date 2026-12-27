//! A tree that turns: nodes are taken out, swapped and put in again, as the treap of TheAlgorithms does it.
use std::mem;
#[derive(Clone, Copy)] enum Side { Left, Right }
impl Side { fn other(self) -> Side { match self { Side::Left => Side::Right, Side::Right => Side::Left } } }
struct Node<T> { v: T, l: Option<Box<Node<T>>>, r: Option<Box<Node<T>>> }
impl<T: std::fmt::Display> Node<T> {
    fn child(&mut self, s: Side) -> &mut Option<Box<Node<T>>> { match s { Side::Left => &mut self.l, Side::Right => &mut self.r } }
    fn moved(&mut self, s: Side) { let x = self.child(s.other()).take().unwrap(); *self.child(s) = Some(x); }
    fn lifted(&mut self, s: Side) { let mut x = self.child(s.other()).take().unwrap(); *self.child(s.other()) = x.child(s).take(); }
    fn swapped(&mut self, s: Side) { let mut x = self.child(s.other()).take().unwrap(); mem::swap(self, x.as_mut()); }
    fn both(&mut self, s: Side) { let mut x = self.child(s.other()).take().unwrap(); mem::swap(self, x.as_mut()); *self.child(s) = Some(x); }
    fn rotate(&mut self, s: Side) {
        if self.child(s.other()).is_none() { return; }
        let mut x = self.child(s.other()).take().unwrap();
        *self.child(s.other()) = x.child(s).take();
        mem::swap(self, x.as_mut());
        *self.child(s) = Some(x);
    }
    fn show(&self, n: usize) -> String { if n > 5 { return "...".into(); } let of = |x: &Option<Box<Node<T>>>| x.as_ref().map_or(String::from("-"), |x| x.show(n + 1)); format!("({} {}{})", self.v, of(&self.l), of(&self.r)) }
}
#[cfg(test)] mod tests { use super::*;
    fn n<T>(v: T, l: Option<Node<T>>, r: Option<Node<T>>) -> Node<T> { Node { v, l: l.map(Box::new), r: r.map(Box::new) } }
    fn new() -> Node<String> { let s = |s: &str| s.to_string(); n(s("a"), Some(n(s("b"), Some(n(s("c"), None, None)), Some(n(s("d"), None, None)))), Some(n(s("e"), None, None))) }
    #[test] fn t_turned() {
        let once = |f: fn(&mut Node<String>, Side)| { let mut x = new(); f(&mut x, Side::Right); x.show(0) };
        assert_eq!([once(Node::moved), once(Node::lifted), once(Node::swapped), once(Node::both), once(Node::rotate)], ["(a -(b (c --)(d --)))", "(a (d --)(e --))", "(b (c --)(d --))", "(b (c --)(a -(e --)))", "(b (c --)(a (d --)(e --)))"]);
        let mut x = new(); for _ in 0..3 { x.rotate(Side::Right); } for _ in 0..2 { x.rotate(Side::Left); } assert_eq!(x.show(0), "(a (b (c --)(d --))(e --))");
    }
}
