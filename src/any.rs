//! What the generator writes for a type that it sees, for one that it does not see: inside
//! of a generic function, `T` may be a number, a list of your own types, or a reference.
//! Which it is, is known when machine code is made (see `ask.rs`), and then these fit.
//!
//! What a type is, is said by a table, and `of.rs` does the rest. So a `Vec` of your own types
//! costs a table and a few tiny functions, not code for everything that can be done with it.
use crate::list::{Book, List, Map, Row};
use crate::of::*;
use crate::rt::*;
use crate::value::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hash};

type Table = &'static Vt;
/// That of a field, which rustc knows.
pub fn of_field<T, X>(_: fn(&T) -> &X) -> Table { X::TABLE }
pub trait Shape: Sized {
    /// All about it.
    const TABLE: Table;
    /// Where to find that, for somebody who only knows that it is something of this type.
    const BY: Option<fn() -> Table>;
    /// Hands it over.
    fn to_v(x: Self) -> V;
    /// It stays where it is. `sh`: behind a `&`, so never written to.
    fn see(x: &Self, sh: bool) -> V;
    fn from_v(v: V) -> Option<Self>;
    /// Could it become one?
    fn fits(v: &V, by_ref: bool) -> bool;
    /// For a `&X` or `&mut X` argument.
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>>;
}
impl<X> Shape for X {
    default const TABLE: Table = X::VT;
    default const BY: Option<fn() -> Table> = None;
    fn to_v(x: X) -> V { let x = std::mem::ManuallyDrop::new(x); unsafe { own_at(&x as *const _ as *mut (), X::TABLE) } }
    fn see(x: &X, sh: bool) -> V { unsafe { see_at(x as *const X as *const (), sh, X::TABLE) } }
    fn from_v(v: V) -> Option<X> { crate::made!(|p| make_at(p, v, X::TABLE)) }
    fn fits(v: &V, by_ref: bool) -> bool { fits_at(v, by_ref, X::TABLE) }
    fn arg(v: V, mutable: bool) -> Option<Arg<X>> { Arg::of(arg_in(v, mutable, X::TABLE)) }
}
/// What a `&T` points to, with a `T: ?Sized`.
#[cfg(feature = "live")]
pub trait Behind { fn at(c: &mut crate::rt::Args, how: u32) -> Option<*mut Self>; fn fits(v: &V) -> bool; fn fits_mut(v: &V) -> bool; }
#[cfg(feature = "live")]
impl<X: ?Sized> Behind for X {
    default fn at(c: &mut crate::rt::Args, how: u32) -> Option<*mut X> { if how & crate::of::MUT != 0 { c.get::<&mut X>().map(|x| x as *mut X) } else { c.get::<&X>().map(|x| x as *const X as *mut X) } }
    default fn fits(v: &V) -> bool { <&X as Shape>::fits(v, false) }
    default fn fits_mut(v: &V) -> bool { <&mut X as Shape>::fits(v, false) }
}
#[cfg(feature = "live")]
impl<X> Behind for X {
    fn at(c: &mut crate::rt::Args, how: u32) -> Option<*mut X> { c.at::<X>(how).map(|mut a| a.long_mut() as *mut X) }
    fn fits(v: &V) -> bool { <X as Shape>::fits(v, true) }
    fn fits_mut(v: &V) -> bool { <X as Shape>::fits(v, true) }
}
/// `self` in a default method of a trait. It need not have a size there.
pub trait Any { fn known(&self) -> bool; fn me(&self) -> V; fn me_mut(&mut self) -> V; }
impl<X: ?Sized> Any for X { default fn known(&self) -> bool { needs("a default method of a trait was edited, and is used by a type without a size"); false } default fn me(&self) -> V { nobody() } default fn me_mut(&mut self) -> V { nobody() } }
impl<X> Any for X { fn known(&self) -> bool { true } fn me(&self) -> V { Shape::to_v(self) } fn me_mut(&mut self) -> V { Shape::to_v(self) } }
fn nobody() -> V { panic!("rustlive: a default method of a trait that was edited, for a type without a size, needs a rebuild") }
fn from<X>(v: V) -> Option<X> { Shape::from_v(v) }
/// One like it. The value itself stays with the interpreter.
pub fn copied<X>(v: V) -> Option<X> { crate::made!(|p| copy_at(p, v, X::TABLE)) }
/// The value itself, and nobody looks into it: a `&[u8]` that is read from gets shorter.
pub fn as_it_is<X>(x: X) -> V { Ext::own(x, X::VT) }
/// An iterator that we made, for compiled code to go over: all that is in it, one after the other.
pub fn goes_over<X>(v: V) -> Option<std::vec::IntoIter<X>> { let l = match &v { V::It(i) => crate::rt::drained(i)?, _ => list_of(v.clone())? }; let l: Option<Vec<X>> = crate::made!(|p| list_at(p, l, <Vec<X> as Shape>::TABLE)); match l { Some(l) => Some(l.into_iter()), None => None } }
/// All that an iterator gives.
pub fn gone_over<X: Iterator>(i: X) -> V { let mut l = vals(); for x in i { l.push(Shape::to_v(x)); } items(l) }
/// A result that borrows: a copy if there can be one.
pub fn copy<X>(x: &X) -> V { match Shape::see(x, true) { V::Ext(e) => e.dup().unwrap_or(V::Ext(e)), v => v } }
pub fn arg<X>(v: V, mutable: bool) -> Option<Arg<X>> { Shape::arg(v, mutable) }
pub fn fits<X>(v: &V, by_ref: bool) -> bool { <X as Shape>::fits(v, by_ref) }
/// An argument that has to stay for good.
pub fn stay<X>(a: Arg<X>) -> *mut X { a.0.stays() as *mut X }

// ---- types whose parts we know ----

/// `more`: what it has of its own. The table for somebody who does not look into it says where that one is.
macro_rules! shape { ([$($g:tt)*] $t:ty, $f:expr, $($more:tt)*) => {
    impl<$($g)*> Shape for $t {
        const TABLE: Table = &Vt { open: Some(by_table), to: Some($f.0), make: Some($f.1), $($more)*, ..<Self as Known>::SHAPED };
        const BY: Option<fn() -> Table> = Some(crate::ask::table::<Self>);
    }
} }
/// The table of a list or a map. `S`: the elements are behind a `&`.
const fn row<T: List>() -> Option<Row> { Some(crate::list::row::<T>(<T::X as Shape>::TABLE, T::STILL)) }
const fn book<T: Map>() -> Option<Book> { Some(crate::list::book::<T>(<T::K as Shape>::TABLE, <T::X as Shape>::TABLE)) }
shape!([X] Vec<X>, LIST, row: row::<Self>());
shape!([X] VecDeque<X>, LIST, row: row::<Self>());
shape!([X, const N: usize] [X; N], ARRAY, row: row::<Self>());
shape!([K: Eq + Hash, X, S: BuildHasher + Default] HashMap<K, X, S>, BOOK, book: book::<Self>());
shape!([K: Ord, X] BTreeMap<K, X>, BOOK, book: book::<Self>());
shape!([K: Eq + Hash, S: BuildHasher + Default] HashSet<K, S>, BOOK, book: book::<Self>());
shape!([K: Ord] BTreeSet<K>, BOOK, book: book::<Self>());
unsafe fn opt_get<X>(p: *const ()) -> (usize, *const ()) { match &*(p as *const Option<X>) { None => (0, std::ptr::null()), Some(x) => (1, x as *const X as *const ()) } }
unsafe fn opt_put<X>(p: *mut (), k: usize, x: *mut ()) { (p as *mut Option<X>).write(if k == 0 { None } else { Some((x as *mut X).read()) }) }
unsafe fn res_get<X, Y>(p: *const ()) -> (usize, *const ()) { match &*(p as *const Result<X, Y>) { Ok(x) => (0, x as *const X as *const ()), Err(x) => (1, x as *const Y as *const ()) } }
unsafe fn res_put<X, Y>(p: *mut (), k: usize, x: *mut ()) { (p as *mut Result<X, Y>).write(if k == 0 { Ok((x as *mut X).read()) } else { Err((x as *mut Y).read()) }) }
shape!([X] Option<X>, SUM, sum: Some(Sum { tid: OPTION, parts: [None, Some(<X as Shape>::TABLE)], get: opt_get::<X>, put: opt_put::<X> }));
shape!([X, Y] Result<X, Y>, SUM, sum: Some(Sum { tid: RESULT, parts: [Some(<X as Shape>::TABLE), Some(<Y as Shape>::TABLE)], get: res_get::<X, Y>, put: res_put::<X, Y> }));
macro_rules! tuple { ($($x:ident $i:tt),*) => { shape!([$($x),*] ($($x,)*), TUP, tup: Some(&[$((std::mem::offset_of!(Self, $i), <$x as Shape>::TABLE)),*])); } }
tuple!(A 0); tuple!(A 0, B 1); tuple!(A 0, B 1, C 2); tuple!(A 0, B 1, C 2, D 3); tuple!(A 0, B 1, C 2, D 3, E 4); tuple!(A 0, B 1, C 2, D 3, E 4, F 5);

/// Lists that are handed over as they are. `$from`: how to make one of a `Vec`.
unsafe fn as_it_lies(p: *mut (), vt: Table) -> V { Ext::moved(p, vt) }
unsafe fn see_still(p: *const (), _: bool, vt: Table) -> V { Ext::lend(p, vt, true) }
unsafe fn out_of<X, T: From<Vec<X>>>(p: *mut (), v: V, vt: Table) -> bool {
    if is_a(&v, vt) { return whole_at(p, &v, vt); }
    let l: Option<Vec<X>> = Shape::from_v(v); match l { Some(l) => { (p as *mut T).write(l.into()); true } None => false }
}
shape!([X] Box<[X]>, (as_it_lies, out_of::<X, Self>), row: row::<Self>());
shape!([X] std::rc::Rc<[X]>, (as_it_lies, out_of::<X, Self>), row: row::<Self>(), see: Some(see_still));
shape!([X] std::sync::Arc<[X]>, (as_it_lies, out_of::<X, Self>), row: row::<Self>(), see: Some(see_still));
unsafe fn slice<X>(p: *mut (), v: V, _: Table) -> bool { slice_at(p, v, <X as Of>::ROWS, &|v, p| unsafe { make_at(p, v, <X as Shape>::TABLE) }) }
shape!(['a, X] &'a [X], (as_it_lies, slice::<X>), row: row::<Self>(), see: Some(see_still));
/// It points into a list of compiled code. What changes in it goes back there.
unsafe fn part_to(p: *mut (), vt: Table) -> V { crate::value::lasts(Ext::moved(p, vt)) }
/// `&mut self.entries` of a `Vec`, or of an array: where its elements are. If we made the list, it is in the memory of the app from now on.
unsafe fn part<X>(p: *mut (), v: V, vt: Table) -> bool {
    if is_a(&v, vt) { return take_at(p, v, vt); }
    let rows = <X as Of>::ROWS; let l = crate::of::slice_arg(v, true, rows, &|v, p| unsafe { make_at(p, v, <X as Shape>::TABLE) }, crate::of::own_at).and_then(|l| l.house(rows));
    match l { Some((at, n, k)) => { crate::rt::keeps(&k); (p as *mut *mut [()]).write(std::ptr::slice_from_raw_parts_mut(at as *mut (), n)); true } None => false }
}
shape!(['a, X] &'a mut [X], (part_to, part::<X>), row: row::<Self>());

// ---- types that are something else for the interpreter ----

/// The functions get the types that they need, and are only made for those.
macro_rules! other { ([$($g:tt)*] $t:ty, $($more:tt)*) => { impl<$($g)*> Shape for $t { const TABLE: Table = &Vt { by: None, $($more)*, ..*<Self as Known>::VT }; const BY: Option<fn() -> Table> = Some(crate::ask::table::<Self>); } } }
/// One that is made by a function of ours, if it is not one already.
unsafe fn or_whole<X>(p: *mut (), v: V, vt: Table, f: impl FnOnce(V) -> Option<X>) -> bool { if is_a(&v, vt) { return whole_at(p, &v, vt); } match f(v) { Some(x) => { (p as *mut X).write(x); true } None => false } }
macro_rules! texts { ($($t:ty)*) => { $(other!([] $t, see: Some({ unsafe fn f(p: *const (), _: bool, _: Table) -> V { sstr(&**(p as *const $t)) } f }), to: Some({ unsafe fn f(p: *mut (), _: Table) -> V { sstr(&*(p as *mut $t).read()) } f }),
    make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole::<$t>(p, v, vt, |v| str_arg(&v).map(|s| (&*s).into())) } f }), fits: Some(text_fits));)* } }
fn text_fits(v: &V, _: bool, vt: Table) -> bool { str_ok(v) || is_a(v, vt) }
texts!(Box<str> std::rc::Rc<str> std::sync::Arc<str>);
other!([] (), see: Some({ unsafe fn f(_: *const (), _: bool, _: Table) -> V { V::Unit } f }), to: Some({ unsafe fn f(_: *mut (), _: Table) -> V { V::Unit } f }), make: Some({ unsafe fn f(_: *mut (), _: V, _: Table) -> bool { true } f }), fits: Some({ fn f(v: &V, _: bool, vt: Table) -> bool { matches!(v, V::Unit) || is_a(v, vt) } f }));
macro_rules! wide { ($($t:ty)*) => { $(other!([] $t, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole::<$t>(p, v, vt, |v| if let V::Int(n, crate::value::T::Lit) = v { <$t>::try_from(n).ok() } else { None }) } f }),
    fits: Some({ fn f(v: &V, by_ref: bool, vt: Table) -> bool { matches!(v, V::Int(_, crate::value::T::Lit)) || fits_as(v, vt, by_ref) } f }));)* } }
wide!(u128 i128);
/// `err.as_ref() as _`: the same error, as something that says less about it.
fn as_error(v: &V) -> Option<&'static (dyn std::error::Error + 'static)> {
    let V::Ext(x) = v else { return None };
    macro_rules! t { ($($d:ty),*) => { $(t!(@ $d: &'static $d, Box<$d>, std::sync::Arc<$d>, std::rc::Rc<$d>);)* }; (@ $d:ty: $($t:ty),*) => { $(if let Some(p) = x.find::<$t>() { x.keep(); return Some(unsafe { &**p }); })* } }
    t!(dyn std::error::Error + Send + Sync, dyn std::error::Error + Send, dyn std::error::Error);
    None
}
pub fn error_from(v: V) -> Option<&'static (dyn std::error::Error + 'static)> { if let Some(x) = as_error(&v) { return Some(x); } Of::take(v) }

// What a box or a reference points to.
fn inner(vt: Table) -> Table { (vt.deref.unwrap().1)() }
unsafe fn to(p: *const ()) -> *mut () { *(p as *const *mut ()) }
unsafe fn box_to(p: *mut (), vt: Table) -> V { let t = inner(vt); let v = own_at(to(p), t); t.free(to(p)); v }
unsafe fn box_see(p: *const (), sh: bool, vt: Table) -> V { see_at(to(p), sh, inner(vt)) }
unsafe fn box_make(p: *mut (), v: V, vt: Table) -> bool { let t = inner(vt); let q = t.room(); if !make_at(q, v, t) { t.free(q); return false; } (p as *mut *mut ()).write(q); true }
fn box_fits(v: &V, by_ref: bool, vt: Table) -> bool { fits_at(v, by_ref, inner(vt)) || is_a(v, vt) }
fn box_arg(v: V, mutable: bool, vt: Table) -> Option<Raw> {
    // We have what is in it, and for a `&Box<X>` that is enough: a box is an address. That of
    // the box itself nobody knows any more, so this one is another, which nobody frees.
    if let (V::Ext(x), false) = (&v, mutable) { if x.find_as(vt.id).is_none() { if let Some(p) = x.find_as(inner(vt).id) { let slot: *mut *mut () = Box::leak(Box::new(p)); return Some(Raw::there(slot as *mut (), v, false, vt)); } } }
    arg_made(v, mutable, vt)
}
other!([X] Box<X>, to: Some(box_to), see: Some(box_see), make: Some(box_make), fits: Some(box_fits), arg: Some(box_arg));
// What a reference points to stays for good: nobody can tell how long it is needed.
unsafe fn ref_to(p: *mut (), vt: Table) -> V { see_at(to(p), true, inner(vt)) }
unsafe fn ref_see(p: *const (), _: bool, vt: Table) -> V { see_at(to(p), true, inner(vt)) }
unsafe fn ref_make(p: *mut (), v: V, vt: Table) -> bool { match at(v, false, inner(vt)) { Some(q) => { (p as *mut *mut ()).write(q); true } None => false } }
// The interpreter has what it points to.
fn ref_fits(v: &V, _: bool, vt: Table) -> bool { fits_at(v, true, inner(vt)) }
fn ref_arg(v: V, _: bool, vt: Table) -> Option<Raw> { Raw::made(v.clone(), vt, &mut |p| unsafe { make_at(p, v.clone(), vt) }) }
other!(['a, X] &'a X, to: Some(ref_to), see: Some(ref_see), make: Some(ref_make), fits: Some(ref_fits), arg: Some(ref_arg));
// `&dyn Any` for a `Box<dyn Any>` or an `Arc<dyn Any>`.
#[cfg(feature = "live")]
fn wide_in<D: ?Sized>(v: &V) -> Option<*const D> {
    let V::Ext(x) = v else { return None };
    macro_rules! t { ($($t:ty),*) => { $(if let Some(p) = <$t as Of>::ptr_to(v) { x.keep(); return Some(unsafe { &**p }); })* } }
    t!(&D, &mut D, Box<D>, std::rc::Rc<D>, std::sync::Arc<D>); None
}
#[cfg(feature = "live")]
unsafe fn wide_make<D: ?Sized>(p: *mut (), v: V, vt: Table) -> bool { if !is_a(&v, vt) { if let Some(d) = wide_in::<D>(&v) { (p as *mut *const D).write(d); return true; } } crate::of::make_plain(p, v, vt) }
#[cfg(feature = "live")]
fn wide_fits<D: ?Sized>(v: &V, by_ref: bool, vt: Table) -> bool { crate::of::fits_plain(v, by_ref, vt) || is_a(v, <Box<D> as Known>::VT) || is_a(v, <&mut D as Known>::VT) || is_a(v, <std::rc::Rc<D> as Known>::VT) || is_a(v, <std::sync::Arc<D> as Known>::VT) }
#[cfg(feature = "live")]
impl<'a, D: ?Sized> Shape for &'a D {
    default const TABLE: Table = &Vt { by: None, make: Some(wide_make::<D>), fits: Some(wide_fits::<D>), ..*<Self as Known>::VT };
    default const BY: Option<fn() -> Table> = Some(crate::ask::table::<Self>);
}
unsafe fn mut_to(p: *mut (), vt: Table) -> V { let t = inner(vt); if t.shaped() { see_at(to(p), false, t) } else { Ext::lend(to(p), t, false) } }
// Of a text or a number, a copy would say nothing about where it is.
unsafe fn mut_see(p: *const (), sh: bool, vt: Table) -> V { let t = inner(vt); crate::value::far(if t.how.plain { Ext::lend(to(p), t, sh) } else { see_at(to(p), sh, t) }) }
unsafe fn mut_make(p: *mut (), v: V, vt: Table) -> bool { match at(v, true, inner(vt)) { Some(q) => { (p as *mut *mut ()).write(q); true } None => false } }
// Through a `& &mut X` nobody changes the `X`, so it can be one that was made for this.
fn mut_arg(v: V, mutable: bool, vt: Table) -> Option<Raw> { let q = at(v.clone(), mutable, inner(vt))?; Raw::made(v, vt, &mut |p| unsafe { (p as *mut *mut ()).write(q); true }).map(|r| r.seen()) }
other!(['a, X] &'a mut X, to: Some(mut_to), see: Some(mut_see), make: Some(mut_make), fits: Some(ref_fits), arg: Some(mut_arg));
/// A place for it that stays.
fn at(v: V, mutable: bool, t: Table) -> Option<*mut ()> {
    let v = here(v);
    if let V::Ext(e) = &v { if let Some(p) = e.find_as(t.id) { e.keep(); if mutable { crate::of::lent_mut(&v); } return Some(p); } }
    // A text of ours is one, too.
    if let (V::S(_), true) = (&v, t.id == id_of::<String>()) { let a = arg_at(v, mutable, t)?; return if mutable { a.stays_there() } else { Some(a.stays()) }; }
    // `&mut &mut list`, a list that we made ourselves: from now on it is in the memory of the app, and we look at it there.
    if mutable && matches!(look(v.clone()), V::A(_) | V::D(_) | V::M(_)) && !t.rust().starts_with('&') { if let Some((p, k)) = arg_in(v.clone(), true, t).and_then(|a| a.house()) { crate::rt::keeps(&k); return Some(p); } missed(); return None; }
    // Made for this. Nobody would see what changes in it. For a `S` that is a `&mut Names` that is only the
    // reference, and what it points to is where it was.
    if mutable && !t.rust().starts_with("&mut ") { return None; }
    if mutable { let p = t.room(); return if unsafe { make_at(p, v, t) } { Some(p) } else { unsafe { t.free(p) }; None }; }
    // Behind a `&` nothing is taken away from us: a `&Box<Expr>` for an `Expr` that we have.
    // And what it points to is not copied with it: there is only one, and the next reference to it is the same.
    let _c = crate::of::Copying::new(false);
    let l = Looks::set(true); let a = arg_in(v.clone(), false, t); drop(l);
    let a = match a { Some(a) => a, None => { missed(); Raw::made(v.clone(), t, &mut |p| unsafe { make_at(p, v.clone(), t) })? } }; Some(a.placed())
}

// A `Cow` that we have is what is in it, so a list or a text may have to become one again.
type Cow<'a, X> = std::borrow::Cow<'a, X>;
unsafe fn cow_list<'a, X: Clone + 'a>(p: *mut (), v: V, vt: Table) -> bool { or_whole::<Cow<'a, [X]>>(p, v, vt, |v| { if let Some(p) = <&'a [X] as Of>::ptr_to(&v) { return Some(Cow::Borrowed(unsafe { *p })); } from(v).map(Cow::Owned) }) }
fn cow_list_fits<X>(v: &V, _: bool, vt: Table) -> bool { is_a(v, vt) || fits_at(v, false, <Vec<X> as Shape>::TABLE) || is_a(v, <&[X] as Shape>::TABLE) }
other!(['a, X: Clone] Cow<'a, [X]>, make: Some(cow_list::<X>), fits: Some(cow_list_fits::<X>));
other!(['a] Cow<'a, str>, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole(p, v, vt, crate::rt::cow) } f }), fits: Some(text_fits));
other!(['a] Cow<'a, std::path::Path>, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole(p, v, vt, |v| <std::path::PathBuf as Paths>::path_from(v).map(Cow::<'static, std::path::Path>::Owned)) } f }));
other!(['a] Cow<'a, std::ffi::OsStr>, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole(p, v, vt, |v| <std::ffi::OsString as Paths>::path_from(v).map(Cow::<'static, std::ffi::OsStr>::Owned)) } f }));
unsafe fn cow_make<'a, X: Clone + 'a>(p: *mut (), v: V, vt: Table) -> bool { or_whole::<Cow<'a, X>>(p, v, vt, |v| { if let V::Ext(e) = &v { if !e.whole() { if let Some(p) = <X as Of>::ptr_to(&v) { e.keep(); return Some(Cow::Borrowed(unsafe { &*p })); } } } from(v).map(Cow::Owned) }) }
fn cow_fits<X>(v: &V, by_ref: bool, vt: Table) -> bool { is_a(v, vt) || fits_at(v, by_ref, <X as Shape>::TABLE) }
other!(['a, X: Clone] Cow<'a, X>, make: Some(cow_make::<X>), fits: Some(cow_fits::<X>));
other!(['a] &'a str, to: Some({ unsafe fn f(p: *mut (), _: Table) -> V { given(*(p as *mut &'static str)) } f }), see: Some({ unsafe fn f(p: *const (), _: bool, _: Table) -> V { text(*(p as *const &'static str)) } f }),
    make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { match leak(&v) { Some(s) => { (p as *mut &'static str).write(s); true } None => false } } f }), fits: Some(text_fits));
// To read: a call that changes it is for compiled code only.
other!(['a] &'a mut str, to: Some({ unsafe fn f(p: *mut (), _: Table) -> V { given(*(p as *mut &'static str)) } f }), see: Some({ unsafe fn f(p: *const (), _: bool, _: Table) -> V { text(*(p as *const &'static str)) } f }),
    // It still points to where it did, unless that was not one of those.
    make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { match look(v) { V::Str(s) => { (p as *mut &'static str).write(s.longer()); true } _ => false } } f }), fits: Some({ fn f(v: &V, _: bool, _: Table) -> bool { matches!(look(v.clone()), V::Str(_)) } f }));
macro_rules! printed { ($($t:ident $d:literal)*) => { $(other!(['a] &'a (dyn std::fmt::$t + 'a), make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { (p as *mut &'static dyn std::fmt::$t).write(printed(v)); true } f }), fits: Some({ fn f(v: &V, _: bool, _: Table) -> bool { prints(v, $d) } f }));)* } }
printed!(Debug true Display false);
other!(['a] &'a (dyn std::error::Error + 'static), make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { match <&'static (dyn std::error::Error + 'static) as Of>::dyn_from("Error", v, error_from) { Some(x) => { (p as *mut &'static (dyn std::error::Error + 'static)).write(x); true } None => false } } f }));
other!([] std::path::PathBuf, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { if let V::Ext(_) = &v { return take_at(p, v, vt); } match str_of(&v) { Some(s) => { (p as *mut std::path::PathBuf).write(s.to_string().into()); true } None => false } } f }));
other!([] std::ffi::OsString, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { if let V::Ext(_) = &v { return take_at(p, v, vt); } match str_of(&v) { Some(s) => { (p as *mut std::ffi::OsString).write(s.to_string().into()); true } None => false } } f }));
other!(['a] &'a std::ffi::OsStr, to: Some({ unsafe fn f(p: *mut (), _: Table) -> V { Of::own((*(p as *mut &'static std::ffi::OsStr)).to_os_string()) } f }), see: Some({ unsafe fn f(p: *const (), _: bool, _: Table) -> V { Of::own((*(p as *const &'static std::ffi::OsStr)).to_os_string()) } f }),
    make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { match <std::ffi::OsString as Paths>::path_arg(v) { Some(a) => { (p as *mut &'static std::ffi::OsStr).write(&***Box::leak(Box::new(a))); true } None => false } } f }),
    fits: Some({ fn f(v: &V, _: bool, vt: Table) -> bool { fits_as(v, <std::ffi::OsString as Known>::VT, true) || is_a(v, vt) } f }), arg: Some(ref_arg));
/// An error in a box, out of a text.
macro_rules! errors { ($($t:ty, $k:literal;)*) => { $(other!([] $t, make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { match str_arg(&v) { Some(s) if !matches!(&v, V::Ext(_)) => { let e: Box<dyn std::error::Error + Send + Sync> = s.to_string().into(); (p as *mut $t).write(e); true } _ => box_at(p, $k, v, vt) } } f }));)* } }
errors!(Box<dyn std::error::Error>, "Box Error"; Box<dyn std::error::Error + Send + Sync>, "Box Error Send Sync"; Box<dyn std::error::Error + Send>, "Box Error Send";);
/// An iterator of ours in a box.
macro_rules! lazy { ($($n:ident [$($b:tt)*];)*) => { $(
    unsafe fn $n<'a, X: 'a>(p: *mut (), v: V, vt: Table) -> bool { or_whole::<Box<dyn $($b)* + 'a>>(p, v, vt, |v| match crate::rt::Lazy::new("an iterator", v, from::<X>) { Some(i) => Some(Box::new(i) as Box<dyn $($b)* + 'a>), None => None }) }
    other!(['a, X: 'a] Box<dyn $($b)* + 'a>, make: Some($n::<X>));
)* } }
lazy!(one_by_one [Iterator<Item = X>]; sent [Iterator<Item = X> + Send]; shared [Iterator<Item = X> + Send + Sync]; from_both_ends [DoubleEndedIterator<Item = X>]; so_many [ExactSizeIterator<Item = X>];);
other!(['a] &'a std::path::Path, to: Some({ unsafe fn f(p: *mut (), _: Table) -> V { Of::own((*(p as *mut &'static std::path::Path)).to_path_buf()) } f }), see: Some({ unsafe fn f(p: *const (), _: bool, _: Table) -> V { Of::own((*(p as *const &'static std::path::Path)).to_path_buf()) } f }),
    make: Some({ unsafe fn f(p: *mut (), v: V, _: Table) -> bool { match <std::path::PathBuf as Paths>::path_arg(v) { Some(a) => { (p as *mut &'static std::path::Path).write(&***Box::leak(Box::new(a))); true } None => false } } f }),
    // `AsRef<Path>` of a text gives the text, here.
    fits: Some({ fn f(v: &V, _: bool, vt: Table) -> bool { fits_as(v, <std::path::PathBuf as Known>::VT, true) || is_a(v, vt) || matches!(v, V::Str(_) | V::S(_)) } f }), arg: Some(ref_arg));

// Of numbers and the like: the interpreter has its own.
fn ranges(v: &V, inc: bool, first: bool, last: bool) -> bool { matches!(v, V::Range(r) if r.2 == inc && first != matches!(r.0, V::Unit) && last != matches!(r.1, V::Unit)) }
fn ends<X>(v: V, inc: bool) -> Option<(X, X)> { let V::Range(r) = v else { return None }; if r.2 != inc { return None; } Some((from(r.0.clone())?, from(r.1.clone())?)) }
// Open on one side.
fn end<X>(v: V, inc: bool, first: bool) -> Option<X> { let V::Range(r) = v else { return None }; let (x, no) = if first { (&r.0, &r.1) } else { (&r.1, &r.0) }; if r.2 != inc || !matches!(no, V::Unit) { return None; } from(x.clone()) }
fn see<X>(x: &X) -> V { Shape::see(x, false) }
macro_rules! range { ($t:ty, |$x:ident| $see:expr, |$v:ident| $from:expr, $inc:literal, $first:literal, $last:literal) => {
    impl<X> Shape for $t {
        const TABLE: Table = {
            unsafe fn see_it<X>(p: *const (), sh: bool, vt: Table) -> V { if <X as Shape>::TABLE.how.plain { let $x = &*(p as *const $t); $see } else { Ext::lend(p, vt, sh) } }
            // What is seen of a text is only there as long as the text is.
            unsafe fn to_it<X>(p: *mut (), vt: Table) -> V { if <X as Shape>::TABLE.how.plain && !<X as Shape>::TABLE.drops() { see_it::<X>(p, true, vt) } else { Ext::moved(p, vt) } }
            unsafe fn make<X>(p: *mut (), v: V, vt: Table) -> bool { or_whole::<$t>(p, v, vt, |$v| $from) }
            fn fits<X>(v: &V, by_ref: bool, vt: Table) -> bool { is_a(v, vt) || ranges(v, $inc, $first, $last) && matches!(v, V::Range(r) if [($first, &r.0), ($last, &r.1)].iter().all(|x| !x.0 || fits_at(x.1, by_ref, <X as Shape>::TABLE))) }
            &Vt { by: None, see: Some(see_it::<X>), to: Some(to_it::<X>), make: Some(make::<X>), fits: Some(fits::<X>), ..*<Self as Known>::VT }
        };
        const BY: Option<fn() -> Table> = Some(crate::ask::table::<Self>);
    }
} }
range!(std::ops::Range<X>, |x| crate::rt::range(see(&x.start), see(&x.end), false), |v| ends(v, false).map(|x| x.0..x.1), false, true, true);
range!(std::ops::RangeInclusive<X>, |x| crate::rt::range(see(x.start()), see(x.end()), true), |v| ends(v, true).map(|x| x.0..=x.1), true, true, true);
range!(std::ops::RangeFrom<X>, |x| crate::rt::range(see(&x.start), V::Unit, false), |v| end(v, false, true).map(|x| x..), false, true, false);
range!(std::ops::RangeTo<X>, |x| crate::rt::range(V::Unit, see(&x.end), false), |v| end(v, false, false).map(|x| ..x), false, false, true);
range!(std::ops::RangeToInclusive<X>, |x| crate::rt::range(V::Unit, see(&x.end), true), |v| end(v, true, false).map(|x| ..=x), true, false, true);
other!([] std::ops::RangeFull, fits: Some({ fn f(v: &V, _: bool, vt: Table) -> bool { is_a(v, vt) || matches!(v, V::Range(r) if matches!((&r.0, &r.1), (V::Unit, V::Unit))) } f }), to: Some({ unsafe fn f(_: *mut (), _: Table) -> V { crate::rt::range(V::Unit, V::Unit, false) } f }), see: Some({ unsafe fn f(_: *const (), _: bool, _: Table) -> V { crate::rt::range(V::Unit, V::Unit, false) } f }),
    make: Some({ unsafe fn f(p: *mut (), v: V, vt: Table) -> bool { or_whole(p, v, vt, |v| matches!(v, V::Range(r) if matches!((&r.0, &r.1), (V::Unit, V::Unit))).then_some(..)) } f }));
/// Iterators that somebody keeps in a struct. The interpreter has its own, and makes one of
/// these out of what is left of it.
macro_rules! goes { ([$($g:tt)*] $t:ty, |$v:ident| $from:expr) => { impl<$($g)*> Goes for $t { fn from_it($v: V) -> Option<$t> { $from } } goes!(@ [$($g)*] $t); }; (@ [$($g:tt)*] $t:ty) => { other!([$($g)*] $t, make: Some(goes_make::<Self>), fits: Some(goes_fits)); } }
trait Goes: Sized { fn from_it(v: V) -> Option<Self>; }
unsafe fn goes_make<X: Goes>(p: *mut (), v: V, vt: Table) -> bool { or_whole::<X>(p, v, vt, |v| X::from_it(plain_it(v))) }
/// Not for a `&mut`: what it takes from ours would still be there.
fn goes_fits(v: &V, by_ref: bool, vt: Table) -> bool { !by_ref && matches!(v, V::It(_)) || fits_as(v, vt, by_ref) }
/// Without the shell around it.
fn plain_it(v: V) -> V { let i = match &v { V::It(i) => match &*i.borrow() { It::Dyn(x) => Some(x.clone()), _ => None }, _ => None }; i.map_or(v, plain_it) }
goes!([X] std::vec::IntoIter<X>, |v| { let l: Option<Vec<X>> = from(arr(left(&v)?)); l.map(|l| l.into_iter()) });
goes!(['a, X] std::slice::Iter<'a, X>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Arr(a, k, _) = &*i else { return None }; from::<&'a [X]>(V::A(a.clone()))?.get(*k..).map(|l| l.iter()) });
goes!(['a] std::str::Chars<'a>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Chars(s, k) = &*i else { return None }; leak(&V::Str(s.sub(&s[*k..]))).map(|s| s.chars()) });
goes!(['a] std::str::CharIndices<'a>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Indices(s, k) = &*i else { return None }; let mut c = leak(&V::Str(s.clone()))?.char_indices(); while c.offset() < *k { c.next(); } Some(c) });
goes!([X: Iterator] std::iter::Peekable<X>, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let It::Peek(i, None) = &*i else { return None }; from::<X>(V::It(std::rc::Rc::new(std::cell::RefCell::new(i.dup())))).map(|i| i.peekable()) });
goes!([X] std::iter::Empty<X>, |v| left(&v)?.is_empty().then(std::iter::empty));
goes!([X] std::iter::Once<X>, |v| { let mut l: Vec<X> = from(arr(left(&v)?))?; if l.len() == 1 { l.pop().map(std::iter::once) } else { None } });
// The parts of these, put together again.
fn part_of<X>(i: &It) -> Option<X> { from::<X>(/* One of ours with a `next` is what it is. */ plain_it(V::It(std::rc::Rc::new(std::cell::RefCell::new(i.dup()))))) }
macro_rules! parts { ($([$($g:tt)*] $t:ty, $p:pat => $e:expr;)*) => { $(goes!([$($g)*] $t, |v| { let V::It(i) = &v else { return None }; let i = i.borrow(); let $p = &*i else { return None }; $e });)* } }
parts! {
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
