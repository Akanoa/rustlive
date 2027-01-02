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

/// The type of an element. `sh`: it is behind a `&`.
#[derive(Clone, Copy)]
pub struct Elem {
    pub vt: &'static Vt, sh: bool, pub size: usize,
    /// A number or the like: nothing has to be known to see it, and nobody has it as a part of this list.
    num: Option<See>,
}
impl Elem {
    const fn new(vt: &'static Vt, sh: bool) -> Elem { Elem { vt, sh, size: vt.size, num: if vt.prim { vt.see } else { None } } }
    #[inline]
    pub unsafe fn see(&self, p: *const ()) -> V { match self.num { Some(f) => f(p, false, self.vt), None => crate::of::see_at(p, self.sh, self.vt) } }
}
/// A place for one of them, or a few, on the way.
pub(crate) struct Tmp(pub *mut (), std::alloc::Layout);
impl Tmp {
    pub fn of(vt: &Vt) -> Tmp { Tmp::new(vt.size, vt.align, 1) }
    pub fn new(size: usize, align: usize, n: usize) -> Tmp { let l = std::alloc::Layout::from_size_align(size * n, align).unwrap(); Tmp(if l.size() == 0 { align as *mut () } else { unsafe { std::alloc::alloc(l) as *mut () } }, l) }
}
impl Drop for Tmp { fn drop(&mut self) { if self.1.size() > 0 { unsafe { std::alloc::dealloc(self.0 as *mut u8, self.1) } } } }

/// What can be done with a list of this type.
#[derive(Clone, Copy)]
pub struct Row {
    pub e: Elem,
    /// Where the first one is, if they lie next to each other, and how many there are.
    ends: Ends,
    at: unsafe fn(*const (), usize) -> *const (),
    /// They lie next to each other.
    pub flat: bool,
    /// If it can: a new one in its place, place for so many more, and it has so many now.
    grow: Option<(unsafe fn(*mut ()), unsafe fn(*mut (), usize), unsafe fn(*mut (), usize))>,
    /// If they do not lie next to each other: one more from there, and one less, which goes there.
    ring: Option<(unsafe fn(*mut (), usize, *const ()), unsafe fn(*mut (), usize, *mut ()))>,
    /// So many of them, from there on, as a `&[X]` or a `&mut [X]`.
    some: unsafe fn(*const (), usize) -> V, some_mut: unsafe fn(*mut (), usize) -> V,
    /// It stays as long as it is. And: nobody can write there.
    pub part: bool, still: bool,
    /// The size of the list itself.
    me: usize,
}
type Ends = unsafe fn(*const ()) -> (*const (), usize);
/// What a list can do, whatever is in it.
pub trait List {
    type X;
    /// Where its first one is and how many there are, if that is the same for any `X`.
    const ENDS: Option<Ends> = None;
    const FLAT: bool = true; const GROWS: bool = false; const PART: bool = false; const STILL: bool = false;
    fn many(&self) -> usize;
    fn nth(&self, i: usize) -> *const Self::X;
    fn fresh() -> Self where Self: Sized { unreachable!() }
    fn room(&mut self, _: usize) {}
    unsafe fn set(&mut self, _: usize) {}
    unsafe fn add(&mut self, _: usize, _: *const Self::X) {}
    unsafe fn take(&mut self, _: usize, _: *mut Self::X) {}
}
macro_rules! flat { ([$($g:tt)*] $t:ty $(, $more:item)*) => { impl<$($g)*> List for $t { type X = X; fn many(&self) -> usize { self.len() } fn nth(&self, i: usize) -> *const X { unsafe { self.as_ptr().add(i) } } $($more)* } } }
flat!([X] Vec<X>, const GROWS: bool = true;, fn fresh() -> Self { vec![] }, fn room(&mut self, n: usize) { self.reserve(n) }, unsafe fn set(&mut self, n: usize) { self.set_len(n) });
flat!([X, const N: usize] [X; N]); flat!([X] Box<[X]>, const ENDS: Option<Ends> = Some(wide);); flat!([X] Rc<[X]>, const STILL: bool = true;); flat!([X] std::sync::Arc<[X]>, const STILL: bool = true;); flat!(['a, X] &'a [X], const STILL: bool = true;, const ENDS: Option<Ends> = Some(wide);); flat!(['a, X] &'a mut [X], const PART: bool = true;, const ENDS: Option<Ends> = Some(wide););
impl<X> List for VecDeque<X> { type X = X; const FLAT: bool = false; const GROWS: bool = true; fn many(&self) -> usize { self.len() } fn nth(&self, i: usize) -> *const X { &self[i] } fn fresh() -> Self { VecDeque::new() } unsafe fn add(&mut self, i: usize, x: *const X) { self.insert(i, x.read()) } unsafe fn take(&mut self, i: usize, to: *mut X) { to.write(self.remove(i).unwrap()) } }
/// `&[X]`, `&mut [X]` and `Box<[X]>` are all the same pointer.
unsafe fn wide(p: *const ()) -> (*const (), usize) { let l = *(p as *const *const [()]); (l as *const (), l.len()) }
/// The table for one type.
pub const fn row<T: List>(x: &'static Vt, sh: bool) -> Row {
    unsafe fn ends<T: List>(p: *const ()) -> (*const (), usize) { let l = &*(p as *const T); (if T::FLAT { l.nth(0) as *const () } else { std::ptr::null() }, l.many()) }
    unsafe fn at<T: List>(p: *const (), i: usize) -> *const () { (*(p as *const T)).nth(i) as *const () }
    unsafe fn fresh<T: List>(p: *mut ()) { (p as *mut T).write(T::fresh()) }
    unsafe fn room<T: List>(p: *mut (), n: usize) { (*(p as *mut T)).room(n) }
    unsafe fn set<T: List>(p: *mut (), n: usize) { (*(p as *mut T)).set(n) }
    unsafe fn add<T: List>(p: *mut (), i: usize, x: *const ()) { (*(p as *mut T)).add(i, x as *const T::X) }
    unsafe fn take<T: List>(p: *mut (), i: usize, to: *mut ()) { (*(p as *mut T)).take(i, to as *mut T::X) }
    #[cfg(feature = "live")] unsafe fn some<X>(p: *const (), n: usize) -> V { crate::any::Shape::to_v(std::slice::from_raw_parts(p as *const X, n)) }
    #[cfg(feature = "live")] unsafe fn some_mut<X>(p: *mut (), n: usize) -> V { crate::any::Shape::to_v(std::slice::from_raw_parts_mut(p as *mut X, n)) }
    #[cfg(not(feature = "live"))] unsafe fn some<X>(_: *const (), _: usize) -> V { unreachable!() }
    #[cfg(not(feature = "live"))] unsafe fn some_mut<X>(_: *mut (), _: usize) -> V { unreachable!() }
    Row { e: Elem::new(x, sh), ends: match T::ENDS { Some(f) => f, None => ends::<T> }, at: at::<T>, flat: T::FLAT, grow: if T::GROWS { Some((fresh::<T>, room::<T>, set::<T>)) } else { None }, ring: if T::GROWS && !T::FLAT { Some((add::<T>, take::<T>)) } else { None }, some: some::<T::X>, some_mut: some_mut::<T::X>, part: T::PART, still: T::STILL, me: std::mem::size_of::<T>() }
}
impl Row {
    pub fn grows(&self) -> bool { self.grow.is_some() }
    pub unsafe fn len(&self, p: *const ()) -> usize { (self.ends)(p).1 }
    pub unsafe fn at(&self, p: *const (), i: usize) -> *const () { (self.at)(p, i) }
    /// That one, if there are so many.
    #[inline]
    pub unsafe fn nth(&self, p: *const (), i: usize) -> Option<*const ()> { let (first, n) = (self.ends)(p); if i >= n { None } else if self.flat { Some((first as *const u8).add(i * self.e.size) as *const ()) } else { Some((self.at)(p, i)) } }
    pub unsafe fn ends(&self, p: *const ()) -> (*const (), usize) { (self.ends)(p) }
    /// A new one there, with a place for so many.
    pub unsafe fn fill(&self, p: *mut (), n: usize) { let g = self.grow.unwrap(); (g.0)(p); (g.1)(p, n); }
    /// Takes all of them out.
    pub unsafe fn empty(&self, p: *mut (), f: &mut dyn FnMut(*mut (), &'static Vt) -> V) -> Vec<V> {
        let n = self.len(p);
        if let Some(r) = self.ring { let t = Tmp::of(self.e.vt); return (0..n).map(|_| { (r.1)(p, 0, t.0); f(t.0, self.e.vt) }).collect(); }
        let l = (0..n).map(|i| f(self.at(p, i) as *mut (), self.e.vt)).collect(); if let Some(g) = self.grow { (g.2)(p, 0); } l
    }
    /// One more at the end, if this makes one.
    pub unsafe fn push_by(&self, p: *mut (), make: &mut dyn FnMut(*mut ()) -> bool) -> bool { let t = Tmp::of(self.e.vt); if !make(t.0) { return false; } self.insert(p, self.len(p), t.0); true }
    /// One more, from there.
    unsafe fn insert(&self, p: *mut (), i: usize, x: *const ()) {
        if let Some(r) = self.ring { return (r.0)(p, i, x); }
        let (g, n, size) = (self.grow.unwrap(), self.len(p), self.e.size); (g.1)(p, 1);
        let at = self.at(p, i) as *mut (); copy(at, (at as *mut u8).add(size) as *mut (), (n - i) * size); copy(x, at, size); (g.2)(p, n + 1);
    }
    pub unsafe fn add(&self, p: *mut (), i: usize, v: V) -> bool { let t = Tmp::of(self.e.vt); if !crate::of::make_at(t.0, v, self.e.vt) { return false; } self.insert(p, i, t.0); true }
    /// Without this one, which is dropped, or was taken out before.
    pub unsafe fn lose(&self, p: *mut (), i: usize, drop: bool) {
        let t = Tmp::of(self.e.vt);
        if let Some(r) = self.ring { (r.1)(p, i, t.0); } else { let (n, size) = (self.len(p), self.e.size); let at = self.at(p, i) as *mut (); copy(at, t.0, size); copy((at as *const u8).add(size) as *const (), at, (n - i - 1) * size); (self.grow.unwrap().2)(p, n - 1); }
        if let (true, Some(d)) = (drop, self.e.vt.drop) { d(t.0); }
    }
    /// Only so many of them.
    pub unsafe fn cut(&self, p: *mut (), to: usize) {
        let n = self.len(p); if to >= n { return; }
        if self.ring.is_some() { for _ in to..n { self.lose(p, to, true); } return; }
        let l: Vec<*const ()> = if self.e.vt.drop.is_some() { (to..n).map(|i| self.at(p, i)).collect() } else { vec![] };
        (self.grow.unwrap().2)(p, to); if let Some(d) = self.e.vt.drop { for x in l { d(x as *mut ()); } }
    }
    /// These two change places.
    pub unsafe fn swap(&self, p: *mut (), i: usize, j: usize) {
        let (a, b, t) = (self.at(p, i) as *mut (), self.at(p, j) as *mut (), Tmp::of(self.e.vt)); let n = self.e.size; copy(a, t.0, n); copy(b, a, n); copy(t.0, b, n);
    }
    /// All of them, if it is about to go.
    pub unsafe fn list(&self, p: *const ()) -> Vec<V> { (0..self.len(p)).map(|i| self.e.see(self.at(p, i))).collect() }
    /// The whole list agrees with this one.
    pub unsafe fn store(&self, p: *mut (), v: &V) -> Option<bool> {
        if self.still { return Some(false); }
        let V::A(a) = &crate::rt::look(v.clone()) else { return None };
        let (new, size) = (a.v.borrow().to_vec(), self.e.size);
        if self.grow.is_none() && new.len() != self.len(p) { return None; }
        if new.iter().any(crate::rt::gone) { return Some(false); }
        // Where the elements of the new one are to be, for as long as it takes.
        let made = |l: &[V], had: &dyn Fn(usize, &V) -> Option<Option<*const ()>>| -> Option<Tmp> {
            let t = Tmp::new(size, self.e.vt.align, l.len());
            for (i, v) in l.iter().enumerate() { let to = (t.0 as *mut u8).add(i * size) as *mut (); match had(i, v)? { Some(x) => copy(x, to, size), None => if !crate::of::make_at(to, v.clone(), self.e.vt) { return None; } } }
            Some(t)
        };
        // Elements that were taken out may still be in use, so their memory stays.
        let renew = |t: &Tmp, n: usize| { let g = self.grow.unwrap(); (g.0)(p); if self.ring.is_some() { for i in 0..n { self.insert(p, i, (t.0 as *const u8).add(i * size) as *const ()); } } else { (g.1)(p, n); copy(t.0, self.at(p, 0) as *mut (), n * size); (g.2)(p, n); } };
        if self.grow.is_some() && vacant_in(p as usize, self.me) { let t = made(&new, &|_, _| Some(None))?; renew(&t, new.len()); return Some(true); }
        let len = self.len(p); let spots: Vec<*const ()> = (0..len).map(|i| self.at(p, i)).collect();
        let first = spots.first().map(|x| self.e.see(*x)); let plain = !matches!(&first, Some(V::Ext(_)));
        // Which element of the old list is this? What is behind a `Box` is found there.
        let search = !plain && (self.ring.is_some() || matches!((&first, spots.first()), (Some(V::Ext(e)), Some(x)) if e.addr() != *x && e.vt.size > 0));
        let by: HashMap<usize, usize> = if search { spots.iter().enumerate().filter_map(|(i, x)| if let V::Ext(e) = self.e.see(*x) { Some((e.addr() as usize, i)) } else { None }).collect() } else { HashMap::new() };
        let which = |v: &V| -> Option<usize> { let V::Ext(e) = v else { return None }; if search { return by.get(&(e.addr() as usize)).copied(); } let d = (e.addr() as usize).wrapping_sub(*spots.first()? as usize); if size > 0 && d % size == 0 && d / size < len { Some(d / size) } else { None } };
        if new.len() >= len && (plain || size == 0 && self.grow.is_none() || new[..len].iter().enumerate().all(|(i, v)| match which(v) { Some(k) => k == i, None => self.grow.is_none() })) {
            // Nothing moved. There may be changes inside, and more at the end.
            let mut changed = new.len() > len;
            for (x, v) in spots.iter().zip(&new) { changed |= crate::of::put_at(*x as *mut (), v, self.e.vt)?; }
            for (i, v) in new.iter().enumerate().skip(len) { if !self.add(p, i, v.clone()) { return None; } }
            return Some(changed);
        }
        if plain { for (x, v) in spots.iter().zip(&new) { crate::of::put_at(*x as *mut (), v, self.e.vt)?; } self.cut(p, new.len()); return Some(true); }
        let used = RefCell::new(vec![false; len]);
        // On failure nothing has changed yet.
        let t = made(&new, &|_, v| match which(v).filter(|i| !used.borrow()[*i]) { Some(i) => { if let V::Ext(e) = v { e.flush()?; } used.borrow_mut()[i] = true; Some(Some(spots[i])) } None => Some(None) })?;
        // Whatever was moved out of here has something in its place again. What is not used any more is not dropped.
        for x in &spots { vacant_in(*x as usize, size); }
        if self.grow.is_some() { renew(&t, new.len()); } else { for (i, x) in spots.iter().enumerate() { copy((t.0 as *const u8).add(i * size) as *const (), *x as *mut (), size); } }
        Some(true)
    }
}
/// What can be done with a map or a set of this type.
#[derive(Clone, Copy)]
pub struct Book {
    k: &'static Vt, pub e: Elem,
    /// It has only keys, and it is sorted.
    pub set: bool, pub sorted: bool,
    len: unsafe fn(*const ()) -> usize,
    /// Where the value for this key is, or that is nowhere. In a set, where the key is.
    find: unsafe fn(*const (), *const ()) -> *const (),
    each: unsafe fn(*const (), &mut dyn FnMut(*const (), *const ())),
    /// A key that was not in there, and its value. Both are read from there.
    add: unsafe fn(*mut (), *const (), *const ()) -> *const (),
    /// Without this one. The value is dropped, or was taken out before.
    lose: unsafe fn(*mut (), *const (), bool),
    clear: unsafe fn(*mut ()), fresh: unsafe fn(*mut ()),
    /// Takes everything out.
    drain: unsafe fn(*mut (), &mut dyn FnMut(*mut (), *mut ())),
    /// The first or the last key.
    end: unsafe fn(*const (), bool) -> *const (),
    me: usize,
}
/// What a map can do, whatever is in it.
pub trait Map: Default {
    type K; type X;
    const SET: bool = false; const SORTED: bool = false;
    fn many(&self) -> usize;
    fn find(&self, k: &Self::K) -> *const Self::X;
    fn each(&self, f: &mut dyn FnMut(*const (), *const ()));
    fn add(&mut self, k: Self::K, x: Self::X) -> *const Self::X;
    fn take(&mut self, k: &Self::K) -> Option<Self::X>;
    fn none(&mut self);
    fn drain(self, f: &mut dyn FnMut(*mut (), *mut ()));
    fn end(&self, _: bool) -> *const Self::K { std::ptr::null() }
}
fn or_null<A>(x: Option<&A>) -> *const A { x.map_or(std::ptr::null(), |x| x) }
macro_rules! maps { ($([$($g:tt)*] $m:ty, $sorted:literal { $($end:tt)* })*) => { $(
    impl<$($g)*> Map for $m { type K = A; type X = B; const SORTED: bool = $sorted;
        fn many(&self) -> usize { self.len() } fn find(&self, k: &A) -> *const B { or_null(self.get(k)) } fn each(&self, f: &mut dyn FnMut(*const (), *const ())) { for (k, x) in self { f(k as *const A as *const (), x as *const B as *const ()) } }
        fn add(&mut self, k: A, x: B) -> *const B { self.entry(k).or_insert(x) } fn take(&mut self, k: &A) -> Option<B> { self.remove(k) } fn none(&mut self) { self.clear() } fn drain(self, f: &mut dyn FnMut(*mut (), *mut ())) { for x in self { let mut x = std::mem::ManuallyDrop::new(x); let (k, x) = &mut *x; f(k as *mut A as *mut (), x as *mut B as *mut ()) } } $($end)* } )* } }
maps!([A: Eq + Hash, B, S: BuildHasher + Default] HashMap<A, B, S>, false {} [A: Ord, B] BTreeMap<A, B>, true { fn end(&self, last: bool) -> *const A { or_null(if last { self.keys().next_back() } else { self.keys().next() }) } });
macro_rules! sets { ($([$($g:tt)*] $s:ty, $sorted:literal { $($end:tt)* })*) => { $(
    impl<$($g)*> Map for $s { type K = A; type X = (); const SET: bool = true; const SORTED: bool = $sorted;
        fn many(&self) -> usize { self.len() } fn find(&self, k: &A) -> *const () { or_null(self.get(k)) as *const () } fn each(&self, f: &mut dyn FnMut(*const (), *const ())) { for k in self { let k = k as *const A as *const (); f(k, k) } }
        fn add(&mut self, k: A, _: ()) -> *const () { self.insert(k); std::ptr::null() } fn take(&mut self, k: &A) -> Option<()> { if self.remove(k) { Some(()) } else { None } } fn none(&mut self) { self.clear() } fn drain(self, f: &mut dyn FnMut(*mut (), *mut ())) { for x in self { let mut x = std::mem::ManuallyDrop::new(x); let k = &mut *x as *mut A as *mut (); f(k, k) } } $($end)* } )* } }
sets!([A: Eq + Hash, S: BuildHasher + Default] HashSet<A, S>, false {} [A: Ord] BTreeSet<A>, true { fn end(&self, last: bool) -> *const A { or_null(if last { self.last() } else { self.first() }) } });
/// The table for one type.
pub const fn book<T: Map>(k: &'static Vt, x: &'static Vt) -> Book {
    unsafe fn len<T: Map>(p: *const ()) -> usize { (*(p as *const T)).many() }
    unsafe fn find<T: Map>(p: *const (), k: *const ()) -> *const () { (*(p as *const T)).find(&*(k as *const T::K)) as *const () }
    unsafe fn each<T: Map>(p: *const (), f: &mut dyn FnMut(*const (), *const ())) { (*(p as *const T)).each(f) }
    unsafe fn add<T: Map>(p: *mut (), k: *const (), x: *const ()) -> *const () { (*(p as *mut T)).add((k as *const T::K).read(), (x as *const T::X).read()) as *const () }
    unsafe fn lose<T: Map>(p: *mut (), k: *const (), drop: bool) { let x = (*(p as *mut T)).take(&*(k as *const T::K)); if !drop { std::mem::forget(x); } }
    unsafe fn clear<T: Map>(p: *mut ()) { (*(p as *mut T)).none() }
    unsafe fn fresh<T: Map>(p: *mut ()) { (p as *mut T).write(T::default()) }
    unsafe fn drain<T: Map>(p: *mut (), f: &mut dyn FnMut(*mut (), *mut ())) { (p as *mut T).read().drain(f) }
    unsafe fn end<T: Map>(p: *const (), last: bool) -> *const () { (*(p as *const T)).end(last) as *const () }
    Book { k, e: Elem::new(x, false), set: T::SET, sorted: T::SORTED, len: len::<T>, find: find::<T>, each: each::<T>, add: add::<T>, lose: lose::<T>, clear: clear::<T>, fresh: fresh::<T>, drain: drain::<T>, end: end::<T>, me: std::mem::size_of::<T>() }
}
impl Book {
    /// Maps are looked at through a copy of their keys.
    unsafe fn key(&self, k: *const ()) -> V { match crate::of::see_at(k, true, self.k) { V::Ext(e) => e.dup().unwrap_or(V::Ext(e)), v => v } }
    pub unsafe fn renew(&self, p: *mut ()) { (self.fresh)(p) }
    /// Takes everything out, and it is gone.
    pub unsafe fn empty(&self, p: *mut ()) -> Vec<(V, V)> { let mut l = vec![]; (self.drain)(p, &mut |k, x| l.push((crate::of::own_at(k, self.k), if self.set { V::Unit } else { crate::of::own_at(x, self.e.vt) }))); l }
    pub unsafe fn len(&self, p: *const ()) -> usize { (self.len)(p) }
    /// With this key: where it is, or with one that is made for that.
    unsafe fn with<X>(&self, k: &V, f: impl FnOnce(*const ()) -> X) -> Option<X> {
        if let V::Ext(x) = k { if let Some(p) = x.find_as(self.k.id) { return Some(f(p)); } }
        let t = Tmp::of(self.k); if !crate::of::make_at(t.0, twin(k), self.k) { return None; }
        let r = f(t.0); if let Some(d) = self.k.drop { d(t.0); } Some(r)
    }
    /// Where the value for this key is. `None`: the key cannot be made. `Some(None)`: it is not in there.
    pub unsafe fn find(&self, p: *const (), k: &V) -> Option<Option<*const ()>> { self.with(k, |k| { let x = (self.find)(p, k); if x.is_null() { None } else { Some(x) } }) }
    /// All keys, and where their values are.
    pub unsafe fn each(&self, p: *const (), f: &mut dyn FnMut(V, *const ())) { (self.each)(p, &mut |k, x| f(self.key(k), x)) }
    pub unsafe fn add(&self, p: *mut (), k: V, v: V) -> Option<*const ()> {
        let (a, b) = (Tmp::of(self.k), Tmp::of(self.e.vt));
        if !crate::of::make_at(a.0, k, self.k) { return None; } if !crate::of::make_at(b.0, v, self.e.vt) { if let Some(d) = self.k.drop { d(a.0); } return None; }
        Some((self.add)(p, a.0, b.0))
    }
    pub unsafe fn lose(&self, p: *mut (), k: &V, drop: bool) { self.with(k, |k| (self.lose)(p, k, drop)); }
    pub unsafe fn clear(&self, p: *mut ()) { (self.clear)(p) }
    pub unsafe fn end(&self, p: *const (), last: bool) -> Option<V> { let k = (self.end)(p, last); if k.is_null() { None } else { Some(self.key(k)) } }
    pub unsafe fn map(&self, p: *const ()) -> BTreeMap<K, V> {
        let mut l = vec![]; self.each(p, &mut |k, x| l.push((k, x))); if let (true, Some(k)) = (self.sorted, l.first()) { ranked(&k.0); }
        l.into_iter().map(|(k, x)| (K(k), if self.set { V::Unit } else { self.e.see(x) })).collect()
    }
    /// The whole map agrees with this one.
    pub unsafe fn store(&self, p: *mut (), v: &V) -> Option<bool> {
        let V::M(m) = &crate::rt::look(v.clone()) else { return None };
        let new: Vec<(V, V)> = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect();
        if new.iter().any(|x| crate::rt::gone(&x.1)) { return Some(false); }
        let mut changed = vacant_in(p as usize, self.me); if changed { (self.fresh)(p); }
        let (mut had, mut more) = (HashSet::new(), vec![]);
        for (k, v) in new { match self.find(p, &k)? { Some(x) => { if !self.set { changed |= crate::of::put_at(x as *mut (), &v, self.e.vt)?; } had.insert(x as usize); } None => more.push((k, v)) } }
        if had.len() < self.len(p) {
            // Some are gone. Like in a `Vec`, what was taken out may still be in use.
            let old = Tmp::new(self.me, 16, 1); copy(p, old.0, self.me); (self.fresh)(p);
            (self.each)(old.0, &mut |k, x| if had.contains(&(x as usize)) { (self.add)(p, k, x); } else { vacant_in(x as usize, self.e.size); });
            changed = true;
        }
        changed |= !more.is_empty();
        // Our view of it stays, so nothing is taken out of there.
        for (k, v) in more { self.add(p, twin(&k), v)?; }
        Some(changed)
    }
}
/// Another one like it, if it would be moved.
fn twin(k: &V) -> V { match k { V::Ext(x) if x.whole() => x.dup().unwrap_or_else(|| k.clone()), V::D(_) | V::A(_) | V::M(_) => k.twin().unwrap_or_else(|| k.clone()), k => k.clone() } }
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
    pub fn pairs(&self) -> Vec<(V, V)> { self.by.iter().filter_map(|(i, v)| Some((self.keys.get(i)?.clone(), v.clone()))).collect() }
    pub fn any(&self, f: impl FnMut(&V) -> bool) -> bool { self.by.values().any(f) }
    /// Those from there on are one further, or one less.
    fn shift(&mut self, from: usize, by: isize) { let l = std::mem::take(&mut self.by); self.by = l.into_iter().map(|(i, v)| (if i >= from { (i as isize + by) as usize } else { i }, v)).collect(); self.order = self.by.keys().copied().collect(); }
    pub fn put(&mut self, i: usize, v: V) -> Option<V> { let old = self.by.insert(i, v); if old.is_none() { self.order.push(i); } old }
}
/// It is where that element is, and changes there.
fn in_place(x: &Ext, v: &V, at: *const ()) -> Option<bool> { let V::Ext(k) = v else { return Some(false) }; if k.addr() == at { return Some(true); } if x.has(v) { return None; } Some(false) }
fn look_at(x: &Ext, at: *const (), e: &Elem) -> V { x.within(|| unsafe { e.see(at) }) }
/// The element `i`, which is there. `key`: that of a map.
fn one(x: &Ext, i: usize, at: *const (), e: &Elem, key: impl FnOnce() -> Option<V>) -> V {
    if let (Some(f), true) = (e.num, x.kids.borrow().is_empty()) { return unsafe { f(at, false, e.vt) }; }
    let had = if x.kids.borrow().is_empty() { None } else { x.kids.borrow().by.get(&i).cloned() };
    if let Some(o) = had.as_ref().filter(|o| in_place(x, o, at).is_some()) { return o.clone(); }
    let v = look_at(x, at, e);
    if match &v { V::Ext(k) => k.shared, v => x.shared || !v.is_obj() } { return v; }
    // Behind a `Box`, or it is somewhere else now.
    if let (Some(V::Ext(o)), V::Ext(k)) = (&had, &v) { if o.vt.id == k.vt.id && o.addr() == k.addr() { return V::Ext(o.clone()); } }
    tidy(x); let mut k = x.kids.borrow_mut(); k.put(i, v.clone()); if let Some(n) = key() { k.keys.insert(i, n); } drop(k); v
}
/// Is there something like that among the values of a map? In whatever order they are.
pub(crate) fn in_map(x: &Ext, f: &mut dyn FnMut(&V) -> bool) -> bool {
    let Some((p, b)) = x.book() else { return false }; if b.set { return false; }
    let mut l = vec![]; x.within(|| unsafe { b.each(p, &mut |_, at| l.push(at)) }); l.into_iter().any(|at| f(&look_at(x, at, &b.e)))
}
pub(crate) fn length(x: &Ext) -> usize { now(x).1 }
pub(crate) fn get(x: &Ext, i: usize) -> Option<V> {
    let Some((p, row)) = x.row() else { gone(x) }; let at = unsafe { row.nth(p, i) }?;
    Some(one(x, i, at, &row.e, || None))
}
/// `l[i]` and `l.len()` of a list in memory, without making the list for it. `None`: not that easy.
pub fn nth(x: &Ext, i: usize) -> Option<V> { if !x.plain_row() { return None; } num(x, i).or_else(|| get(x, i)) }
pub fn count(x: &Ext) -> Option<usize> { if !x.plain_row() { return None; } let (p, row) = x.row()?; Some(unsafe { row.len(p) }) }
/// The shortest way to a number.
#[inline]
fn num(x: &Ext, i: usize) -> Option<V> { let (p, row) = x.row()?; let f = row.e.num?; if !x.kids.borrow().is_empty() { return None; } unsafe { row.nth(p, i).map(|at| f(at, false, row.e.vt)) } }
/// Where that element is, if it is still there, and what can be done with it.
fn spot(x: &Ext, i: usize) -> Option<(*const (), &'static Elem)> {
    if let Some((p, row)) = x.row() { return unsafe { row.nth(p, i) }.map(|at| (at, &row.e)); }
    let (_, book) = x.book()?; Some((i as *const (), &book.e))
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
    let mine = lone(&k) && !crate::value::led(&k); x.kids.borrow_mut().by.insert(i, k.clone()); if !mine { return false; }
    if write(x, vec![(i, k)]).is_none() { return false; }
    let mut l = x.kids.borrow_mut(); let old = (l.by.remove(&i), l.keys.remove(&i)); drop(l); drop(old); true
}
/// Compiled code may have moved it since.
#[inline]
fn now(x: &Ext) -> (*const (), usize, &'static Row) { let Some((p, row)) = x.row() else { gone(x) }; (p, unsafe { row.len(p) }, row) }
fn read(x: &Ext) -> (*const (), &'static Book) { x.book().unwrap_or_else(|| gone(x)) }
#[cold]
fn gone(x: &Ext) -> ! { panic!("rustlive: not supported: a list or map that is not there any more, of {}", x.vt.rust()) }
/// Memory gets what changed in these. `None` if that is not possible.
pub fn write(x: &Ext, l: Vec<(usize, V)>) -> Option<()> {
    let mut rest = vec![];
    for (i, k) in l { let Some(s) = spot(x, i) else { continue }; match in_place(x, &k, s.0) { Some(false) => rest.push((i, k, s)), _ => if let V::Ext(k) = k { k.flush()?; } } }
    if rest.is_empty() { return Some(()); }
    let mut changed = vec![];
    let (r, _end) = x.storing(false, || { for (i, k, s) in &rest { if unsafe { crate::of::put_at(s.0 as *mut (), k, s.1.vt) }? { changed.push(*i); } } Some(!changed.is_empty()) });
    if r? {
        for (i, k, s) in rest { if !changed.contains(&i) { continue; } let k = kept_as(&k, look_at(x, s.0, s.1)); if x.kids.borrow().by.contains_key(&i) { let old = x.kids.borrow_mut().by.insert(i, k); drop(old); } }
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
        for (i, v) in k.by { let key = k.keys.get(&i); match key.and_then(|k| unsafe { book.find(p, k) }).flatten() { Some(at) => { n.put(at as usize, v); n.keys.insert(at as usize, key.unwrap().clone()); } None => gone.push(v) } }
        *x.kids.borrow_mut() = n; for v in gone { if let V::Ext(k) = v { k.close(); } }
        x.kids.borrow().held()
    } else { x.kids.borrow().held() };
    for (i, k) in l {
        let new = spot(x, i).map(|s| look_at(x, s.0, s.1));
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
        let (p, b) = read(x); let mut l = vec![]; x.within(|| unsafe { b.each(p, &mut |k, at| l.push((k, at))) });
        if let (true, Some(k)) = (b.sorted, l.first()) { ranked(&k.0); }
        let n = l.len(); let l: Vec<(K, V)> = l.into_iter().map(|(k, at)| { let v = if b.set { V::Unit } else { one(x, at as usize, at, &b.e, || Some(asks_for(&k))) }; (K(k), v) }).collect();
        let m: BTreeMap<K, V> = apart(|| l.into_iter().collect()); if m.len() != n { doubt(); } m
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
    pub fn ends(&self, id: TypeId) -> Option<(*const (), usize)> { let x = self.place()?; let row = x.row()?.1; if row.e.vt.id != id || !row.flat { return None; } x.sync(); let (p, n, _) = now(&x); if n == 0 { return None; } Some((unsafe { row.at(p, 0) }, n)) }

    pub fn len(&self) -> usize { match &*self.at.borrow() { Some(x) => now(x).1, None => self.l.borrow().len() } }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get(&self, i: usize) -> Option<V> { if let Some(x) = &*self.at.borrow() { if let Some(v) = num(x, i) { return Some(v); } } if let Some(x) = self.place() { return get(&x, i); } self.l.borrow().get(i).cloned() }
    pub fn first(&self) -> Option<V> { self.get(0) }
    /// These elements.
    pub fn some(&self, r: std::ops::Range<usize>) -> Vec<V> { match self.place() { Some(x) => r.filter_map(|i| get(&x, i)).collect(), None => self.l.borrow()[r].to_vec() } }
    /// The same as a list, which is where they are if this one is in memory. `mutable`: what is changed in it is changed there.
    pub fn slice(&self, r: std::ops::Range<usize>, mutable: bool) -> Option<V> {
        let x = self.place()?; let row = x.row()?.1; if !row.flat || mutable && x.shared { return None; }
        x.sync(); let (p, n, row) = now(&x); if r.end > n { return None; }
        let _l = lend_to(Some(Rc::new(vec![V::Ext(x)])));
        let p = if r.is_empty() { row.e.size.max(16) as *const () } else { unsafe { row.at(p, r.start) } };
        Some(unsafe { if mutable { (row.some_mut)(p as *mut (), r.len()) } else { (row.some)(p, r.len()) } })
    }
    /// Nobody can make one of its elements of this, and the one that is there would be gone before that is clear.
    pub fn bars(&self, v: &V) -> bool { !v.is_plain() && self.place().is_some_and(|x| !x.shared && x.row().is_some_and(|(_, r)| r.e.vt.drops() && !crate::of::fits_at(v, false, r.e.vt))) }
    /// `l[i] = v`, for a number or the like. `false`: that is not possible right there.
    pub fn set(&self, i: usize, v: &V) -> bool {
        let Some(x) = self.place() else { return false }; let Some((p, row)) = x.row() else { gone(&x) }; let Some(at) = (unsafe { row.nth(p, i) }) else { return false };
        if x.shared { return false; }
        // Something of ours, or in the place of something like that: it waits to be written, and the old one goes.
        if !v.is_plain() || row.e.num.is_none() && !look_at(&x, at, &row.e).is_plain() { let Some(old) = get(&x, i) else { return false }; let at = x.home(); let k = x.kids.borrow_mut().put(i, v.clone()); drop(k); over(old, Some(at)); return true; }
        // The `&mut [X]` may be gone before what it points to is.
        if x.outside() { if row.part { crate::again::writes(at as *mut (), here, 0, row.e.size); } else { crate::again::writes(p as *mut (), row.at, i, row.e.size); } }
        let put = || unsafe { crate::of::put_at(at as *mut (), v, row.e.vt) };
        match if row.e.num.is_some() { put() } else { x.within(put) } { Some(c) => { if c { x.wrote(); } true } None => false }
    }
    /// Ready to be changed as a list, where it is.
    fn whole(&self, longer: bool) -> Option<(Rc<Ext>, *mut (), usize, &'static Row)> {
        let x = self.place()?; let row = now(&x).2; if longer && !row.grows() || x.shared || x.flush().is_none() { return None; }
        let (p, n, row) = now(&x); Some((x, p as *mut (), n, row))
    }
    /// One more, before that one. `false`: not there, so all of them are needed.
    pub fn insert(&self, i: usize, v: &V) -> bool {
        let Some((x, p, n, row)) = self.whole(true) else { return false };
        let first = |p| if n > 0 { unsafe { row.at(p, 0) } } else { std::ptr::null() };
        let was = first(p);
        let (ok, _end) = x.storing(true, || Some(unsafe { row.add(p, i, v.clone()) })); if ok != Some(true) { return false; }
        if first(p) != was { if row.flat { crate::again::moved(was as usize, was as usize + n * row.e.size); } else { crate::again::moved_any(); } }
        if x.outside() { if i == n { crate::again::undoes(p, move || unsafe { row.cut(p, n) }); } else { crate::again::did(); } }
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
        let at = unsafe { row.at(p, i) };
        let v = match get(&x, i)? {
            V::Ext(k) => { if k.shared || k.addr() != at || !x.has(&V::Ext(k.clone())) { return None; } let v = k.move_out()?; vacant_in(at as usize, row.e.size); if let V::Ext(n) = &v { k.follow(n); } unsafe { row.lose(p, i, false) }; v }
            v if v.is_plain() && i + 1 == n => { if x.outside() { let v = v.clone(); crate::again::undoes(p, move || unsafe { row.add(p, i, v); }); } unsafe { row.cut(p, i) }; v }
            v if v.is_plain() || matches!(v, V::S(_)) => { stays(&v, 0); if x.outside() { crate::again::did(); } unsafe { row.lose(p, i, true) }; v }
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
        unsafe { row.cut(p, to) }; x.wrote(); true
    }
    pub fn swap(&self, i: usize, j: usize) -> bool {
        let Some((x, p, n, row)) = self.whole(false) else { return false }; if i >= n || j >= n { return false; }
        if x.outside() { if row.part { for k in [i, j] { crate::again::writes(unsafe { row.at(p, k) } as *mut (), here, 0, row.e.size); } } else { crate::again::undoes(p, move || unsafe { row.swap(p, i, j) }); } }
        unsafe { row.swap(p, i, j) }; refresh(&x); x.wrote(); true
    }
    /// Each that we have, with the one in the same place there.
    pub fn pairs(&self, to: &Items, mut f: impl FnMut(&V, &V)) {
        match self.place() { Some(x) => { let l = x.kids.borrow().held(); for (i, k) in l { if let Some(n) = to.get(i) { f(&k, &n); } } } None => for (a, b) in self.l.borrow().iter().zip(to.borrow().iter()) { f(a, b); } }
    }

}
impl Pairs {
    pub fn len(&self) -> usize { match &*self.at.borrow() { Some(x) => { let (p, b) = read(x); unsafe { b.len(p) } } None => self.l.borrow().len() } }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// Where the value for this key is. `None`: all of it is needed to say that.
    fn find(&self, k: &V) -> Option<(Rc<Ext>, &'static Book, *mut (), Option<*const ()>)> { let x = self.place()?; let (p, b) = read(&x); let at = unsafe { b.find(p, k) }?; Some((x, b, p as *mut (), at)) }
    pub fn has(&self, k: &V) -> bool { match self.find(k) { Some(f) => f.3.is_some(), None => self.borrow().contains_key(&K(k.clone())) } }
    pub fn get(&self, k: &V) -> Option<V> {
        let Some((x, b, _, at)) = self.find(k) else { return self.borrow().get(&K(k.clone())).cloned() };
        let at = at?; if b.set { return Some(V::Unit); } Some(one(&x, at as usize, at, &b.e, || Some(asks_for(k))))
    }
    /// The first or the last key.
    pub fn end(&self, last: bool) -> Option<V> {
        if let Some(x) = self.place() { let (p, b) = read(&x); if b.sorted { return x.within(|| unsafe { b.end(p, last) }); } }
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
            let old = one(&x, at as usize, at, &b.e, || Some(asks_for(k)));
            if !v.is_plain() || !old.is_plain() { let old = leave(old, Some(x.home())); let n = { let mut l = x.kids.borrow_mut(); l.keys.insert(at as usize, asks_for(k)); l.put(at as usize, v.clone()) }; drop(n); return Some(Some(old)); }
            let c = x.within(|| unsafe { crate::of::put_at(at as *mut (), v, b.e.vt) })?;
            if c { if x.outside() { let (k, old) = (asks_for(k), old.clone()); crate::again::undoes(p, move || unsafe { if let Some(Some(at)) = b.find(p, &k) { crate::of::put_at(at as *mut (), &old, b.e.vt); } }); } x.wrote(); }
            return Some(Some(old));
        }
        if x.flush().is_none() { return None; }
        let (p, _) = read(&x); let mut new = None; let plain = v.is_plain();
        // It gets a key of its own.
        let key = match k { V::Ext(k) => k.dup()?, k => k.clone() };
        if !plain { crate::again::moved_any(); }
        let (_, _end) = x.storing(true, || { new = unsafe { b.add(p as *mut (), key, v.clone()) }; Some(true) }); let at = new?;
        if x.outside() { let k = asks_for(k); if plain && !matches!(k, V::Ext(_)) { crate::again::undoes(p as *mut (), move || unsafe { b.lose(p as *mut (), &k, true); }); } else { crate::again::did(); } }
        refresh(&x);
        if !plain && !lone(v) { let n = one(&x, at as usize, at, &b.e, || Some(asks_for(k))); if let V::Ext(_) = n { kept_as(v, n); } }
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
        let (v, drops) = if b.set { (V::Unit, true) } else { match one(&x, at as usize, at, &b.e, || Some(asks_for(k))) {
            V::Ext(k) => { if k.shared || k.addr() != at || !x.has(&V::Ext(k.clone())) { return None; } let v = k.move_out()?; vacant_in(at as usize, k.vt.size); if let V::Ext(n) = &v { k.follow(n); } (v, false) }
            v if v.is_plain() || matches!(v, V::S(_)) => { stays(&v, 0); (v, true) }
            _ => return None,
        } };
        { let mut l = x.kids.borrow_mut(); let old = (l.by.remove(&(at as usize)), l.keys.remove(&(at as usize))); drop(l); drop(old); }
        if x.outside() { crate::again::did(); }
        unsafe { b.lose(p, k, drops) }; refresh(&x); x.wrote(); Some(Some(v))
    }
    pub fn clear(&self, home: Option<Home>) {
        if let Some(x) = self.place() { if !x.shared && x.flush().is_some() && !x.kids.borrow().any(|k| !lone(k)) {
            for (_, k) in x.kids.take().all() { if let V::Ext(k) = k { k.close(); } }
            if x.outside() { crate::again::did(); } let (p, b) = read(&x); unsafe { b.clear(p as *mut ()) }; return x.wrote();
        } }
        let l = std::mem::take(&mut *self.borrow_mut()); for x in l.into_values() { over(x, home); }
    }
}
/// A key that stays when the one that was asked for is gone.
fn asks_for(k: &V) -> V { match k { V::S(s) => sstr(&s.borrow()), V::Str(s) => sstr(s), V::Ext(x) if x.whole() => x.dup().unwrap_or_else(|| k.clone()), k => k.clone() } }
