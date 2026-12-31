//! Who has what: values that are dropped when something else takes their place, lists whose
//! nodes own the next one, references to values that are kept in an `Option`.
use std::collections::{BTreeMap, HashMap, VecDeque}; use std::rc::Rc; use std::cell::RefCell;

type Log = Rc<RefCell<Vec<u8>>>;
/// Says when it goes.
pub struct Loud(u8, Log); impl Drop for Loud { fn drop(&mut self) { self.1.borrow_mut().push(self.0); } }
pub struct Hold { one: Option<Loud>, l: Vec<Loud>, q: VecDeque<Loud>, m: BTreeMap<u8, Loud>, b: Box<Loud>, log: Log }
impl Hold {
    fn say(&self, n: u8) { self.log.borrow_mut().push(n); }
    pub fn unset(&mut self) { self.one = None; self.say(100); }
    pub fn first(&mut self, x: Loud) { self.l[0] = x; self.say(100); }
    pub fn front(&mut self) { self.q.pop_front(); self.say(100); let x = self.q.pop_front(); self.say(101); drop(x); self.say(102); }
    pub fn cut(&mut self) { self.l.truncate(1); self.say(100); self.l.retain(|x| x.0 > 50); self.say(101); }
    pub fn map(&mut self, x: Loud) { self.m.remove(&2); self.say(100); self.m.insert(1, x); self.say(101); self.m.clear(); }
    pub fn boxed(&mut self, x: Loud) { *self.b = x; self.say(100); }
    pub fn turn(&mut self) { let x = self.l.remove(0); self.l.push(x); let y = std::mem::replace(&mut self.one, self.l.pop()); self.say(100); self.q.extend(y); }
}
pub fn put(o: &mut Option<Loud>, x: Loud, log: &Log) { *o = Some(x); log.borrow_mut().push(100); *o = None; log.borrow_mut().push(101); }
/// What a pattern gave a name goes at the end of its code, and not when something else takes the place.
pub fn each(it: impl Iterator<Item = Loud>, log: &Log) -> usize { let mut n = 0; for (i, x) in it.enumerate() { log.borrow_mut().push(100 + x.0); n += i; } log.borrow_mut().push(200); n }
pub fn taken(l: &mut Vec<Loud>, log: &Log) { while let Some(x) = l.pop() { log.borrow_mut().push(100 + x.0); if x.0 == 2 { break; } } log.borrow_mut().push(200); if let Some(x) = l.pop() { log.borrow_mut().push(100 + x.0); } log.borrow_mut().push(201); match l.pop() { Some(x) if x.0 > 90 => log.borrow_mut().push(1), Some(y) => { log.borrow_mut().push(100 + y.0); } None => {} } log.borrow_mut().push(202); }
#[derive(Clone, Debug, PartialEq)] pub struct Job { name: String, of: Rc<u8> }
pub struct Queue { l: VecDeque<Job>, by: HashMap<String, Vec<Job>> }
impl Queue { pub fn add(&mut self, j: Job) { self.l.push_back(j.clone()); self.by.entry(j.name.clone()).or_default().push(j); } pub fn next(&mut self) -> Option<Job> { let j = self.l.pop_front()?; if let Some(l) = self.by.get_mut(&j.name) { l.pop(); if l.is_empty() { self.by.remove(&j.name); } } Some(j) } }
// values that are dropped when something else takes their place
pub struct Ring<T> { l: Vec<Option<T>>, one: Option<T> }
impl<T> Ring<T> { pub fn clear(&mut self) { self.l.fill_with(|| None); } pub fn unset(&mut self) { self.one = None; } pub fn pop(&mut self) { self.l.pop(); } pub fn cut(&mut self) { self.l.truncate(1); } pub fn set(&mut self, x: T) { self.l[0] = Some(x); } }
pub struct Named { it: Option<Rc<u8>>, l: Vec<Rc<u8>> } impl Named { pub fn unset(&mut self) { self.it = None; } pub fn clear(&mut self) { self.l.clear(); } pub fn first(&mut self, x: Rc<u8>) { self.l[0] = x; } }
#[derive(Debug)] pub struct Node<T> { pub v: T, pub next: Option<Box<Node<T>>> }
#[derive(Debug)] pub struct List<T> { pub head: Option<Box<Node<T>>>, pub n: usize }
pub struct IterMut<'a, T> { next: Option<&'a mut Node<T>> }
impl<'a, T> Iterator for IterMut<'a, T> { type Item = &'a mut T; fn next(&mut self) -> Option<&'a mut T> { self.next.take().map(|n| { self.next = n.next.as_deref_mut(); &mut n.v }) } }
impl<T> List<T> { pub fn push(&mut self, v: T) { let old = self.head.take(); self.head = Some(Box::new(Node { v, next: old })); self.n += 1; }
 pub fn pop(&mut self) -> Option<T> { self.head.take().map(|n| { self.head = n.next; self.n -= 1; n.v }) }
 pub fn iter_mut(&mut self) -> IterMut<'_, T> { IterMut { next: self.head.as_deref_mut() } }
 pub fn last(&mut self, v: T) { let mut cur = &mut self.head; while let Some(n) = cur { cur = &mut n.next; } *cur = Some(Box::new(Node { v, next: None })); self.n += 1; }
 pub fn rev(&mut self) { let mut cur = self.head.take(); while let Some(mut n) = cur { cur = n.next.take(); n.next = self.head.take(); self.head = Some(n); } } }
pub fn bump(l: &mut List<String>) { let mut cur = l.head.as_deref_mut(); while let Some(n) = cur.take() { n.v.push('!'); cur = n.next.as_deref_mut(); } }
pub fn bump2(l: &mut List<(Rc<u8>, u8)>) { let mut cur = l.head.as_deref_mut(); while let Some(n) = cur.take() { n.v.1 += 1; cur = n.next.as_deref_mut(); } }
pub struct Two<'a> { a: &'a mut Vec<String>, b: &'a mut Vec<String>, l: Vec<&'a mut String> } impl<'a> Two<'a> { pub fn turn(&mut self) { std::mem::swap(&mut self.a, &mut self.b); self.a.push("x".into()); } pub fn set(&mut self, s: &'a mut String) { self.l[0] = s; self.l[0].push('?'); } }
#[cfg(test)] mod tests { use super::*;
type R = fn(&mut Ring<Rc<u8>>);
fn left(f: R) -> usize { let x = Rc::new(1); let mut r = Ring { l: vec![Some(x.clone()), Some(x.clone()), None], one: Some(x.clone()) }; f(&mut r); let n = Rc::strong_count(&x); drop(r); assert_eq!(Rc::strong_count(&x), 1); n }
#[test] fn dropped() { assert_eq!(left(Ring::clear), 2); assert_eq!(left(Ring::unset), 3); assert_eq!(left(|r| { r.pop(); r.pop(); }), 3); assert_eq!(left(Ring::cut), 3); assert_eq!(left(|r| r.set(Rc::new(5))), 3); let x = Rc::new(2); let mut n = Named { it: Some(x.clone()), l: vec![x.clone(), x.clone()] }; n.unset(); assert_eq!(Rc::strong_count(&x), 3); n.first(Rc::new(9)); assert_eq!(Rc::strong_count(&x), 2); n.clear(); assert_eq!(Rc::strong_count(&x), 1); }
#[test] fn when() {
    let log = Log::default(); let x = |n| Loud(n, log.clone()); let said = || std::mem::take(&mut *log.borrow_mut());
    let mut h = Hold { one: Some(x(1)), l: vec![x(2), x(3), x(60)], q: [4, 5, 6].map(x).into(), m: [(1, x(7)), (2, x(8))].into(), b: Box::new(x(9)), log: log.clone() };
    h.unset(); assert_eq!(said(), [1, 100]); h.first(x(70)); assert_eq!(said(), [2, 100]); h.front(); assert_eq!(said(), [4, 100, 101, 5, 102]); h.cut(); assert_eq!(said(), [3, 60, 100, 101]);
    h.map(x(10)); assert_eq!(said(), [8, 100, 7, 101, 10]); h.boxed(x(11)); assert_eq!(said(), [9, 100]); h.turn(); assert_eq!(said(), [100]);
    drop(h); assert_eq!(said(), [70, 6, 11]); let mut o = Some(x(1)); put(&mut o, x(2), &log); assert_eq!(said(), [1, 100, 2, 101]);
}
#[test] fn named() {
    let log = Log::default(); let x = |n| Loud(n, log.clone()); let said = || std::mem::take(&mut *log.borrow_mut()); let made = |n: u8| (0..n).map(|n| { log.borrow_mut().push(50 + n); Loud(n, log.clone()) });
    assert_eq!(each(made(3), &log), 3); assert_eq!(said(), [50, 100, 0, 51, 101, 1, 52, 102, 2, 200]);
    let mut l: Vec<Loud> = [5, 4, 3, 2, 1].map(x).into(); taken(&mut l, &log); assert_eq!(said(), [101, 1, 102, 2, 200, 103, 3, 201, 104, 4, 202]);
}
#[test] fn queue() { let x = Rc::new(1); let mut q = Queue { l: VecDeque::new(), by: HashMap::new() }; for n in ["a", "b", "a", "c"] { q.add(Job { name: n.into(), of: x.clone() }); } assert_eq!(Rc::strong_count(&x), 9); assert_eq!(q.next().unwrap().name, "a"); assert_eq!(q.next().unwrap().name, "b"); assert_eq!((q.l.len(), q.by.len(), Rc::strong_count(&x)), (2, 2, 5)); drop(q); assert_eq!(Rc::strong_count(&x), 1); }
#[test] fn all() { let mut l = List { head: None, n: 0 }; for s in ["a", "b", "c"] { l.push(s.to_string()); } l.last("z".into()); for s in l.iter_mut() { s.push('+'); } bump(&mut l); l.rev(); assert_eq!(l.pop().as_deref(), Some("z+!")); assert_eq!(l.pop().as_deref(), Some("a+!")); assert_eq!(l.n, 2); assert_eq!(l.head.as_ref().unwrap().v, "b+!"); }
#[test] fn counts() { let x = Rc::new(1); let mut l = List { head: None, n: 0 }; for i in 0..4 { l.push((x.clone(), i)); } bump2(&mut l); for s in l.iter_mut() { s.1 += 1; } assert_eq!(Rc::strong_count(&x), 5); l.rev(); l.last((x.clone(), 9)); assert_eq!(Rc::strong_count(&x), 6); assert_eq!(l.pop().unwrap().1, 2); assert_eq!(Rc::strong_count(&x), 5); drop(l); assert_eq!(Rc::strong_count(&x), 1); }
#[test] fn two() { let (mut a, mut b, mut s, mut t) = (vec![], vec![], String::new(), String::new()); let mut w = Two { a: &mut a, b: &mut b, l: vec![&mut s] }; w.turn(); w.set(&mut t); w.turn(); w.turn(); assert_eq!((a.len(), b.len(), s, t), (1, 2, "".into(), "?".into())); }
}
