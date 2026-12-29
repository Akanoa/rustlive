//! What is in a list or a map.
//!
//! What the interpreter makes itself is a `Vec` of values. A list that is in the app's memory
//! stays there: we know where it is, and ask for one element at a time, however long it is.
//! Only what needs or changes the list as a whole gets all of it, and once that was written back
//! we only know where it is again.
//!
//! The one of the two that has the elements is kept alive by the other: a list that is in memory
//! keeps that memory, and memory that has not seen yet what changed in a list keeps the list.
//!
//! Maps and sets are the same, only that compiled code looks for the key.
use crate::value::*;
use std::any::TypeId;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hash};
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
impl<X> List for VecDeque<X> { type X = X; const FLAT: bool = false; const GROWS: bool = true; fn many(&self) -> usize { self.len() } fn nth(&self, i: usize) -> *const X { &self[i] } fn add(&mut self, i: usize, x: X) { self.insert(i, x) } fn take(&mut self, i: usize) -> Option<X> { self.remove(i) } fn cut(&mut self, n: usize) { self.truncate(n) } fn turn(&mut self, i: usize, j: usize) { self.swap(i, j) } }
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
/// What can be done with a map or a set of this type without knowing it.
#[derive(Clone, Copy)]
pub struct Book {
    /// It has only keys, and it is sorted.
    pub set: bool, pub sorted: bool,
    pub len: unsafe fn(*const ()) -> usize,
    /// Where the value for this key is. `None`: the key cannot be made. `Some(None)`: it is not in there.
    pub find: unsafe fn(*const (), &V) -> Option<Option<*const ()>>,
    /// All keys, and where their values are.
    pub each: unsafe fn(*const (), &mut dyn FnMut(V, *const ())),
    pub see: unsafe fn(*const ()) -> V,
    pub put: unsafe fn(*mut (), &V) -> Option<bool>,
    /// A key that was not in there.
    pub add: unsafe fn(*mut (), V, V) -> Option<*const ()>,
    /// Without this one. The value is dropped, or was taken out before.
    pub lose: unsafe fn(*mut (), &V, bool) -> bool,
    pub clear: unsafe fn(*mut ()),
    /// The first or the last key.
    pub end: unsafe fn(*const (), bool) -> Option<V>,
}
/// What a map can do, whatever is in it.
pub trait Map {
    type K; type X;
    const SET: bool = false; const SORTED: bool = false;
    fn many(&self) -> usize;
    fn find(&self, k: &Self::K) -> Option<*const Self::X>;
    fn each(&self, f: &mut dyn FnMut(&Self::K, *const Self::X));
    fn add(&mut self, k: Self::K, x: Self::X) -> *const Self::X;
    fn take(&mut self, k: &Self::K) -> Option<(Self::K, Self::X)>;
    fn none(&mut self);
    fn end(&self, _: bool) -> Option<&Self::K> { None }
}
/// There is one for each key of a set, and it is nowhere.
fn unit() -> *const () { std::ptr::NonNull::<()>::dangling().as_ptr() }
macro_rules! maps { ($([$($g:tt)*] $m:ty, $s:ty, $sorted:literal { $($end:tt)* })*) => { $(
    impl<$($g)*> Map for $m { type K = A; type X = B; const SORTED: bool = $sorted;
        fn many(&self) -> usize { self.len() } fn find(&self, k: &A) -> Option<*const B> { self.get(k).map(|x| x as *const B) } fn each(&self, f: &mut dyn FnMut(&A, *const B)) { for (k, x) in self { f(k, x) } }
        fn add(&mut self, k: A, x: B) -> *const B { self.entry(k).or_insert(x) } fn take(&mut self, k: &A) -> Option<(A, B)> { self.remove_entry(k) } fn none(&mut self) { self.clear() } $($end)* } )* } }
maps!([A: Eq + Hash, B, S: BuildHasher] HashMap<A, B, S>, HashSet<A, S>, false {} [A: Ord, B] BTreeMap<A, B>, BTreeSet<A>, true { fn end(&self, last: bool) -> Option<&A> { if last { self.keys().next_back() } else { self.keys().next() } } });
macro_rules! sets { ($([$($g:tt)*] $s:ty, $sorted:literal { $($end:tt)* })*) => { $(
    impl<$($g)*> Map for $s { type K = A; type X = (); const SET: bool = true; const SORTED: bool = $sorted;
        fn many(&self) -> usize { self.len() } fn find(&self, k: &A) -> Option<*const ()> { if self.contains(k) { Some(unit()) } else { None } } fn each(&self, f: &mut dyn FnMut(&A, *const ())) { for k in self { f(k, unit()) } }
        fn add(&mut self, k: A, _: ()) -> *const () { self.insert(k); unit() } fn take(&mut self, k: &A) -> Option<(A, ())> { <$s>::take(self, k).map(|k| (k, ())) } fn none(&mut self) { self.clear() } $($end)* } )* } }
sets!([A: Eq + Hash, S: BuildHasher] HashSet<A, S>, false {} [A: Ord] BTreeSet<A>, true { fn end(&self, last: bool) -> Option<&A> { if last { self.last() } else { self.first() } } });
/// A key, to look for it: where it is, or one that is made for this.
pub fn asked<A, X>(k: &V, make: impl Fn(V) -> Option<A>, f: impl FnOnce(&A) -> X) -> Option<X> {
    if let Some(p) = <A as crate::of::Of>::ptr_to(k) { return Some(f(unsafe { &*p })); }
    Some(f(&make(match k { V::Ext(x) if x.whole() => x.dup().unwrap_or_else(|| k.clone()), V::D(_) | V::A(_) | V::M(_) => k.twin().unwrap_or_else(|| k.clone()), k => k.clone() })?))
}
/// The table for one type. What is done with a key and a value is said by whoever knows them.
#[macro_export]
macro_rules! book { ($t:ty; |$k:pat_param| $key:expr, $from:expr; |$x:pat_param| $see:expr, |$y:pat_param, $v:pat_param| $put:expr, $made:expr) => {{
    type K__ = <$t as $crate::list::Map>::K; type X__ = <$t as $crate::list::Map>::X;
    unsafe fn len(p: *const ()) -> usize { $crate::list::Map::many(&*(p as *const $t)) }
    unsafe fn find(p: *const (), k: &$crate::value::V) -> Option<Option<*const ()>> { $crate::list::asked::<K__, _>(k, $from, |k| $crate::list::Map::find(&*(p as *const $t), k).map(|x| x as *const ())) }
    unsafe fn each(p: *const (), f: &mut dyn FnMut($crate::value::V, *const ())) { $crate::list::Map::each(&*(p as *const $t), &mut |$k: &K__, x| f($key, x as *const ())) }
    unsafe fn see(p: *const ()) -> $crate::value::V { let $x: &X__ = &*(p as *const X__); $see }
    unsafe fn put(p: *mut (), $v: &$crate::value::V) -> Option<bool> { let $y: &mut X__ = &mut *(p as *mut X__); $put }
    unsafe fn add(p: *mut (), k: $crate::value::V, v: $crate::value::V) -> Option<*const ()> { let (f, g) = ($from, $made); let (k, v): (K__, X__) = (f(k)?, g(v)?); Some($crate::list::Map::add(&mut *(p as *mut $t), k, v) as *const ()) }
    unsafe fn lose(p: *mut (), k: &$crate::value::V, drop: bool) -> bool { match $crate::list::asked::<K__, _>(k, $from, |k| $crate::list::Map::take(&mut *(p as *mut $t), k)) { Some(Some((_k, x))) => { if !drop { std::mem::forget(x); } true } _ => false } }
    unsafe fn clear(p: *mut ()) { $crate::list::Map::none(&mut *(p as *mut $t)) }
    unsafe fn end(p: *const (), last: bool) -> Option<$crate::value::V> { $crate::list::Map::end(&*(p as *const $t), last).map(|$k: &K__| $key) }
    $crate::list::Book { set: <$t as $crate::list::Map>::SET, sorted: <$t as $crate::list::Map>::SORTED, len, find, each, see, put, add, lose, clear, end }
}} }

/// Elements of a list in memory that somebody has, or had a moment ago. There is only one of us for
/// each. What is not in its place there waits to be written. In a list they are known by their
/// number, and in a map by where they are.
pub struct Kids { by: HashMap<usize, V>, keys: HashMap<usize, V>, /** The latest ones. */ order: Vec<usize>, /** When to look through all of them. */ many: usize }
impl Default for Kids { fn default() -> Kids { Kids { by: HashMap::new(), keys: HashMap::new(), order: vec![], many: 64 } } }
impl Kids {
    pub fn is_empty(&self) -> bool { self.by.is_empty() }
    pub fn all(self) -> impl Iterator<Item = (usize, V)> { self.by.into_iter() }
    pub fn held(&self) -> Vec<(usize, V)> { self.by.iter().map(|(i, k)| (*i, k.clone())).collect() }
    /// Of a map, with their keys.
    pub fn known(mut self) -> impl Iterator<Item = (V, V)> { let mut k = std::mem::take(&mut self.keys); self.by.into_iter().filter_map(move |(i, v)| Some((k.remove(&i)?, v))) }
    pub fn any(&self, f: impl FnMut(&V) -> bool) -> bool { self.by.values().any(f) }
    /// Those from there on are one further, or one less.
    fn shift(&mut self, from: usize, by: isize) { let l = std::mem::take(&mut self.by); self.by = l.into_iter().map(|(i, v)| (if i >= from { (i as isize + by) as usize } else { i }, v)).collect(); self.order = self.by.keys().copied().collect(); }
    pub fn put(&mut self, i: usize, v: V) -> Option<V> { let old = self.by.insert(i, v); if old.is_none() { self.order.push(i); } old }
}
/// It is where that element is, and changes there.
fn in_place(x: &Ext, v: &V, at: *const ()) -> Option<bool> { let V::Ext(k) = v else { return Some(false) }; if k.addr() == at { return Some(true); } if x.has(v) { return None; } Some(false) }
type See = unsafe fn(*const ()) -> V;
fn see_at(x: &Ext, at: *const (), f: See) -> V { x.within(|| unsafe { f(at) }) }
/// The element `i`, which is there. `key`: that of a map.
fn one(x: &Ext, i: usize, at: *const (), f: See, key: impl FnOnce() -> Option<V>) -> V {
    let had = if x.kids.borrow().is_empty() { None } else { x.kids.borrow().by.get(&i).cloned() };
    if let Some(o) = had.as_ref().filter(|o| in_place(x, o, at).is_some()) { return o.clone(); }
    let v = see_at(x, at, f);
    if match &v { V::Ext(k) => k.shared, v => x.shared || !v.is_obj() } { return v; }
    // Behind a `Box`, or it is somewhere else now.
    if let (Some(V::Ext(o)), V::Ext(k)) = (&had, &v) { if o.vt.id == k.vt.id && o.addr() == k.addr() { return V::Ext(o.clone()); } }
    tidy(x); let mut k = x.kids.borrow_mut(); k.put(i, v.clone()); if let Some(n) = key() { k.keys.insert(i, n); } drop(k); v
}
fn get(x: &Ext, i: usize) -> Option<V> { let (p, n, row) = now(x); if i >= n { return None; } Some(one(x, i, unsafe { (row.at)(p, i) }, row.see, || None)) }
/// Where that element is, if it is still there, and what can be done with it.
fn spot(x: &Ext, i: usize) -> Option<(*const (), See, unsafe fn(*mut (), &V) -> Option<bool>)> {
    if let Some((p, row)) = x.row() { return if i < unsafe { (row.len)(p) } { Some((unsafe { (row.at)(p, i) }, row.see, row.put)) } else { None }; }
    let (_, book) = x.book()?; Some((i as *const (), book.see, book.put))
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
    let mut l = x.kids.borrow_mut(); let old = (l.by.remove(&i), l.keys.remove(&i)); drop(l); drop(old); true
}
/// Compiled code may have moved it since.
#[inline]
fn now(x: &Ext) -> (*const (), usize, Row) { let Some((p, row)) = x.row() else { gone(x) }; (p, unsafe { (row.len)(p) }, row) }
fn read(x: &Ext) -> (*const (), Book) { x.book().unwrap_or_else(|| gone(x)) }
#[cold]
fn gone(x: &Ext) -> ! { panic!("rustlive: not supported: a list or map that is not there any more, of {}", x.vt.rust()) }
/// Memory gets what changed in these. `None` if that is not possible.
pub fn write(x: &Ext, l: Vec<(usize, V)>) -> Option<()> {
    let mut rest = vec![];
    for (i, k) in l { let Some(s) = spot(x, i) else { continue }; match in_place(x, &k, s.0) { Some(false) => rest.push((i, k, s)), _ => if let V::Ext(k) = k { k.flush()?; } } }
    if rest.is_empty() { return Some(()); }
    let mut changed = vec![];
    let (r, _end) = x.storing(false, || { for (i, k, s) in &rest { if unsafe { (s.2)(s.0 as *mut (), k) }? { changed.push(*i); } } Some(!changed.is_empty()) });
    if r? {
        for (i, k, s) in rest { if !changed.contains(&i) { continue; } let k = kept_as(&k, see_at(x, s.0, s.1)); if x.kids.borrow().by.contains_key(&i) { let old = x.kids.borrow_mut().by.insert(i, k); drop(old); } }
        x.wrote();
    }
    Some(())
}
/// Compiled code had it.
pub fn refresh(x: &Ext) {
    if x.kids.borrow().is_empty() { return; }
    let book = x.book(); if book.is_none() && x.row().is_none() { return; }
    let l = if let Some((p, book)) = book {
        // They are found by their keys, wherever they are now.
        let k = x.kids.take(); let mut n = Kids { many: k.many, ..Kids::default() }; let mut gone = vec![];
        for (i, v) in k.by { let key = k.keys.get(&i); match key.and_then(|k| unsafe { (book.find)(p, k) }).flatten() { Some(at) => { n.put(at as usize, v); n.keys.insert(at as usize, key.unwrap().clone()); } None => gone.push(v) } }
        *x.kids.borrow_mut() = n; for v in gone { if let V::Ext(k) = v { k.close(); } }
        x.kids.borrow().held()
    } else { x.kids.borrow().held() };
    for (i, k) in l {
        let new = spot(x, i).map(|s| see_at(x, s.0, s.1));
        match (&k, new) {
            (V::Ext(k), Some(V::Ext(e))) if e.vt.id == k.vt.id && !k.whole() => k.is_at(&e),
            (V::Ext(k), None) => { let old = x.kids.borrow_mut().by.remove(&i); drop(old); k.close(); }
            (_, None) => { let old = x.kids.borrow_mut().by.remove(&i); drop(old); }
            (_, Some(n)) => { let n = kept_as(&k, n); let old = x.kids.borrow_mut().by.insert(i, n); drop(old); }
        }
    }
}

/// What is in a list or a map: here, or in memory.
#[derive(Default)]
pub struct Place<C> { l: RefCell<C>, at: RefCell<Option<Rc<Ext>>> }
pub type Items = Place<Vec<V>>;
pub type Pairs = Place<BTreeMap<K, V>>;
/// All of it. What is in memory is only looked at for this.
pub enum All<'a, C> { Ref(Ref<'a, C>), Own(C) }
impl<C> std::ops::Deref for All<'_, C> { type Target = C; #[inline(always)] fn deref(&self) -> &C { match self { All::Ref(l) => l, All::Own(l) => l } } }
pub trait Held: Default {
    /// All that is there.
    fn read(x: &Ext) -> Self;
    fn any(&self, f: &mut dyn FnMut(&V) -> bool) -> bool;
}
impl Held for Vec<V> { fn read(x: &Ext) -> Vec<V> { (0..now(x).1).filter_map(|i| get(x, i)).collect() } fn any(&self, f: &mut dyn FnMut(&V) -> bool) -> bool { self.iter().any(f) } }
impl Held for BTreeMap<K, V> {
    fn read(x: &Ext) -> BTreeMap<K, V> {
        let (p, b) = read(x); let mut l = vec![]; x.within(|| unsafe { (b.each)(p, &mut |k, at| l.push((k, at))) });
        if let (true, Some(k)) = (b.sorted, l.first()) { ranked(&k.0); }
        l.into_iter().map(|(k, at)| { let v = if b.set { V::Unit } else { one(x, at as usize, at, b.see, || Some(k.clone())) }; (K(k), v) }).collect()
    }
    fn any(&self, f: &mut dyn FnMut(&V) -> bool) -> bool { self.values().any(f) }
}
impl<C: Held> Place<C> {
    pub fn new(l: C) -> Place<C> { Place { l: RefCell::new(l), at: RefCell::new(None) } }
    /// The one that this is.
    pub fn of(x: Rc<Ext>) -> Place<C> { Place { l: RefCell::default(), at: RefCell::new(Some(x)) } }
    /// The list itself, if it is in memory.
    #[inline(always)]
    pub fn place(&self) -> Option<Rc<Ext>> { self.at.borrow().clone() }
    #[inline(always)]
    pub fn is_view(&self) -> bool { self.at.borrow().is_some() }
    /// It is what `x` is, and nothing has to be written there.
    pub fn views(&self, x: &Ext) -> bool { self.at.borrow().as_ref().map_or(false, |v| std::ptr::eq(&**v, x)) }
    pub fn borrow(&self) -> All<'_, C> { match self.place() { Some(x) => All::Own(C::read(&x)), None => All::Ref(self.l.borrow()) } }
    pub fn try_borrow(&self) -> Result<All<'_, C>, std::cell::BorrowError> { if self.is_view() { return Ok(self.borrow()); } self.l.try_borrow().map(All::Ref) }
    pub fn borrow_mut(&self) -> RefMut<'_, C> { self.all(); self.l.borrow_mut() }
    pub fn take(&self) -> C { self.all(); self.l.take() }
    /// From now on we have all of them, and whoever has the memory asks us.
    pub fn all(&self) {
        let Some(x) = self.place() else { return }; let l = C::read(&x);
        // They may change places, and a text that is still in memory would be overwritten by another one.
        l.any(&mut |v| { stays(v, 0); false });
        *self.at.borrow_mut() = None; *self.l.borrow_mut() = l;
        if Rc::strong_count(&x) > 1 { x.asks(self as *const Self as *const ()); } else { x.kids.take(); }
    }
    /// Everything that we have ourselves: an element that nobody asked for is only in memory.
    pub fn any(&self, mut f: impl FnMut(&V) -> bool) -> bool { match self.place() { Some(x) => { let l = x.kids.borrow().held(); l.into_iter().any(|k| f(&k.1)) } None => self.l.borrow().any(&mut f) } }
    pub fn every(&self, mut f: impl FnMut(&V) -> bool) -> bool { !self.any(|v| !f(v)) }
    pub(crate) fn lone(&self) -> bool { match &*self.at.borrow() { Some(x) => Rc::strong_count(x) == 1 && !x.kids.borrow().any(|k| !lone(k)), None => !self.l.borrow().any(&mut |v| !lone(v)) } }
    /// It was written back, and nobody has a part of what we have: the memory is enough.
    pub fn back(&self, x: Rc<Ext>) -> bool { if self.is_view() || x.row().is_none() && x.book().is_none() || !self.lone() { return false; } let l = self.l.take(); *self.at.borrow_mut() = Some(x); drop(l); true }
    /// The contents of `new`, for a list that somebody has. `false`: they have to be compared one by one.
    pub fn become_(&self, new: &Self) -> bool {
        let Some(x) = new.place() else { self.all(); return false };
        if self.views(&x) { refresh(&x); return true; }
        if !self.lone() { self.all(); return false; }
        let l = (self.l.take(), self.at.replace(Some(x))); drop(l); true
    }
}
/// For a place that is an element itself.
unsafe fn here(p: *const (), _: usize) -> *const () { p }
impl Items {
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
        if !v.is_plain() || !see_at(&x, unsafe { (row.at)(p, i) }, row.see).is_plain() { let Some(old) = get(&x, i) else { return false }; let at = x.home(); let k = x.kids.borrow_mut().put(i, v.clone()); drop(k); over(old, Some(at)); return true; }
        // The `&mut [X]` may be gone before what it points to is.
        if x.outside() { if row.part { crate::again::writes(unsafe { (row.at)(p, i) } as *mut (), here, 0, row.size); } else { crate::again::writes(p as *mut (), row.at, i, row.size); } }
        let p = unsafe { (row.at)(p, i) } as *mut ();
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
        let was = first(p);
        let (ok, _end) = x.storing(true, || Some(unsafe { (row.add)(p, i, v.clone()) })); if ok != Some(true) { return false; }
        if first(p) != was { if row.flat { crate::again::moved(was as usize, was as usize + n * row.size); } else { crate::again::moved_any(); } }
        if x.outside() { if i == n { crate::again::grows(p, row.cut, n); } else { crate::again::did(); } }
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
            v if v.is_plain() || matches!(v, V::S(_)) => { stays(&v, 0); if x.outside() { crate::again::did(); } unsafe { (row.lose)(p, i, true) }; v }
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
        if x.outside() { if row.part { for k in [i, j] { crate::again::writes(unsafe { (row.at)(p, k) } as *mut (), here, 0, row.size); } } else { crate::again::swaps(p, row.swap, i, j); } }
        unsafe { (row.swap)(p, i, j) }; refresh(&x); x.wrote(); true
    }
    /// Each that we have, with the one in the same place there.
    pub fn pairs(&self, to: &Items, mut f: impl FnMut(&V, &V)) {
        match self.place() { Some(x) => { let l = x.kids.borrow().held(); for (i, k) in l { if let Some(n) = to.get(i) { f(&k, &n); } } } None => for (a, b) in self.l.borrow().iter().zip(to.borrow().iter()) { f(a, b); } }
    }

}
impl Pairs {
    pub fn len(&self) -> usize { match &*self.at.borrow() { Some(x) => { let (p, b) = read(x); unsafe { (b.len)(p) } } None => self.l.borrow().len() } }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// Where the value for this key is. `None`: all of it is needed to say that.
    fn find(&self, k: &V) -> Option<(Rc<Ext>, Book, *mut (), Option<*const ()>)> { let x = self.place()?; let (p, b) = read(&x); let at = unsafe { (b.find)(p, k) }?; Some((x, b, p as *mut (), at)) }
    pub fn has(&self, k: &V) -> bool { match self.find(k) { Some(f) => f.3.is_some(), None => self.borrow().contains_key(&K(k.clone())) } }
    pub fn get(&self, k: &V) -> Option<V> {
        let Some((x, b, _, at)) = self.find(k) else { return self.borrow().get(&K(k.clone())).cloned() };
        let at = at?; if b.set { return Some(V::Unit); } Some(one(&x, at as usize, at, b.see, || Some(asks_for(k))))
    }
    /// The first or the last key.
    pub fn end(&self, last: bool) -> Option<V> {
        if let Some(x) = self.place() { let (p, b) = read(&x); if b.sorted { return x.within(|| unsafe { (b.end)(p, last) }); } }
        let l = self.borrow(); if last { l.keys().next_back() } else { l.keys().next() }.map(|k| k.0.clone())
    }
    /// What was there before.
    pub fn insert(&self, k: V, v: V, home: Option<Home>) -> Option<V> {
        if let Some(old) = self.put(&k, &v) { return old; }
        // The new one goes where that was.
        let mut l = self.borrow_mut(); let k = K(k); let old = l.get(&k).cloned().map(|x| leave(x, home)); l.insert(k, v); old
    }
    /// `None`: that is not possible right there.
    fn put(&self, k: &V, v: &V) -> Option<Option<V>> {
        let (x, b, p, at) = self.find(k)?; if x.shared { return None; }
        if let Some(at) = at {
            if b.set { return Some(Some(V::Unit)); }
            let old = one(&x, at as usize, at, b.see, || Some(asks_for(k)));
            if !v.is_plain() || !old.is_plain() { let old = leave(old, Some(x.home())); let n = { let mut l = x.kids.borrow_mut(); l.keys.insert(at as usize, asks_for(k)); l.put(at as usize, v.clone()) }; drop(n); return Some(Some(old)); }
            let c = x.within(|| unsafe { (b.put)(at as *mut (), v) })?;
            if c { if x.outside() { let (k, old) = (asks_for(k), old.clone()); crate::again::undoes(p, move || unsafe { if let Some(Some(at)) = (b.find)(p, &k) { (b.put)(at as *mut (), &old); } }); } x.wrote(); }
            return Some(Some(old));
        }
        if x.flush().is_none() { return None; }
        let (p, _) = read(&x); let mut new = None; let plain = v.is_plain();
        // It gets a key of its own.
        let key = match k { V::Ext(k) => k.dup()?, k => k.clone() };
        if !plain { crate::again::moved_any(); }
        let (_, _end) = x.storing(true, || { new = unsafe { (b.add)(p as *mut (), key, v.clone()) }; Some(true) }); let at = new?;
        if x.outside() { let k = asks_for(k); if plain && !matches!(k, V::Ext(_)) { crate::again::undoes(p as *mut (), move || unsafe { (b.lose)(p as *mut (), &k, true); }); } else { crate::again::did(); } }
        refresh(&x);
        if !plain && !lone(v) { let n = one(&x, at as usize, at, b.see, || Some(asks_for(k))); if let V::Ext(_) = n { kept_as(v, n); } }
        x.wrote(); Some(None)
    }
    /// The value of this one, out of the map.
    pub fn remove(&self, k: &V, home: Option<Home>) -> Option<V> {
        if let Some(r) = self.lose(k) { return r; }
        self.borrow_mut().remove(&K(k.clone())).map(|x| out(x, home))
    }
    fn lose(&self, k: &V) -> Option<Option<V>> {
        let (x, _, _, _) = self.find(k)?; if x.shared || x.flush().is_none() { return None; }
        let (x, b, p, at) = self.find(k)?; let Some(at) = at else { return Some(None) };
        let (v, drops) = if b.set { (V::Unit, true) } else { match one(&x, at as usize, at, b.see, || Some(asks_for(k))) {
            V::Ext(k) => { if k.shared || k.addr() != at || !x.has(&V::Ext(k.clone())) { return None; } let v = k.move_out()?; vacant_in(at as usize, k.vt.size); if let V::Ext(n) = &v { k.follow(n); } (v, false) }
            v if v.is_plain() || matches!(v, V::S(_)) => { stays(&v, 0); (v, true) }
            _ => return None,
        } };
        { let mut l = x.kids.borrow_mut(); let old = (l.by.remove(&(at as usize)), l.keys.remove(&(at as usize))); drop(l); drop(old); }
        if x.outside() { crate::again::did(); }
        unsafe { (b.lose)(p, k, drops) }; refresh(&x); x.wrote(); Some(Some(v))
    }
    pub fn clear(&self, home: Option<Home>) {
        if let Some(x) = self.place() { if !x.shared && x.flush().is_some() && !x.kids.borrow().any(|k| !lone(k)) {
            for (_, k) in x.kids.take().all() { if let V::Ext(k) = k { k.close(); } }
            if x.outside() { crate::again::did(); } let (p, b) = read(&x); unsafe { (b.clear)(p as *mut ()) }; return x.wrote();
        } }
        let l = std::mem::take(&mut *self.borrow_mut()); for x in l.into_values() { over(x, home); }
    }
}
/// A key that stays when the one that was asked for is gone.
fn asks_for(k: &V) -> V { match k { V::S(s) => sstr(&s.borrow()), V::Str(s) => sstr(s), V::Ext(x) if x.whole() => x.dup().unwrap_or_else(|| k.clone()), k => k.clone() } }
