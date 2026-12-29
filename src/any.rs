//! What the generator writes for a type that it sees, for one that it does not see: inside
//! of a generic function, `T` may be a number, a list of your own types, or a reference.
//! Which it is, is known when machine code is made (see `ask.rs`), and then these fit.
//!
//! The same rules as in `gen.rs`: `to_v`, `see` and `from_v` there.
use crate::list::{Book, List, Map, Row};
use crate::of::Of;
use crate::rt::*;
use crate::value::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hash};

/// A field like this is a number to us, without an address.
pub fn plain<T, X: Shape>(_: fn(&T) -> &X) -> bool { X::TABLE.prim.is_some() || X::TABLE.copy }
pub trait Shape: Sized {
    /// Hands it over.
    fn to_v(x: Self) -> V;
    /// It stays where it is. `sh`: behind a `&`, so never written to.
    fn see(x: &Self, sh: bool) -> V;
    fn from_v(v: V) -> Option<Self>;
    /// How to look into it.
    const TABLE: &'static Vt;
    /// Could it become one?
    fn fits(v: &V, by_ref: bool) -> bool;
    /// For a `&X` or `&mut X` argument.
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>>;
}
impl<X> Shape for X {
    default fn to_v(x: X) -> V { Of::own(x) }
    default fn see(x: &X, sh: bool) -> V { Of::lend(x, sh) }
    default fn from_v(v: V) -> Option<X> {
        if let Some(k) = crate::rt::boxed_dyn(std::any::type_name::<X>()) { return Of::box_from(&k, v); }
        Of::take(v)
    }
    default const TABLE: &'static Vt = X::VT;
    default fn fits(v: &V, by_ref: bool) -> bool {
        // Of a list or a map only the whole of it is one of a kind.
        if X::TABLE.open.is_some() && X::TABLE.key.is_empty() && X::PLAIN.is_none() { return match v { V::Ext(e) => e.vt.id == X::VT.id, V::A(_) | V::M(_) | V::D(_) => true, _ => false }; }
        <X as Of>::fits(v, by_ref) || !by_ref && crate::rt::boxed_dyn(std::any::type_name::<X>()).map_or(false, |k| crate::rt::boxes(&k))
    }
    /// What the interpreter made is only good for that if nothing in it lives elsewhere: that
    /// would be taken away from there.
    default fn arg(v: V, mutable: bool) -> Option<Arg<X>> {
        if !matches!(v, V::Ext(_)) && !whole(&v) { return None; }
        if let (V::Ext(_), None) = (&v, <X as Of>::ptr_to(&v)) { return Of::copied(v.clone()).map(|x| Arg::Own(Some(x), v, Back::No)).filter(|_| !mutable); }
        Of::arg_as(v, mutable, from, Shape::to_v)
    }
}
/// `self` in a default method of a trait. It need not have a size there.
pub trait Any { fn known(&self) -> bool; fn me(&self) -> V; fn me_mut(&mut self) -> V; }
impl<X: ?Sized> Any for X { default fn known(&self) -> bool { needs("a default method of a trait was edited, and is used by a type without a size"); false } default fn me(&self) -> V { nobody() } default fn me_mut(&mut self) -> V { nobody() } }
impl<X> Any for X { fn known(&self) -> bool { true } fn me(&self) -> V { Shape::to_v(self) } fn me_mut(&mut self) -> V { Shape::to_v(self) } }
fn nobody() -> V { panic!("rustlive: a default method of a trait that was edited, for a type without a size, needs a rebuild") }
/// Where there is nothing any more, or never was.
pub unsafe fn make<X>(p: *mut (), v: V) -> bool { match <X as Shape>::from_v(v) { Some(x) => { std::ptr::write(p as *mut X, x); true } None => false } }
/// For the types whose shape we know, whatever is in them.
trait Look: Sized {
    fn open(x: &Self) -> V;
    fn store(x: &mut Self, v: &V) -> Option<bool>;
    /// For a list: how to get to one of its elements.
    const ROW: Option<Row> = None;
    /// For a map or a set: how to find a key.
    const BOOK: Option<Book> = None;
    const LOOK: &'static Vt = &Vt { prim: None, open: Some(unsafe { opener::<Self>(Self::open) }), store: Some(unsafe { storer::<Self>(Self::store) }), row: Self::ROW, book: Self::BOOK, ..<Self as Known>::SHAPED };
}
fn there<X: Look>(x: &X, sh: bool) -> V { Ext::lend(x as *const X as *const (), X::LOOK, sh) }
fn see<X>(x: &X) -> V { Shape::see(x, false) }
fn from<X>(v: V) -> Option<X> { Shape::from_v(v) }
/// One like it. The value itself stays with the interpreter.
pub fn copied<X>(v: V) -> Option<X> {
    if !matches!(v, V::Ext(_)) && X::TABLE.open.is_some() && X::TABLE.key.is_empty() && X::PLAIN.is_none() { return match v.twin() { Some(v) => Shape::from_v(v), None if may_take() => Shape::from_v(v), None => { note_miss(&v, std::any::type_name::<X>()); None } }; }
    Of::copied(v)
}
fn list<'a, X: 'a>(l: impl Iterator<Item = &'a X>, sh: bool) -> V { let mut o = vals(); for x in l { o.push(Shape::see(x, sh)); } arr(o) }
fn own<X>(l: impl Iterator<Item = X>) -> V { let mut o = vals(); for x in l { o.push(Shape::to_v(x)); } arr(o) }

macro_rules! shape { ([$($g:tt)*] $t:ty, |$x:pat_param| $to:expr, |$v:ident| $from:expr) => {
    impl<$($g)*> Shape for $t {
        fn to_v($x: $t) -> V { $to }
        fn see(x: &$t, sh: bool) -> V { there(x, sh) }
        fn from_v($v: V) -> Option<$t> { $from }
        const TABLE: &'static Vt = <$t as Look>::LOOK;
    }
} }
/// The table of a list, see `row!`. `S`: its elements are behind a `&`.
const fn row<T: List, const S: bool>() -> Row {
    unsafe fn len<T: List>(p: *const ()) -> usize { (*(p as *const T)).many() }
    unsafe fn at<T: List>(p: *const (), i: usize) -> *const () { (*(p as *const T)).nth(i) as *const () }
    unsafe fn look<X, const S: bool>(p: *const ()) -> V { Shape::see(&*(p as *const X), S) }
    unsafe fn put<X>(p: *mut (), v: &V) -> Option<bool> { Of::put(&mut *(p as *mut X), v, see, from) }
    unsafe fn add<T: List>(p: *mut (), i: usize, v: V) -> bool { match from::<T::X>(v) { Some(x) => { (*(p as *mut T)).add(i, x); true } None => false } }
    unsafe fn lose<T: List>(p: *mut (), i: usize, drop: bool) { let x = (*(p as *mut T)).take(i); if !drop { std::mem::forget(x); } }
    unsafe fn swap<T: List>(p: *mut (), i: usize, j: usize) { (*(p as *mut T)).turn(i, j) }
    unsafe fn cut<T: List>(p: *mut (), n: usize) { (*(p as *mut T)).cut(n) }
    unsafe fn some<X>(p: *const (), n: usize) -> V { Shape::to_v(std::slice::from_raw_parts(p as *const X, n)) }
    unsafe fn some_mut<X>(p: *mut (), n: usize) -> V { Shape::to_v(std::slice::from_raw_parts_mut(p as *mut X, n)) }
    Row { id: id_of::<T::X>(), size: std::mem::size_of::<T::X>(), len: len::<T>, at: at::<T>, flat: T::FLAT, see: look::<T::X, S>, put: put::<T::X>, add: add::<T>, lose: lose::<T>, cut: cut::<T>, swap: swap::<T>, grows: T::GROWS, some: some::<T::X>, some_mut: some_mut::<T::X>, part: T::PART }
}
/// The table of a map, see `book!`.
const fn book<T: Map>() -> Book {
    unsafe fn len<T: Map>(p: *const ()) -> usize { (*(p as *const T)).many() }
    unsafe fn find<T: Map>(p: *const (), k: &V) -> Option<Option<*const ()>> { crate::list::asked::<T::K, _>(k, from, |k| (*(p as *const T)).find(k).map(|x| x as *const ())) }
    unsafe fn each<T: Map>(p: *const (), f: &mut dyn FnMut(V, *const ())) { (*(p as *const T)).each(&mut |k, x| f(key(k), x as *const ())) }
    unsafe fn look<X>(p: *const ()) -> V { Shape::see(&*(p as *const X), false) }
    unsafe fn put<X>(p: *mut (), v: &V) -> Option<bool> { Of::put(&mut *(p as *mut X), v, see, from) }
    unsafe fn add<T: Map>(p: *mut (), k: V, v: V) -> Option<*const ()> { let (k, v) = (from::<T::K>(k)?, from::<T::X>(v)?); Some((*(p as *mut T)).add(k, v) as *const ()) }
    unsafe fn lose<T: Map>(p: *mut (), k: &V, drop: bool) -> bool { match crate::list::asked::<T::K, _>(k, from, |k| (*(p as *mut T)).take(k)) { Some(Some((_k, x))) => { if !drop { std::mem::forget(x); } true } _ => false } }
    unsafe fn clear<T: Map>(p: *mut ()) { (*(p as *mut T)).none() }
    unsafe fn end<T: Map>(p: *const (), last: bool) -> Option<V> { (*(p as *const T)).end(last).map(key) }
    Book { set: T::SET, sorted: T::SORTED, len: len::<T>, find: find::<T>, each: each::<T>, see: look::<T::X>, put: put::<T::X>, add: add::<T>, lose: lose::<T>, clear: clear::<T>, end: end::<T> }
}
shape!([X] Vec<X>, |x| own(x.into_iter()), |v| Of::vec_from(v, from));
impl<X> Look for Vec<X> { const ROW: Option<Row> = Some(row::<Self, false>()); fn open(x: &Self) -> V { list(x.iter(), false) } fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_vec(x, v, see, from) } }
shape!([X] VecDeque<X>, |x| own(x.into_iter()), |v| Of::or_whole(v, |v| Of::vec_from(v, from).map(|l| l.into())));
impl<X> Look for VecDeque<X> { const ROW: Option<Row> = Some(row::<Self, false>()); fn open(x: &Self) -> V { list(x.iter(), false) } fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_deque(x, v, see, from) } }
shape!([X] Option<X>, |x| match x { Some(x) => some(Shape::to_v(x)), None => none() }, |v| Of::opt_from(v, from));
impl<X> Look for Option<X> { fn open(x: &Self) -> V { match x { Some(x) => some(see(x)), None => none() } } fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_opt(x, v, see, from) } }
shape!([X, Y] Result<X, Y>, |x| match x { Ok(x) => ok(Shape::to_v(x)), Err(x) => err(Shape::to_v(x)) }, |v| Of::res_from(v, from, from));
impl<X, Y> Look for Result<X, Y> { fn open(x: &Self) -> V { match x { Ok(x) => ok(see(x)), Err(x) => err(see(x)) } } fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_res(x, v, see, from, see, from) } }

macro_rules! map { ($made:ident [$($g:tt)*] $t:ty, $k:ty, $x:ty) => {
    shape!([$($g)*] $t, |x| { let mut m = pairs_v(); for (k, x) in x { m.push((Shape::to_v(k), Shape::to_v(x))); } $made(m, false) }, |v| Of::or_whole(v, |v| Of::pairs(v, from, from).map(|l| l.into_iter().collect())));
    impl<$($g)*> Look for $t { const BOOK: Option<Book> = Some(book::<Self>());
        fn open(x: &Self) -> V { let mut m = pairs_v(); for (k, x) in x.iter() { m.push((key(k), see(x))); } $made(m, false) }
        fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_map(x, v, false, |m| m.len(), |m, k: &$k| m.get_mut(k).map(|x| x as *mut $x), |m, k, v| { m.insert(k, v); }, from, see, from) }
    }
} }
macro_rules! set { ($made:ident [$($g:tt)*] $t:ty, $k:ty) => {
    shape!([$($g)*] $t, |x| { let mut m = pairs_v(); for k in x { m.push((Shape::to_v(k), V::Unit)); } $made(m, true) }, |v| Of::or_whole(v, |v| Of::singles(v, from).map(|l| l.into_iter().collect())));
    impl<$($g)*> Look for $t { const BOOK: Option<Book> = Some(book::<Self>());
        fn open(x: &Self) -> V { let mut m = pairs_v(); for k in x.iter() { m.push((key(k), V::Unit)); } $made(m, true) }
        fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_map(x, v, true, |m| m.len(), |m, k: &$k| if m.contains(k) { Some(std::ptr::NonNull::<()>::dangling().as_ptr()) } else { None }, |m, k, _| { m.insert(k); }, from, |_| V::Unit, |_| Some(())) }
    }
} }
/// The value itself, and nobody looks into it: a `&[u8]` that is read from gets shorter.
pub fn as_it_is<X>(x: X) -> V { Ext::own(x, X::VT) }
/// All that an iterator gives.
/// An iterator that we made, for compiled code to go over: all that is in it, one after the other.
pub fn goes_over<X>(v: V) -> Option<std::vec::IntoIter<X>> { let l = match &v { V::It(i) => crate::rt::drained(i)?, _ => list_of(v.clone())? }; Of::all(l, from).map(|l: Vec<X>| l.into_iter()) }
pub fn gone_over<X: Iterator>(i: X) -> V { let mut l = vals(); for x in i { l.push(Shape::to_v(x)); } items(l) }
/// A result that borrows: a copy if there can be one.
pub fn copy<X>(x: &X) -> V { match Shape::see(x, true) { V::Ext(e) => e.dup().unwrap_or(V::Ext(e)), v => v } }
/// Maps are looked at through a copy of their keys.
fn key<K>(k: &K) -> V { copy(k) }
pub fn arg<X>(v: V, mutable: bool) -> Option<Arg<X>> { Shape::arg(v, mutable) }
pub fn fits<X>(v: &V, by_ref: bool) -> bool { <X as Shape>::fits(v, by_ref) }
fn whole(v: &V) -> bool {
    match v { V::Ext(x) => x.whole(), V::A(a) => !a.v.is_view() && a.v.every(whole), V::D(d) => { let p = crate::rt::current(); /* What a reference points to is not taken. */ let refs: Vec<bool> = if d.tid > crate::value::ERROR { p.types.get(d.tid as usize).and_then(|t| t.variants.get(d.var.get() as usize)).map_or(vec![], |v| v.ftypes.iter().map(|t| matches!(t, syn::Type::Reference(_))).collect()) } else { vec![] }; d.f.borrow().iter().enumerate().all(|(i, v)| refs.get(i).copied().unwrap_or(false) || whole(v)) } V::M(m) => m.m.borrow().iter().all(|(k, v)| whole(&k.0) && whole(v)), V::Range(r) => whole(&r.0) && whole(&r.1), _ => true }
}
/// An argument that has to stay for good.
pub fn stay<X>(a: Arg<X>) -> *mut X { let a = Of::kept(a); if let Arg::Ptr(p, v, _) = &a { if let V::Ext(e) = v { e.keep(); } return *p; } let a = Box::leak(Box::new(a)); &mut **a }
map!(map_v [K: Eq + Hash, X, S: BuildHasher + Default] HashMap<K, X, S>, K, X);
map!(tree_v [K: Ord, X] BTreeMap<K, X>, K, X);
set!(map_v [K: Eq + Hash, S: BuildHasher + Default] HashSet<K, S>, K);
set!(tree_v [K: Ord] BTreeSet<K>, K);

shape!([X] Box<[X]>, |x| Ext::own(x, <Self as Look>::LOOK), |v| Of::or_whole(v, |v| Of::vec_from(v, from).map(Vec::into_boxed_slice)));
impl<X> Look for Box<[X]> { const ROW: Option<Row> = Some(row::<Self, false>());
    fn open(x: &Self) -> V { list(x.iter(), false) }
    fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_row(x, v, see, from) }
}
macro_rules! shared { ($($t:ident $p:path),*) => { $(
    impl<X> Shape for $p { fn to_v(x: Self) -> V { Ext::own(x, <Self as Look>::LOOK) } fn see(x: &Self, _: bool) -> V { there(x, true) } fn from_v(v: V) -> Option<Self> { Of::or_whole(v, |v| Of::vec_from(v, from).map(|l: Vec<X>| l.into())) } const TABLE: &'static Vt = <Self as Look>::LOOK; }
    impl<X> Look for $p { const ROW: Option<Row> = Some(row::<Self, true>()); fn open(x: &Self) -> V { list(x.iter(), true) } fn store(_: &mut Self, _: &V) -> Option<bool> { Some(false) } }
)* } }
shared!(Rc std::rc::Rc<[X]>, Arc std::sync::Arc<[X]>);
macro_rules! texts { ($($t:ty)*) => { $(impl Shape for $t { fn to_v(x: Self) -> V { sstr(&*x) } fn see(x: &Self, _: bool) -> V { sstr(&**x) } fn from_v(v: V) -> Option<Self> { Of::or_whole(v, |v| str_arg(&v).map(|s| (&*s).into())) } fn fits(v: &V, _: bool) -> bool { str_ok(v) || <Self as Of>::is_whole(v) } })* } }
texts!(Box<str> std::rc::Rc<str> std::sync::Arc<str>);

macro_rules! tuple { ($n:literal, $($x:ident $v:ident $i:tt),*) => {
    shape!([$($x),*] ($($x,)*), |x| tuple(vec![$(Shape::to_v(x.$i)),*]), |v| { let [$($v),*] = tup_from::<$n>(v)?; Some(($(from($v)?,)*)) });
    impl<$($x),*> Look for ($($x,)*) {
        fn open(x: &Self) -> V { tuple(vec![$(see(&x.$i)),*]) }
        fn store(x: &mut Self, v: &V) -> Option<bool> { let f = tup_from::<$n>(v.clone())?; let mut c = false; $(c |= Of::put(&mut x.$i, &f[$i], see, from)?;)* Some(c) }
    }
} }
tuple!(1, A a 0); tuple!(2, A a 0, B b 1); tuple!(3, A a 0, B b 1, C c 2); tuple!(4, A a 0, B b 1, C c 2, D d 3);
tuple!(5, A a 0, B b 1, C c 2, D d 3, E e 4); tuple!(6, A a 0, B b 1, C c 2, D d 3, E e 4, F f 5);
shape!([X, const N: usize] [X; N], |x| crate::rt::array(own(x.into_iter())), |v| Of::or_whole(v, |v| Of::vec_from(v, from).and_then(|l| l.try_into().ok())));
impl<X, const N: usize> Look for [X; N] { const ROW: Option<Row> = Some(row::<Self, false>());
    fn open(x: &Self) -> V { list(x.iter(), false) }
    fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_row(x, v, see, from) }
}

macro_rules! other { ([$($g:tt)*] $t:ty, |$x:ident| $to:expr, |$y:ident, $s:ident| $see:expr, |$v:ident| $from:expr $(; $($more:tt)*)?) => {
    impl<$($g)*> Shape for $t { fn to_v($x: $t) -> V { $to } fn see($y: &$t, $s: bool) -> V { $see } fn from_v($v: V) -> Option<$t> { $from } $($($more)*)? }
} }
other!([] (), |x| { let () = x; V::Unit }, |x, s| { let _ = (x, s); V::Unit }, |v| { let _ = v; Some(()) };
    fn fits(v: &V, _: bool) -> bool { matches!(v, V::Unit) || <Self as Of>::is_whole(v) });
/// `err.as_ref() as _`: the same error, as something that says less about it.
fn as_error(v: &V) -> Option<&'static (dyn std::error::Error + 'static)> {
    let V::Ext(x) = v else { return None };
    macro_rules! t { ($($d:ty),*) => { $(t!(@ $d: &'static $d, Box<$d>, std::sync::Arc<$d>, std::rc::Rc<$d>);)* }; (@ $d:ty: $($t:ty),*) => { $(if let Some(p) = x.find::<$t>() { x.keep(); return Some(unsafe { &**p }); })* } }
    t!((dyn std::error::Error + Send + Sync), (dyn std::error::Error + Send), (dyn std::error::Error));
    None
}
pub fn error_from(v: V) -> Option<&'static (dyn std::error::Error + 'static)> { if <&'static (dyn std::error::Error + 'static) as Of>::is_whole(&v) { return Of::whole(&v); } as_error(&v).or_else(|| Of::take(v)) }
macro_rules! wide { ($($t:ty)*) => { $(other!([] $t, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, |v| if let V::Int(n, crate::value::T::Lit) = v { <$t>::try_from(n).ok() } else { None });
    fn fits(v: &V, by_ref: bool) -> bool { matches!(v, V::Int(_, crate::value::T::Lit)) || <$t as Of>::fits(v, by_ref) });)* } }
wide!(u128 i128);
other!([X] Box<X>, |x| Shape::to_v(*x), |x, s| Shape::see(&**x, s), |v| Shape::from_v(v).map(Box::new);
    fn fits(v: &V, by_ref: bool) -> bool { <X as Shape>::fits(v, by_ref) || <Self as Of>::is_whole(v) }
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>> {
        // We have what is in it, and for a `&Box<X>` that is enough: a box is an address. That of
        // the box itself nobody knows any more, so this one is another, which nobody frees.
        if let (Some(p), None, false) = (<X as Of>::ptr_to(&v), <Self as Of>::ptr_to(&v), mutable) { let slot: *mut *mut X = Box::leak(Box::new(p)); return Some(Arg::Ptr(slot as *mut Box<X>, v, false)); }
        if !matches!(v, V::Ext(_)) && !whole(&v) { return None; }
        if let (V::Ext(_), None) = (&v, <Self as Of>::ptr_to(&v)) { return Of::copied(v.clone()).map(|x| Arg::Own(Some(x), v, Back::No)).filter(|_| !mutable); }
        Of::arg_as(v, mutable, from, Shape::to_v)
    });
// A `Cow` that we have is what is in it, so a list or a text may have to become one again.
type Cow<'a, X> = std::borrow::Cow<'a, X>;
other!(['a, X: Clone] Cow<'a, [X]>, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, |v| { if let Some(p) = <&'a [X] as Of>::ptr_to(&v) { return Some(Cow::Borrowed(unsafe { *p })); } Of::vec_from(v, from).map(Cow::Owned) });
    fn fits(v: &V, _: bool) -> bool { <Self as Of>::is_whole(v) || <Vec<X> as Shape>::fits(v, false) || <&'a [X] as Of>::is_whole(v) });
other!(['a] Cow<'a, str>, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, crate::rt::cow);
    fn fits(v: &V, _: bool) -> bool { <Self as Of>::is_whole(v) || str_ok(v) });
other!(['a] Cow<'a, std::path::Path>, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, |v| <std::path::PathBuf as Of>::path_from(v).map(Cow::Owned)));
other!(['a] Cow<'a, std::ffi::OsStr>, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, |v| <std::ffi::OsString as Of>::path_from(v).map(Cow::Owned)));
other!(['a, X: Clone] Cow<'a, X>, |x| Of::own(x), |x, s| Of::lend(x, s), |v| Of::or_whole(v, |v| { if let V::Ext(e) = &v { if !e.whole() { if let Some(p) = <X as Of>::ptr_to(&v) { e.keep(); return Some(Cow::Borrowed(unsafe { &*p })); } } } from(v).map(Cow::Owned) });
    fn fits(v: &V, by_ref: bool) -> bool { <Self as Of>::is_whole(v) || <X as Shape>::fits(v, by_ref) });
other!(['a] &'a str, |x| sstr(x), |x, s| { let _ = s; text(x) }, |v| leak(&v);
    fn fits(v: &V, _: bool) -> bool { str_ok(v) || <Self as Of>::is_whole(v) });
other!(['a] &'a std::path::Path, |x| Of::own(x.to_path_buf()), |x, s| { let _ = s; Of::own(x.to_path_buf()) }, |v| <std::path::PathBuf as Of>::path_arg(v).map(|a| &***Box::leak(Box::new(a)));
    fn fits(v: &V, _: bool) -> bool { <std::path::PathBuf as Of>::fits(v, true) || <Self as Of>::is_whole(v) }
    fn arg(v: V, _: bool) -> Option<Arg<Self>> { Some(Arg::Own(Some(from(v.clone())?), v, Back::No)) });
// Of numbers and the like: the interpreter has its own.
fn ranges(v: &V, inc: bool, first: bool, last: bool) -> bool { matches!(v, V::Range(r) if r.2 == inc && first != matches!(r.0, V::Unit) && last != matches!(r.1, V::Unit)) }
fn ends<X>(v: V, inc: bool) -> Option<(X, X)> { let V::Range(r) = v else { return None }; if r.2 != inc { return None; } Some((from(r.0.clone())?, from(r.1.clone())?)) }
other!([X] std::ops::Range<X>, |x| if X::PLAIN.is_some() { range(Shape::to_v(x.start), Shape::to_v(x.end), false) } else { Of::own(x) },
    |x, s| if X::PLAIN.is_some() { range(see(&x.start), see(&x.end), false) } else { Of::lend(x, s) }, |v| Of::or_whole(v, |v| ends(v, false).map(|x| x.0..x.1));
    fn fits(v: &V, _: bool) -> bool { ranges(v, false, true, true) || <Self as Of>::is_whole(v) });
other!([X] std::ops::RangeInclusive<X>, |x| if X::PLAIN.is_some() { range(see(x.start()), see(x.end()), true) } else { Of::own(x) },
    |x, s| if X::PLAIN.is_some() { range(see(x.start()), see(x.end()), true) } else { Of::lend(x, s) }, |v| Of::or_whole(v, |v| ends(v, true).map(|x| x.0..=x.1));
    fn fits(v: &V, _: bool) -> bool { ranges(v, true, true, true) || <Self as Of>::is_whole(v) });
// Open on one side.
fn end<X>(v: V, inc: bool, first: bool) -> Option<X> { let V::Range(r) = v else { return None }; let (x, no) = if first { (&r.0, &r.1) } else { (&r.1, &r.0) }; if r.2 != inc || !matches!(no, V::Unit) { return None; } from(x.clone()) }
other!([X] std::ops::RangeFrom<X>, |x| if X::PLAIN.is_some() { range(Shape::to_v(x.start), V::Unit, false) } else { Of::own(x) },
    |x, s| if X::PLAIN.is_some() { range(see(&x.start), V::Unit, false) } else { Of::lend(x, s) }, |v| Of::or_whole(v, |v| end(v, false, true).map(|x| x..));
    fn fits(v: &V, _: bool) -> bool { ranges(v, false, true, false) || <Self as Of>::is_whole(v) });
other!([X] std::ops::RangeTo<X>, |x| if X::PLAIN.is_some() { range(V::Unit, Shape::to_v(x.end), false) } else { Of::own(x) },
    |x, s| if X::PLAIN.is_some() { range(V::Unit, see(&x.end), false) } else { Of::lend(x, s) }, |v| Of::or_whole(v, |v| end(v, false, false).map(|x| ..x));
    fn fits(v: &V, _: bool) -> bool { ranges(v, false, false, true) || <Self as Of>::is_whole(v) });
other!([X] std::ops::RangeToInclusive<X>, |x| if X::PLAIN.is_some() { range(V::Unit, Shape::to_v(x.end), true) } else { Of::own(x) },
    |x, s| if X::PLAIN.is_some() { range(V::Unit, see(&x.end), true) } else { Of::lend(x, s) }, |v| Of::or_whole(v, |v| end(v, true, false).map(|x| ..=x));
    fn fits(v: &V, _: bool) -> bool { ranges(v, true, false, true) || <Self as Of>::is_whole(v) });
other!([] std::ops::RangeFull, |x| { let _: std::ops::RangeFull = x; range(V::Unit, V::Unit, false) }, |x, s| { let _ = (x, s); range(V::Unit, V::Unit, false) },
    |v| Of::or_whole(v, |v| matches!(v, V::Range(r) if matches!((&r.0, &r.1), (V::Unit, V::Unit))).then_some(..)));
// What a reference points to stays for good: nobody can tell how long it is needed.
other!(['a, X] &'a X, |x| Shape::see(x, true), |x, s| { let _ = s; Shape::see(*x, true) }, |v| at(v, false).map(|p| unsafe { &*p });
    // The interpreter has what it points to.
    fn fits(v: &V, _: bool) -> bool { <X as Shape>::fits(v, true) }
    fn arg(v: V, _: bool) -> Option<Arg<Self>> { Some(Arg::Own(Some(from(v.clone())?), v, Back::No)) });
other!(['a, X] &'a mut X, |x| if X::TABLE.open.is_some() && X::TABLE.key.is_empty() && X::PLAIN.is_none() { Shape::see(x, false) } else { Of::lent(x, false) },
    // Of a text or a number, a copy would say nothing about where it is.
    |x, s| crate::value::far(if X::PLAIN.is_some() { Of::lent(&**x, s) } else { Shape::see(&**x, s) }), |v| at(v, true).map(|p| unsafe { &mut *p });
    fn fits(v: &V, _: bool) -> bool { <X as Shape>::fits(v, true) }
    // Through a `& &mut X` nobody changes the `X`, so it can be one that was made for this.
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>> { Some(Arg::Own(Some(unsafe { &mut *at(v.clone(), mutable)? }), v, Back::Seen)) });
impl<'a, X> Shape for &'a [X] {
    fn to_v(x: Self) -> V { Ext::own(x, <Self as Look>::LOOK) }
    fn see(x: &Self, _: bool) -> V { there(x, true) }
    fn from_v(v: V) -> Option<Self> {
        if !stays_there(&v) { return Of::vec_from(v, from).map(|x| &*x.leak()); }
        if let Some(p) = <&'a [X] as Of>::ptr_to(&v) { return Some(unsafe { *p }); }
        if let Some(p) = <Vec<X> as Of>::ptr_to(&v) { if let V::Ext(e) = &v { e.keep(); } return Some(unsafe { &*p }); }
        if let Some((p, n)) = <X as Of>::row_at(&v) { crate::of::keep_list(&v); return Some(unsafe { std::slice::from_raw_parts(p, n) }); }
        Of::vec_from(v, from).map(|x| &*x.leak())
    }
    const TABLE: &'static Vt = <Self as Look>::LOOK;
}
/// It points into a list of compiled code. What changes in it goes back there.
impl<'a, X> Shape for &'a mut [X] {
    fn to_v(x: Self) -> V { crate::value::lasts(Ext::own(x, <Self as Look>::LOOK)) }
    fn see(x: &Self, sh: bool) -> V { there(x, sh) }
    const TABLE: &'static Vt = <Self as Look>::LOOK;
}
impl<'a, X> Look for &'a mut [X] { const ROW: Option<Row> = Some(row::<Self, false>()); fn open(x: &Self) -> V { let V::A(l) = list(x.iter(), false) else { unreachable!() }; V::A(std::rc::Rc::new(crate::value::Arr { v: Items::new(l.v.take()), copy: false, part: true })) } fn store(x: &mut Self, v: &V) -> Option<bool> { Of::put_row(x, v, see, from) } }
impl<'a, X> Look for &'a [X] { const ROW: Option<Row> = Some(row::<Self, true>()); fn open(x: &Self) -> V { list(x.iter(), false) } /** Nobody writes there. */ fn store(_: &mut Self, _: &V) -> Option<bool> { Some(false) } }
/// Iterators that somebody keeps in a struct. The interpreter has its own, and makes one of
/// these out of what is left of it.
macro_rules! goes { ([$($g:tt)*] $t:ty, |$v:ident| $from:expr) => { impl<$($g)*> Shape for $t { fn from_v(v: V) -> Option<$t> { Of::or_whole(v, |v| { let $v = plain_it(v); $from }) } /** Not for a `&mut`: what it takes from ours would still be there. */ fn fits(v: &V, by_ref: bool) -> bool { !by_ref && matches!(v, V::It(_)) || <Self as Of>::fits(v, by_ref) } } } }
/// Without the shell around it.
fn plain_it(v: V) -> V { let i = match &v { V::It(i) => match &*i.borrow() { It::Dyn(x) => Some(x.clone()), _ => None }, _ => None }; i.map_or(v, plain_it) }
goes!([X] std::vec::IntoIter<X>, |v| Of::all(left(&v)?, from).map(|l: Vec<X>| l.into_iter()));
goes!(['a, X] std::slice::Iter<'a, X>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Arr(a, k, _) = &*i else { return None }; from::<&'a [X]>(V::A(a.clone()))?.get(*k..).map(|l| l.iter()) });
goes!(['a] std::str::Chars<'a>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Chars(s, k) = &*i else { return None }; leak(&V::Str(s.sub(&s[*k..]))).map(|s| s.chars()) });
goes!(['a] std::str::CharIndices<'a>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Indices(s, k) = &*i else { return None }; let mut c = leak(&V::Str(s.clone()))?.char_indices(); while c.offset() < *k { c.next(); } Some(c) });
goes!([X: Iterator] std::iter::Peekable<X>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Peek(i, None) = &*i else { return None }; from::<X>(V::It(std::rc::Rc::new(std::cell::RefCell::new(i.dup())))).map(|i| i.peekable()) });
goes!([X] std::iter::Empty<X>, |v| left(&v)?.is_empty().then(std::iter::empty));
goes!([X] std::iter::Once<X>, |v| { let mut l = Of::all(left(&v)?, from)?; if l.len() == 1 { l.pop().map(std::iter::once) } else { None } });
// The parts of these, put together again.
fn part_of<X>(i: &It) -> Option<X> { from::<X>(V::It(std::rc::Rc::new(std::cell::RefCell::new(i.dup())))) }
macro_rules! made { ($([$($g:tt)*] $t:ty, $p:pat => $e:expr;)*) => { $(goes!([$($g)*] $t, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let $p = &*i else { return None }; $e });)* } }
made! {
    [X: Iterator] std::iter::Enumerate<X>, It::Enumerate(i, 0) => Some(part_of::<X>(i)?.enumerate());
    [X: Iterator] std::iter::Skip<X>, It::Skip(i, n) => Some(part_of::<X>(i)?.skip(*n));
    [X: Iterator] std::iter::Take<X>, It::Take(i, n) => Some(part_of::<X>(i)?.take(*n));
    [X: Iterator, Y: Iterator] std::iter::Zip<X, Y>, It::Zip(a, b) => Some(part_of::<X>(a)?.zip(part_of::<Y>(b)?));
    [X: Iterator, Y: Iterator<Item = X::Item>] std::iter::Chain<X, Y>, It::Chain(a, b, false) => Some(part_of::<X>(a)?.chain(part_of::<Y>(b)?));
    ['a, T: Clone + 'a, X: Iterator<Item = &'a T>] std::iter::Cloned<X>, It::Cloned(i) => Some(part_of::<X>(i)?.cloned());
    ['a, T: Copy + 'a, X: Iterator<Item = &'a T>] std::iter::Copied<X>, It::Cloned(i) => Some(part_of::<X>(i)?.copied());
}
macro_rules! revs { ($($n:ty)*) => { $(goes!([] std::iter::Rev<std::ops::Range<$n>>, |v| { let V::It(i) = &v else { return None }; let It::RevRange(a, b, t) = &*i.borrow() else { return None }; Some((from::<$n>(V::Int(*a, *t))?..from::<$n>(V::Int(*b, *t))?).rev()) });)* } }
revs!(usize u8 u16 u32 u64 isize i8 i16 i32 i64);
/// A place for it that stays.
fn at<X>(v: V, mutable: bool) -> Option<*mut X> {
    if let Some(p) = <X as Of>::ptr_to(&v) { if let V::Ext(e) = &v { e.keep(); } return Some(p); }
    // Made for this. Nobody would see what changes in it. For a `S` that is a `&mut Names` that is only the
    // reference, and what it points to is where it was.
    if mutable && !std::any::type_name::<X>().starts_with("&mut ") { return None; }
    // Behind a `&` nothing is taken away from us: a `&Box<Expr>` for an `Expr` that we have.
    if !mutable { return crate::rt::lent(|| match <X as Shape>::arg(v.clone(), false) { Some(a) => Some(<X as Of>::stays(a)), None => { missed(); Some(Box::into_raw(Box::new(from::<X>(v)?))) } }); }
    Some(Box::into_raw(Box::new(from::<X>(v)?)))
}
