//! The elements of a list.
//!
//! What the interpreter makes itself is a `Vec` of values. A list that is in the app's memory
//! stays there: we know where it is, and ask for one element at a time, however long it is.
//! Only what needs or changes the list as a whole gets all of it, and once that was written back
//! we only know where it is again.
//!
//! The one of the two that has the elements is kept alive by the other: a list that is in memory
//! keeps that memory, and memory that has not seen yet what changed in a list keeps the list.
use crate::value::*;
use std::any::TypeId;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::rc::Rc;

/// What can be done with a list of this type without knowing it.
#[derive(Clone, Copy)]
pub struct Row {
    /// Of an element.
    pub id: TypeId, pub size: usize,
    pub len: unsafe fn(*const ()) -> usize,
    pub at: unsafe fn(*const (), usize) -> *const (),
    /// They lie next to each other.
    pub flat: bool,
    pub see: unsafe fn(*const ()) -> V,
    /// Makes that element agree with this value. `Some(false)`: it does already.
    pub put: unsafe fn(*mut (), &V) -> Option<bool>,
    /// For a list that can do that: one more there, one less (which is dropped, or was taken out
    /// before), and only so many of them.
    pub add: unsafe fn(*mut (), usize, V) -> bool,
    pub lose: unsafe fn(*mut (), usize, bool),
    pub cut: unsafe fn(*mut (), usize),
    /// These two change places.
    pub swap: unsafe fn(*mut (), usize, usize),
    pub grows: bool,
    /// So many of them, from there on, as a `&[X]` or a `&mut [X]`.
    pub some: unsafe fn(*const (), usize) -> V,
    pub some_mut: unsafe fn(*mut (), usize) -> V,
    /// It stays as long as it is.
    pub part: bool,
}
/// What a list can do, whatever is in it.
pub trait List {
    type X;
    const FLAT: bool = true; const GROWS: bool = false; const PART: bool = false;
    fn many(&self) -> usize;
    fn nth(&self, i: usize) -> *const Self::X;
    fn add(&mut self, _: usize, _: Self::X) {}
    fn take(&mut self, _: usize) -> Option<Self::X> { None }
    fn cut(&mut self, _: usize) {}
    fn turn(&mut self, i: usize, j: usize);
}
macro_rules! flat { ([$($g:tt)*] $t:ty, $part:literal $($more:tt)*) => { impl<$($g)*> List for $t { type X = X; const PART: bool = $part; fn many(&self) -> usize { self.len() } fn nth(&self, i: usize) -> *const X { unsafe { self.as_ptr().add(i) } } fn turn(&mut self, i: usize, j: usize) { let p = self.as_ptr() as *mut X; assert!(i < self.len() && j < self.len()); unsafe { std::ptr::swap(p.add(i), p.add(j)) } } $($more)* } } }
flat!([X] Vec<X>, false const GROWS: bool = true; fn add(&mut self, i: usize, x: X) { self.insert(i, x) } fn take(&mut self, i: usize) -> Option<X> { Some(self.remove(i)) } fn cut(&mut self, n: usize) { self.truncate(n) });
flat!([X, const N: usize] [X; N], false); flat!([X] Box<[X]>, false); flat!([X] Rc<[X]>, false); flat!([X] std::sync::Arc<[X]>, false); flat!(['a, X] &'a [X], false); flat!(['a, X] &'a mut [X], true);
impl<X> List for std::collections::VecDeque<X> { type X = X; const FLAT: bool = false; const GROWS: bool = true; fn many(&self) -> usize { self.len() } fn nth(&self, i: usize) -> *const X { &self[i] } fn add(&mut self, i: usize, x: X) { self.insert(i, x) } fn take(&mut self, i: usize) -> Option<X> { self.remove(i) } fn cut(&mut self, n: usize) { self.truncate(n) } fn turn(&mut self, i: usize, j: usize) { self.swap(i, j) } }
/// The table for one type. What is done with an element is said by whoever knows it.
#[macro_export]
macro_rules! row { ($t:ty; |$x:pat_param| $see:expr, |$y:pat_param, $v:pat_param| $put:expr, $from:expr) => {{
    type X__ = <$t as $crate::list::List>::X;
    unsafe fn len(p: *const ()) -> usize { $crate::list::List::many(&*(p as *const $t)) }
    unsafe fn at(p: *const (), i: usize) -> *const () { $crate::list::List::nth(&*(p as *const $t), i) as *const () }
    unsafe fn see(p: *const ()) -> $crate::value::V { let $x: &X__ = &*(p as *const X__); $see }
    unsafe fn put(p: *mut (), $v: &$crate::value::V) -> Option<bool> { let $y: &mut X__ = &mut *(p as *mut X__); $put }
    unsafe fn add(p: *mut (), i: usize, v: $crate::value::V) -> bool { let f = $from; match f(v) { Some(x) => { $crate::list::List::add(&mut *(p as *mut $t), i, x); true } None => false } }
    unsafe fn lose(p: *mut (), i: usize, drop: bool) { let x = $crate::list::List::take(&mut *(p as *mut $t), i); if !drop { std::mem::forget(x); } }
    unsafe fn swap(p: *mut (), i: usize, j: usize) { $crate::list::List::turn(&mut *(p as *mut $t), i, j) }
    unsafe fn cut(p: *mut (), n: usize) { $crate::list::List::cut(&mut *(p as *mut $t), n) }
    unsafe fn some(p: *const (), n: usize) -> $crate::value::V { $crate::any::Shape::to_v(std::slice::from_raw_parts::<'static, X__>(p as *const X__, n)) }
    unsafe fn some_mut(p: *mut (), n: usize) -> $crate::value::V { $crate::any::Shape::to_v(std::slice::from_raw_parts_mut::<'static, X__>(p as *mut X__, n)) }
    $crate::list::Row { id: $crate::value::id_of::<X__>(), size: std::mem::size_of::<X__>(), len, at, flat: <$t as $crate::list::List>::FLAT, see, put, add, lose, cut, swap, grows: <$t as $crate::list::List>::GROWS, some, some_mut, part: <$t as $crate::list::List>::PART }
}} }
/// Elements of a list in memory that somebody has, or had a moment ago. There is only one of us for
/// each. What is not in its place there waits to be written.
pub struct Kids { by: HashMap<usize, V>, /** The latest ones. */ order: Vec<usize>, /** When to look through all of them. */ many: usize }
impl Default for Kids { fn default() -> Kids { Kids { by: HashMap::new(), order: vec![], many: 64 } } }
impl Kids {
    pub fn is_empty(&self) -> bool { self.by.is_empty() }
    pub fn all(self) -> impl Iterator<Item = (usize, V)> { self.by.into_iter() }
    pub fn held(&self) -> Vec<(usize, V)> { self.by.iter().map(|(i, k)| (*i, k.clone())).collect() }
    pub fn any(&self, f: impl FnMut(&V) -> bool) -> bool { self.by.values().any(f) }
    /// Those from there on are one further, or one less.
    fn shift(&mut self, from: usize, by: isize) { let l = std::mem::take(&mut self.by); self.by = l.into_iter().map(|(i, v)| (if i >= from { (i as isize + by) as usize } else { i }, v)).collect(); self.order = self.by.keys().copied().collect(); }
    pub fn put(&mut self, i: usize, v: V) -> Option<V> { let old = self.by.insert(i, v); if old.is_none() { self.order.push(i); } old }
}
/// It is where that element is, and changes there.
fn in_place(x: &Ext, v: &V, at: *const ()) -> Option<bool> { let V::Ext(k) = v else { return Some(false) }; if k.addr() == at { return Some(true); } if x.has(v) { return None; } Some(false) }
fn get(x: &Ext, i: usize) -> Option<V> {
    let (p, n, row) = now(x); if i >= n { return None; }
    let had = if x.kids.borrow().is_empty() { None } else { x.kids.borrow().by.get(&i).cloned() };
    if let Some(o) = &had { if in_place(x, o, unsafe { (row.at)(p, i) }).is_some() { return had; } }
    let v = see(x, p, i, &row);
    if match &v { V::Ext(k) => k.shared, v => x.shared || !v.is_obj() } { return Some(v); }
    // Behind a `Box`, or it is somewhere else now.
    if let (Some(V::Ext(o)), V::Ext(k)) = (&had, &v) { if o.vt.id == k.vt.id && o.addr() == k.addr() { return had; } }
    tidy(x); x.kids.borrow_mut().put(i, v.clone()); Some(v)
}
/// Nobody has the latest ones any more: what changed in them goes to memory.
fn tidy(x: &Ext) {
    loop {
        let Some(i) = x.kids.borrow().order.last().copied() else { break };
        if !done(x, i) { break; } x.kids.borrow_mut().order.pop();
    }
    { let l = x.kids.borrow(); if l.by.len() < l.many { return; } }
    let l = std::mem::take(&mut x.kids.borrow_mut().order); let l: Vec<usize> = l.into_iter().filter(|i| !done(x, *i)).collect();
    let mut k = x.kids.borrow_mut(); k.many = 64.max(l.len() * 2); k.order = l;
}
fn done(x: &Ext, i: usize) -> bool {
    let Some(k) = x.kids.borrow_mut().by.remove(&i) else { return true };
    let mine = lone(&k); x.kids.borrow_mut().by.insert(i, k.clone()); if !mine { return false; }
    if write(x, vec![(i, k)]).is_none() { return false; }
    let old = x.kids.borrow_mut().by.remove(&i); drop(old); true
}
fn see(x: &Ext, p: *const (), i: usize, row: &Row) -> V { x.within(|| unsafe { (row.see)((row.at)(p, i)) }) }
/// Compiled code may have moved it since.
#[inline]
fn now(x: &Ext) -> (*const (), usize, Row) { let Some((p, row)) = x.row() else { gone(x) }; (p, unsafe { (row.len)(p) }, row) }
#[cold]
fn gone(x: &Ext) -> ! { panic!("rustlive: not supported: a list that is not there any more, of {}", x.vt.rust()) }
/// Memory gets what changed in these. `None` if that is not possible.
pub fn write(x: &Ext, l: Vec<(usize, V)>) -> Option<()> {
    let Some((p, row)) = x.row() else { return Some(()) }; let n = unsafe { (row.len)(p) };
    let mut rest = vec![];
    for (i, k) in l { if i >= n { continue; } match in_place(x, &k, unsafe { (row.at)(p, i) }) { Some(false) => rest.push((i, k)), _ => if let V::Ext(k) = k { k.flush()?; } } }
    if rest.is_empty() { return Some(()); }
    let mut changed = vec![];
    let (r, _end) = x.storing(false, || { for (i, k) in &rest { if unsafe { (row.put)((row.at)(p, *i) as *mut (), k) }? { changed.push(*i); } } Some(!changed.is_empty()) });
    if r? {
        for (i, k) in rest { if !changed.contains(&i) { continue; } let k = kept_as(&k, see(x, p, i, &row)); if x.kids.borrow().by.contains_key(&i) { let old = x.kids.borrow_mut().by.insert(i, k); drop(old); } }
        x.wrote();
    }
    Some(())
}
/// Compiled code had it.
pub fn refresh(x: &Ext) {
    if x.kids.borrow().is_empty() { return; } let Some((p, row)) = x.row() else { return }; let n = unsafe { (row.len)(p) };
    let l = x.kids.borrow().held();
    for (i, k) in l {
        let new = if i < n { Some(see(x, p, i, &row)) } else { None };
        match (&k, new) {
            (V::Ext(k), Some(V::Ext(e))) if e.vt.id == k.vt.id && !k.whole() => k.is_at(&e),
            (V::Ext(k), None) => { x.kids.borrow_mut().by.remove(&i); k.close(); }
            (_, None) => { x.kids.borrow_mut().by.remove(&i); }
            (_, Some(n)) => { let n = kept_as(&k, n); let old = x.kids.borrow_mut().by.insert(i, n); drop(old); }
        }
    }
}

/// The elements of a list: here, or in memory.
#[derive(Default)]
pub struct Items { l: RefCell<Vec<V>>, at: RefCell<Option<Rc<Ext>>> }
/// All of them. What is in memory is only looked at for this.
pub enum All<'a> { Ref(Ref<'a, Vec<V>>), Own(Vec<V>) }
impl std::ops::Deref for All<'_> { type Target = Vec<V>; #[inline(always)] fn deref(&self) -> &Vec<V> { match self { All::Ref(l) => l, All::Own(l) => l } } }
impl Items {
    pub fn new(l: Vec<V>) -> Items { Items { l: RefCell::new(l), at: RefCell::new(None) } }
    /// The list that this one is.
    pub fn of(x: Rc<Ext>) -> Items { Items { l: RefCell::default(), at: RefCell::new(Some(x)) } }
    /// The list itself, if it is in memory.
    #[inline(always)]
    pub fn place(&self) -> Option<Rc<Ext>> { self.at.borrow().clone() }
    #[inline(always)]
    pub fn is_view(&self) -> bool { self.at.borrow().is_some() }
    /// It is what `x` is, and nothing has to be written there.
    pub fn views(&self, x: &Ext) -> bool { self.at.borrow().as_ref().map_or(false, |v| std::ptr::eq(&**v, x)) }
    /// Where its elements are, if they are of this type.
    pub fn ends(&self, id: TypeId) -> Option<(*const (), usize)> { let x = self.place()?; let row = x.row()?.1; if row.id != id || !row.flat { return None; } x.sync(); let (p, n, _) = now(&x); if n == 0 { return None; } Some((unsafe { (row.at)(p, 0) }, n)) }

    pub fn len(&self) -> usize { match &*self.at.borrow() { Some(x) => now(x).1, None => self.l.borrow().len() } }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get(&self, i: usize) -> Option<V> { if let Some(x) = self.place() { return get(&x, i); } self.l.borrow().get(i).cloned() }
    pub fn first(&self) -> Option<V> { self.get(0) }
    /// These elements.
    pub fn some(&self, r: std::ops::Range<usize>) -> Vec<V> { match self.place() { Some(x) => r.filter_map(|i| get(&x, i)).collect(), None => self.l.borrow()[r].to_vec() } }
    /// The same as a list, which is where they are if this one is in memory. `mutable`: what is changed in it is changed there.
    pub fn slice(&self, r: std::ops::Range<usize>, mutable: bool) -> Option<V> {
        let x = self.place()?; let row = x.row()?.1; if !row.flat || mutable && x.shared { return None; }
        x.sync(); let (p, n, row) = now(&x); if r.end > n { return None; }
        let _l = lend_to(Some(Rc::new(vec![V::Ext(x)])));
        let p = if r.is_empty() { row.size.max(16) as *const () } else { unsafe { (row.at)(p, r.start) } };
        Some(unsafe { if mutable { (row.some_mut)(p as *mut (), r.len()) } else { (row.some)(p, r.len()) } })
    }
    /// `l[i] = v`, for a number or the like. `false`: that is not possible right there.
    pub fn set(&self, i: usize, v: &V) -> bool {
        let Some(x) = self.place() else { return false }; let (p, n, row) = now(&x);
        if i >= n || x.shared { return false; }
        // Something of ours, or in the place of something like that: it waits to be written, and the old one goes.
        if !v.is_plain() || !see(&x, p, i, &row).is_plain() { let Some(old) = get(&x, i) else { return false }; let at = x.home(); let k = x.kids.borrow_mut().put(i, v.clone()); drop(k); over(old, Some(at)); return true; }
        let p = unsafe { (row.at)(p, i) } as *mut ();
        if x.outside() { crate::again::writes(p, row.size); }
        match x.within(|| unsafe { (row.put)(p, v) }) { Some(c) => { if c { x.wrote(); } true } None => false }
    }
    /// Ready to be changed as a list, where it is.
    fn whole(&self, longer: bool) -> Option<(Rc<Ext>, *mut (), usize, Row)> {
        let x = self.place()?; let row = now(&x).2; if longer && !row.grows || x.shared || x.flush().is_none() { return None; }
        let (p, n, row) = now(&x); Some((x, p as *mut (), n, row))
    }
    /// One more, before that one. `false`: not there, so all of them are needed.
    pub fn insert(&self, i: usize, v: &V) -> bool {
        let Some((x, p, n, row)) = self.whole(true) else { return false };
        let first = |p| if n > 0 { unsafe { (row.at)(p, 0) } } else { std::ptr::null() };
        let (was, moves) = (first(p), crate::again::waits());
        let (ok, _end) = x.storing(true, || Some(unsafe { (row.add)(p, i, v.clone()) })); if ok != Some(true) { return false; }
        if x.outside() { if i == n { crate::again::grows(p, row.cut, n); if moves && first(p) != was { crate::again::did(); } } else { crate::again::did(); } }
        if i < n { x.kids.borrow_mut().shift(i, 1); }
        // Before anything is written: they are somewhere else now.
        refresh(&x);
        // Somebody may still look at it, as `sort` does in `l.push(x); l.sort()`.
        if !v.is_plain() && !lone(v) { if let Some(n @ V::Ext(_)) = get(&x, i) { kept_as(v, n); } }
        x.wrote(); true
    }
    pub fn push(&self, v: &V) -> bool { self.is_view() && self.insert(self.len(), v) }
    /// This one, out of the list. `None`: all of them are needed.
    pub fn remove(&self, i: usize) -> Option<V> {
        let (x, p, n, row) = self.whole(true)?; if i >= n { return None; }
        let at = unsafe { (row.at)(p, i) };
        let v = match get(&x, i)? {
            V::Ext(k) => { if k.shared || k.addr() != at || !x.has(&V::Ext(k.clone())) { return None; } let v = k.move_out()?; vacant_in(at as usize, row.size); if let V::Ext(n) = &v { k.follow(n); } unsafe { (row.lose)(p, i, false) }; v }
            v if v.is_plain() && i + 1 == n => { if x.outside() { crate::again::shrinks(p, row.add, i, &v); } unsafe { (row.cut)(p, i) }; v }
            v if v.is_plain() || matches!(v, V::S(_)) => { if x.outside() { crate::again::did(); } unsafe { (row.lose)(p, i, true) }; v }
            _ => return None,
        };
        { let mut k = x.kids.borrow_mut(); let old = k.by.remove(&i); if i + 1 < n { k.shift(i + 1, -1); } drop(k); drop(old); }
        refresh(&x); x.wrote(); Some(v)
    }
    pub fn pop(&self) -> Option<V> { if !self.is_view() { return None; } self.remove(self.len().checked_sub(1)?) }
    /// Only the first ones stay.
    pub fn truncate(&self, to: usize) -> bool {
        let Some((x, p, n, row)) = self.whole(true) else { return false }; if to >= n { return true; }
        let l: Vec<usize> = x.kids.borrow().by.iter().filter(|k| *k.0 >= to).map(|k| *k.0).collect();
        if l.iter().any(|i| x.kids.borrow().by.get(i).map_or(false, |k| !lone(k))) { return false; }
        for i in l { let old = x.kids.borrow_mut().by.remove(&i); if let Some(V::Ext(k)) = &old { k.close(); } drop(old); }
        if x.outside() { crate::again::did(); }
        unsafe { (row.cut)(p, to) }; x.wrote(); true
    }
    pub fn swap(&self, i: usize, j: usize) -> bool {
        let Some((x, p, n, row)) = self.whole(false) else { return false }; if i >= n || j >= n { return false; }
        if x.outside() { crate::again::swaps(p, row.swap, i, j); }
        unsafe { (row.swap)(p, i, j) }; refresh(&x); x.wrote(); true
    }
    pub fn borrow(&self) -> All<'_> { match self.place() { Some(x) => All::Own((0..now(&x).1).filter_map(|i| get(&x, i)).collect()), None => All::Ref(self.l.borrow()) } }
    pub fn try_borrow(&self) -> Result<All<'_>, std::cell::BorrowError> { if self.is_view() { return Ok(self.borrow()); } self.l.try_borrow().map(All::Ref) }
    pub fn borrow_mut(&self) -> RefMut<'_, Vec<V>> { self.all(); self.l.borrow_mut() }
    pub fn take(&self) -> Vec<V> { self.all(); self.l.take() }
    /// From now on we have all of them, and whoever has the memory asks us.
    pub fn all(&self) {
        let Some(x) = self.place() else { return }; let l = self.borrow().to_vec();
        *self.at.borrow_mut() = None; *self.l.borrow_mut() = l;
        if Rc::strong_count(&x) > 1 { x.asks(self); } else { x.kids.take(); }
    }
    /// Everything that we have ourselves: an element that nobody asked for is only in memory.
    pub fn any(&self, mut f: impl FnMut(&V) -> bool) -> bool { match self.place() { Some(x) => { let l = x.kids.borrow().held(); l.into_iter().any(|k| f(&k.1)) } None => self.l.borrow().iter().any(f) } }
    pub fn every(&self, mut f: impl FnMut(&V) -> bool) -> bool { !self.any(|v| !f(v)) }
    pub(crate) fn lone(&self) -> bool { match &*self.at.borrow() { Some(x) => Rc::strong_count(x) == 1 && !x.kids.borrow().any(|k| !lone(k)), None => self.l.borrow().iter().all(lone) } }
    /// Each that we have, with the one in the same place there.
    pub fn pairs(&self, to: &Items, mut f: impl FnMut(&V, &V)) {
        match self.place() { Some(x) => { let l = x.kids.borrow().held(); for (i, k) in l { if let Some(n) = to.get(i) { f(&k, &n); } } } None => for (a, b) in self.l.borrow().iter().zip(to.borrow().iter()) { f(a, b); } }
    }
    /// It was written back, and nobody has a part of what we have: the memory is enough.
    pub fn back(&self, x: Rc<Ext>) -> bool { if self.is_view() || x.row().is_none() || !self.lone() { return false; } let l = self.l.take(); *self.at.borrow_mut() = Some(x); drop(l); true }
    /// The contents of `new`, for a list that somebody has. `false`: they have to be compared one by one.
    pub fn become_(&self, new: &Items) -> bool {
        let Some(x) = new.place() else { self.all(); return false };
        if self.views(&x) { refresh(&x); return true; }
        if !self.lone() { self.all(); return false; }
        let l = (self.l.take(), self.at.replace(Some(x))); drop(l); true
    }
}
