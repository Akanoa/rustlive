//! Run-time half of the hybrid mode. Generated code (see gen.rs) registers typed
//! wrappers here, and every compiled function asks `live()` on entry whether it
//! has been edited since the build. If so, its body is interpreted instead.
use crate::eval::{un, Ctl, Fut, Host, In, Native, R};
use crate::lower::{lower_fn, Pl, N, P};
use crate::prog::{ty_name, Prog};
use crate::value::*;
use crate::{files, module, stamp, Stamp};
use corosensei::{stack::DefaultStack, Coroutine, CoroutineResult, Yielder};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::{Acquire, Relaxed, Release}};
use std::sync::OnceLock;

// ---- converting values ----

/// Types the interpreter can look into: plain ones here, the app's own in generated code.
pub trait Conv: Sized {
    fn to_v(self) -> V;
    fn ref_v(&self) -> V;
    fn from_v(v: V) -> Option<Self>;
    fn ok(v: &V) -> bool;
}
/// The app's own types, implemented by generated code.
pub trait App: Sized + 'static {
    /// Our name for it.
    const KEY: &'static str;
    /// The crate it is from, and that calls it so.
    fn me() -> &'static Me;
    /// Fields as they are in memory.
    fn view(&self) -> V;
    fn store(&mut self, v: &V) -> Option<bool>;
    /// From a value the interpreter made. `copy` leaves that value usable.
    fn build(v: V) -> Option<Self>;
    fn copy(v: V) -> Option<Self>;
}
macro_rules! conv_int { ($($t:ident $k:ident)*) => { $(impl Conv for $t {
    fn to_v(self) -> V { V::Int(self as i64, T::$k) }
    fn ref_v(&self) -> V { V::Int(*self as i64, T::$k) }
    fn from_v(v: V) -> Option<$t> { if let V::Int(x, T::$k | T::Lit) = v { Some(x as $t) } else { None } }
    fn ok(v: &V) -> bool { matches!(v, V::Int(_, T::$k | T::Lit)) }
})* } }
conv_int! { i8 I8 i16 I16 i32 I32 i64 I64 isize Isize u8 U8 u16 U16 u32 U32 u64 U64 usize Usize }
macro_rules! conv { ($t:ty, $a:ident => $to:expr, $r:ident => $rf:expr, $p:pat => $from:expr) => { impl Conv for $t {
    fn to_v(self) -> V { let $a = self; $to }
    fn ref_v(&self) -> V { let $r = self; $rf }
    fn from_v(v: V) -> Option<$t> { match v { $p => Some($from), _ => None } }
    fn ok(v: &V) -> bool { #[allow(unused_variables)] { matches!(v, $p) } }
} } }
conv!(bool, x => V::Bool(x), x => V::Bool(*x), V::Bool(b) => b);
conv!(char, x => V::Char(x), x => V::Char(*x), V::Char(b) => b);
conv!(f64, x => V::F(x), x => V::F(*x), V::F(b) => b);
conv!((), _x => V::Unit, _x => V::Unit, V::Unit => ());
impl Conv for f32 { fn to_v(self) -> V { V::F(self as f64) } fn ref_v(&self) -> V { V::F(*self as f64) } fn from_v(v: V) -> Option<f32> { if let V::F(x) = v { Some(x as f32) } else { None } } fn ok(v: &V) -> bool { matches!(v, V::F(_)) } }
impl Conv for String {
    fn to_v(self) -> V { string(self) }
    fn ref_v(&self) -> V { string(self.as_str()) }
    fn from_v(v: V) -> Option<String> { str_arg(&v).map(|s| s.to_string()) }
    fn ok(v: &V) -> bool { str_ok(v) }
}
/// Stands in for a type that has no name (a query row, a closure's type, a type
/// parameter) wherever compiled code only passes it along.
#[derive(Clone)]
pub struct Dyn(pub V, usize);
unsafe impl Send for Dyn {} // see `OneThread`
unsafe impl Sync for Dyn {}
impl Dyn { fn text(&self, debug: bool) -> String { let _in = within(self.1); let p = current(); let mut s = String::new(); let mut i = In::new(p.clone(), Rc::new(Auto::default())); if debug || i.show(&self.0, &mut s).is_err() { s = i.debug(&self.0, |d| format!("{d:?}")).unwrap_or_else(|e| panic!("rustlive: {}", match *e { Ctl::Unsupported(s) => format!("not supported: {s}"), _ => "printing failed".into() })); } s } }
impl std::fmt::Display for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.text(false)) } }
impl std::fmt::Debug for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.text(true)) } }
impl std::error::Error for Dyn {}
impl Conv for Dyn { fn to_v(self) -> V { self.0 } fn ref_v(&self) -> V { self.0.clone() } fn from_v(v: V) -> Option<Dyn> { Some(Dyn(v, cur())) } fn ok(_: &V) -> bool { true } }

pub fn str_arg(v: &V) -> Option<Rc<str>> { match v { V::Ext(x) => unsafe { x.find::<String>().map(|p| Rc::from((*p).as_str())) }, v => str_of(v) } }
pub fn str_ok(v: &V) -> bool { match v { V::Str(_) | V::S(_) => true, V::Ext(x) => x.find::<String>().is_some(), _ => false } }
/// For compiled code that wants a `&'static str`, or whose result borrows from a
/// string argument. Each distinct text is kept once.
pub fn leak(v: &V) -> Option<&'static str> {
    thread_local!(static KEPT: RefCell<std::collections::HashSet<&'static str>> = RefCell::default());
    let s = str_arg(v)?;
    Some(KEPT.with(|k| { let mut k = k.borrow_mut(); if let Some(x) = k.get(&*s) { return *x; } let x: &'static str = Box::leak(s.to_string().into_boxed_str()); k.insert(x); x }))
}
pub fn tid(key: &str) -> u32 { current().ty_id(key).unwrap_or(u32::MAX) }
/// Look inside, if it is compiled code's.
fn look(v: V) -> V { if let V::Ext(x) = &v { if let Some(o) = x.prim().or_else(|| x.open()) { return o; } } v }
pub fn is_type(me: &Me, key: &'static str, v: &V) -> bool { matches!(v, V::D(d) if d.tid == me.tid(key)) }
/// The fields of `v`, if it is one of these, and which variant.
pub fn fields(me: &Me, key: &'static str, v: &V) -> Option<(u32, Vec<V>)> { let V::D(d) = v else { return None }; if d.tid != me.tid(key) { return None; } let f = d.f.borrow().clone(); Some((d.var.get(), f)) }
pub fn parts(me: &Me, key: &'static str, v: V) -> Option<(u32, std::vec::IntoIter<V>)> {
    let V::D(d) = &look(v) else { return None };
    if d.tid != me.tid(key) { return None; }
    let f = d.f.borrow().clone();
    Some((d.var.get(), f.into_iter()))
}
fn is_var(v: &V, t: u32, var: u32) -> Option<V> { if let V::D(d) = &look(v.clone()) { if d.tid == t && d.var.get() == var { return Some(d.f.borrow().first().cloned().unwrap_or(V::Unit)); } } None }
/// All of it at once, if it already is one.
fn whole<X: 'static>(v: &V) -> Option<X> { if let V::Ext(x) = v { x.take::<X>() } else { None } }
fn is_whole<X: 'static>(v: &V) -> bool { matches!(v, V::Ext(x) if x.is::<X>()) }
pub fn opt_from<X: 'static>(v: V, f: impl Fn(V) -> Option<X>) -> Option<Option<X>> { if is_whole::<Option<X>>(&v) { return whole(&v); } if is_var(&v, OPTION, 0).is_some() { return Some(None); } f(is_var(&v, OPTION, 1)?).map(Some) }
pub fn opt_ok(v: &V, f: impl Fn(&V) -> bool) -> bool { is_var(v, OPTION, 0).is_some() || is_var(v, OPTION, 1).map_or(false, |x| f(&x)) }
pub fn res_from<X: 'static, Y: 'static>(v: V, f: impl Fn(V) -> Option<X>, g: impl Fn(V) -> Option<Y>) -> Option<Result<X, Y>> { if is_whole::<Result<X, Y>>(&v) { return whole(&v); } match is_var(&v, RESULT, 0) { Some(x) => f(x).map(Ok), None => g(is_var(&v, RESULT, 1)?).map(Err) } }
pub fn res_ok(v: &V, f: impl Fn(&V) -> bool, g: impl Fn(&V) -> bool) -> bool { match is_var(v, RESULT, 0) { Some(x) => f(&x), None => is_var(v, RESULT, 1).map_or(false, |x| g(&x)) } }
pub fn vec_from<X: 'static>(v: V, f: impl Fn(V) -> Option<X>) -> Option<Vec<X>> { if is_whole::<Vec<X>>(&v) { return whole(&v); } let V::A(a) = &look(v) else { return None }; let a = a.v.borrow().clone(); a.into_iter().map(f).collect() }
/// For the containers above and maps: the value itself, or something we can build it from.
pub fn or_whole<X: 'static>(v: V, f: impl FnOnce(V) -> Option<X>) -> Option<X> { if is_whole::<X>(&v) { return whole(&v); } f(v) }
pub fn pairs<A, B>(v: V, f: impl Fn(V) -> Option<A>, g: impl Fn(V) -> Option<B>) -> Option<Vec<(A, B)>> { let V::M(m) = &look(v) else { return None }; let l: Vec<(V, V)> = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect(); l.into_iter().map(|(k, v)| Some((f(k)?, g(v)?))).collect() }
/// What an iterator from compiled code gives.
pub fn items(l: Vec<V>) -> V { it(It::Own(l.into())) }
pub fn range(a: V, b: V, inclusive: bool) -> V { V::Range(Rc::new((a, b, inclusive))) }
pub fn range_ok(v: &V, inclusive: bool, f: impl Fn(&V) -> bool) -> bool { matches!(v, V::Range(r) if r.2 == inclusive && f(&r.0) && f(&r.1)) }
pub fn map_ok(v: &V) -> bool { matches!(look(v.clone()), V::M(_)) }
/// Arguments for the interpreter: lent by the function that was called, whatever we were doing.
pub fn args(f: impl FnOnce() -> Vec<V>) -> Vec<V> { lending(None, f) }
/// Turns a result into a value. If it borrows from the arguments, they stay alive with it.
pub fn tied<X>(a: Option<Rc<Vec<V>>>, x: X, f: impl FnOnce(X) -> V) -> V { lending(a, || f(x)) }
pub fn owners(a: &[V]) -> Option<Rc<Vec<V>>> { let l: Vec<V> = a.iter().filter(|v| matches!(v, V::Ext(_))).cloned().collect(); if l.is_empty() { None } else { Some(Rc::new(l)) } }
pub fn plain<X: Conv>(v: V) -> Option<X> { let x = X::from_v(look(v.clone())); if x.is_none() { note_miss(&v, std::any::type_name::<X>()); } x }
pub fn plain_ok<X: Conv>(v: &V) -> bool { X::ok(v) || matches!(v, V::Ext(_)) && X::ok(&look(v.clone())) }
pub fn vec_ok(v: &V, f: impl Fn(&V) -> bool) -> bool { if let V::A(a) = &look(v.clone()) { a.v.borrow().first().map_or(true, f) } else { false } }
pub fn tup_from<const K: usize>(v: V) -> Option<[V; K]> { let V::D(d) = &look(v) else { return None }; if d.tid != TUPLE { return None; } let f = d.f.borrow().clone(); f.try_into().ok() }
pub fn tup_ok(v: &V, fs: &[&dyn Fn(&V) -> bool]) -> bool { if let V::D(d) = &look(v.clone()) { let f = d.f.borrow(); d.tid == TUPLE && f.len() == fs.len() && f.iter().zip(fs).all(|(v, g)| g(v)) } else { false } }
pub fn map_v(it: impl Iterator<Item = (V, V)>, set: bool) -> V { map(it.map(|(k, v)| (K(k), v)).collect(), set) }
pub fn fut(f: impl std::future::Future<Output = Option<V>> + 'static) -> Option<V> { Some(Ext::own(Box::pin(f) as Fut, fut_vt())) }
fn fut_vt() -> &'static Vt { static S: OnceLock<Vt> = OnceLock::new(); S.get_or_init(|| blank::<Fut>()) }
/// Only the lifetime changes; the value is used no longer than the original borrow.
pub unsafe fn erase<A, B>(x: *const A) -> *const B { x as *const B }

/// The same for a value passed by itself.
pub unsafe fn recast<A, B>(x: A) -> B { let x = std::mem::ManuallyDrop::new(x); assert!(std::mem::size_of::<A>() == std::mem::size_of::<B>()); std::ptr::read(&*x as *const A as *const B) }
/// A `&T` or `&mut T` for compiled code: the real thing if it lives in memory.
/// A value we had to build goes back to its owner afterwards, with whatever the
/// call changed.
pub enum Arg<X> { Ptr(*mut X, V, bool), Own(Option<X>, V, Box<dyn Fn(X) -> Option<V>>) }
impl<X> std::ops::Deref for Arg<X> { type Target = X; fn deref(&self) -> &X { match self { Arg::Ptr(p, ..) => unsafe { &**p }, Arg::Own(x, ..) => x.as_ref().unwrap() } } }
impl<X> std::ops::DerefMut for Arg<X> { fn deref_mut(&mut self) -> &mut X { match self { Arg::Ptr(p, ..) => unsafe { &mut **p }, Arg::Own(x, ..) => x.as_mut().unwrap() } } }
impl<X> Drop for Arg<X> { fn drop(&mut self) { match self { Arg::Ptr(_, V::Ext(x), true) => x.touched(), Arg::Own(x, v, f) => if let Some(n) = f(x.take().unwrap()) { graft(v, n) }, _ => {} } } }
fn ptr_to<X: 'static>(v: &V) -> Option<*mut X> { if let V::Ext(x) = v { x.find::<X>() } else { None } }
/// For `&Vec<T>`, `&mut Option<T>` and the like.
pub fn arg_as<X: 'static>(v: V, mutable: bool, from: impl Fn(V) -> Option<X>, to: impl Fn(X) -> V + 'static) -> Option<Arg<X>> {
    if let Some(p) = ptr_to::<X>(&v) { return Some(Arg::Ptr(p, v, mutable)); }
    from(v.clone()).map(|x| Arg::Own(Some(x), v, Box::new(move |x| Some(to(x)))))
}
pub enum List<X: 'static> { Vec(Arg<Vec<X>>), Ref(&'static [X], #[allow(dead_code)] V) }
impl<X> std::ops::Deref for List<X> { type Target = [X]; fn deref(&self) -> &[X] { match self { List::Vec(a) => a, List::Ref(r, _) => r } } }
impl<X> std::ops::DerefMut for List<X> { fn deref_mut(&mut self) -> &mut [X] { match self { List::Vec(a) => a, List::Ref(..) => panic!("rustlive: a shared slice where a mutable one is needed") } } }
/// For `&[T]`.
pub fn list_arg<X: 'static>(v: V, mutable: bool, from: impl Fn(V) -> Option<X>, to: impl Fn(X) -> V + 'static) -> Option<List<X>> {
    if let Some(p) = ptr_to::<&'static [X]>(&v) { return Some(List::Ref(unsafe { *p }, v)); }
    if let Some(p) = ptr_to::<Vec<X>>(&v) { return Some(List::Vec(Arg::Ptr(p, v, mutable))); }
    if !mutable { if let Some(r) = row::<X>(&v) { return Some(List::Ref(r, v)); } }
    vec_from(v.clone(), from).map(|x| List::Vec(Arg::Own(Some(x), v, Box::new(move |x| if mutable { Some(arr(x.into_iter().map(&to).collect())) } else { None }))))
}

pub fn blank<X: 'static>() -> Vt { Vt { id: std::any::TypeId::of::<X>(), name: std::any::type_name::<X>(), size: std::mem::size_of::<X>(), align: std::mem::align_of::<X>(), copy: false, key: "", me: None, drop: |p| unsafe { drop(Box::from_raw(p as *mut X)) }, clone: None, display: None, debug: None, eq: None, cmp: None, prim: None, open: None, store: None, assign: None, source: None, deref: None } }
/// Adds how to look into a type whose shape we know, but whose parts may be
/// anything: `Vec`, `Option`, tuples...
pub fn shaped<X: 'static>(t: Vt, open: fn(&X) -> V, store: fn(&mut X, &V) -> Option<bool>) -> Vt {
    Vt { prim: None, open: Some(Box::new(move |p| open(unsafe { &*(p as *const X) }))), store: Some(Box::new(move |p, v| store(unsafe { &mut *(p as *mut X) }, v))), assign: Some(Box::new(|p, v| match whole::<X>(&v) { Some(x) => { let p = unsafe { &mut *(p as *mut X) }; let gone = vacant(p); set(p, x, gone, true); true } None => false })), ..t }
}
pub fn lend_as<X: 'static>(x: &X, vt: &'static Vt, shared: bool) -> V { Ext::lend(x as *const X as *const (), vt, shared) }

// ---- writing changes back ----

thread_local!(static MISS: RefCell<String> = const { RefCell::new(String::new()) });
/// Remembers the innermost value that could not be converted, for the message.
fn miss<X, Y>(v: &V) -> Option<Y> { note_miss(v, std::any::type_name::<X>()); None }
fn note_miss(v: &V, x: &str) {
    MISS.with(|m| { let mut m = m.borrow_mut(); if m.is_empty() { let mut s = format!("{:?}", crate::eval::Dbg(v, &current())); if s.len() > 60 { s = s.chars().take(60).collect::<String>() + "..."; } *m = format!(" ({x} from {s})"); } });
}
/// The table of a type is made when it is first needed.
pub fn once(s: &'static OnceLock<Vt>, f: &dyn Fn() -> Vt) -> &'static Vt { s.get_or_init(f) }
pub fn missed() -> String { MISS.with(|m| std::mem::take(&mut *m.borrow_mut())) }
/// Moved into compiled code. Rust makes sure that nobody looks at that place again.
fn gone(v: &V) -> bool { matches!(v, V::Ext(x) if x.addr().is_null()) }
fn inside(v: &V) -> bool { matches!(v, V::Ext(x) if x.opens()) }
/// `*p = n`. The old value is dropped only if nothing can still point into it.
fn set<X>(p: &mut X, n: X, gone: bool, keep: bool) { if gone { unsafe { std::ptr::write(p, n) } } else { let old = std::mem::replace(p, n); if keep { std::mem::forget(old) } } }
/// A field, or an element: `v` is what the interpreter now has in it.
pub fn put<X>(p: &mut X, v: &V, see: impl Fn(&X) -> V, from: impl Fn(V) -> Option<X>) -> Option<bool> {
    if gone(v) { return Some(false); }
    // Still the same place: it knows best what changed in it, or was moved out of it.
    if let V::Ext(e) = v { if e.addr() == p as *const X as *const () && e.vt.size == std::mem::size_of::<X>() { return e.flush().map(|_| false); } }
    if vacant(p) { let n = from(v.clone())?; set(p, n, true, false); return Some(true); }
    let now = see(p);
    if let (V::Ext(a), V::Ext(b)) = (&now, v) { if a.at(b.addr(), b.vt.id) { return b.flush().map(|_| false); } }
    if same(&now, v) { return Some(false); }
    let n = from(v.clone())?;
    set(p, n, false, inside(&now));
    Some(true)
}
/// The whole value was replaced, by another variant for instance.
pub fn renew<X>(p: &mut X, v: &V, from: impl Fn(V) -> Option<X>) -> Option<bool> { let gone = vacant(p); let n = from(v.clone())?; set(p, n, gone, true); Some(true) }
pub fn put_opt<X: 'static>(p: &mut Option<X>, v: &V, see: impl Fn(&X) -> V, from: impl Fn(V) -> Option<X>) -> Option<bool> {
    if is_var(v, OPTION, 0).is_some() { return match p { None => Some(false), Some(x) => { let (gone, deep) = (vacant(x), inside(&see(x))); set(p, None, gone, deep); Some(true) } }; }
    let x = is_var(v, OPTION, 1)?;
    match p { Some(p) => put(p, &x, see, from), None => { *p = Some(from(x)?); Some(true) } }
}
pub fn put_res<X: 'static, Y: 'static>(p: &mut Result<X, Y>, v: &V, see: impl Fn(&X) -> V, from: impl Fn(V) -> Option<X>, see2: impl Fn(&Y) -> V, from2: impl Fn(V) -> Option<Y>) -> Option<bool> {
    match (&mut *p, is_var(v, RESULT, 0), is_var(v, RESULT, 1)) {
        (Ok(p), Some(x), _) => put(p, &x, see, from),
        (Err(p), _, Some(x)) => put(p, &x, see2, from2),
        _ => renew(p, v, |v| res_from(v, &from, &from2)),
    }
}
pub fn put_vec<X: 'static>(p: &mut Vec<X>, v: &V, see: impl Fn(&X) -> V, from: impl Fn(V) -> Option<X>) -> Option<bool> {
    let V::A(a) = &look(v.clone()) else { return None };
    let new = a.v.borrow().clone();
    if new.iter().any(gone) { return Some(false); }
    if vacant(p) { let n = new.into_iter().map(from).collect::<Option<Vec<X>>>()?; set(p, n, true, false); return Some(true); }
    let (base, len, size) = (p.as_ptr() as usize, p.len(), std::mem::size_of::<X>());
    // Which element of the old list is this?
    let at = |v: &V| if let V::Ext(e) = v { let d = (e.addr() as usize).wrapping_sub(base); if size > 0 && d % size == 0 && d / size < len { Some(d / size) } else { None } } else { None };
    let plain = p.first().map_or(true, |x| !matches!(see(x), V::Ext(_)));
    if new.len() >= len && (plain || new[..len].iter().enumerate().all(|(i, v)| at(v) == Some(i))) {
        // Nothing moved. There may be changes inside, and more at the end.
        let mut changed = new.len() > len;
        for (x, v) in p.iter_mut().zip(&new) { changed |= put(x, v, &see, &from)?; }
        for v in &new[len..] { let x = from(v.clone())?; p.push(x); }
        return Some(changed);
    }
    if plain { *p = new.into_iter().map(from).collect::<Option<_>>()?; return Some(true); }
    let mut used = vec![false; len];
    let mut out: Vec<std::mem::MaybeUninit<X>> = Vec::with_capacity(new.len());
    for v in &new {
        out.push(match at(v).filter(|i| !used[*i]) {
            Some(i) => { if let V::Ext(e) = v { e.flush()?; } used[i] = true; std::mem::MaybeUninit::new(unsafe { std::ptr::read(p.as_ptr().add(i)) }) }
            None => std::mem::MaybeUninit::new(from(v.clone())?), // on failure nothing has changed yet
        });
    }
    let out = out.into_iter().map(|x| unsafe { x.assume_init() }).collect::<Vec<X>>();
    // Elements that were taken out may still be in use, so their memory stays.
    std::mem::forget(std::mem::replace(p, out));
    Some(true)
}
pub fn put_deque<X: 'static>(p: &mut std::collections::VecDeque<X>, v: &V, see: impl Fn(&X) -> V, from: impl Fn(V) -> Option<X>) -> Option<bool> {
    let lost = vacant(p);
    if let (false, V::A(a)) = (lost, &look(v.clone())) {
        let new = a.v.borrow().clone();
        if new.iter().any(gone) { return Some(false); }
        if new.len() == p.len() && p.iter().zip(&new).all(|(x, v)| match (see(x), v) { (V::Ext(a), V::Ext(b)) => a.at(b.addr(), b.vt.id), (V::Ext(_), _) => false, _ => true }) {
            let mut c = false; for (x, v) in p.iter_mut().zip(&new) { c |= put(x, v, &see, &from)?; } return Some(c);
        }
    }
    let n = vec_from(v.clone(), from)?;
    set(p, n.into(), lost, true);
    Some(true)
}
/// Maps and sets are looked at through a copy of their keys.
pub fn put_map<M: Default, A, B>(p: &mut M, v: &V, set_: bool, len: fn(&M) -> usize, get: impl Fn(&mut M, &A) -> Option<*mut B>, add: impl Fn(&mut M, A, B), key: impl Fn(V) -> Option<A>, see: impl Fn(&B) -> V, from: impl Fn(V) -> Option<B>) -> Option<bool> {
    let V::M(m) = &look(v.clone()) else { return None };
    let new: Vec<(V, V)> = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect();
    if new.iter().any(|x| gone(&x.1)) { return Some(false); }
    let gone = vacant(p);
    let (mut old, mut fresh, mut changed) = (0, vec![], gone);
    for (k, v) in new {
        let k = key(k)?;
        match if gone { None } else { get(p, &k) } {
            Some(x) => { old += 1; if !set_ { changed |= put(unsafe { &mut *x }, &v, &see, &from)?; } }
            None => fresh.push((k, from(v)?)),
        }
    }
    changed |= !fresh.is_empty();
    if gone { set(p, M::default(), true, false); } else if old < len(p) {
        // Some are gone. Like in a `Vec`, what was taken out may still be in use.
        let mut n = M::default();
        for (k, v) in m.m.borrow().iter() { let k = key(k.0.clone())?; if let Some(x) = get(p, &k) { let x = unsafe { std::ptr::read(x) }; add(&mut n, k, x); } let _ = v; }
        std::mem::forget(std::mem::replace(p, n));
        changed = true;
    }
    for (k, v) in fresh { add(p, k, v); }
    Some(changed)
}
/// A slice of elements that already lie next to each other in memory.
fn row<X: 'static>(v: &V) -> Option<&'static [X]> {
    let V::A(a) = v else { return None };
    let a = a.v.borrow();
    let V::Ext(f) = a.first()? else { return None };
    let (p, n) = (f.addr() as *const X, std::mem::size_of::<X>());
    if n == 0 || !a.iter().enumerate().all(|(i, v)| matches!(v, V::Ext(e) if e.at(unsafe { p.add(i) } as *const (), std::any::TypeId::of::<X>()))) { return None; }
    f.sync();
    Some(unsafe { std::slice::from_raw_parts(p, a.len()) })
}
/// A reference that compiled code may keep.
/// `&Path` and `&OsStr`: the interpreter may still have it as text.
pub fn path_arg<X: From<String> + 'static>(v: V) -> Option<Arg<X>> {
    if let Some(p) = ptr_to::<X>(&v) { return Some(Arg::Ptr(p, v, false)); }
    let s = str_of(&v)?;
    Some(Arg::Own(Some(X::from(s.to_string())), v, Box::new(|_| None)))
}
pub fn path_from<X: From<String> + 'static>(v: V) -> Option<X> { if let V::Ext(_) = &v { return whole(&v).or_else(|| miss::<X, X>(&v)); } str_of(&v).map(|s| X::from(s.to_string())) }
/// Runs a call that needs a real `Formatter`. Interpreted code writes to a text buffer.
pub fn formatting<R>(v: &V, g: impl FnOnce(&mut std::fmt::Formatter<'static>) -> R) -> Option<R> {
    type F = std::fmt::Formatter<'static>;
    match v {
        V::Ext(x) => x.find::<F>().map(|p| g(unsafe { &mut *p })),
        V::S(b) => {
            struct W<G, R>(RefCell<Option<G>>, RefCell<Option<R>>);
            impl<R, G: FnOnce(&mut F) -> R> std::fmt::Display for W<G, R> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { let g = self.0.borrow_mut().take().unwrap(); let r = g(unsafe { &mut *(f as *mut std::fmt::Formatter<'_> as *mut F) }); *self.1.borrow_mut() = Some(r); Ok(()) } }
            let w = W(RefCell::new(Some(g)), RefCell::new(None));
            let s = w.to_string();
            b.borrow_mut().push_str(&s);
            w.1.into_inner()
        }
        _ => None,
    }
}
pub fn formatter_ok(v: &V) -> bool { matches!(v, V::S(_)) || matches!(v, V::Ext(x) if x.find::<std::fmt::Formatter<'static>>().is_some()) }
/// A function pointer that compiled code can call.
pub fn fn_from<X: 'static>(v: V, ty: &str) -> Option<X> {
    let v = match v { V::FnP(i) => { let k = current().fns.get(i as usize)?.key.clone(); (reg().ptrs.iter().find(|p| p.0 == k && p.1 == ty)?.2)() } v => v };
    whole(&v).or_else(|| miss::<X, X>(&v))
}
/// `&T` where `&dyn Trait` is needed.
pub fn dyn_from<X>(name: &str, v: V, whole: impl Fn(V) -> Option<X>) -> Option<X> {
    if !dyn_ok(name, &v) { return whole(v); }
    let g = reg();
    let d = g.dyns.iter().filter(|d| d.0 == name).find_map(|d| (d.1)(v.clone()))?;
    whole(d)
}
pub fn dyn_ok(name: &str, v: &V) -> bool {
    let key = match v { V::Ext(x) if !x.vt.key.is_empty() => x.vt.name(), V::D(d) => return current().implements(d.tid, name), _ => return false };
    let p = current();
    p.ty_id(key).map_or(false, |i| p.implements(i, name))
}
/// The rest of a text the interpreter was going through.
pub fn chars_from(v: V) -> Option<std::str::Chars<'static>> {
    if let V::Ext(x) = &v { return x.take(); }
    let V::It(i) = &v else { return None };
    if let It::Chars(s, k) = &*i.borrow() { leak(&sstr(&s[*k..])).map(|s| s.chars()) } else { None }
}
pub fn slice_from<X: 'static>(v: V, from: impl Fn(V) -> Option<X>) -> Option<&'static [X]> {
    if let Some(p) = ptr_to::<&'static [X]>(&v) { return Some(unsafe { *p }); }
    if let Some(p) = ptr_to::<Vec<X>>(&v) { if let V::Ext(e) = &v { e.keep(); } return Some(unsafe { &*p }); }
    if let Some(r) = row::<X>(&v) { return Some(r); }
    vec_from(v, from).map(|x| &*x.leak())
}
/// Compiled code had a `&mut` to it.
pub struct Touch(Option<V>);
impl Drop for Touch { fn drop(&mut self) { if let Some(V::Ext(x)) = &self.0 { x.touched(); } } }
/// An argument the result may borrow from: `tied` keeps it alive.
pub fn hold<X: 'static>(mut a: Arg<X>, mutable: bool) -> Option<(*mut X, Touch)> {
    if let Arg::Ptr(p, v, m) = &mut a { *m = false; return Some((*p, Touch(if mutable { Some(v.clone()) } else { None }))); }
    // Built for this call, so nobody would keep it, or see what changes in it.
    if mutable { None } else { Some((&mut **Box::leak(Box::new(a)) as *mut X, Touch(None))) }
}
pub fn hold_list<X: 'static>(a: List<X>, mutable: bool) -> Option<(*mut [X], Touch)> {
    match a { List::Ref(r, _) if !mutable => Some((r as *const [X] as *mut [X], Touch(None))), List::Vec(a) => hold(a, mutable).map(|(p, t)| (unsafe { (*p).as_mut_slice() as *mut [X] }, t)), _ => None }
}
/// `&T` out of an argument, for good.
pub fn stay<X: 'static>(a: Arg<X>) -> &'static mut X { if let Arg::Ptr(p, v, _) = &a { if let V::Ext(e) = v { e.keep(); } return unsafe { &mut **p }; } &mut **Box::leak(Box::new(a)) }

/// Compile-time questions about a concrete type ("does it implement Clone?"),
/// answered by method resolution: the `Yes` impl needs one auto-ref less.
pub mod probe {
    use super::*;
    use std::fmt::Write;
    pub struct P<X>(PhantomData<fn(X) -> X>);
    impl<X> P<X> { pub fn new() -> P<X> { P(PhantomData) } pub fn of(_: &X) -> P<X> { P(PhantomData) } }
    // Functions, not closures: each closure would come with a second function that calls it.
    macro_rules! ask { ($yes:ident $no:ident $m:ident: $ret:ty, [$($b:tt)*] |$($a:ident: $t:ty),*| $($r:ty)?, $e:expr) => {
        pub trait $yes { fn $m(&self) -> Option<$ret>; }
        impl<X: 'static + $($b)*> $yes for P<X> { fn $m(&self) -> Option<$ret> { unsafe fn f<X: 'static + $($b)*>($($a: $t),*) $(-> $r)? { $e } Some(f::<X>) } }
        pub trait $no { fn $m(&self) -> Option<$ret> { None } }
        impl<X> $no for &P<X> {}
    } }
    ask!(CloneY CloneN clone_: unsafe fn(*const ()) -> *mut (), [Clone] |p: *const ()| *mut (), Box::into_raw(Box::new((*(p as *const X)).clone())) as *mut ());
    ask!(DispY DispN display_: unsafe fn(*const (), &mut String), [std::fmt::Display] |p: *const (), s: &mut String|, { let _ = s.write_fmt(format_args!("{}", &*(p as *const X))); });
    ask!(DbgY DbgN debug_: unsafe fn(*const (), &mut String), [std::fmt::Debug] |p: *const (), s: &mut String|, { let _ = s.write_fmt(format_args!("{:?}", &*(p as *const X))); });
    ask!(EqY EqN eq_: unsafe fn(*const (), *const ()) -> bool, [PartialEq] |a: *const (), b: *const ()| bool, *(a as *const X) == *(b as *const X));
    ask!(OrdY OrdN cmp_: unsafe fn(*const (), *const ()) -> std::cmp::Ordering, [Ord] |a: *const (), b: *const ()| std::cmp::Ordering, (*(a as *const X)).cmp(&*(b as *const X)));
    ask!(SrcY SrcN source_: unsafe fn(*const ()) -> V, [std::error::Error] |p: *const ()| V, match std::error::Error::source(&*(p as *const X)) { None => none(), Some(e) => some(dyn_error(e)) });
    ask!(AsErrY AsErrN as_err_: unsafe fn(*const ()) -> V, [AsRef<dyn std::error::Error>] |p: *const ()| V, match (*(p as *const X)).as_ref().source() { None => none(), Some(e) => some(dyn_error(e)) });
    pub trait CopyY { fn copy_(&self) -> bool; }
    impl<X: Copy> CopyY for P<X> { fn copy_(&self) -> bool { true } }
    pub trait CopyN { fn copy_(&self) -> bool { false } }
    impl<X> CopyN for &P<X> {}
    pub trait DerefY { type To; fn target(&self) -> P<Self::To>; fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()>; }
    impl<X: std::ops::Deref> DerefY for P<X> where X::Target: Sized { type To = X::Target; fn target(&self) -> P<X::Target> { P::new() } fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()> { Some(|p| unsafe { &**(p as *const X) as *const X::Target as *const () }) } }
    pub trait DerefN { fn target(&self) -> P<()> { P::new() } fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()> { None } }
    impl<X> DerefN for &P<X> {}

    /// How to convert an `X`, if it is a plain value or one of the app's types.
    pub struct Plain<X> { to: fn(X) -> V, by: fn(&X) -> V, from: fn(V) -> Option<X>, ok: fn(&V) -> bool, prim: bool }
    pub struct Mine<X> { me: &'static Me, key: &'static str, view: fn(&X) -> V, store: fn(&mut X, &V) -> Option<bool>, build: fn(V) -> Option<X>, copy: fn(V) -> Option<X> }
    impl<X> Clone for Mine<X> { fn clone(&self) -> Self { *self } } impl<X> Copy for Mine<X> {}
    impl<X> Clone for Plain<X> { fn clone(&self) -> Self { *self } } impl<X> Copy for Plain<X> {}
    pub trait PlainY<X> { fn plain_(&self) -> Option<Plain<X>>; }
    impl<X: Conv + 'static> PlainY<X> for P<X> { fn plain_(&self) -> Option<Plain<X>> { Some(Plain { to: X::to_v, by: X::ref_v, from: X::from_v, ok: X::ok, prim: std::any::TypeId::of::<X>() != std::any::TypeId::of::<String>() }) } }
    pub trait PlainN<X> { fn plain_(&self) -> Option<Plain<X>> { None } }
    impl<X> PlainN<X> for &P<X> {}
    pub trait MineY<X> { fn mine_(&self) -> Option<Mine<X>>; }
    impl<X: App> MineY<X> for P<X> { fn mine_(&self) -> Option<Mine<X>> { Some(Mine { me: X::me(), key: X::KEY, view: X::view, store: X::store, build: X::build, copy: X::copy }) } }
    pub trait MineN<X> { fn mine_(&self) -> Option<Mine<X>> { None } }
    impl<X> MineN<X> for &P<X> {}

    impl<X: 'static> P<X> {
        pub fn own(&self, x: X, a: Option<Plain<X>>, vt: &dyn Fn() -> &'static Vt) -> V { match a { Some(a) => (a.to)(x), None => Ext::own(x, vt()) } }
        /// A result that borrows: a copy if there can be one.
        pub fn shared(&self, x: &X, a: Option<Plain<X>>, vt: &dyn Fn() -> &'static Vt) -> V { if let Some(a) = a { return (a.by)(x); } let b = Ext::lend(x as *const X as *const (), vt(), true); if let V::Ext(e) = &b { if let Some(c) = e.dup() { return c; } } b }
        pub fn lend(&self, x: &X, a: Option<Plain<X>>, vt: &dyn Fn() -> &'static Vt, shared: bool) -> V { match a { Some(a) => (a.by)(x), None => Ext::lend(x as *const X as *const (), vt(), shared) } }
        pub fn take(&self, v: V, a: Option<Plain<X>>, b: Option<Mine<X>>) -> Option<X> {
            if let V::Ext(x) = &v { if x.is::<X>() && a.is_none() { return x.take::<X>(); } if a.is_none() { if let Some(x) = x.copy_out::<X>() { return Some(x); } } }
            let x = if let Some(a) = a { (a.from)(look(v.clone())) } else if let Some(b) = b { (b.build)(v.clone()) } else { None };
            if x.is_none() { note_miss(&v, std::any::type_name::<X>()); }
            x
        }
        pub fn copied(&self, v: V, a: Option<Plain<X>>, b: Option<Mine<X>>) -> Option<X> {
            if let V::Ext(x) = &v { if x.is::<X>() && a.is_none() { x.vt.clone?; return x.take::<X>(); } if a.is_none() { if let Some(x) = x.copy_out::<X>() { return Some(x); } } }
            if let Some(a) = a { return (a.from)(look(v)); }
            (b?.copy)(v)
        }
        pub fn arg(&self, v: V, a: Option<Plain<X>>, b: Option<Mine<X>>, mutable: bool, vt: &dyn Fn() -> &'static Vt) -> Option<Arg<X>> {
            if let Some(p) = ptr_to::<X>(&v) { return Some(Arg::Ptr(p, v, mutable)); }
            if let Some(a) = a { let x = (a.from)(look(v.clone()))?; return Some(Arg::Own(Some(x), v, Box::new(move |x| Some((a.to)(x))))); }
            let vt = vt();
            let x = (b?.build)(v.clone())?;
            Some(Arg::Own(Some(x), v, Box::new(move |x| if let V::Ext(x) = Ext::own(x, vt) { x.open() } else { None })))
        }
        pub fn fits(&self, v: &V, a: Option<Plain<X>>, b: Option<Mine<X>>, by_ref: bool) -> bool {
            if let V::Ext(x) = v { if if by_ref { x.find::<X>().is_some() } else { x.is::<X>() } { return true; } if a.is_none() { return false; } }
            if let Some(a) = a { return (a.ok)(&look(v.clone())); }
            match b { Some(b) => is_type(b.me, b.key, v), None => false }
        }
        #[allow(clippy::too_many_arguments)]
        pub fn table(&self, a: Option<Plain<X>>, b: Option<Mine<X>>, more: Vt, deref: Option<(unsafe fn(*const ()) -> *const (), &'static Vt)>) -> Vt {
            let mut t = Vt { deref, ..more };
            if let Some(a) = a { if a.prim { t.prim = Some(Box::new(move |p| (a.by)(unsafe { &*(p as *const X) }))); } else { // text
                t.open = Some(Box::new(move |p| (a.by)(unsafe { &*(p as *const X) })));
                t.store = Some(Box::new(move |p, v| { let x = unsafe { &mut *(p as *mut X) }; let gone = vacant(x); if !gone && same(&(a.by)(x), v) { return Some(false); } let n = (a.from)(v.clone())?; set(x, n, gone, false); Some(true) }));
            } }
            if let Some(b) = b { t.key = b.key; t.me = Some(b.me); t.open = Some(Box::new(move |p| (b.view)(unsafe { &*(p as *const X) }))); t.store = Some(Box::new(move |p, v| (b.store)(unsafe { &mut *(p as *mut X) }, v))); }
            t.assign = Some(Box::new(move |p, v| { match P::<X>::new().take(v, a, b) { Some(x) => { let p = unsafe { &mut *(p as *mut X) }; let gone = vacant(p); set(p, x, gone, false); true } None => false } }));
            t
        }
    }
}
#[macro_export]
macro_rules! vt { ($p:expr) => {{
    use $crate::rt::probe::*;
    static S: ::std::sync::OnceLock<$crate::value::Vt> = ::std::sync::OnceLock::new();
    let p0 = &$p; let p1 = &p0.target(); let p2 = &p1.target(); let p3 = &p2.target();
    macro_rules! one { ($q:expr, $d:expr) => {{ let q = $q; let mut t = $crate::rt::vt_of(q, q.clone_(), q.display_(), q.debug_(), q.eq_(), q.cmp_(), match q.source_() { None => q.as_err_(), s => s }); t.copy = q.copy_(); q.table(q.plain_(), q.mine_(), t, $d) }} }
    macro_rules! leak { ($e:expr) => { &*::std::boxed::Box::leak(::std::boxed::Box::new($e)) } }
    macro_rules! next { ($q:expr, $e:expr) => { match $q.step() { Some(f) => Some((f, leak!($e))), None => None } } }
    $crate::rt::once(&S, &|| one!(p0, next!(p0, one!(p1, next!(p1, one!(p2, next!(p2, one!(p3, None))))))))
}} }
/// The same for a type we look into without its help.
#[macro_export]
macro_rules! shape { ($t:ty; $open:expr, $store:expr) => {{
    use $crate::rt::probe::*;
    static S: ::std::sync::OnceLock<$crate::value::Vt> = ::std::sync::OnceLock::new();
    $crate::rt::once(&S, &|| { let q = &P::<$t>::new(); let mut t = $crate::rt::vt_of(q, q.clone_(), q.display_(), q.debug_(), q.eq_(), q.cmp_(), None); t.copy = q.copy_(); $crate::rt::shaped::<$t>(t, $open, $store) })
}} }
pub fn vt_of<X: 'static>(_: &probe::P<X>, clone: Option<unsafe fn(*const ()) -> *mut ()>, display: Option<unsafe fn(*const (), &mut String)>, debug: Option<unsafe fn(*const (), &mut String)>, eq: Option<unsafe fn(*const (), *const ()) -> bool>, cmp: Option<unsafe fn(*const (), *const ()) -> std::cmp::Ordering>, source: Option<unsafe fn(*const ()) -> V>) -> Vt {
    Vt { clone, display, debug, eq, cmp, source, ..blank::<X>() }
}
/// Hand a value to the interpreter: plain values as they are, the rest by address.
#[macro_export]
macro_rules! own { ($x:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(&x); p.own(x, p.plain_(), &|| $crate::vt!(*p)) }} }
/// The same for a guard or smart pointer, saying how to look into what it holds.
#[macro_export]
macro_rules! own_as { ($x:expr, $inner:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(&x);
    static S: ::std::sync::OnceLock<$crate::value::Vt> = ::std::sync::OnceLock::new();
    let vt = $crate::rt::once(&S, &|| { let mut t = $crate::rt::vt_of(p, p.clone_(), p.display_(), p.debug_(), p.eq_(), p.cmp_(), None); t.deref = match p.step() { Some(f) => Some((f, $inner)), None => None }; t });
    p.own(x, None, &|| vt)
}} }
#[macro_export]
macro_rules! shared { ($x:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(x); p.shared(x, p.plain_(), &|| $crate::vt!(*p)) }} }
/// A field, or an element, of something the interpreter is looking into.
#[macro_export]
macro_rules! lend { ($x:expr, $s:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(x); p.lend(x, p.plain_(), &|| $crate::vt!(*p), $s) }} }
/// A `&T` or `&mut T` argument, valid while the interpreted function runs.
#[macro_export]
macro_rules! lent { ($x:expr, $s:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(x); $crate::value::Ext::lend(x as *const _ as *const (), $crate::vt!(*p), $s) }} }
#[macro_export]
macro_rules! take { ($t:ty; $v:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.take($v, p.plain_(), p.mine_()) }} }
#[macro_export]
macro_rules! copied { ($t:ty; $v:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.copied($v, p.plain_(), p.mine_()) }} }
#[macro_export]
macro_rules! arg { ($t:ty; $v:expr) => { $crate::arg!($t; $v, false) }; ($t:ty; $v:expr, $m:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.arg($v, p.plain_(), p.mine_(), $m, &|| $crate::vt!(*p)) }} }
#[macro_export]
macro_rules! fits { ($t:ty; $v:expr, $r:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.fits($v, p.plain_(), p.mine_(), $r) }} }

// ---- registry ----

/// One call the app makes to compiled code, with concrete types.
pub struct Shim { pub name: &'static str, pub args: &'static str, pub ret: &'static str, /** The whole return type. */ pub full: &'static str, pub n: usize, pub loose: bool, pub fits: fn(&[V]) -> bool, pub call: Native }
#[derive(Default)]
pub struct Reg { /** For the `Me` of a patch. */ pub me: usize, /** Versions of functions that use what cannot be wrapped. */ pub stuck: Vec<(&'static str, u64)>, /** Functions that were compiled again: name, version. */ pub over: Vec<(&'static str, u64, Native)>, pub methods: HashMap<&'static str, Vec<Shim>>, pub statics: HashMap<&'static str, Vec<Shim>>, /** By name, then by path. */ pub consts: HashMap<&'static str, Vec<(&'static str, fn() -> V)>>, pub tries: Vec<Shim>, pub dyns: Vec<(&'static str, fn(V) -> Option<V>)>, /** Our functions as function pointers: name, type, value. */ pub ptrs: Vec<(&'static str, &'static str, fn() -> V)>, pub fns: Vec<(&'static str, Native)>, pub entries: std::collections::HashSet<&'static str> }
impl Reg {
    fn add(l: &mut Vec<Shim>, s: Shim) { if s.loose { l.push(s) } else { l.insert(0, s) } }
    pub fn method(&mut self, s: Shim) { Self::add(self.methods.entry(s.name).or_default(), s); }
    pub fn stat(&mut self, s: Shim) { Self::add(self.statics.entry(named(s.name).0).or_default(), s); }
    pub fn value(&mut self, name: &'static str, f: fn() -> V) { let (n, p) = named(name); let l = self.consts.entry(n).or_default(); l.retain(|x| x.0 != p); l.push((p, f)); }
    pub fn attempt(&mut self, s: Shim) { Self::add(&mut self.tries, s); }
}
/// `fs::write` and, if there is more to say, `std::fs::write`.
fn named(p: &str) -> (&str, &str) { p.split_once('\n').unwrap_or((p, "")) }
/// Which of the things called `fs::write` are the one that is meant: those with the same
/// path. If there are none, one that may well be the same, by another way: nobody
/// says that `sqlx::PgPool` is not `sqlx::postgres::PgPool`. But never one of several.
fn meant<'a>(want: &'a str, l: impl Iterator<Item = &'a str> + Clone) -> Option<&'a str> {
    if l.clone().any(|p| p == want) { return Some(want); }
    let root = |p: &'a str| p.split("::").next().filter(|r| r.starts_with(|c: char| c.is_lowercase()) && p.contains("::") && !matches!(*r, "crate" | "self" | "super"));
    let std = |r: &str| matches!(r, "std" | "core" | "alloc");
    let mut near = l.filter(|p| match (root(p), root(want)) { (Some(a), Some(b)) => a == b || std(a) && std(b), _ => true });
    let first = near.next()?;
    if near.all(|p| p == first) { Some(first) } else { None }
}
pub const ANY: usize = usize::MAX;
fn pick<'a>(name: &str, l: &'a [Shim], a: &[V], want: Option<&syn::Type>) -> Option<&'a Shim> { pick_of(name, l, a, want, |_| true) }
fn pick_of<'a>(name: &str, l: &'a [Shim], a: &[V], want: Option<&syn::Type>, this: impl Fn(&Shim) -> bool) -> Option<&'a Shim> {
    let ok = |s: &&Shim| this(s) && (s.n == ANY || s.n == a.len()) && (s.fits)(a);
    // `x.into()` means different things depending on who receives it. Never guess:
    // what we do ourselves then keeps the value as it is, and that fits any of them.
    let turns = matches!(name, "into" | "try_into" | "parse" | "as_ref" | "as_mut" | "borrow");
    let only = |s: &'a Shim| if l.iter().any(|o| (turns || o.args == s.args) && o.full != s.full && ok(&o)) { None } else { Some(s) };
    if let Some(w) = want {
        let (short, full) = (hint(Some(w)).unwrap(), crate::prog::norm(w));
        if let Some(s) = l.iter().filter(|s| s.full == full).find(ok) { return Some(s); }
        let m: Vec<&Shim> = l.iter().filter(|s| s.ret == short).filter(ok).collect();
        if let Some(s) = m.first() { return if m.iter().all(|o| o.args != s.args || o.full == s.full) { Some(s) } else { None }; }
        // Something else is wanted than what we have.
        if turns && short != "?" { return None; }
    }
    l.iter().find(ok).and_then(only)
}
/// `sqlx::Error` and `Error` may be the same type, `sqlx::Error` and `anyhow::Error` are not.
fn same_path(a: &str, b: &str) -> bool { let (l, s) = if a.len() >= b.len() { (a, b) } else { (b, a) }; l == s || l.strip_suffix(s).map_or(false, |r| r.ends_with("::")) }
fn last_two(p: &str) -> &str { match p.rmatch_indices("::").nth(1) { Some((i, _)) => &p[i + 2..], None => p } }

// ---- the program in memory, one copy per thread ----

pub struct Setup { /** The crate, if there are several. */ pub name: &'static str, /** Where it is in the workspace. */ pub at: &'static str, pub src: &'static str, pub base: &'static str, /** Crates like this whose types it can use. */ pub kin: &'static [&'static str], pub register: fn(&mut Reg), /** Runs a task without letting it change threads, if this runtime would. */ pub stay: Option<fn(Task)> }
/// A crate that can be edited, with its own program, types and functions: `lib::Config`
/// is something else in every crate.
struct Unit { setup: Setup, /** The edited functions as of some generation, so that threads which never reach one of them do not have to load the program. */ hot: std::sync::RwLock<(u64, std::collections::BTreeSet<String>)> }
static APPS: std::sync::RwLock<Vec<&'static Unit>> = std::sync::RwLock::new(vec![]);
/// Every crate has one of these, and its generated code hands it to us.
pub struct Me(std::sync::atomic::AtomicUsize, /** What others call the crate. */ &'static str);
impl Me {
    pub const fn new(name: &'static str) -> Me { Me(std::sync::atomic::AtomicUsize::new(usize::MAX), name) }
    pub fn set(&self, i: usize) { self.0.store(i, Release) }
    /// What the program at hand calls the type `key` of this crate: `config::Config`,
    /// but `mdbook_core::config::Config` in all other crates.
    pub fn name(&self, key: &'static str) -> &'static str {
        if self.0.load(Acquire) == cur() { return key; }
        thread_local!(static FAR: RefCell<HashMap<(usize, usize, usize), &'static str>> = RefCell::default());
        FAR.with(|f| *f.borrow_mut().entry((self.1.as_ptr() as usize, key.as_ptr() as usize, key.len())).or_insert_with(|| Box::leak(format!("{}::{}", self.1, key.trim_start_matches("lib::")).into_boxed_str())))
    }
    pub fn tid(&self, key: &'static str) -> u32 { tid(self.name(key)) }
}
thread_local!(static CUR: Cell<usize> = const { Cell::new(0) });
/// While this lives, "the program" is that of this crate.
struct Within(usize);
fn within(i: usize) -> Within { Within(CUR.with(|c| c.replace(i))) }
impl Drop for Within { fn drop(&mut self) { CUR.with(|c| c.set(self.0)) } }
pub fn cur() -> usize { CUR.with(|c| c.get()) }
fn app() -> &'static Unit { APPS.read().unwrap()[cur()] }
/// How to call a function of this crate in messages.
fn full(key: &str) -> String { let n = app().setup.name; if n.is_empty() { key.into() } else { format!("{n}::{}", key.trim_start_matches("lib::").trim_start_matches("main::")) } }
static GEN: AtomicU64 = AtomicU64::new(0);
static EDITS: AtomicU64 = AtomicU64::new(0);
/// A file of any of the crates, and what it was when the app was built.
struct Source { at: PathBuf, base: PathBuf, stamp: Option<Stamp>, edited: bool }
static FILES: std::sync::Mutex<Vec<Source>> = std::sync::Mutex::new(vec![]);
/// A type that is not what it was. The app that runs has the old one everywhere, so no
/// edit can be taken in until there is a new app, in whatever crate or file: code that
/// goes with the new type would do anything with the old one.
fn held(g: u64) -> Option<String> {
    static LAST: std::sync::Mutex<(u64, Option<String>)> = std::sync::Mutex::new((u64::MAX, None));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.0 != g {
        let l: Vec<(PathBuf, PathBuf)> = FILES.lock().unwrap().iter().filter(|f| f.edited).map(|f| (f.at.clone(), f.base.clone())).collect();
        let shapes = |p: &Path| crate::prog::shapes(&std::fs::read_to_string(p).ok()?);
        let mut broken = false;
        let new = l.iter().find_map(|(f, b)| { let old = shapes(b)?; let Some(new) = shapes(f) else { broken = true; return None }; old.into_iter().find(|(k, t)| new.get(k).map_or(false, |n| n != t)).map(|x| x.0) });
        // With a syntax error, nobody can tell.
        *last = (g, if broken { new.or(last.1.take()) } else { new });
    }
    last.1.clone()
}
struct Live { gen: u64, edit: u64, /** What the last edit changed. */ last: Vec<String>,  list: Vec<PathBuf>, root: PathBuf, prog: Rc<Prog>, seen: HashMap<PathBuf, Stamp>, /** What we have loaded of each file. */ text: HashMap<PathBuf, String>, broken: BTreeMap<PathBuf, String> }
thread_local! {
    static LIVE: RefCell<Vec<Option<Live>>> = const { RefCell::new(vec![]) };
    static REG: RefCell<Vec<Option<(usize, Rc<Reg>)>>> = const { RefCell::new(vec![]) };
}
/// What this thread has for the current crate.
fn mine<X>(l: &mut Vec<Option<X>>) -> &mut Option<X> { let i = cur(); if l.len() <= i { l.resize_with(i + 1, || None); } &mut l[i] }
fn reg() -> Rc<Reg> {
    REG.with(|r| {
        let (mut r, n) = (r.borrow_mut(), COUNT.load(Acquire));
        let r = mine(&mut r);
        if let Some((k, g)) = &*r { if *k == n { return g.clone(); } }
        let mut g = Reg { me: cur(), ..Reg::default() };
        (app().setup.register)(&mut g);
        for (i, f) in &PATCHES.lock().unwrap()[..n] { if *i == cur() { f(&mut g); } }
        let g = Rc::new(g);
        *r = Some((n, g.clone()));
        g
    })
}

// ---- compiled code that arrives while the app runs, see patch.rs ----

/// Tells `rustlive` where the app is in memory.
#[no_mangle]
#[used]
pub static __rustlive_anchor: u8 = 1;
static PATCHES: std::sync::Mutex<Vec<(usize, fn(&mut Reg))>> = std::sync::Mutex::new(vec![]);
/// The last edit, as in `EDITS`, that rustc looked at in the background.
static ASKED: AtomicU64 = AtomicU64::new(u64::MAX);
/// The state of the source, as in `GEN`, that rustc did not compile.
static BROKEN: AtomicU64 = AtomicU64::new(u64::MAX);
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Asks `rustlive hybrid <dir> run`, which is waiting for this, for the compiled
/// code that the current source needs. `had` is how many patches the caller knows.
/// Without `what`, only in case that rustc knows of something that we do not. If somebody
/// else got something while we waited for our turn, `enough` says whether that will do.
fn patch(what: &str, had: usize, whole: &[&str], enough: impl Fn() -> bool) -> bool {
    // What did not work, so that every thread does not try it again.
    static ONE: std::sync::Mutex<(u64, String)> = std::sync::Mutex::new((0, String::new()));
    let Some(dir) = std::env::var_os("LIVE_PATCH").map(PathBuf::from) else { return false };
    // A new version is on its way, and will have it.
    if dir.join("busy").exists() { return false; }
    let mut one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    // Another thread may have asked for the same while we waited.
    let n = COUNT.load(Acquire);
    if n > had && enough() { return true; }
    let this = (GEN.load(Relaxed), format!("{} {what} {}", cur(), whole.join(" ")));
    if *one == this { return false; }
    let t = std::time::Instant::now();
    if !what.is_empty() { say(if whole.is_empty() { format!("new to the running app, compiling it: {what}") } else { format!("compiling {}: {what}", whole.iter().map(|k| full(k)).collect::<Vec<_>>().join(", ")) }); }
    let (ask, answer) = (dir.join("ask"), dir.join("answer"));
    let _ = std::fs::remove_file(&answer);
    let new = dir.join("ask.new");
    if std::fs::write(&new, format!("{} {} {}{}\n{}", if app().setup.name.is_empty() { "-" } else { app().setup.name }, &raw const __rustlive_anchor as usize, if what.is_empty() { "maybe" } else { "now" }, PATCHES.lock().unwrap().iter().map(|f| format!(" {}", f.1 as usize)).collect::<String>(), whole.join("\n"))).and_then(|_| std::fs::rename(&new, &ask)).is_err() { return false; }
    let r = loop {
        if let Ok(s) = std::fs::read_to_string(&answer) { break s; }
        if t.elapsed().as_secs() > 120 { return false; }
        std::thread::sleep(std::time::Duration::from_millis(1));
    };
    match r.strip_prefix("ok ").ok_or_else(|| r.clone()).and_then(|f| load(Path::new(f))) {
        Ok(f) => { PATCHES.lock().unwrap().push((cur(), f)); COUNT.store(n + 1, Release); say(format!("added in {:.0} ms, without a restart", t.elapsed().as_secs_f64() * 1e3)); true }
        Err(e) => {
            if e.starts_with(crate::BROKEN) { say(e); BROKEN.store(this.0, Relaxed); } else if !what.is_empty() { say(format!("not possible while running: {e}")); }
            *one = this;
            false
        }
    }
}
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn load(f: &Path) -> Result<fn(&mut Reg), String> {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    extern "C" { fn dlopen(f: *const c_char, flags: c_int) -> *mut c_void; fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void; fn dlerror() -> *const c_char; }
    let name = CString::new(f.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    unsafe {
        // Everything is looked up now, so that nothing can be missing later.
        let h = dlopen(name.as_ptr(), 2);
        let s = if h.is_null() { h } else { dlsym(h, c"rustlive_patch".as_ptr()) };
        if s.is_null() { let e = dlerror(); return Err(if e.is_null() { "it does not load".into() } else { CStr::from_ptr(e).to_string_lossy().into_owned() }); }
        Ok(std::mem::transmute::<*mut c_void, fn(&mut Reg)>(s))
    }
}
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn load(_: &Path) -> Result<fn(&mut Reg), String> { Err("only on x86-64 Linux".into()) }
fn list(root: &Path) -> Vec<PathBuf> { let mut l = vec![]; files(root, &mut l); l }
fn say(s: String) { eprintln!("[live] {s}"); }
/// Every thread finds out about an edit by itself. The first one says so.
fn say_once(what: &str, more: &str) {
    static SAID: std::sync::Mutex<(u64, std::collections::BTreeSet<String>)> = std::sync::Mutex::new((0, std::collections::BTreeSet::new()));
    let (mut s, g) = (SAID.lock().unwrap_or_else(|e| e.into_inner()), EDITS.load(Relaxed));
    if s.0 != g { *s = (g, Default::default()); }
    if s.1.insert(what.into()) { say(format!("{what}{more}")); }
}

/// Every crate does this when one of its functions is called for the first time.
pub fn init(me: &'static Me, s: Setup) {
    let a: &'static Unit = Box::leak(Box::new(Unit { setup: s, hot: Default::default() }));
    let i = { let mut l = APPS.write().unwrap(); l.push(a); l.len() - 1 };
    me.set(i);
    let _in = within(i);
    if std::env::var_os("LIVE").is_some() { GEN.fetch_max(1, Relaxed); }
    // Edits made since the build count too, even if the app was not running. A short
    // program may be over soon, so look before anything runs. Times and sizes are
    // enough for files that nobody touched.
    let (src, base) = (PathBuf::from(a.setup.src), base());
    let l = list(&src);
    let known: HashMap<String, String> = std::fs::read_to_string(base.join("../stamps.txt")).unwrap_or_default().lines().filter_map(|l| l.split_once('\t').map(|x| (x.0.into(), x.1.into()))).collect();
    let seen: Vec<(PathBuf, Option<Stamp>)> = l.into_iter().map(|f| { let s = stamp(&f); (f, s) }).collect();
    let same = |(f, s): &(PathBuf, Option<Stamp>)| { let r = f.strip_prefix(&src).unwrap(); s.map_or(false, |s| known.get(&*r.to_string_lossy()) == Some(&crate::stamp_text(s))) || std::fs::read(f).ok() == std::fs::read(base.join(r)).ok() };
    if !seen.iter().all(same) { GEN.fetch_add(1, Relaxed); }
    FILES.lock().unwrap().extend(seen.into_iter().map(|x| { let old = same(&x); Source { base: base.join(x.0.strip_prefix(&src).unwrap()), at: x.0, stamp: x.1, edited: !old } }));
    if i > 0 { return; }
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
        let mut new = false;
        for f in FILES.lock().unwrap().iter_mut() { let n = stamp(&f.at); if n != f.stamp { (f.stamp, f.edited, new) = (n, true, true); } }
        if new { EDITS.fetch_add(1, Relaxed); GEN.fetch_add(1, Relaxed); }
    });
    // What an edit needs, new compiled code or even a new version of the app, takes a
    // while. So look at it right away, not when somebody calls the function.
    if std::env::var_os("LIVE_PATCH").is_some() { std::thread::spawn(|| {
        let mut last = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1));
            let g = GEN.load(Relaxed);
            if g == last { continue; }
            last = g;
            let edit = EDITS.load(Relaxed);
            let all = APPS.read().unwrap().len();
            let mut more = false;
            for i in 0..all { let _in = within(i); more |= std::panic::catch_unwind(|| {
                // It runs already. Now ask rustc, which sees more: a call that has a wrapper,
                // but not for these types, or code that does not compile.
                let p = current();
                let l: Vec<&str> = p.fns.iter().filter(|f| f.live.get() && !f.over.get() && f.built.is_some()).map(|f| f.key.as_str()).collect();
                !l.is_empty() && patch("", COUNT.load(Acquire), &l, || true)
            }).unwrap_or(false); }
            ASKED.store(edit, Release);
            // Every thread looks again at what the last edit changed.
            if more && GEN.compare_exchange(last, last + 1, Relaxed, Relaxed).is_ok() { last += 1; for i in 0..all { let _in = within(i); let _ = std::panic::catch_unwind(current); } }
        }
    }); }
}
fn provided(g: &Reg) -> std::collections::HashSet<String> { g.statics.keys().chain(g.consts.keys()).map(|s| s.to_string()).collect() }
fn start() -> Live {
    let s = &app().setup;
    let (base, reg) = (base(), reg());
    let mut p = Prog::new();
    p.provided = provided(&reg);
    let mut text = HashMap::new();
    let mut l = vec![];
    for f in list(&base) {
        let rel = f.strip_prefix(&base).unwrap();
        let m = module(&base, &f);
        p.dirs.insert(m.clone(), Path::new(s.src).join(rel).parent().unwrap().into());
        let t = std::fs::read_to_string(&f).unwrap_or_default();
        if let Ok(x) = syn::parse_file(crate::without_tests(&t)) { p.scan(&m, &x); l.push((m, x)); }
        text.insert(Path::new(s.src).join(rel), t);
    }
    for k in s.kin { p.kin(k, &std::fs::read_to_string(crates().join("kin").join(format!("{k}.rs"))).unwrap_or_default()); }
    for (m, x) in l { p.load(&m, x); }
    p.finish(); p.stale.clear();
    p.known = p.types.iter().filter_map(|t| Some((t.key.clone(), t.src.clone()?))).collect();
    for (k, f) in &reg.fns { if let Some(i) = p.fnames.get(*k) { p.fns[*i as usize].native.set(Some(*f)); } }
    for f in &mut p.fns { f.built = Some((f.sig.clone(), f.body.clone())); }
    if std::env::var("LIVE").map_or(false, |v| v == "all") {
        // Test mode: interpret everything that can be, edited or not.
        let (mut yes, mut no) = (0, vec![]);
        let skip = std::env::var("LIVE_SKIP").unwrap_or_default();
        for i in 0..p.fns.len() { let f = &p.fns[i]; if p.is_test(&f.module) || skip.split(',').any(|s| s == f.key || s == full(&f.key)) { continue; } match check(&p, i, &reg) { Ok(()) => { f.live.set(true); yes += 1; } Err(e) => no.push(format!("{}: {e}", f.key)) } }
        if std::env::var_os("LIVE_LOG").is_some() { say(format!("{yes} functions interpreted, {} stay compiled:\n  {}", no.len(), no.join("\n  "))); }
    }
    // LIVE=only:some::function pretends that this one was edited.
    if let Some(k) = std::env::var("LIVE").ok().and_then(|v| v.strip_prefix("only:").map(String::from)) {
        let k = if s.name.is_empty() { k } else { p.fns.iter().map(|f| f.key.clone()).find(|x| full(x) == k).unwrap_or_default() };
        if let Some(&i) = p.fnames.get(&k) { match check(&p, i as usize, &reg) { Ok(()) => p.fns[i as usize].live.set(true), Err(e) => { eprintln!("[live] {k}: refused: {e}"); std::process::exit(9); } } }
    }
    if std::env::var_os("LIVE_LIST").is_some() { let mut l: Vec<_> = reg.entries.iter().collect(); l.sort(); for k in l { println!("{}", full(k)); } if s.name.is_empty() { std::process::exit(0); } }
    let root = PathBuf::from(s.src);
    Live { gen: 0, edit: u64::MAX, last: vec![], list: list(&root), root, prog: Rc::new(p), seen: HashMap::new(), text, broken: BTreeMap::new() }
}
fn sync(l: &mut Live) {
    let g = GEN.load(Relaxed);
    if g == l.gen { return; }
    // Still running on the old code? Then the next call picks the edit up.
    let Some(p) = Rc::get_mut(&mut l.prog) else { return };
    l.gen = g;
    if let Some(t) = held(g) { return rebuild(&format!("type {t} changed")); }
    let t = std::time::Instant::now();
    for f in &l.list {
        let Some(s) = stamp(f) else { continue };
        if l.seen.insert(f.clone(), s) == Some(s) { continue; }
        // Only touched, or back to what we have.
        let new = std::fs::read_to_string(f).unwrap_or_default();
        if new.is_empty() { l.seen.remove(f); continue; }
        if l.text.get(f) == Some(&new) && l.broken.remove(f).is_none() { continue; }
        let parsed = crate::parse_text(f, crate::without_tests(&new));
        l.text.insert(f.clone(), new);
        match parsed { Ok(t) => { l.broken.remove(f); p.load(&module(&l.root, f), t) } Err(e) => { say_once(&format!("syntax error, keeping the previous version: {e}"), ""); l.broken.insert(f.clone(), e); } }
    }
    let mut why = vec![];
    let mut changed = p.finish();
    // Nothing new here, maybe in another crate? Then there is nothing new to say.
    let edit = EDITS.load(Relaxed);
    let old = changed.is_empty() && l.edit != edit;
    if changed.is_empty() { changed = std::mem::take(&mut l.last); } else { l.edit = edit; }
    let say_once = |a: &str, b: &str| if !old { say_once(a, b) };
    // A compiled new version has copies of what was added around it, maybe of this.
    if !changed.is_empty() { for f in p.fns.iter().filter(|f| f.over.get()) { if !changed.contains(&f.key) { changed.push(f.key.clone()); } } }
    l.last = changed.clone();
    // Calls that no compiled code makes yet can be added to the running app. With them
    // we ask for the function itself in its new version, in case that is not enough.
    let (had, g) = (COUNT.load(Acquire), reg());
    let hard: Vec<(&str, String)> = changed.iter().filter_map(|k| Some((k.as_str(), over(p, *p.fnames.get(k)? as usize, &g, &l.text).err()?))).filter(|x| !x.1.is_empty()).collect();
    if !hard.is_empty() && l.broken.is_empty() && p.stale.is_empty() && patch(&hard.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("; "), had, &hard.iter().map(|x| x.0).collect::<Vec<_>>(), || {
        // What was made in the meantime may have been for the edit before this one.
        for f in &p.fns { *f.code.borrow_mut() = None; }
        let g = reg();
        changed.iter().filter_map(|k| p.fnames.get(k)).all(|i| over(p, *i as usize, &g, &l.text).map_or_else(|e| e.is_empty(), |_| true))
    }) { for f in &p.fns { *f.code.borrow_mut() = None; } }
    p.provided = provided(&reg());
    let reg = reg();
    for k in changed {
        let Some(&i) = p.fnames.get(&k) else { continue };
        let f = &p.fns[i as usize];
        // Undoing an edit brings the compiled version back.
        if f.built.as_ref().map_or(false, |b| b.0 == f.sig && *b.1 == *f.body) { f.live.set(false); f.over.set(false); f.native.set(reg.fns.iter().find(|x| x.0 == k).map(|x| x.1)); say_once(&format!("{}: back to the compiled version", full(&k)), ""); continue; }
        f.over.set(false);
        if let Ok(Some(n)) = over(p, i as usize, &reg, &l.text) { f.native.set(Some(n)); f.over.set(true); f.live.set(true); say_once(&format!("{}: new version compiled", full(&k)), ""); continue; }
        let r = if f.built.as_ref().map_or(false, |b| b.0 != f.sig) { Err(if f.built.is_none() { "it is new to compiled code" } else { "its signature changed" }.into()) } else if f.built.is_some() && !reg.entries.contains(&*f.key) { Err("compiled code cannot be redirected to it".into()) } else { check(p, i as usize, &reg) };
        match r { Ok(()) => { f.live.set(true); say_once(&format!("{}: updated", full(&k)), &format!(" in {:.1} ms", t.elapsed().as_secs_f64() * 1e3)); } // Only edited code can call what is new. Whoever does has the same problem.
            Err(e) => { f.live.set(false); if f.built.is_some() { why.push(format!("{}: {e}", full(&k))); } } }
    }
    for s in p.stale.drain(..) { why.push(format!("type {s} changed")); }
    // Saved again in the meantime? Then this is about a version that is gone already, and
    // the compiled code that came may have been for the new one, which is next.
    if !why.is_empty() && GEN.load(Relaxed) == l.gen { rebuild(&why.join("; ")); }
}
/// Which version of what is new in its module.
fn added(f: &crate::prog::FnE, text: &HashMap<PathBuf, String>) -> u64 {
    let src = PathBuf::from(app().setup.src);
    // The file with the longest name that fits: `a::b` may be in a file of `a`.
    let Some((file, m)) = text.keys().map(|p| (p, module(&src, p))).filter(|x| f.module == x.1 || f.module.strip_prefix(&x.1).map_or(false, |r| r.starts_with("::"))).max_by_key(|x| x.1.len()) else { return 0 };
    let built = std::fs::read_to_string(base().join(file.strip_prefix(&src).unwrap())).unwrap_or_default();
    crate::prog::added(&built, &text[file], &f.module[m.len()..]).1
}
/// The compiled new version of this function, if it needs one and there is one. An
/// error if there is not: why it needs one, or nothing if it cannot have one.
fn over(p: &Prog, i: usize, g: &Reg, text: &HashMap<PathBuf, String>) -> Result<Option<Native>, String> {
    let f = &p.fns[i];
    let Some(b) = &f.built else { return Ok(None) };
    if b.0 != f.sig || *b.1 == *f.body || !g.entries.contains(&*f.key) { return Err(String::new()); }
    // Most functions never had a compiled version: do not even look.
    let v = if g.over.iter().any(|x| x.0 == f.key) { crate::prog::finger(&f.sig, &f.body, added(f, text)) } else { 0 };
    // Interpreting it may look possible and still have failed: that is why there is one.
    if let Some(x) = g.over.iter().rev().find(|x| x.0 == f.key && x.1 == v) { return Ok(Some(x.2)); }
    let e = if g.stuck.iter().any(|x| x.0 == f.key && x.1 == v) { "uses a call that needs a new type".to_string() } else { let Err(e) = check(p, i, g) else { return Ok(None) }; e };
    Err(e)
}
/// The source as it was built.
fn crates() -> PathBuf { std::env::var_os("LIVE_BASE").map_or_else(|| PathBuf::from(app().setup.base), PathBuf::from) }
fn base() -> PathBuf { crates().join(app().setup.at).join("src") }
/// The program as of now.
pub fn current() -> Rc<Prog> { LIVE.with(|l| match l.try_borrow_mut() { Ok(mut l) => { let l = mine(&mut l).get_or_insert_with(start); sync(l); l.prog.clone() } Err(_) => panic!("rustlive is still loading") }) }
/// Asked by every compiled function on entry. Costs one atomic load until something is edited.
#[inline]
pub fn live(me: &'static Me, key: &'static str) -> bool { GEN.load(Relaxed) != 0 && is_live(me, key) }
#[cold]
fn is_live(me: &'static Me, key: &str) -> bool {
    let _in = within(me.0.load(Acquire));
    let app = app();
    { let h = app.hot.read().unwrap(); if h.0 == GEN.load(Relaxed) && !h.1.contains(key) { return false; } }
    let p = current();
    LIVE.with(|l| if let Some(l) = mine(&mut l.borrow_mut()) { let mut h = app.hot.write().unwrap(); if h.0 < l.gen { *h = (l.gen, p.fns.iter().filter(|f| f.live.get()).map(|f| f.key.clone()).collect()); } });
    p.fnames.get(key).map_or(false, |i| p.fns[*i as usize].live.get())
}

// ---- running interpreted functions ----

// Interpreters that are waiting for compiled code, and their crates.
thread_local!(static ACTIVE: RefCell<Vec<(usize, *mut In)>> = const { RefCell::new(vec![]) });
/// Compiled code runs an interpreted closure, during a call made by the interpreter.
/// The closure is code of crate `me`, whoever calls it.
pub fn callback<X>(me: &'static Me, f: &V, a: impl FnOnce() -> Vec<V>, back: impl FnOnce(V) -> Option<X>) -> X {
    let me = me.0.load(Acquire);
    let i = ACTIVE.with(|c| c.borrow().iter().rev().find(|x| x.0 == me).map(|x| x.1)).expect("rustlive: an interpreted closure outlived the call it was made for");
    let _in = within(me);
    // The interpreter below us on the stack is waiting for this very call.
    let a = a();
    let r = lending(None, || unsafe { (*i).call_v(f, a) });
    back(finish("closure", r)).expect("rustlive: a closure returned a value of the wrong type")
}
struct Active;
impl Active { fn new(i: &mut In) -> Active { ACTIVE.with(|c| c.borrow_mut().push((cur(), i))); Active } }
impl Drop for Active { fn drop(&mut self) { ACTIVE.with(|c| c.borrow_mut().pop()); } }
#[derive(Default)]
struct Auto { y: Cell<Option<*const Yielder<Option<V>, Fut>>>, last: RefCell<String> }
/// Asks for a rebuild. `rustlive hybrid <dir> run` is waiting for this.
fn rebuild(why: &str) {
    if BROKEN.load(Relaxed) == GEN.load(Relaxed) { return say_once("keeping the previous version", ""); }
    say_once(&format!("needs a rebuild: {why}"), ""); if let Some(f) = std::env::var_os("LIVE_ERRORS") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(f) { let _ = writeln!(f, "{}", why.replace('\n', " ")); } } if let Some(f) = std::env::var_os("LIVE_REBUILD") { let _ = std::fs::write(f, why); } }
fn finish(key: &str, r: R) -> V {
    match r {
        Ok(v) => v,
        Err(e) => match *e {
            Ctl::Panic(s) => panic!("{s}"),
            Ctl::Exit(c) => std::process::exit(c),
            Ctl::Unsupported(s) => {
                // From now on this thread uses the compiled version again.
                let p = current();
                if let Some(i) = p.fnames.get(key) {
                    let f = &p.fns[*i as usize];
                    f.live.set(false);
                    // The next call gets this version after all, compiled.
                    let v = crate::prog::finger(&f.sig, &f.body, LIVE.with(|l| mine(&mut l.borrow_mut()).as_ref().map_or(0, |l| added(f, &l.text))));
                    let there = |g: &Reg| g.over.iter().any(|x| x.0 == key && x.1 == v);
                    if f.built.as_ref().map_or(false, |b| b.0 == f.sig && *b.1 != *f.body) && (there(&reg()) || patch(&s, COUNT.load(Acquire), &[key], || there(&reg()))) {
                        if let Some(n) = reg().over.iter().rev().find(|x| x.0 == key && x.1 == v) { f.native.set(Some(n.2)); f.over.set(true); f.live.set(true); panic!("rustlive: {}: not supported: {s}. It is compiled now, try again", full(key)); }
                    }
                }
                if LIVE.with(|l| mine(&mut l.borrow_mut()).as_ref().map_or(true, |l| l.gen == GEN.load(Relaxed))) { rebuild(&format!("{}: not supported: {s}", full(key))); }
                panic!("rustlive: {}: not supported: {s}", full(key))
            }
            _ => panic!("rustlive: stray control flow"),
        },
    }
}
/// Memory gets the changes made through `&mut` arguments.
fn settle(key: &str, lent: &[V], failed: bool) { for v in lent { if let V::Ext(x) = v { let r = x.flush(); x.close(); if r.is_none() && !failed { finish(key, un(format!("writing a changed {} back{}", x.vt.name, missed()))); } } } }
/// The interpreter's result does not convert to what compiled code expects.
fn wrong(key: &str) -> ! { finish(key, un(format!("the value it returned has an unexpected type{}", missed()))); unreachable!() }
fn ran() { if let Some(f) = std::env::var_os("LIVE_RAN") { let _ = std::fs::write(f, ""); } }
pub fn enter<X>(me: &'static Me, key: &'static str, a: impl FnOnce() -> Vec<V>, back: impl FnOnce(V) -> Option<X>) -> X {
    let _in = within(me.0.load(Acquire));
    ran(); missed();
    let a = args(a);
    let p = current();
    let id = p.fnames[key];
    let mut i = In::new(p, Rc::new(Auto::default())); i.live = true;
    let lent = a.clone();
    let r = lending(None, || i.call(id, a));
    drop(i);
    settle(key, &lent, r.is_err());
    back(finish(key, r)).unwrap_or_else(|| wrong(key))
}
/// The interpreter runs on its own stack. When it reaches `.await` on compiled
/// code it hands us the future, we await it properly, and it carries on.
pub fn enter_async<X>(me: &'static Me, key: &'static str, a: impl FnOnce() -> Vec<V>, back: impl FnOnce(V) -> Option<X>) -> OneThread<impl std::future::Future<Output = X>> {
    let me = me.0.load(Acquire);
    let _in = within(me);
    ran();
    let a = args(a);
    OneThread(async move {
        let p = { let _in = within(me); current() };
        let id = p.fnames[key];
        let mut co = Coroutine::with_stack(DefaultStack::new(16 << 20).expect("stack"), move |y: &Yielder<Option<V>, Fut>, _: Option<V>| {
            let mut i = In::new(p, Rc::new(Auto { y: Cell::new(Some(y)), last: RefCell::default() })); i.live = true;
            let lent = a.clone();
            let mut r = i.call(id, a);
            // The new version, compiled: a future like any other.
            if i.p.fns[id as usize].over.get() { if let Ok(V::Ext(x)) = &r { if x.is::<Fut>() { let f = x.take().unwrap(); r = i.host.clone().wait(f); } } }
            settle(key, &lent, r.is_err());
            r
        });
        let mut input = None;
        let r = loop { let next = { let _in = within(me); co.resume(input) }; match next { CoroutineResult::Yield(f) => input = f.await, CoroutineResult::Return(r) => break r } };
        let _in = within(me);
        back(finish(key, r)).unwrap_or_else(|| wrong(key))
    }, None)
}
/// Interpreted code is single-threaded, but some runtimes move tasks between
/// threads and want `Send` futures. This claims to be one, and on such a runtime
/// runs to the end on the thread it started on.
pub struct OneThread<F>(F, Option<std::thread::ThreadId>);
unsafe impl<F> Send for OneThread<F> {}
pub type Task = std::pin::Pin<Box<dyn std::future::Future<Output = ()>>>;
impl<F: std::future::Future> std::future::Future for OneThread<F> {
    type Output = F::Output;
    fn poll(self: std::pin::Pin<&mut Self>, c: &mut std::task::Context) -> std::task::Poll<F::Output> {
        let me = unsafe { self.get_unchecked_mut() };
        if me.1.is_none() {
            me.1 = Some(std::thread::current().id());
            if let Some(stay) = APPS.read().unwrap().iter().find_map(|a| a.setup.stay) {
                let mut out = None;
                let f: std::pin::Pin<Box<dyn std::future::Future<Output = ()> + '_>> = Box::pin(async { out = Some(unsafe { std::pin::Pin::new_unchecked(&mut me.0) }.await) });
                // `stay` either finishes the task before returning or drops it untouched.
                stay(unsafe { std::mem::transmute::<std::pin::Pin<Box<dyn std::future::Future<Output = ()> + '_>>, Task>(f) });
                if let Some(x) = out { return std::task::Poll::Ready(x); }
            }
        }
        assert!(me.1 == Some(std::thread::current().id()), "rustlive: this task moved to another thread while running interpreted code");
        unsafe { std::pin::Pin::new_unchecked(&mut me.0) }.poll(c)
    }
}

fn hint(h: Option<&syn::Type>) -> Option<String> { h.map(|h| { let n = ty_name(h); if matches!(n.as_str(), "Result" | "Option") { crate::prog::generic(h, 0).map(ty_name).unwrap_or(n) } else { n } }) }
impl Host for Auto {
    fn wait(&self, f: Fut) -> R {
        let Some(y) = self.y.get() else { return un("`.await` in a function that is not async") };
        // Lives on the coroutine's stack, like the interpreter itself.
        unsafe { &*y }.suspend(f).map_or_else(|| un(format!("passing these values to compiled code: {}", self.last.borrow())), Ok)
    }
    fn note(&self, s: &str) { *self.last.borrow_mut() = s.into(); }
    fn knows(&self, name: &str) -> bool { reg().methods.contains_key(name) }
    fn missing(&self, what: &str) -> bool {
        let had = REG.with(|r| mine(&mut r.borrow_mut()).as_ref().map_or(0, |r| r.0));
        // rustc looked at this edit already. There is no wrapper that would do.
        if ASKED.load(Acquire) == EDITS.load(Relaxed) && COUNT.load(Acquire) == had { return false; }
        patch(&format!("uses {what}"), had, &[], || true)
    }
    fn call(&self, i: &mut In, path: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        let (g, (path, full)) = (reg(), named(path));
        let path = last_two(path);
        if a.is_empty() { if let Some(l) = g.consts.get(path) { if let Some(p) = meant(full, l.iter().map(|x| x.0)) { return Some(Ok((l.iter().find(|x| x.0 == p)?.1)())); } } }
        for v in a.iter_mut() { *v = i.strip(v.clone()); }
        if path == "anyhow!" && !g.statics.contains_key(path) { return Some(Ok(error(str_arg(&a[0])?, "Error", V::Unit))); }
        let l = g.statics.get(path)?;
        let p = meant(full, l.iter().map(|s| named(s.name).1))?;
        let s = pick_of(path, l, a, h, |s| named(s.name).1 == p)?;
        let _on = Active::new(i);
        Some((s.call)(std::mem::take(a)).map_or_else(|| un(format!("these arguments for {path}{}", missed())), Ok))
    }
    fn method(&self, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        let g = reg();
        let l = g.methods.get(name)?;
        let mut all = vec![r.clone()];
        for v in a.iter() { all.push(i.strip(v.clone())); }
        let s = pick(name, l, &all, h)?;
        *self.last.borrow_mut() = format!(".{name}({})", s.args);
        let _on = Active::new(i);
        Some((s.call)(all).map_or_else(|| un(format!("these arguments for .{name}(){}", missed())), Ok))
    }
    fn convert(&self, t: &str, e: &V) -> Option<V> { let g = reg(); let a = [e.clone()]; let s = g.tries.iter().find(|s| same_path(s.ret, t) && (s.fits)(&a))?; (s.call)(a.into()) }
}

// ---- can this function be interpreted? ----

/// For people.
pub fn said(p: &str) -> &str { let (n, f) = named(p); if f.is_empty() { n } else { f } }
/// Do we have a wrapper for this?
fn has(path: &str, g: &Reg) -> bool {
    let (n, full) = named(path); let n = last_two(n);
    n == "anyhow!" || g.statics.get(n).map_or(false, |l| meant(full, l.iter().map(|s| named(s.name).1)).is_some()) || g.consts.get(n).map_or(false, |l| meant(full, l.iter().map(|x| x.0)).is_some())
}

/// Looks at everything the function does before running any of it, so an edit
/// that needs new compiled code asks for a rebuild instead of failing halfway.
const NEW: &str = ", which no compiled code calls yet";
fn check(p: &Prog, id: usize, g: &Reg) -> Result<(), String> { check_in(p, id, g, &mut vec![]) }
fn check_in(p: &Prog, id: usize, g: &Reg, seen: &mut Vec<usize>) -> Result<(), String> {
    seen.push(id);
    let c = lower_fn(p, &p.fns[id]);
    let mut bad = None;
    for (_, q) in &c.pats { pat(q, &mut bad); }
    walk(&c.body, &mut |n| {
        if bad.is_some() { return; }
        match n {
            N::Unsupported(s) => bad = Some(format!("uses {s}")),
            // A helper without a compiled wrapper (a generic one, say) runs interpreted too.
            N::Call(f, _) if p.fns[*f as usize].native.get().is_none() && !seen.contains(&(*f as usize)) => if let Err(e) = check_in(p, *f as usize, g, seen) { bad = Some(format!("calls {}, which {e}", p.fns[*f as usize].key)); },
            N::Host(path, ..) => if !has(path, g) { bad = Some(format!("uses `{}`{NEW}", said(path))); },
            N::Method(_, m, name, ..) => if *m == crate::eval::M::Other && !g.methods.contains_key(&**name) && !matches!(&**name, "try_into" | "fmt" | "source") && !p.fnames.keys().any(|k| k.rsplit("::").next() == Some(&**name)) { bad = Some(format!("uses `.{name}()`{NEW}")); },
            N::Let(q, ..) | N::LetCond(q, _) | N::For(_, q, ..) => { pat(q, &mut bad); known(q, g, &mut bad) }
            N::Match(_, arms) => for a in arms { pat(&a.0, &mut bad); known(&a.0, g, &mut bad) },
            _ => {}
        }
    });
    bad.map_or(Ok(()), Err)
}
fn known(q: &P, g: &Reg, bad: &mut Option<String>) {
    match q { P::Eq(p) => if !g.consts.contains_key(last_two(named(p).0)) || !has(p, g) { *bad = Some(format!("uses `{}` in a pattern{NEW}", said(p))) }, P::Bind(_, _, Some(q)) => known(q, g, bad), P::Data(_, _, l) => l.iter().for_each(|q| known(&q.1, g, bad)), P::Seq(l, ..) | P::Or(l) => l.iter().for_each(|q| known(q, g, bad)), _ => {} }
}
fn pat(q: &P, bad: &mut Option<String>) {
    match q { P::Bad => *bad = Some("uses a pattern that is not supported".into()), P::Bind(_, _, Some(q)) => pat(q, bad), P::Data(_, _, l) => l.iter().for_each(|q| pat(&q.1, bad)), P::Seq(l, ..) | P::Or(l) => l.iter().for_each(|q| pat(q, bad)), _ => {} }
}
fn walk(n: &N, f: &mut dyn FnMut(&N)) {
    f(n);
    let mut all = |l: &[N]| l.iter().for_each(|n| walk(n, f));
    match n {
        N::Copy(a) | N::Not(a) | N::Neg(a) | N::Deref(a) | N::Cast(a, _) | N::Try(a, _) | N::Await(a) | N::From(_, a) | N::Field(a, _) | N::LetSlot(_, a, _) | N::Loop(_, a) | N::LetCond(_, a) => walk(a, f),
        N::Bin(_, a, b) | N::AndAnd(a, b) | N::OrOr(a, b) | N::Index(a, b) | N::Repeat(a, b, _) | N::While(_, a, b) | N::For(_, _, a, _, b) => { walk(a, f); walk(b, f) }
        N::Assign(p, a) | N::OpAssign(_, p, a) => { place(p, f); walk(a, f) }
        N::RefMut(p) => place(p, f),
        N::Let(_, a, b) | N::Assert(a, _, b) => { walk(a, f); if let Some(b) = b { walk(b, f) } }
        N::Scope(b, ..) => walk(b, f),
        N::Block(l, t) => { all(l); if let Some(t) = t { walk(t, f) } }
        N::If(a, b, c) => { walk(a, f); walk(b, f); if let Some(c) = c { walk(c, f) } }
        N::ForRange(_, _, a, b, _, c) => { walk(a, f); walk(b, f); walk(c, f) }
        N::Match(a, arms) => { walk(a, f); for (_, g, b) in arms { if let Some(g) = g { walk(g, f) } walk(b, f) } }
        N::Call(_, l) | N::Builtin(_, l, _) | N::Data(_, _, l) | N::Array(l, _) | N::Host(_, l, _) => all(l),
        N::CallV(a, l) | N::Method(a, _, _, l, _, _) => { walk(a, f); l.iter().for_each(|n| walk(n, f)) }
        N::Struct(_, _, l, r) => { l.iter().for_each(|n| walk(&n.1, f)); if let Some(r) = r { walk(r, f) } }
        N::Closure(c, _) => walk(&c.body, f),
        N::Range(a, b, _) => { for n in [a, b].into_iter().flatten() { walk(n, f) } }
        N::Return(a) | N::Break(_, a) => if let Some(a) = a { walk(a, f) },
        N::Format(_, d, _, l) => { if let Some(d) = d { walk(d, f) } l.iter().for_each(|n| walk(n, f)) }
        N::AssertEq(a, b, _, m) => { walk(a, f); walk(b, f); if let Some(m) = m { walk(m, f) } }
        N::Const(_) | N::NewStr(_) | N::Local(_) | N::Default(_) | N::Continue(_) | N::Global(_) | N::Unsupported(_) => {}
    }
}
fn place(p: &Pl, f: &mut dyn FnMut(&N)) { match p { Pl::Field(a, _) | Pl::Deref(a) | Pl::Temp(a) => walk(a, f), Pl::Index(a, b) => { walk(a, f); walk(b, f) } Pl::Tuple(l) => l.iter().for_each(|p| place(p, f)), Pl::Local(_) | Pl::Wild => {} } }
