//! Run-time half of the hybrid mode. Generated code (see gen.rs) registers typed
//! wrappers here, and every compiled function asks `live()` on entry whether it
//! has been edited since the build. If so, its body is interpreted instead.
use crate::eval::{un, Ctl, Fut, Host, In, Native, R};
use crate::lower::{lower_fn, walk, N, P};
pub use crate::of::*;
use crate::macros::Macros;
use crate::prog::{ty_name, Prog};
use crate::value::*;
use crate::{files, module, stamp, Stamp};
use corosensei::{stack::DefaultStack, Coroutine, CoroutineResult, Yielder};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::any::TypeId;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::{Acquire, Relaxed, Release}};

// ---- converting values ----

/// Types the interpreter can look into: plain ones here, the app's own in generated code.
pub trait Conv: Sized {
    fn to_v(self) -> V;
    fn ref_v(&self) -> V;
    fn from_v(v: V) -> Option<Self>;
    fn ok(v: &V) -> bool;
    /// The same by address, see `of.rs`. These are functions of ours, and not made anew in the app.
    const PLAIN: Plain;
}
/// How to convert a plain value. `text`: it can be looked into.
#[derive(Clone, Copy)]
pub struct Plain { pub to: Give, pub see: See, pub make: Make, pub ok: fn(&V) -> bool, pub text: bool }
macro_rules! by_address { ($t:ty, $text:literal, |$p:ident, $sh:ident| $see:expr) => { const PLAIN: Plain = {
    unsafe fn to(p: *mut (), _: &'static Vt) -> V { (p as *mut $t).read().to_v() }
    unsafe fn see($p: *const (), $sh: bool, _: &'static Vt) -> V { let _ = $sh; let $p = $p as *const $t; $see }
    unsafe fn make(p: *mut (), v: V, _: &'static Vt) -> bool { match <$t as Conv>::from_v(v) { Some(x) => { (p as *mut $t).write(x); true } None => false } }
    Plain { to, see, make, ok: <$t as Conv>::ok, text: $text }
}; }; ($t:ty) => { by_address!($t, false, |p, sh| (*p).ref_v()); } }
/// The app's own types, implemented by generated code.
pub trait App: Sized + 'static {
    /// Our name for it.
    const KEY: &'static str;
    /// The crate it is from, and that calls it so.
    fn me() -> &'static Me;
    /// Which variant it is, and where its fields are.
    fn each(&self, f: &mut Fields) -> u32;
    /// A new one of this variant, out of these.
    fn build(k: u32, f: &mut Parts) -> Option<Self>;
}
impl Conv for std::cmp::Ordering {
    fn to_v(self) -> V { ord(self) }
    fn ref_v(&self) -> V { ord(*self) }
    fn from_v(v: V) -> Option<Self> { if let V::D(d) = &v { if d.tid == ORDERING { return Some(match d.var.get() { 0 => Self::Less, 1 => Self::Equal, _ => Self::Greater }); } } None }
    fn ok(v: &V) -> bool { matches!(v, V::D(d) if d.tid == ORDERING) }
    by_address!(std::cmp::Ordering);
}
macro_rules! conv_int { ($($t:ident $k:ident)*) => { $(impl Conv for $t {
    fn to_v(self) -> V { V::Int(self as i64, T::$k) }
    fn ref_v(&self) -> V { V::Int(*self as i64, T::$k) }
    fn from_v(v: V) -> Option<$t> { if let V::Int(x, T::$k | T::Lit) = v { Some(x as $t) } else { None } }
    fn ok(v: &V) -> bool { matches!(v, V::Int(_, T::$k | T::Lit)) }
    by_address!($t);
})* } }
conv_int! { i8 I8 i16 I16 i32 I32 i64 I64 isize Isize u8 U8 u16 U16 u32 U32 u64 U64 usize Usize }
macro_rules! conv_wide { ($($t:ident $k:ident)*) => { $(impl Conv for $t {
    fn to_v(self) -> V { crate::wide::w(crate::wide::Wide::$k(self)) }
    fn ref_v(&self) -> V { (*self).to_v() }
    fn from_v(v: V) -> Option<$t> { match v { V::W(x) => if let crate::wide::Wide::$k(x) = *x { Some(x) } else { None }, V::Int(x, T::Lit) => Some(x as $t), _ => None } }
    fn ok(v: &V) -> bool { matches!(v, V::Int(_, T::Lit)) || matches!(v, V::W(x) if matches!(**x, crate::wide::Wide::$k(_))) }
    by_address!($t);
})* } }
conv_wide! { i128 I u128 U }
macro_rules! conv { ($t:ty, $a:ident => $to:expr, $r:ident => $rf:expr, $p:pat => $from:expr) => { impl Conv for $t {
    fn to_v(self) -> V { let $a = self; $to }
    fn ref_v(&self) -> V { let $r = self; $rf }
    fn from_v(v: V) -> Option<$t> { match v { $p => Some($from), _ => None } }
    fn ok(v: &V) -> bool { #[allow(unused_variables)] { matches!(v, $p) } }
    by_address!($t);
} } }
conv!(bool, x => V::Bool(x), x => V::Bool(*x), V::Bool(b) => b);
conv!(char, x => V::Char(x), x => V::Char(*x), V::Char(b) => b);
conv!(f64, x => V::F(x), x => V::F(*x), V::F(b) => b);
conv!((), _x => V::Unit, _x => V::Unit, V::Unit => ());
impl Conv for f32 { fn to_v(self) -> V { V::F32(self) } fn ref_v(&self) -> V { V::F32(*self) } fn from_v(v: V) -> Option<f32> { match v { V::F32(x) => Some(x), V::F(x) => Some(x as f32), _ => None } } fn ok(v: &V) -> bool { matches!(v, V::F(_) | V::F32(_)) } by_address!(f32); }
/// A `&str` in a lock, say. What goes in there stays for good.
impl Conv for &'static str { fn to_v(self) -> V { sstr(self) } fn ref_v(&self) -> V { sstr(*self) } fn from_v(v: V) -> Option<&'static str> { match &v { V::Str(_) | V::S(_) => leak(&v), _ => None } } fn ok(v: &V) -> bool { str_ok(v) } by_address!(&'static str); }
impl Conv for String {
    by_address!(String, true, |p, sh| string_at(&*p, sh));
    fn to_v(self) -> V { string(self) }
    fn ref_v(&self) -> V { string(self.as_str()) }
    fn from_v(v: V) -> Option<String> {
        // `.collect()` of characters or parts, and it was not clear into what.
        if let V::A(a) = &v { return a.v.borrow().iter().map(|x| match look(x.clone()) { V::Char(c) => Some(c.to_string()), x => str_of(&x).map(|s| s.to_string()) }).collect(); }
        str_arg(&v).map(|s| s.to_string())
    }
    fn ok(v: &V) -> bool { str_ok(v) }
}
/// Stands in for a type that has no name (a query row, a closure's type, a type
/// parameter) wherever compiled code only passes it along.
#[derive(Clone)]
pub struct Dyn(pub V, Out);
/// The crate that a `Dyn` belongs to, and how many of its thread there still are.
struct Out(&'static Away);
struct Away { me: usize, n: std::sync::atomic::AtomicIsize }
thread_local!(static AWAY: RefCell<Vec<Option<&'static Away>>> = const { RefCell::new(vec![]) });
impl Out {
    fn new() -> Out { let a = AWAY.with(|a| *mine(&mut a.borrow_mut()).get_or_insert_with(|| Box::leak(Box::new(Away { me: cur(), n: Default::default() })))); a.add(1); Out(a) }
    /// Who has it gives it back as soon as a call is over.
    fn lent() -> Out { let o = Out::new(); o.0.add(-1); o }
}
// Mostly it is the thread that made it, so this does not have to be exact otherwise.
impl Away { #[inline(always)] fn add(&self, k: isize) { self.n.store(self.n.load(Relaxed) + k, Relaxed); } }
impl Clone for Out { fn clone(&self) -> Out { self.0.add(1); Out(self.0) } }
impl Drop for Out { fn drop(&mut self) { self.0.add(-1); } }
unsafe impl Send for Dyn {} // see `OneThread`
unsafe impl Sync for Dyn {}
impl Dyn { fn text(&self, f: &mut std::fmt::Formatter, debug: bool) -> std::fmt::Result { let _in = within(self.1.0.me); let mut run = || In::new(current(), Rc::new(Auto::default())).print(&self.0, f, debug); let r = if room() { run() } else { roomy(run).expect("a stack") }; r.unwrap_or_else(|e| panic!("rustlive: {}", match *e { Ctl::Unsupported(s) => format!("not supported: {s}"), _ => "printing failed".into() })) } }
impl std::fmt::Display for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { self.text(f, false) } }
impl std::fmt::Debug for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { self.text(f, true) } }
impl std::error::Error for Dyn {}
impl Conv for Dyn { fn to_v(self) -> V { self.0 } fn ref_v(&self) -> V { self.0.clone() } fn from_v(v: V) -> Option<Dyn> { Some(Dyn(v, Out::new())) } fn ok(_: &V) -> bool { true } by_address!(Dyn); }

/// `Cow::Borrowed` is a text that nobody owns here either, and some ask which one it is.
pub fn cow(v: V) -> Option<std::borrow::Cow<'static, str>> { match look(v.clone()) { s @ V::Str(_) => leak(&s).map(std::borrow::Cow::Borrowed), _ => str_arg(&v).map(|s| std::borrow::Cow::Owned(s.to_string())) } }
pub fn str_arg(v: &V) -> Option<Str> { known_str(v).or_else(|| if let V::Ext(x) = v { x.text().map(|p| Str::at(unsafe { &*p }, Keep::Ours(v.clone()))) } else { None }) }
/// The same without asking a type of others for its `Deref`, as it may have its own way to compare.
pub fn known_str(v: &V) -> Option<Str> { match v { V::Ext(x) => unsafe { x.find::<String>().map(|p| Str::at((*p).as_str(), Keep::Ours(v.clone()))).or_else(|| x.find::<std::borrow::Cow<'static, str>>().map(|p| Str::at(&**p, Keep::Ours(v.clone())))) }.or_else(|| match through(v)? { V::Ext(_) => None, v => str_of(&v) }), v => str_of(v) } }
/// What `Deref` of a type gives that only compiled code knows.
pub fn through(v: &V) -> Option<V> {
    let a = [v.clone()];
    let find = |g: &Reg| { let s = g.methods.get("deref")?.iter().find(|s| s.fit(&a))?; at_home(|| (s.call)(a.to_vec())) };
    // A type of somebody else that derefs says so itself.
    local().and_then(|l| find(&l)).or_else(|| find(&reg())).or_else(|| if let V::Ext(x) = v { x.inner() } else { None })
}
pub fn str_ok(v: &V) -> bool { match v { V::Str(_) | V::S(_) => true, V::Ext(x) => x.find::<String>().is_some(), _ => false } }
/// For compiled code that wants a `&'static str`, or whose result borrows from a
/// string argument. Each distinct text is kept once.
pub fn leak(v: &V) -> Option<&'static str> {
    let s = str_arg(v)?; if let Some(s) = s.lasts() { return Some(s); }
    Some(KEPT.with(|k| { let mut k = k.borrow_mut(); if let Some(x) = k.get(&*s) { return *x; } let x: &'static str = Box::leak(s.to_string().into_boxed_str()); k.insert(x); x }))
}
pub fn tid(key: &str) -> u32 { current().ty_id(key).unwrap_or(u32::MAX) }
/// Look inside, if it is compiled code's.
pub(crate) fn look(v: V) -> V { if let V::Ext(x) = &v { if let Some(o) = x.prim().or_else(|| x.open()) { return o; } } v }
pub fn is_type(me: &Me, key: &'static str, v: &V) -> bool { matches!(v, V::D(d) if d.tid == me.tid(key)) }
/// The fields of `v`, if it is one of these, and which variant.
pub fn fields(me: &Me, key: &'static str, v: &V) -> Option<(u32, Vec<V>)> { let V::D(d) = v else { return None }; if d.tid != me.tid(key) { return None; } let f = d.f.borrow().clone(); Some((d.var.get(), f)) }
pub fn parts(me: &Me, key: &'static str, v: V) -> Option<(u32, std::vec::IntoIter<V>)> {
    let V::D(d) = &look(v) else { return None };
    if d.tid != me.tid(key) { return None; }
    let f = d.f.borrow().clone();
    Some((d.var.get(), f.into_iter()))
}
pub(crate) fn is_var(v: &V, t: u32, var: u32) -> Option<V> { if let V::D(d) = &look(v.clone()) { if d.tid == t && d.var.get() == var { return Some(d.f.borrow().first().cloned().unwrap_or(V::Unit)); } } None }
pub(crate) fn list_of(v: V) -> Option<Vec<V>> { let V::A(a) = &look(v) else { return None }; let a = a.v.borrow().clone(); Some(a) }
pub(crate) fn map_of(v: &V) -> Option<Vec<(V, V)>> {
    let v = look(v.clone());
    // `.collect()`, and it was not clear into what: a list of pairs.
    if let V::A(a) = &v { return a.v.borrow().iter().map(|x| if let V::D(d) = look(x.clone()) { let f = d.f.borrow(); if d.tid == TUPLE && f.len() == 2 { Some((f[0].clone(), f[1].clone())) } else { None } } else { None }).collect(); }
    let V::M(m) = &v else { return None }; let l = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect(); Some(l) }
/// What an iterator from compiled code gives.
pub fn items(l: Vec<V>) -> V { it(It::Own(l.into())) }
/// An array: whoever gets one has a copy.
pub fn array(v: V) -> V { if let V::A(a) = &v { return V::A(Rc::new(Arr { v: Items::new(a.v.take()), copy: true, part: false })); } v }
pub fn range(a: V, b: V, inclusive: bool) -> V { V::Range(Rc::new((a, b, inclusive))) }
pub fn map_ok(v: &V) -> bool { matches!(look(v.clone()), V::M(_)) }
/// Arguments for the interpreter: lent by the function that was called, whatever we were doing.
pub fn args(f: impl FnOnce() -> Vec<V>) -> Vec<V> { let _b = lend_to(None); f() }
/// Turns a result into a value. If it borrows from the arguments, they stay alive with it.
pub fn tied<X>(a: Option<Rc<Vec<V>>>, x: X, f: impl FnOnce(X) -> V) -> V { let _b = lend_to(a); f(x) }
/// Somebody may keep a `&mut` to it for good.
pub fn keeps(t: &Touch) { if let Some(V::Ext(x)) = &t.0 { x.keep(); } }
/// And what an argument was put into for that.
pub fn housed(own: Option<Rc<Vec<V>>>, t: &Touch) -> Option<Rc<Vec<V>>> {
    let x = match &t.0 {
        Some(V::Ext(x)) => x,
        // Only to look at.
        Some(V::A(a)) => { let mut l = own.map_or(vec![], |o| o.to_vec()); l.extend(a.v.borrow().iter().cloned()); return Some(Rc::new(l)); }
        _ => return own,
    };
    if own.iter().flat_map(|o| o.iter()).any(|o| matches!(o, V::Ext(o) if Rc::ptr_eq(o, x))) { return own; }
    // What has the same list in another place gets it at the end, and knows nothing of what changes until then.
    let mut l = own.map_or(vec![], |o| o.iter().filter(|o| !matches!(o, V::Ext(o) if o.sees_same(x))).cloned().collect()); l.push(V::Ext(x.clone())); Some(Rc::new(l))
}
/// The same for a text that was made for that, or is somewhere in one of ours.
pub fn with_text(own: Option<Rc<Vec<V>>>, s: &Str) -> Option<Rc<Vec<V>>> { if s.is_callers() { return own; } let mut l = own.map_or(vec![], |o| o.to_vec()); l.push(V::Str(s.clone())); Some(Rc::new(l)) }
pub fn owners(a: &[V]) -> Option<Rc<Vec<V>>> { let l: Vec<V> = a.iter().filter(|v| matches!(v, V::Ext(_))).cloned().collect(); if l.is_empty() { None } else { Some(Rc::new(l)) } }
pub fn plain<X: Conv>(v: V) -> Option<X> { let x = X::from_v(look(v.clone())); if x.is_none() { note_miss(&v, std::any::type_name::<X>()); } x }
/// So many of them?
pub fn many(v: &V, n: usize) -> bool { list_of(v.clone()).map_or(false, |l| l.len() == n) }
pub fn grows(v: &V) -> bool { match v { V::A(a) => !a.part, V::Ext(x) => !matches!(x.open(), Some(V::A(a)) if a.part), _ => true } }
pub(crate) fn tup_of(v: V, n: usize) -> Option<Vec<V>> { let V::D(d) = &look(v) else { return None }; let f = d.f.borrow(); if d.tid != TUPLE || f.len() != n { return None; } Some(f.clone()) }
pub fn vals() -> Vec<V> { vec![] }
pub fn pairs_v() -> Vec<(V, V)> { vec![] }
/// The same for a `BTreeMap` or a `BTreeSet`.
pub fn tree_v(l: Vec<(V, V)>, set: bool) -> V { if let Some(x) = l.first() { crate::value::ranked(&x.0); } map_v(l, set) }
pub fn map_v(l: Vec<(V, V)>, set: bool) -> V { map(l.into_iter().map(|(k, v)| (K(k), v)).collect(), set) }
pub fn fut(f: impl std::future::Future<Output = Option<V>> + 'static) -> Option<V> { Some(Ext::own(Box::pin(f) as Fut, &<Fut as Known>::BLANK)) }
/// Only the lifetime changes; the value is used no longer than the original borrow.
pub unsafe fn erase<A, B>(x: *const A) -> *const B { x as *const B }

/// Files and folders: the interpreter may still have a name of one as text.
pub trait Paths: Sized { fn path_from(v: V) -> Option<Self>; /** `&Path` and `&OsStr`. */ fn path_arg(v: V) -> Option<Arg<Self>>; }
#[cfg(feature = "live")]
macro_rules! paths { ($($t:ty)*) => { $(impl Paths for $t {
    fn path_from(v: V) -> Option<Self> { if let V::Ext(_) = &v { return Of::take(v); } Some(Self::from(str_of(&v)?.to_string())) }
    fn path_arg(v: V) -> Option<Arg<Self>> {
        if let Some(p) = <Self as Of>::ptr_to(&v) { return Arg::of(Some(Raw::there(p as *mut (), v, false, <Self as Known>::VT))); }
        let mut x = Some(Self::from(str_of(&v)?.to_string())); Arg::of(Raw::made(v, <Self as Known>::VT, &mut |p| unsafe { (p as *mut Self).write(x.take().unwrap()); true }))
    }
})* } }
#[cfg(feature = "live")]
paths!(PathBuf std::ffi::OsString);

/// The same function. Only the pointer that it gets has another name.
pub unsafe fn by_table(_: *const ()) -> V { unreachable!() }
pub(crate) fn whole_as(v: &V, plain: bool, id: TypeId) -> Option<Got> {
    let (V::Ext(x), false) = (v, plain) else { return None };
    if x.is_a(id) { return Some(x.take_as(id)); }
    match x.copy_as(id) { Got::No => None, g => Some(g) }
}
pub(crate) fn copy_as(v: &V, plain: bool, id: TypeId) -> Option<Got> {
    let (V::Ext(x), false) = (v, plain) else { return None };
    if x.is_a(id) { return Some(x.clone_as(id)); }
    match x.copy_as(id) { Got::No => None, g => Some(g) }
}
pub(crate) fn fits_as(v: &V, vt: &Vt, by_ref: bool) -> bool {
    if let V::Ext(x) = v { if if by_ref { x.leads_to(vt.id) } else { x.is_a(vt.id) } { return true; } if vt.how.ok.is_none() { return false; } }
    if let Some(ok) = vt.how.ok { return ok(&look(v.clone())); }
    match vt.me { Some(me) => is_type(me(), vt.key, v), None => false }
}

// ---- writing changes back ----

thread_local!(static MISS: RefCell<String> = const { RefCell::new(String::new()) });
/// Remembers the innermost value that could not be converted, for the message.
pub fn note_miss(v: &V, x: &str) {
    if !MISS.with(|m| m.borrow().is_empty()) { return; }
    // Its `Debug` may be one that we run.
    let mut s = glance(|| format!("{:?}", crate::eval::Dbg(v, &current()))); if s.len() > 60 { s = s.chars().take(60).collect::<String>() + "..."; }
    MISS.with(|m| *m.borrow_mut() = format!(" ({x} from {s})"));
}
/// If nobody has said more.
fn note_was(s: &str) { MISS.with(|m| { let mut m = m.borrow_mut(); if m.is_empty() { *m = format!(": {s}"); } }) }
pub fn missed() -> String { MISS.with(|m| std::mem::take(&mut *m.borrow_mut())) }
/// Moved into compiled code. Rust makes sure that nobody looks at that place again.
/// That is where this value is.
pub fn is_there(v: &V, p: *const ()) -> bool { matches!(v, V::Ext(x) if x.addr() == p) }
pub(crate) fn gone(v: &V) -> bool { matches!(v, V::Ext(x) if x.addr().is_null()) }
pub fn is<X>(v: &V) -> bool { is_a(v, X::VT) }
thread_local!(static TAKES: Cell<bool> = const { Cell::new(false) });
/// Something that has no `clone` is lent in a list or a map that is made for the call: then it goes there itself,
/// and comes back.
pub(crate) struct Taking(bool);
impl Taking { pub(crate) fn new() -> Taking { Taking(TAKES.with(|t| t.replace(true))) } }
impl Drop for Taking { fn drop(&mut self) { TAKES.with(|t| t.set(self.0)); } }
pub fn may_take() -> bool { TAKES.with(|t| t.get()) }
thread_local!(static LENT: Cell<bool> = const { Cell::new(false) });
/// For a call that only looks at it and gives nothing back: a list in there is copied, not moved.
pub fn lent<X>(f: impl FnOnce() -> X) -> X { let _l = Looks::set(true); f() }
pub(crate) fn is_lent() -> bool { LENT.with(|l| l.get()) }
pub struct Looks(bool);
impl Looks { #[inline(never)] pub fn set(on: bool) -> Looks { Looks(LENT.with(|l| l.replace(on))) } }
impl Drop for Looks { fn drop(&mut self) { LENT.with(|l| l.set(self.0)); } }
/// Compiled code has taken nothing out of it.
pub fn intact(v: &V) -> bool { match v { V::Ext(_) => !gone(v), V::A(a) => if let Some(x) = a.v.place() { !gone(&V::Ext(x)) } else { a.v.every(intact) }, V::D(d) => d.f.borrow().iter().all(intact), V::M(m) => if let Some(x) = m.m.place() { !gone(&V::Ext(x)) } else { m.m.borrow().iter().all(|(k, v)| intact(&k.0) && intact(v)) }, _ => true } }
pub(crate) fn inside(v: &V) -> bool { matches!(v, V::Ext(x) if x.opens()) }
pub(crate) enum Before { Done(Option<bool>), Vacant, Look }
pub(crate) fn before(p: *const (), size: usize, v: &V) -> Before {
    if gone(v) { return Before::Done(Some(false)); }
    // Still the same place: it knows best what changed in it, or was moved out of it.
    if let V::Ext(e) = v { if e.addr() == p && e.vt.size == size { return Before::Done(e.flush().map(|_| false)); } }
    if let V::S(s) = v { if s.is_at(p) { return Before::Done(Some(false)); } }
    if crate::value::vacant_in(p as usize, size) { Before::Vacant } else { Before::Look }
}
/// `Ok`: it has to be written. `true` if somebody may still look into the old one.
pub(crate) fn after(now: V, v: &V) -> Result<bool, Option<bool>> {
    // Behind a `Box` it is still the same one, and it knows which of its parts were moved out.
    if let (V::Ext(a), V::Ext(b)) = (&now, v) { if a.at(b.addr(), b.vt.id) { return Err(b.flush().map(|_| false)); } }
    if crate::value::hollow(&now) { return Ok(true); }
    if same(&now, v) { Err(Some(false)) } else { Ok(inside(&now)) }
}
/// Runs a call that needs the `Formatter` in this value.
pub fn formatting<R>(v: &V, g: impl FnOnce(&'static mut std::fmt::Formatter<'static>) -> R) -> Option<R> { crate::eval::pen(v).map(|f| g(unsafe { &mut *(f as *mut std::fmt::Formatter<'static>) })) }
pub fn formatter_ok(v: &V) -> bool { crate::eval::pen(v).is_some() }
pub use crate::eval::{pen, tell, told};
/// `&dyn Debug`: whatever it is, the interpreter can print it.
pub fn printed(v: V) -> &'static Dyn { Box::leak(Box::new(Dyn(v, Out::lent()))) }
pub fn prints(v: &V, debug: bool) -> bool { match v { V::Clo(_) | V::FnP(_) | V::Ctor(..) => false, V::Ext(x) => x.opens() || x.shown(debug).is_some(), _ => true } }
/// `Box Shape Send` for a `Box<dyn Shape + Send>`, as the generator calls the ways to make one.
pub fn boxed_dyn(t: &str) -> Option<String> {
    // Where `std` has them inside is its own business: `alloc::rc::Rc`, or `alloc::rcs::rc::Rc` since Rust 1.98.
    let (k, r) = t.split_once("<dyn ").filter(|x| x.0.starts_with("alloc::"))?; let (k, r) = (k.rsplit("::").next().filter(|k| matches!(*k, "Box" | "Rc" | "Arc"))?, r.strip_suffix('>')?);
    let (mut s, mut deep, mut at) = (k.to_string(), 0, 0); let r = r.trim_end_matches(", alloc::alloc::Global");
    let mut one = |b: &str| { let b = b.trim(); let b = b.strip_prefix("for<").and_then(|b| b.split_once("> ")).map_or(b, |b| b.1); let b = b.split(['<', '(']).next().unwrap(); if !b.starts_with('\'') { s.push(' '); s += b.rsplit("::").next().unwrap(); } };
    for (i, c) in r.char_indices() { match c { '<' | '(' => deep += 1, '>' if !r[..i].ends_with('-') => deep -= 1, ')' => deep -= 1, '+' if deep == 0 => { one(&r[at..i]); at = i + 1; } _ => {} } }
    one(&r[at..]);
    Some(s)
}
pub fn boxes(name: &str) -> bool {
    // Whether a closure can be one of those is known elsewhere.
    if ["Fn", "FnMut", "FnOnce"].iter().any(|f| name.split(' ').nth(1) == Some(f)) { return false; }
    let has = |g: &Reg| g.boxes.iter().any(|b| b.0 == name); local().map_or(false, |l| has(&l)) || has(&reg()) }
/// An `F` as a `&dyn Fn`: by that name it can be called wherever it is.
pub fn as_fn(v: &V) -> Vec<V> { let l = local(); let r = l.iter().flat_map(|l| &l.dyns).filter(|d| matches!(d.0, "Fn" | "FnMut" | "FnOnce")).filter_map(|d| (d.1)(v.clone())).collect(); r }
/// Can it be a `&dyn Trait` of this type? The name of the trait does not say enough: `&dyn Fn(&str) -> usize` is no `&dyn Fn(&str) -> String`.
pub fn dyn_ok(name: &str, v: &V, vt: &Vt) -> bool {
    let right = |x: Option<V>| x.is_some_and(|x| crate::of::is_a(&x, vt)); let call = matches!(name, "Fn" | "FnMut" | "FnOnce");
    // Rustc saw one of these become that.
    let seen = || { let n = lent_fns(); let any = |g: &Reg| g.dyns.iter().any(|d| d.0 == name && right((d.1)(v.clone()))); let r = local().map_or(false, |l| any(&l)) || any(&reg()); drop(lent_since(n)); r };
    let held = || { let n = lent_fns(); let r = reg().unbox.iter().any(|b| b.0 == name && (b.1)(v) && (!call || right((b.2)(v.clone())))); drop(lent_since(n)); r };
    let key = match v { V::Ext(x) if !x.vt.key.is_empty() => x.vt.name(), V::D(d) => return current().implements(d.tid, name) || seen(), V::Ext(_) => return held() || seen(), _ => return seen() };
    let p = current();
    p.ty_id(key).map_or(false, |i| p.implements(i, name)) || seen()
}
/// The rest of a text the interpreter was going through.
/// What is left of a list that the interpreter goes over, if nothing has to run for that.
pub fn left(v: &V) -> Option<Vec<V>> { let V::It(i) = v else { return list_of(v.clone()) }; let i = i.borrow(); match &*i { It::Own(l) => Some(l.iter().cloned().collect()), It::Arr(a, k, _) => Some(a.v.borrow().iter().skip(*k).cloned().collect()), It::Range(a, b, t) => Some((*a..*b).map(|n| V::Int(n, *t)).collect()), _ => None } }
/// Compiled code had a `&mut` to it.
pub struct Touch(pub(crate) Option<V>);
impl Drop for Touch { fn drop(&mut self) { if let Some(V::Ext(x)) = &self.0 { x.touched(); } } }

/// What rustc knows about a type, as constants: see `ask.rs`.
pub trait Known: Sized {
    const VT: &'static Vt;
    /// What needs no question.
    const BLANK: Vt = Vt { id: id_of::<Self>(), ty: std::any::type_name::<Self>, size: std::mem::size_of::<Self>(), align: std::mem::align_of::<Self>(), copy: false, key: "", me: None, drop: drops::<Self>(), clone: None, display: None, debug: None, eq: None, cmp: None, part: None, deref_mut: None, notices: None, text: None, list: None, places: None, prim: false, open: None, row: None, book: None, sum: None, tup: None, app: None, store: None, see: None, to: None, make: None, fits: None, arg: None, how: How::NONE, by: None, assign: Assign::No, source: None, deref: None };
    /// For a type that we look into without its help. It is only replaced as a whole.
    const SHAPED: Vt = Vt { prim: false, open: None, store: None, app: None, assign: Assign::Whole, see: None, to: None, how: How::NONE, by: None, key: "", me: None, source: None, deref: None, deref_mut: None, notices: None, text: None, list: None, places: None, ..*Self::VT };
}
/// The same function. Only the pointer that it gets has another name.
const fn drops<X>() -> Option<unsafe fn(*mut ())> { if std::mem::needs_drop::<X>() { Some(unsafe { std::mem::transmute::<unsafe fn(*mut X), unsafe fn(*mut ())>(std::ptr::drop_in_place::<X>) }) } else { None } }
/// `rustlive` itself has no compiled values, and is built by any compiler.
#[cfg(not(feature = "live"))]
impl<X> Known for X { const VT: &'static Vt = &<X as Known>::BLANK; }

pub(crate) fn copy_of(p: *const (), vt: &'static Vt) -> V { let b = Ext::lend(p, vt, true); if let V::Ext(e) = &b { if let Some(c) = e.dup() { return c; } } b }
/// The table of a guard or smart pointer, with our own way to look into what it holds.
/// A plain value that is somewhere in memory.
pub(crate) fn cell(v: &V) -> Option<V> {
    macro_rules! at { ($t:ty, $n:expr) => { Ext::own($n as $t, <$t as Known>::VT) } }
    Some(match v {
        // `s: &mut &str`, which says where the rest of it begins.
        V::Str(_) => Ext::own(leak(v)?, <&'static str as Known>::VT),
        V::Bool(b) => at!(bool, *b), V::Char(c) => at!(char, *c), V::F(f) => at!(f64, *f), V::F32(f) => at!(f32, *f),
        V::Int(n, t) => match t { T::I8 => at!(i8, *n), T::I16 => at!(i16, *n), T::I32 => at!(i32, *n), T::I64 => at!(i64, *n), T::Isize => at!(isize, *n), T::U8 => at!(u8, *n), T::U16 => at!(u16, *n), T::U32 => at!(u32, *n), T::U64 => at!(u64, *n), T::Usize => at!(usize, *n), T::Lit => return None },
        V::W(x) => match **x { crate::wide::Wide::I(x) => at!(i128, x), crate::wide::Wide::U(x) => at!(u128, x) },
        #[cfg(feature = "live")]
        V::Range(r) if !r.2 => {
            let (V::Int(a, t), V::Int(b, u)) = (&r.0, &r.1) else { return None };
            macro_rules! at { ($t:ty) => { Ext::own((*a as $t)..(*b as $t), <std::ops::Range<$t> as crate::any::Shape>::TABLE) } }
            match if *t == T::Lit { u } else { t } { T::I8 => at!(i8), T::I16 => at!(i16), T::I32 => at!(i32), T::I64 => at!(i64), T::Isize => at!(isize), T::U8 => at!(u8), T::U16 => at!(u16), T::U32 => at!(u32), T::U64 => at!(u64), T::Usize => at!(usize), T::Lit => return None }
        }
        _ => return None,
    })
}
pub(crate) fn pointing(vt: &'static Vt, next: fn() -> &'static Vt) -> &'static Vt {
    static ALL: std::sync::Mutex<Vec<(TypeId, fn() -> &'static Vt, &'static Vt)>> = std::sync::Mutex::new(vec![]);
    let mut l = ALL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = l.iter().find(|x| x.0 == vt.id && x.1 as usize == next as usize) { return x.2; }
    let t: &'static Vt = Box::leak(Box::new(Vt { deref: match vt.deref { Some((f, _)) => Some((f, next)), None => None }, ..*vt }));
    l.push((vt.id, next, t)); t
}
/// The table of a type whose shape we know, but whose parts may be anything: `Vec`,
/// `Option`, tuples...
#[macro_export]
macro_rules! shape { ($t:ty; ) => { <$t as $crate::any::Shape>::TABLE } }
/// A value of the interpreter has no lifetime. If one that borrows becomes one, rustc has to
/// be told that whatever it borrows from stays. Else this does not compile.
pub fn still<X: 'static + ?Sized>(_: &X) {}
/// The same type, only that its lifetime is not the one of some caller any more. What it points to is
/// kept as long as the value is, like all that came out of a call.
pub unsafe fn longer<A, B>(a: A) -> B { assert!(std::mem::size_of::<A>() == std::mem::size_of::<B>()); let a = std::mem::ManuallyDrop::new(a); std::mem::transmute_copy::<A, B>(&a) }
// Hand a value to the interpreter: plain values as they are, the rest by address. Macros
// only for the `let`: what is made on the way must be gone before the result is used.
#[macro_export]
macro_rules! own { ($x:expr) => {{ let x = $x; if false { $crate::rt::still(&x) } $crate::rt::Of::own(x) }} }
/// The same for a guard or smart pointer, saying how to look into what it holds.
#[macro_export]
macro_rules! own_as { ($x:expr, $inner:expr) => {{ fn next() -> &'static $crate::value::Vt { $inner } let x = $x; if false { $crate::rt::still(&x) } $crate::rt::Of::own_as(x, next) }} }
/// A result that borrows: a copy if there can be one.
#[macro_export]
macro_rules! shared { ($x:expr) => {{ let x = $x; if false { $crate::rt::still(x) } $crate::rt::Of::shared(x) }} }
/// A field, or an element, of something the interpreter is looking into.
#[macro_export]
macro_rules! lend { ($x:expr, $s:expr) => {{ let x = $x; if false { $crate::rt::still(x) } $crate::rt::Of::lend(x, $s) }} }
/// A `&T` or `&mut T` argument, valid while the interpreted function runs.
#[macro_export]
macro_rules! lent { ($x:expr, $s:expr) => {{ let x = $x; if false { $crate::rt::still(x) } $crate::rt::Of::lent(x, $s) }} }
#[macro_export]
macro_rules! take { ($t:ty; $v:expr) => { <$t as $crate::any::Shape>::from_v($v) } }
#[macro_export]
macro_rules! copied { ($t:ty; $v:expr) => { $crate::any::copied::<$t>($v) } }
/// The result of a call.
#[macro_export]
macro_rules! give { ($x:expr, *) => {{ let x = $x; if false { $crate::rt::still(&*x) } $crate::any::Shape::to_v(x) }}; ($x:expr) => {{ let x = $x; if false { $crate::rt::still(&x) } $crate::any::Shape::to_v(x) }} }
/// A text for the time of the call.
pub fn near<'a>(_: &'a (), s: &'a str) -> &'a str { s }
#[macro_export]
macro_rules! arg { ($t:ty; $v:expr) => { $crate::arg!($t; $v, false) }; ($t:ty; $v:expr, $m:expr) => { <$t as $crate::rt::Of>::arg($v, $m) } }
#[macro_export]
macro_rules! fits { ($t:ty; $v:expr, $r:expr) => { <$t as $crate::any::Shape>::fits($v, $r) } }

// ---- registry ----

/// One call the app makes to compiled code, with concrete types.
#[derive(Clone, Copy)]
pub struct Shim { pub name: &'static str, pub args: &'static str, pub ret: &'static str, /** The whole return type. `!` for a function of ours: nothing in what it is given says which one it is. */ pub full: &'static str, pub n: usize, pub loose: bool, /** What its arguments are. */ pub fits: &'static [Fit], pub call: Native }
impl Shim { fn fit(&self, a: &[V]) -> bool { a.iter().zip(self.fits).all(|(v, f)| match f { Fit::All => true, Fit::Is(t, by_ref) => fits_at(v, *by_ref, t), Fit::There(t) => matches!(v, V::Ext(x) if x.leads_to(t.id)), Fit::Grows(t) => grows(v) && fits_at(v, true, t), Fit::Fun => matches!(v, V::Clo(_) | V::FnP(_) | V::Ctor(..)), Fit::Item(k) => matches!(v, V::FnP(i) if current().fns.get(*i as usize).map_or(false, |f| f.key == *k)), Fit::Fmt => formatter_ok(v), Fit::Goes => matches!(v, V::It(_) | V::A(_)), Fit::By(f) => f(v) }) } }
impl Shim {
    /// Rustc said that it is this one. Then it will do, even if it does not look like it: an `"a".into()` is a text here,
    /// until somebody says that it is a `String`. But what is changed there has to be what it says.
    fn ready(&self, a: &[V]) -> bool {
        if self.n != a.len() { return false; }
        let (mut d, mut from, mut l) = (0, 0, vec![]); for (i, c) in self.args.char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if self.args[..i].ends_with(['-', '=']) => {} '>' | ')' | ']' => d -= 1, ',' if d == 0 => { l.push(&self.args[from..i]); from = i + 1; } _ => {} } } l.push(&self.args[from..]);
        a.iter().enumerate().all(|(k, v)| l.get(k).map_or(false, |t| !t.contains("mut ") && !matches!(self.fits.get(k), Some(Fit::Item(_)))) || Shim { fits: self.fits.get(k..k + 1).unwrap_or(&[]), ..*self }.fit(std::slice::from_ref(v)) || { note_miss(v, l.get(k).unwrap_or(&"?")); false })
    }
}
/// What an argument has to be. `true`: something that points to one will do.
pub enum Fit { All, Is(&'static Vt, bool), /** A `&mut Vec<u8>`: a `&mut [u8]` is none, though both are a list for us. */ Grows(&'static Vt), /** This very type, or what leads to one: nothing is made for it. */ There(&'static Vt), /** A function. */ Fun, /** This one. */ Item(&'static str), /** A `Formatter`. */ Fmt, /** Something to go over. */ Goes, By(fn(&V) -> bool) }
#[derive(Default)]
pub struct Reg { /** The wrappers of a generic function of ours, for the types that it is called with at one place. */ pub frames: HashMap<&'static str, fn(&mut Reg)>, /** What turns a `&mut` to something into a `&mut dyn Trait`: which one, does it fit, and where to put it. */ pub muts: Vec<(TypeId, fn(&V) -> bool, fn(&mut Args, *mut ()) -> Option<()>)>, /** Fields of types that are not ours, by name: where it is, and what. */ pub fields: HashMap<&'static str, Vec<(&'static str, TypeId, usize, &'static Vt)>>, /** A `static` inside of a function: its entry says where it is. */ pub known: std::collections::HashSet<&'static str>, /** Takes a parameter apart, and gives its variables. */ pub undo: HashMap<&'static str, fn(V) -> Option<Vec<V>>>, /** Generic functions of ours, compiled for some types. */ pub gens: HashMap<&'static str, Vec<Shim>>, /** Generic functions, and what their own wrappers are for: see `Entry::with`. And what has none. */ pub locals: HashMap<&'static str, (&'static [&'static str], &'static [&'static str])>, /** Types of ours that nobody can look into. */ pub closed: std::collections::HashSet<&'static str>, /** Types, and which variant of them, that can be looked into but not made. */ pub unmade: std::collections::HashSet<(&'static str, u32)>, /** For the `Me` of a patch. */ pub me: usize, /** Versions of functions that use what cannot be wrapped. */ pub stuck: Vec<(&'static str, u64)>, /** Functions that were compiled again: name, version. */ pub over: Vec<(&'static str, u64, Native)>, pub methods: HashMap<&'static str, Vec<Shim>>, pub statics: HashMap<&'static str, Vec<Shim>>, /** By name, then by path. */ pub consts: HashMap<&'static str, Vec<(&'static str, fn() -> V)>>, pub tries: Vec<Shim>, pub dyns: Vec<(&'static str, fn(V) -> Option<V>)>, /** `&dyn Trait` out of a `Box<dyn Trait>`: is it one, and what is in it. */ pub unbox: Vec<(&'static str, fn(&V) -> bool, fn(V) -> Option<V>)>, /** A value of ours in a `Box<dyn Trait>`. */ pub boxes: Vec<(&'static str, fn(V) -> Option<V>)>, /** Our functions as function pointers: name, type, value. */ /** Errors that can be made of a text. */ pub errors: Vec<(TypeId, fn(String) -> V)>, pub ptrs: Vec<(&'static str, &'static str, fn() -> V)>, pub fns: Vec<(&'static str, Native)>, pub entries: std::collections::HashSet<&'static str> }
impl Reg {
    fn add(l: &mut Vec<Shim>, s: Shim) { if s.loose { l.push(s) } else { l.insert(0, s) } }
    pub fn method(&mut self, s: Shim) { Self::add(self.methods.entry(s.name).or_default(), s); }
    pub fn stat(&mut self, s: Shim) { Self::add(self.statics.entry(named(s.name).0).or_default(), s); }
    /// For the places where rustc said that it is this one, and for all others.
    pub fn method_as(&mut self, id: &'static str, s: Shim) { self.methods.insert(id, vec![s]); self.method(s); }
    pub fn stat_as(&mut self, id: &'static str, s: Shim) { self.statics.insert(id, vec![s]); self.stat(s); }
    pub fn value(&mut self, name: &'static str, f: fn() -> V) { let (n, p) = named(name); let l = self.consts.entry(n).or_default(); l.retain(|x| x.0 != p); l.push((p, f)); }
    pub fn local(&mut self, f: &'static str, what: &'static [&'static str], not: &'static [&'static str]) { self.locals.insert(f, (what, not)); }
    pub fn frame(&mut self, v: &'static str, f: fn(&mut Reg)) { self.frames.insert(v, f); }
    /// Is there a compiled version of it that can be told by what it is given?
    fn told(&self, key: &str, which: Option<&str>) -> bool { match which.map(crate::sure::version) { Some(w) => !w.is_empty() && self.gens.get(key).map_or(false, |l| l.iter().any(|s| s.ret == w)), None => self.has_gen(key) } }
    fn has_gen(&self, key: &str) -> bool { self.gens.get(key).map_or(false, |l| l.iter().any(|s| s.full != "!")) }
    pub fn made_for(&mut self, s: Shim) { Self::add(self.gens.entry(s.name).or_default(), s); }
    pub fn field(&mut self, id: &'static str, name: &'static str, of: TypeId, at: usize, vt: &'static Vt) { self.fields.entry(name).or_default().push((id, of, at, vt)); }
    pub fn stays(&mut self, f: fn(Task)) { let _ = STAY.set(f); }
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
/// Rust also takes a `&Bytes` where a `&[u8]` is wanted: what `Deref` gives.
fn pick_through<'a>(a: &mut Vec<V>, f: impl Fn(&[V]) -> Option<&'a Shim>) -> Option<&'a Shim> {
    if let Some(s) = f(a) { return Some(s); }
    let mut b = a.clone();
    // The receiver is looked through by whoever calls this.
    for i in (0..b.len()).rev() { if let V::Ext(_) = &b[i] { if let Some(t) = through(&b[i]) { let old = std::mem::replace(&mut b[i], t); if let Some(s) = f(&b) { *a = b; return Some(s); } if b.len() == 1 { b[i] = old; } } } }
    None
}
fn pick<'a>(name: &str, l: &'a [Shim], a: &[V], want: Option<&syn::Type>) -> Option<&'a Shim> { pick_of(name, l, a, want, |_| true) }
fn pick_of<'a>(name: &str, l: &'a [Shim], a: &[V], want: Option<&syn::Type>, this: impl Fn(&Shim) -> bool) -> Option<&'a Shim> {
    // `x.into()` means different things depending on who receives it. Never guess:
    // what we do ourselves then keeps the value as it is, and that fits any of them.
    let (exact, want) = crate::sure::parts(want); let turns = matches!(name, "into" | "try_into" | "parse" | "as_ref" | "as_mut" | "borrow");
    let ok = |s: &&Shim| this(s) && (s.n == ANY || s.n == a.len()) && exact.as_ref().map_or(true, |x| s.n == ANY || crate::sure::could(x, &crate::sure::flat_args(s.args))) && s.fit(a);
    // Rustc said which one, by the types of its arguments.
    if let Some(x) = &exact { let m: Vec<&Shim> = l.iter().filter(ok).filter(|s| *crate::sure::flat_args(s.args) == **x).collect(); if m.len() > 1 { if let Some(w) = want { let full = crate::prog::norm(w); if let Some(s) = m.iter().find(|s| s.full == full) { return Some(s); } } } if let [s] = m[..] { if !turns || want.is_none_or(|w| hint(Some(w)).is_none_or(|short| short == "?" || s.ret == short || s.full == crate::prog::norm(w))) { return Some(s); } } }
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

pub struct Setup { /** What runs before `main`. */ pub ready: &'static extern "C" fn(), /** Built as a test. */ pub test: bool, /** The crate, if there are several. */ pub name: &'static str, /** Where it is in the workspace. */ pub at: &'static str, pub src: &'static str, pub base: &'static str, /** Crates like this whose types it can use. */ pub kin: &'static [&'static str], /** 97 for Rust 1.97. */ pub rust: u32, pub register: fn(&mut Reg) }
/// Runs a task without letting it change threads, if this runtime would.
static STAY: std::sync::OnceLock<fn(Task)> = std::sync::OnceLock::new();
/// A crate that can be edited, with its own program, types and functions: `lib::Config`
/// is something else in every crate.
struct Unit { setup: Setup, /** Nothing in it was edited, and nothing will be. */ same: std::sync::atomic::AtomicBool, /** The edited functions as of some generation, so that threads which never reach one of them do not have to load the program. */ hot: std::sync::RwLock<(u64, std::collections::BTreeSet<String>)> }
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
        FAR.with(|f| *f.borrow_mut().entry((self.1.as_ptr() as usize, key.as_ptr() as usize, key.len())).or_insert_with(|| Box::leak(format!("{}::{}", self.1, key.trim_start_matches("lib::")).into_boxed_str())))
    }
    pub fn tid(&self, key: &'static str) -> u32 { tid(self.name(key)) }
}
thread_local!(static CUR: Cell<usize> = const { Cell::new(0) });
/// While this lives, "the program" is that of this crate.
/// Every way from compiled code into the interpreter goes through this. Whoever called that compiled code may have been in the
/// middle of comparing or copying something, and what holds for that does not hold in here.
struct Within(usize, #[allow(dead_code)] crate::value::Calm);
fn within(i: usize) -> Within { Within(CUR.with(|c| c.replace(i)), crate::value::Calm::new()) }
impl Drop for Within { fn drop(&mut self) { CUR.with(|c| c.set(self.0)) } }
pub fn cur() -> usize { CUR.with(|c| c.get()) }
fn app() -> &'static Unit { APPS.read().unwrap()[cur()] }
/// The app, if one is registered. `None` in bare mode (`run`/`test` without `hybrid`),
/// where no compiled app exists. Callers on paths reachable from the bare-mode
/// interpreter must use this instead of `app()`.
fn try_app() -> Option<&'static Unit> { APPS.read().unwrap().get(cur()).copied() }
/// How to call a function of this crate in messages.
fn full(key: &str) -> String { let n = try_app().map_or("", |a| a.setup.name); if n.is_empty() { key.into() } else { format!("{n}::{}", key.trim_start_matches("lib::").trim_start_matches("main::")) } }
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
struct Live { /** Files of the program next to the library. */ other: std::collections::HashSet<PathBuf>, gen: u64, edit: u64, /** What the last edit changed. */ last: Vec<String>,  list: Vec<PathBuf>, root: PathBuf, prog: std::mem::ManuallyDrop<Rc<Prog>>, seen: HashMap<PathBuf, Stamp>, /** What we have loaded of each file. */ text: HashMap<PathBuf, String>, /** Those of the project, as they are now. */ macros: Macros, /** Those of other crates: from which file, and when that was. */ theirs: Vec<(String, PathBuf, String)>, broken: BTreeMap<PathBuf, String> }
// A tree as deep as the code, which may be too deep for what the thread has left.
impl Drop for Live { fn drop(&mut self) { let p = unsafe { std::mem::ManuallyDrop::take(&mut self.prog) }; roomy(move || drop(p)); } }
/// What a thread has when it ends, for the next one: see `hand.rs`.
struct Left { live: Vec<Option<Live>>, reg: Vec<Option<(usize, Rc<Reg>)>>, made: HashMap<usize, Rc<Reg>>, files: crate::hand::Files, said: crate::sure::Said }
// Nobody else has any of it: `leave` looks at that.
unsafe impl Send for Left {}
static LEFT: std::sync::Mutex<Vec<Left>> = std::sync::Mutex::new(vec![]);
/// The first to go when a thread ends, because it was the last to come.
struct Leaves;
thread_local!(static LEAVES: Leaves = const { Leaves });
impl Drop for Leaves { fn drop(&mut self) { OVER.with(|o| o.set(true)); let _ = std::panic::catch_unwind(leave); } }
fn leave() -> Option<()> {
    let live = LIVE.try_with(|l| std::mem::take(&mut *l.borrow_mut())).ok()?;
    let mut reg = REG.try_with(|r| std::mem::take(&mut *r.borrow_mut())).ok()?;
    // What was made for calls that are over. Some of it may be gone already.
    crate::again::leave(); crate::value::last();
    let _ = LENT_FNS.try_with(|l| std::mem::take(&mut *l.borrow_mut())); let _ = KNOWN.try_with(|l| std::mem::take(&mut *l.borrow_mut()));
    let _ = LOCALS.try_with(|l| std::mem::take(&mut *l.borrow_mut()));
    // Somebody still has a value or a closure of ours, in a `static` or a `thread_local!` of the app.
    if AWAY.try_with(|a| a.borrow().iter().flatten().any(|a| a.n.load(Relaxed) != 0)).ok()? { return None; }
    for l in live.iter().flatten() { if Rc::strong_count(&l.prog) != 1 || Rc::weak_count(&l.prog) != 0 { return None; } }
    for l in live.iter().flatten() { for g in &l.prog.globals { let v = g.val.take(); drop(v); let c = g.code.take(); drop(c); } }
    for r in &mut reg { if r.as_ref().map_or(false, |r| Rc::strong_count(&r.1) != 1) { *r = None; } }
    let mut made = MADE.try_with(|l| std::mem::take(&mut *l.borrow_mut())).unwrap_or_default(); made.retain(|_, r| Rc::strong_count(r) == 1);
    let files = crate::hand::leave()?;
    let mut l = LEFT.lock().ok()?;
    // As many as there are at a time, and not those of a thousand threads.
    if l.len() < 32 { l.push(Left { live, reg, made, files, said: crate::sure::Said::leave() }); }
    Some(())
}
thread_local! {
    /// The thread ends, and there is nothing any more to interpret with.
    static OVER: Cell<bool> = const { Cell::new(false) };
    static KEPT: RefCell<std::collections::HashSet<&'static str>> = RefCell::default();
    static FAR: RefCell<HashMap<(usize, usize, usize), &'static str>> = RefCell::default();
    static ALL: RefCell<((usize, usize), HashMap<String, Vec<usize>>)> = RefCell::default();
}
/// They go in the other order. So what is needed to interpret something, or by `leave`, has to be there before `LEAVES`,
/// and that before a value of the app that is dropped at the end, by a function that may have been edited.
fn begins() {
    MISS.with(|_| {}); KEPT.with(|_| {}); FAR.with(|_| {}); ALL.with(|_| {}); ACTIVE.with(|_| {}); LENT_FNS.with(|_| {}); KNOWN.with(|_| {}); LOCALS.with(|_| {}); MADE.with(|_| {}); AWAY.with(|_| {});
    crate::again::first(); crate::value::first(); crate::stacks::first(); crate::sure::Said::first();
    LEAVES.with(|_| {});
}
/// Takes over what a thread has left.
fn enter() {
    let Some(l) = LEFT.lock().ok().and_then(|mut l| l.pop()) else { return };
    if !crate::hand::enter(l.files) { return; }
    for (i, x) in l.live.iter().enumerate() { if let Some(x) = x { let _in = within(i); crate::value::ways(&x.prog.ways); } }
    l.said.enter(); MADE.with(|x| *x.borrow_mut() = l.made);
    LIVE.with(|x| *x.borrow_mut() = l.live); REG.with(|x| if x.borrow().is_empty() { *x.borrow_mut() = l.reg; });
    begins();
}
thread_local! {
    static LIVE: RefCell<Vec<Option<Live>>> = const { RefCell::new(vec![]) };
    static REG: RefCell<Vec<Option<(usize, Rc<Reg>)>>> = const { RefCell::new(vec![]) };
}
/// What this thread has for the current crate.
fn mine<X>(l: &mut Vec<Option<X>>) -> &mut Option<X> { let i = cur(); if l.len() <= i { l.resize_with(i + 1, || None); } &mut l[i] }
/// `range.start += 1` with a `range: &mut Range<usize>` of the app.
#[cfg(not(feature = "live"))]
fn ranges(_: &mut Reg) {}
#[cfg(feature = "live")]
fn ranges(g: &mut Reg) {
    use std::ops::{Range, RangeFrom, RangeTo};
    macro_rules! all { ($($t:ty)*) => { $(
        g.field("", "start", crate::value::id_of::<Range<$t>>(), std::mem::offset_of!(Range<$t>, start), crate::any::of_field(|x: &Range<$t>| &x.start));
        g.field("", "end", crate::value::id_of::<Range<$t>>(), std::mem::offset_of!(Range<$t>, end), crate::any::of_field(|x: &Range<$t>| &x.end));
        g.field("", "start", crate::value::id_of::<RangeFrom<$t>>(), std::mem::offset_of!(RangeFrom<$t>, start), crate::any::of_field(|x: &RangeFrom<$t>| &x.start));
        g.field("", "end", crate::value::id_of::<RangeTo<$t>>(), std::mem::offset_of!(RangeTo<$t>, end), crate::any::of_field(|x: &RangeTo<$t>| &x.end));
    )* } }
    all!(usize u8 u16 u32 u64 isize i8 i16 i32 i64 char f32 f64);
}
pub(crate) fn reg() -> Rc<Reg> {
    REG.with(|r| {
        let (mut r, n) = (r.borrow_mut(), COUNT.load(Acquire));
        let r = mine(&mut r);
        if let Some((k, g)) = &*r { if *k == n { return g.clone(); } }
        let mut g = Reg { me: cur(), ..Reg::default() };
        ranges(&mut g);
        // In bare mode (run/test without hybrid), no app is registered in APPS.
        if let Some(a) = try_app() { (a.setup.register)(&mut g); }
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
    if dir.join("busy").exists() || WANTED.load(Relaxed) == GEN.load(Relaxed) { return false; }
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
/// `LIVE_QUIET` is for programs whose tests look at everything they print.
/// So are tests: what they print may be compared, and that of a program that they start.
fn say(s: String) { if std::env::var_os("LIVE_QUIET").is_none() && testing().is_none() { eprintln!("[live] {s}"); } }
/// Every thread finds out about an edit by itself. The first one says so.
fn say_once(what: &str, more: &str) {
    static SAID: std::sync::Mutex<(u64, std::collections::BTreeSet<String>)> = std::sync::Mutex::new((0, std::collections::BTreeSet::new()));
    let (mut s, g) = (SAID.lock().unwrap_or_else(|e| e.into_inner()), EDITS.load(Relaxed));
    if s.0 != g { *s = (g, Default::default()); }
    if s.1.insert(what.into()) { say(format!("{what}{more}")); }
}

/// Tests that were built before the last edit: the file that gets the reason if they cannot do without a build.
fn testing() -> Option<&'static Path> { static T: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new(); T.get_or_init(|| std::env::var_os("LIVE_TEST").map(|f| f.into())).as_deref() }
/// Before `main`: is everything that was edited in this crate something for us?
pub fn ready(on: fn(&'static str) -> bool) {
    if std::env::var_os("LIVE_TEST").is_none() { return; }
    let _ = std::panic::catch_unwind(|| { on(""); });
    // Compiled code only knows the lines that it was built from, and tests are often below what was edited.
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let was = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |i| {
            was(i);
            if let Some((f, n)) = i.location().and_then(|l| Some((l.file(), now_at(l.file(), l.line() as usize)?))) { eprintln!("That is {f}:{n} since the last edit."); }
        }));
    });
    // The first test can go on from here.
    let _ = std::panic::catch_unwind(leave);
}
/// Where this line of a file is now, if it is somewhere else than it was.
fn now_at(file: &str, line: usize) -> Option<usize> {
    let (was, now) = { let l = FILES.try_lock().ok()?; let f = l.iter().find(|f| f.edited && f.at.ends_with(file))?; (std::fs::read_to_string(&f.base).ok()?, std::fs::read_to_string(&f.at).ok()?) };
    moved(&was, &now, line).filter(|n| *n != line)
}
fn moved(was: &str, now: &str, line: usize) -> Option<usize> {
    let (a, b): (Vec<&str>, Vec<&str>) = (was.lines().collect(), now.lines().collect());
    let same = a.iter().zip(&b).take_while(|x| x.0 == x.1).count();
    if line <= same { return Some(line); }
    let end = a[same..].iter().rev().zip(b[same..].iter().rev()).take_while(|x| x.0 == x.1).count();
    if line > a.len() - end { return Some(line + b.len() - a.len()); }
    // Between two edits: the only one that reads like this.
    let text = a.get(line - 1)?; let mut l = b.iter().enumerate().filter(|x| x.1 == text); match (l.next(), l.next()) { (Some(x), None) => Some(x.0 + 1), _ => None }
}
#[test] fn lines_after_an_edit() {
    let was = "a\nb\nc\nd\ne\n";
    assert_eq!((1..=5).map(|n| moved(was, "a\nb\nx\ny\nc\nd\ne\n", n)).collect::<Vec<_>>(), [Some(1), Some(2), Some(5), Some(6), Some(7)]);
    assert_eq!((1..=5).map(|n| moved(was, "a\nx\nc\nc2\nd\ny\n", n)).collect::<Vec<_>>(), [Some(1), None, Some(3), Some(5), None]);
    assert_eq!((1..=5).map(|n| moved(was, "a\nd\ne\n", n)).collect::<Vec<_>>(), [Some(1), None, None, Some(2), Some(3)]);
}
/// Every crate does this when one of its functions is called for the first time.
pub fn init(me: &'static Me, s: Setup) {
    crate::wide::RUST.store(s.rust, Relaxed);
    let a: &'static Unit = Box::leak(Box::new(Unit { setup: s, same: Default::default(), hot: Default::default() }));
    let i = { let mut l = APPS.write().unwrap(); l.push(a); l.len() - 1 };
    me.set(i);
    let _in = within(i);
    if std::env::var_os("LIVE").is_some() || std::env::var_os("LIVE_LIST").is_some() || std::env::var_os("LIVE_TRACE").is_some() { GEN.fetch_max(1, Relaxed); }
    // Edits made since the build count too, even if the app was not running. A short
    // program may be over soon, so look before anything runs. Times and sizes are
    // enough for files that nobody touched.
    let (src, base) = (PathBuf::from(a.setup.src), base());
    let l = list(&src);
    let known: HashMap<String, String> = std::fs::read_to_string(base.join("../stamps.txt")).unwrap_or_default().lines().filter_map(|l| l.split_once('\t').map(|x| (x.0.into(), x.1.into()))).collect();
    let seen: Vec<(PathBuf, Option<Stamp>)> = l.into_iter().map(|f| { let s = stamp(&f); (f, s) }).collect();
    let same = |(f, s): &(PathBuf, Option<Stamp>)| { let r = f.strip_prefix(&src).unwrap(); known.get(&*r.to_string_lossy()).is_some_and(|k| crate::untouched(k, f, *s)) };
    let edited = !seen.iter().all(same);
    if edited { GEN.fetch_add(1, Relaxed); }
    // Nothing changes any more while tests run, so there is nothing to do for this crate.
    if testing().is_some() && !edited { a.same.store(true, Release); }
    FILES.lock().unwrap().extend(seen.into_iter().map(|x| { let old = same(&x); Source { base: base.join(x.0.strip_prefix(&src).unwrap()), at: x.0, stamp: x.1, edited: !old } }));
    if i > 0 || testing().is_some() { return; }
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
fn provided(g: &Reg) -> std::collections::HashSet<String> { g.locals.values().flat_map(|l| l.0).filter(|n| n.starts_with("site!")).chain(g.statics.keys()).chain(g.consts.keys()).map(|s| s.to_string()).chain(g.consts.keys().map(|k| format!("={k}"))).chain(g.fields.values().flatten().flat_map(|f| std::iter::once(f.0.to_string()).chain((!f.3.prim && !f.3.copy).then(|| format!("&mut {}", f.0))))).collect() }
/// Macros of the project that rustc did not take the way we write them out.
fn not_out(base: &Path) -> std::collections::HashSet<String> { std::fs::read_to_string(base.join("../macros.txt")).unwrap_or_default().lines().map(String::from).collect() }
/// All macros of this crate, as they are now.
fn start() -> Live {
    let s = &app().setup;
    let (base, reg) = (base(), reg());
    let mut p = Prog::new();
    p.book = crate::sure::Book::read(&base.join("../sites.txt")).map(Rc::new);
    p.provided = provided(&reg);
    p.cfgs = crate::cfgs::Cfgs::read(&std::fs::read_to_string(base.join("../cfg.txt")).unwrap_or_default(), Some(s.test));
    let mut text = HashMap::new();
    let mut l = vec![];
    let other = crate::of_others(&base);
    for f in list(&base) {
        let rel = f.strip_prefix(&base).unwrap();
        if other.contains(&f) { continue; }
        let m = module(&base, &f);
        p.dirs.insert(m.clone(), Path::new(s.src).join(rel).parent().unwrap().into());
        let t = std::fs::read_to_string(&f).unwrap_or_default();
        if let Ok(mut x) = crate::hand::read(crate::without_tests(&t)) { p.scan(&m, &mut x); l.push((m, x, Path::new(s.src).join(rel))); }
        text.insert(Path::new(s.src).join(rel), t);
    }
    let mut macros = Macros::known(&std::fs::read_to_string(base.join("../own.macros")).unwrap_or_default(), not_out(&base)); let theirs = s.kin.iter().flat_map(|k| macros.import(k, &std::fs::read_to_string(crates().join("kin").join(format!("{k}.macros"))).unwrap_or_default())).collect();
    for k in s.kin { p.kin(k, &std::fs::read_to_string(crates().join("kin").join(format!("{k}.rs"))).unwrap_or_default()); }
    for (m, x, f) in l { p.file = Rc::new(f); p.load(&m, x); }
    crate::hand::done(); p.finish(); p.stale.clear();
    crate::value::FREE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).extend(p.types.iter().filter(|t| match &t.src { Some(syn::Item::Struct(s)) => s.generics.lifetimes().next().is_none(), Some(syn::Item::Enum(s)) => s.generics.lifetimes().next().is_none(), _ => false }).map(|t| t.key.trim_start_matches("lib::").trim_start_matches("main::").to_string()));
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
    // LIVE=only:some::function pretends that this one was edited, or these: `only:one,two`.
    if let Some(k) = std::env::var("LIVE").ok().and_then(|v| v.strip_prefix("only:").map(String::from)) {
        for k in k.split(',').map(String::from) { let k = if s.name.is_empty() { k } else { p.fns.iter().map(|f| f.key.clone()).find(|x| full(x) == k).unwrap_or_default() };
        if let Some(&i) = p.fnames.get(&k) { match check(&p, i as usize, &reg) { Ok(()) => p.fns[i as usize].live.set(true), Err(e) => { eprintln!("[live] {k}: refused: {e}"); if let Some(f) = std::env::var_os("LIVE_ERRORS") { let _ = std::fs::write(f, format!("refused: {e}")); } std::process::exit(9); } } }
        }
    }
    if std::env::var_os("LIVE_LIST").is_some() { let mut l: Vec<_> = reg.entries.iter().collect(); l.sort(); for k in l { println!("{}", full(k)); } if s.name.is_empty() { std::process::exit(0); } }
    let root = PathBuf::from(s.src);
    begins();
    Live { other: other.iter().map(|f| root.join(f.strip_prefix(&base).unwrap())).collect(), gen: 0, edit: u64::MAX, last: vec![], list: list(&root), root, prog: std::mem::ManuallyDrop::new(Rc::new(p)), seen: HashMap::new(), text, macros, theirs, broken: BTreeMap::new() }
}
fn sync(l: &mut Live) {
    let g = GEN.load(Relaxed);
    if g == l.gen { return; }
    // Still running on the old code? Then the next call picks the edit up.
    let Some(p) = Rc::get_mut(&mut l.prog) else { return };
    l.gen = g;
    if let Some(t) = held(g) { return rebuild(&format!("type {t} changed")); }
    let t = std::time::Instant::now();
    let mut away = vec![];
    // Nobody has touched these since the build.
    let still: HashMap<PathBuf, Option<Stamp>> = if l.seen.is_empty() { FILES.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|f| !f.edited).map(|f| (f.at.clone(), f.stamp)).collect() } else { Default::default() };
    let mut new = vec![];
    for f in &l.list { let Some(s) = stamp(f) else { continue }; if l.seen.insert(f.clone(), s) != Some(s) && still.get(f) != Some(&Some(s)) { new.push(f.clone()); } }
    // Another macro is another text for everybody who uses it.
    let was: Vec<(String, String, String)> = l.macros.says().into_iter().map(|x| (x.0.into(), x.1.into(), x.2.into())).collect();
    for f in &new { let t = std::fs::read_to_string(f).unwrap_or_default(); if !t.is_empty() && (t.contains("macro_rules!") || was.iter().any(|w| w.0 == Macros::file(&l.root, f))) { l.macros.read(&Macros::file(&l.root, f), &t); } }
    for (k, f, s) in &mut l.theirs { let now = stamp(f).map_or(String::new(), crate::stamp_text); if now != *s && !now.is_empty() { *s = now; l.macros.read_of(Some(k), &f.to_string_lossy(), &std::fs::read_to_string(&*f).unwrap_or_default()); } }
    let other: Vec<String> = if l.macros.is_empty() && was.is_empty() { vec![] } else { let now = l.macros.says(); let old: Vec<_> = was.iter().map(|x| (x.0.as_str(), x.1.as_str(), x.2.as_str())).collect(); now.iter().filter(|x| !old.contains(x)).chain(old.iter().filter(|x| !now.contains(x))).map(|x| x.1.to_string()).collect() };
    if !other.is_empty() { new = l.list.clone(); }
    for f in &new {
        // The program next to the library has no code in here.
        if l.other.contains(f) { if std::fs::read(f).ok() != std::fs::read(base().join(f.strip_prefix(&l.root).unwrap())).ok() { away.push(format!("{} changed, which is not part of the library", f.strip_prefix(&l.root).unwrap().display())); } continue; }
        // Only touched, or back to what we have.
        let new = std::fs::read_to_string(f).unwrap_or_default();
        if new.is_empty() { l.seen.remove(f); continue; }
        let new = l.macros.write_out(&Macros::file(&l.root, f), &new).map_or(new, |x| x.0);
        if l.text.get(f) == Some(&new) && l.broken.remove(f).is_none() { continue; }
        let parsed = crate::said(f, crate::hand::read(crate::without_tests(&new)));
        l.text.insert(f.clone(), new);
        match parsed { Ok(t) => { l.broken.remove(f); p.file = Rc::new(f.clone()); p.load(&module(&l.root, f), t) } Err(_) if syn::parse_file(&std::fs::read_to_string(base().join(f.strip_prefix(&l.root).unwrap_or(f))).unwrap_or_default()).is_err() => {} Err(e) => { say_once(&format!("syntax error, keeping the previous version: {e}"), ""); l.broken.insert(f.clone(), e); } }
    }
    crate::hand::done();
    // It is still a macro where it is used, in a test, say. That is compiled code.
    if !other.is_empty() { let left = l.macros.left(l.text.iter().map(|(f, t)| (Macros::file(&l.root, f), t.as_str()))); for m in other { let s = format!("the macro {m} changed"); if left.contains(&m) && !away.contains(&s) { away.push(s); } } }
    let mut why = away;
    let mut changed = p.finish();
    // Nothing new here, maybe in another crate? Then there is nothing new to say.
    let edit = EDITS.load(Relaxed);
    let old = changed.is_empty() && l.edit != edit;
    if changed.is_empty() { changed = std::mem::take(&mut l.last); } else { l.edit = edit; }
    let say_once = |a: &str, b: &str| if !old { say_once(a, b) };
    let runs = |k: &str| if let Some(f) = testing() { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(f.with_extension("ran")) { let _ = f.write_all(format!("{}\n", full(k)).as_bytes()); } };
    // A compiled new version has copies of what was added around it, maybe of this.
    if !changed.is_empty() { for f in p.fns.iter().filter(|f| f.over.get()) { if !changed.contains(&f.key) { changed.push(f.key.clone()); } } }
    l.last = changed.clone();
    // Calls that no compiled code makes yet can be added to the running app. With them
    // we ask for the function itself in its new version, in case that is not enough.
    let (had, g) = (COUNT.load(Acquire), reg());
    let hard: Vec<(&str, String)> = changed.iter().filter_map(|k| Some((k.as_str(), over(p, *p.fnames.get(k)? as usize, &g, &l.text).err()?))).filter(|x| !x.1.is_empty()).collect();
    // Another function takes something else now: the app has to be built again, and who calls that function would not compile before.
    let sure = !why.is_empty() || changed.iter().filter_map(|k| p.fnames.get(k)).map(|i| &p.fns[*i as usize]).any(|f| f.built.as_ref().map_or(false, |b| b.0 != f.sig || *b.1 != *f.body && !g.entries.contains(&*f.key)));
    if !hard.is_empty() && !sure && l.broken.is_empty() && p.stale.is_empty() && patch(&hard.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("; "), had, &hard.iter().map(|x| x.0).collect::<Vec<_>>(), || {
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
        // For tests: what is not certain waits, as it does with a compiler at hand.
        let r = r.and_then(|_| match std::env::var_os("LIVE_SURE").and_then(|_| doubtful(p, i as usize, &reg)) { Some(w) => Err(format!("does something new: {w}")), None => Ok(()) });
        match r { Ok(()) => { f.live.set(true); runs(&k); if let Some(o) = std::env::var_os("LIVE_UNSURE") { use std::io::Write; if let (Some(w), Ok(mut o)) = (doubtful(p, i as usize, &reg), std::fs::OpenOptions::new().append(true).create(true).open(o)) { let _ = writeln!(o, "{}: {w}", full(&k)); } } say_once(&format!("{}: updated", full(&k)), &format!(" in {:.1} ms", t.elapsed().as_secs_f64() * 1e3)); } // Only edited code can call what is new. Whoever does has the same problem.
            Err(e) => { f.live.set(false); if f.built.is_some() { why.push(format!("{}: {e}", full(&k))); } } }
    }
    for s in p.stale.drain(..) { why.push(if s.starts_with("static ") { format!("{s} changed") } else { format!("type {s} changed") }); }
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
/// Why this edit, which could be tried, may take a compiler after all.
fn doubtful(p: &Prog, i: usize, g: &Reg) -> Option<String> { doubtful_in(p, i, g, &mut vec![]) }
fn doubtful_in(p: &Prog, i: usize, g: &Reg, seen: &mut Vec<usize>) -> Option<String> {
    if seen.contains(&i) { return None; } seen.push(i);
    let k = crate::sure::known(p, &p.fns[i]); if let Some(w) = k.unsure.first() { return Some(w.clone()); }
    for (f, a) in &k.asks {
        // There is a compiled version for just these types. For others it runs interpreted, and that has to work as well.
        let f = *f as usize; let key = &*p.fns[f].key;
        if g.gens.get(key).is_some_and(|l| l.iter().any(|s| s.full != "!" && crate::sure::alike_all(a, s.args))) { continue; }
        if p.fns[f].native.get().is_some() { continue; }
        // `self.skip(f)`, with an `f` from who calls this: a compiled closure, maybe, and only compiled code can call that.
        let (mine, calls) = (crate::prog::type_params(&p.fns[i]), |t: &syn::Type| { let t = if let syn::Type::Reference(r) = t { &*r.elem } else { t }; match t { syn::Type::Path(q) => q.path.get_ident().is_some_and(|n| crate::prog::bounds(&p.fns[f]).iter().any(|b| *n == b.0 && b.1.iter().any(|b| matches!(&**b, "Fn" | "FnMut" | "FnOnce")))), syn::Type::ImplTrait(t) => crate::prog::idents(quote::ToTokens::to_token_stream(t)).iter().any(|n| matches!(&**n, "Fn" | "FnMut" | "FnOnce")), _ => false } });
        if p.fns[f].sig.inputs.iter().zip(a).any(|(t, a)| { let a = crate::sure::behind_text(a); (a.starts_with("impl") || mine.iter().any(|m| m == a)) && matches!(t, syn::FnArg::Typed(t) if calls(&t.ty)) }) { return Some(format!("hands on to {key} what only its own caller knows")); }
        if let Err(e) = check_for(p, f, g, &mut vec![(i, true)], Sight::default()) { return Some(format!("calls {key}, maybe for a type that it was not compiled for: {e}")); }
        if p.book.as_ref().is_some_and(|b| b.facts(key).sites().any(|s| s.kind == '?' && matches!(crate::sure::last(&s.path), "write_fmt" | "write_str" | "write_char"))) { return Some(format!("calls {key}, which writes into something of a type that only its caller knows")); }
    }
    // Functions in this one, which are never compiled for themselves.
    let Some(b) = &p.book else { return None }; let mut l = vec![];
    walk(&lower_fn(p, &p.fns[i]).body, &mut |n| if let N::Call(f, ..) = n { let f = *f as usize; if p.fns[f].native.get().is_none() && !b.has(&p.fns[f].key) && !l.contains(&f) { l.push(f); } });
    l.into_iter().find_map(|f| doubtful_in(p, f, g, seen).map(|w| format!("calls {}: {w}", p.fns[f].key)))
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
    if g.stuck.iter().any(|x| x.0 == f.key && x.1 == v) { return Err("uses a call that needs a new type".into()); }
    check(p, i, g)?;
    // It could be tried. But with a compiler at hand, what is not certain can wait for it.
    if std::env::var_os("LIVE_PATCH").is_some() || testing().is_some() { if let Some(w) = doubtful(p, i, g) { return Err(format!("does something new: {w}")); } }
    Ok(None)
}
/// The source as it was built.
fn crates() -> PathBuf { std::env::var_os("LIVE_BASE").map_or_else(|| PathBuf::from(app().setup.base), PathBuf::from) }
fn base() -> PathBuf { crates().join(app().setup.at).join("src") }
/// The program as of now.
pub fn current() -> Rc<Prog> { if LIVE.with(|l| l.try_borrow().map_or(false, |l| l.is_empty())) { enter(); } LIVE.with(|l| match l.try_borrow_mut() { Ok(mut l) => { let l = mine(&mut l); if l.as_ref().map_or(false, |l| l.gen == GEN.load(Relaxed)) || room() { let l = l.get_or_insert_with(start); sync(l); Rc::clone(&l.prog) } else { /* It is read here, and that takes more than a thread may have. */ roomy(|| { let l = l.get_or_insert_with(start); sync(l); Rc::clone(&l.prog) }).expect("stack overflow") } } Err(_) => panic!("rustlive is still loading") }) }
/// Asked by every compiled function on entry. Costs one atomic load until something is edited.
#[inline]
pub fn live(me: &'static Me, key: &'static str) -> bool { GEN.load(Relaxed) != 0 && is_live(me, key) }
#[cold]
fn is_live(me: &'static Me, key: &'static str) -> bool {
    let _in = within(me.0.load(Acquire));
    // LIVE_TRACE=file: only write down which functions are called, the first time each.
    static TRACE: std::sync::OnceLock<Option<(PathBuf, std::sync::Mutex<std::collections::HashSet<(usize, &'static str)>>)>> = std::sync::OnceLock::new();
    if let Some((f, seen)) = TRACE.get_or_init(|| std::env::var_os("LIVE_TRACE").map(|f| (f.into(), std::sync::Mutex::default()))) {
        if seen.lock().unwrap().insert((cur(), key)) { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(f) { let _ = f.write_all(format!("{}\n", full(key)).as_bytes()); } }
        return false;
    }
    // What is dropped now had been there before us. It goes the way that it was compiled.
    if OVER.with(|o| o.get()) { return false; }
    let app = app();
    if app.same.load(Acquire) { return false; }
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
pub fn callback<X>(me: &'static Me, f: &Kept, a: impl FnOnce() -> Vec<V>, back: impl FnOnce(V) -> Option<X>) -> X {
    let (mut a, mut back, mut x) = (Some(a), Some(back), None);
    call_back(me, f, &mut || { let _b = lend_to(None); a.take().unwrap()() }, &mut |v| { x = back.take().unwrap()(v); x.is_some() });
    match x { Some(x) => x, None => unreachable!() }
}
#[inline(never)]
fn call_back(me: &'static Me, f: &Kept, a: &mut dyn FnMut() -> Vec<V>, back: &mut dyn FnMut(V) -> bool) {
    let me = me.0.load(Acquire);
    let _in = within(me);
    // The interpreter below us on the stack is waiting for this very call. Without one, the
    // closure was kept until now, and gets its own.
    // There may be several, one in a call of the other: the variables that it changes are those of the one that made it.
    if let Some(i) = ACTIVE.with(|c| { let c = c.borrow(); let l = || c.iter().rev().filter(|x| x.0 == me); l().find(|x| unsafe { (*x.1).id } == f.2).or_else(|| l().next()).map(|x| x.1) }) { if room() { return callback_in(i, f, a, back); } return roomy(|| callback_in(i, f, a, back)).unwrap_or_else(|| panic!("stack overflow")); }
    let mut run = || { let mut i = In::new(f.1.clone(), Rc::new(Auto::default())); i.live = true; callback_in(&mut i, f, a, back) };
    if room() { run() } else { roomy(run).unwrap_or_else(|| panic!("stack overflow")) }
}
thread_local!(/** Closures of ours that are lent as a `&dyn Fn()`. Who made one takes it from here, or it stays. */ static LENT_FNS: RefCell<Vec<Box<dyn std::any::Any>>> = const { RefCell::new(vec![]) });
pub fn lent_fns() -> usize { LENT_FNS.with(|l| l.borrow().len()) }
pub fn lent_since(n: usize) -> Vec<Box<dyn std::any::Any>> { LENT_FNS.with(|l| { let mut l = l.borrow_mut(); if l.len() > n { l.split_off(n) } else { vec![] } }) }
pub fn lent_fn<F: 'static>(f: F) -> &'static F { let b = Box::new(f); let p: *const F = &*b; LENT_FNS.with(|l| l.borrow_mut().push(b)); unsafe { &*p } }
/// A closure that compiled code has, with the program that it belongs to.
pub struct Kept(V, Rc<Prog>, /** Who runs the function that it is in, see `In::id`. */ u64);
impl Kept { pub fn new(v: V) -> Kept { Kept(v, current(), ACTIVE.with(|c| c.borrow().last().map_or(0, |x| unsafe { (*x.1).id }))) } }
fn callback_in(i: *mut In, f: &Kept, a: &mut dyn FnMut() -> Vec<V>, back: &mut dyn FnMut(V) -> bool) {
    let a = a(); let lent: Vec<V> = a.iter().filter(|v| matches!(v, V::Ext(_))).cloned().collect();
    let mut r = called(i, &f.0, a);
    // What it changed is in memory before compiled code looks at it again.
    settle("closure", &lent, Some(&mut r));
    // Who made it is not there any more to do that for what the closure has.
    if unsafe { (*i).id } != f.2 && !ACTIVE.with(|c| c.borrow().iter().any(|x| unsafe { (*x.1).id } == f.2)) { let mut l = vec![]; taken_along(&f.0, &mut l); if let Err(e) = write_all(&l) { finish("closure", Err(e)); } }
    let l = looked(std::slice::from_ref(&r)); let ok = back(r); given(l);
    if !ok { panic!("rustlive: a closure returned a value of the wrong type") }
}
fn looked(a: &[V]) -> Vec<std::rc::Weak<crate::value::Ext>> { a.iter().filter_map(|v| if let V::Ext(x) = v { x.looked() } else { None }).collect() }
fn given(l: Vec<std::rc::Weak<crate::value::Ext>>) { for x in l { if let Some(x) = x.upgrade() { x.gone(); } } }
/// Calls compiled code with these. What it took is not ours any more, with everything in it.
pub(crate) fn give(call: impl FnOnce(Vec<V>) -> Option<V>, a: Vec<V>) -> Option<V> { let l = looked(&a); let r = { let _g = crate::value::Given::new(); at_home(|| call(a)) }; given(l); r }
/// All that is left in it, which may run closures.
pub fn drained(i: &Rc<RefCell<It>>) -> Option<Vec<V>> {
    let n = ACTIVE.with(|c| c.borrow().iter().rev().find(|x| x.0 == cur()).map(|x| x.1))?;
    let mut it = std::mem::replace(&mut *i.borrow_mut(), It::Own(Default::default())); let _at = unsafe { crate::eval::Place::new(n) };
    let r = { let _l = lend_to(None); unsafe { (*n).drain(&mut it) } };
    match r { Ok(l) => { for v in &l { if let V::Ext(x) = v { x.sync(); } } Some(l) } Err(e) => { finish("an iterator", Err(e)); None } }
}
fn called(i: *mut In, f: &V, a: Vec<V>) -> V { let _at = unsafe { crate::eval::Place::new(i) }; let r = { let _l = lend_to(None); unsafe { (*i).call_v(f, a) } }; finish("closure", r) }
pub use crate::stacks::{at_home, room, roomy};
struct Active;
impl Active { fn new(i: &mut In) -> Active { ACTIVE.with(|c| c.borrow_mut().push((cur(), i))); Active } }
impl Drop for Active { fn drop(&mut self) { ACTIVE.with(|c| c.borrow_mut().pop()); } }
#[derive(Default)]
struct Auto { y: Cell<Option<*const Yielder<Option<V>, Fut>>>, last: RefCell<String> }
/// This one cannot be interpreted. The old version runs until there is a new one.
pub fn needs(what: &str) { rebuild(what); }
/// Asks for a rebuild. `rustlive hybrid <dir> run` is waiting for this.
fn rebuild(why: &str) {
    if let Some(f) = testing() { let _ = std::fs::write(f, why); std::process::exit(9); }
    if BROKEN.load(Relaxed) == GEN.load(Relaxed) { return say_once("keeping the previous version", ""); }
    say_once(&format!("needs a rebuild: {why}"), ""); if let Some(f) = std::env::var_os("LIVE_ERRORS") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(f) { let _ = writeln!(f, "{}", why.replace('\n', " ")); } } if let Some(f) = std::env::var_os("LIVE_REBUILD") { let _ = std::fs::write(f, why); WANTED.store(GEN.load(Relaxed), Relaxed); } }
/// For which edit there will be a new version.
static WANTED: AtomicU64 = AtomicU64::new(u64::MAX);
/// The function as it is now, compiled. From now on this thread uses that one.
fn compiled(key: &str, why: &str) -> Option<Native> {
    let p = current(); let f = &p.fns[*p.fnames.get(key)? as usize];
    f.live.set(false);
    // Nobody edited it.
    if f.built.as_ref().map_or(false, |b| b.0 == f.sig && *b.1 == *f.body) { return reg().fns.iter().find(|x| x.0 == key).map(|x| x.1); }
    let v = crate::prog::finger(&f.sig, &f.body, LIVE.with(|l| mine(&mut l.borrow_mut()).as_ref().map_or(0, |l| added(f, &l.text))));
    let there = |g: &Reg| g.over.iter().rev().find(|x| x.0 == key && x.1 == v).map(|x| x.2);
    if f.built.as_ref().map_or(true, |b| b.0 != f.sig) || there(&reg()).is_none() && !patch(why, COUNT.load(Acquire), &[key], || there(&reg()).is_some()) { return None; }
    let n = there(&reg())?; f.native.set(Some(n)); f.over.set(true); f.live.set(true); Some(n)
}
fn finish(key: &str, r: R) -> V { finish_as(key, r, false) }
/// `had`: this call went to the compiled version of the edit, not to the interpreter.
fn finish_as(key: &str, r: R, had: bool) -> V {
    match r {
        Ok(v) => v,
        Err(e) => match *e {
            Ctl::Panic(s) => panic!("{s}"),
            Ctl::Exit(c) => std::process::exit(c),
            Ctl::Unsupported(s) => {
                if had { let p = current(); if let Some(i) = p.fnames.get(key) { let f = &p.fns[*i as usize]; f.live.set(false); /* It was the compiled one already: only a rebuild helps, say for another type behind `impl Trait`. */ f.over.set(false); f.native.set(None); } }
                else if compiled(key, &s).is_some() && current().fnames.get(key).map_or(false, |i| current().fns[*i as usize].over.get()) { panic!("rustlive: {}: not supported: {s}. It is compiled now, try again", full(key)); }
                if LIVE.with(|l| mine(&mut l.borrow_mut()).as_ref().map_or(true, |l| l.gen == GEN.load(Relaxed))) { rebuild(&format!("{}: not supported: {s}", full(key))); }
                panic!("rustlive: {}: not supported: {s}", full(key))
            }
            _ => panic!("rustlive: stray control flow"),
        },
    }
}
/// Memory gets the changes made through `&mut` arguments.
/// What it returns may be in there: `self.l.push(x); self.l.last_mut()`.
fn settle(key: &str, lent: &[V], r: Option<&mut V>) {
    let failed = r.is_none();
    if aliased() && !failed { settle_aliases(&[]); }
    let done: Vec<bool> = lent.iter().map(|v| if let V::Ext(x) = v { filled(x) } else { true }).collect();
    if let Some(r) = r { if went_any() { *r = here_in(std::mem::replace(r, V::Unit)); } }
    for (v, done) in lent.iter().zip(done) { if let V::Ext(x) = v { x.forget(); if !done && !failed { finish(key, un(format!("writing a changed {} back{}", x.vt.rust(), missed()))); } } }
    went_by();
}
/// Writes it back.
fn filled(x: &crate::value::Ext) -> bool { let ok = crate::value::filling(|| x.flush().is_some()); if !ok { crate::value::not_back(x); } ok }
/// The same for what goes on when the call is over: memory gets what was changed since the last time.
fn write_all(l: &[V]) -> R<()> { for v in l { if let V::Ext(x) = v { if !filled(x) { return un(format!("writing a changed {} back{}", x.vt.rust(), missed())); } } } Ok(()) }
/// What a closure took with it.
fn taken_along(f: &V, l: &mut Vec<V>) { if let V::Clo(c) = f { if let Some(e) = &c.env { for v in e.borrow().iter() { match v { V::Ext(x) if !x.shared => l.push(v.clone()), V::Clo(_) => taken_along(v, l), _ => {} } } } } }
/// The interpreter's result does not convert to what compiled code expects.
fn wrong(key: &str) -> ! { wrong_as(key, false) }
fn wrong_as(key: &str, had: bool) -> ! { finish_as(key, un(format!("the value it returned has an unexpected type{}", missed())), had); unreachable!() }
/// What a value is, as long as we have it. Only for messages, so it has to cost nothing.
fn seen_as(v: &V) -> impl Fn() -> &'static str { let (k, t) = match v { V::Ext(x) => ("", Some(x.vt.ty)), V::D(d) => (match d.tid { OPTION => "an Option", RESULT => "a Result", ERROR => "an error", _ => "a value" }, None), V::It(_) => ("an iterator", None), V::Clo(_) | V::FnP(_) => ("a function", None), V::Str(_) | V::S(_) => ("text", None), V::A(_) => ("a list", None), _ => ("a value", None) }; move || t.map_or(k, |t| t()) }
thread_local!(static KNOWN: RefCell<HashMap<(usize, &'static str), V>> = RefCell::default());
/// For a function that was compiled alone: that of the app.
pub fn static_of<X>(id: &'static str) -> &'static X {
    let v = KNOWN.with(|k| { let k = k.borrow(); let mut l = k.iter().filter(|x| x.0.1 == id); l.clone().find(|x| x.0.0 == cur()).or_else(|| l.next()).map(|x| x.1.clone()) });
    match v { Some(V::Ext(x)) if x.is::<X>() && !x.addr().is_null() => unsafe { &*(x.addr() as *const X) }, _ => panic!("rustlive: {id} was not found") }
}
/// It lives as long as the program does.
pub fn inner_static(me: &'static Me, id: &'static str, v: impl FnOnce() -> V) { let me = me.0.load(Acquire); let _in = within(me); if !KNOWN.with(|k| k.borrow().contains_key(&(me, id))) { let v = { let _l = lend_to(None); v() }; KNOWN.with(|k| k.borrow_mut().insert((me, id), v)); } }
fn ran() { if let Some(f) = std::env::var_os("LIVE_RAN") { let _ = std::fs::write(f, ""); } }
/// A compiled function starts here if there is something to interpret: first the
/// arguments are collected, then `end` runs it. For everybody the same code.
pub fn begin(me: &'static Me, key: &'static str) -> Entry { let w = within(me.0.load(Acquire)); ran(); missed(); Entry { args: vec![], had: false, lazy: false, a: None, run: None, key, lent: Some(lend_to(None)), local: if LOCALS.with(|l| l.borrow().is_empty()) { None } else { Some(Local::new(None)) }, _in: w } }
pub struct Entry { args: Vec<V>, had: bool, lazy: bool, /** What it was given, to start over with. */ a: Option<Vec<V>>, run: Option<crate::again::Try>, key: &'static str, lent: Option<Lent>, local: Option<Local>, _in: Within }
thread_local! {
    /// Wrappers of the generic functions that are being interpreted: those for the `T` at hand.
    static LOCALS: RefCell<Vec<Option<Rc<Reg>>>> = const { RefCell::new(vec![]) };
    static MADE: RefCell<HashMap<usize, Rc<Reg>>> = RefCell::default();
}
pub(crate) fn local() -> Option<Rc<Reg>> { LOCALS.with(|l| l.borrow().last().cloned().flatten()) }
/// Once for every `T`.
fn made_by(f: fn(&mut Reg)) -> Rc<Reg> { MADE.with(|m| m.borrow().get(&(f as usize)).cloned()).unwrap_or_else(|| { let mut r = Reg::default(); f(&mut r); let r = Rc::new(r); MADE.with(|m| m.borrow_mut().insert(f as usize, r.clone())); r }) }
/// While this is alive, they are the ones in use.
struct Local;
impl Local {
    fn new(r: Option<Rc<Reg>>) -> Local { LOCALS.with(|l| l.borrow_mut().push(r)); Local }
}
impl Drop for Local { fn drop(&mut self) { LOCALS.with(|l| l.borrow_mut().pop()); } }
impl Entry {
    /// For a generic function: what it calls that has to do with its `T`.
    pub fn with(mut self, f: fn(&mut Reg)) -> Entry {
        let r = made_by(f);
        self.local = None; self.local = Some(Local::new(Some(r))); self
    }
    /// The same for a result that is an iterator: it goes on when this call is over.
    pub fn end_iter<X>(mut self, from: fn(V) -> Option<X>) -> Lazy<X> { self.lazy = true; let a = std::mem::take(&mut self.args); let v = self.run(a); match Lazy::of(self.key, v, from, std::mem::take(&mut self.args)) { Some(x) => x, None => wrong(self.key) } }
    /// One argument more.
    #[inline(never)] pub fn give(&mut self, v: V) { self.args.push(v) }
pub fn done<X>(self) -> X { let x: Option<X> = crate::made!(|p| { self.end_in(&mut |v| make_at(p, v, crate::of::table::<X>())); true }); match x { Some(x) => x, None => unreachable!() } }
    pub fn end<X>(self, back: impl Fn(V) -> Option<X>) -> X { let mut x = None; self.end_in( &mut |v| { x = back(v); x.is_some() }); match x { Some(x) => x, None => unreachable!() } }
    #[inline(never)]
    fn end_in(mut self, back: &mut dyn FnMut(V) -> bool) {
        let a = std::mem::take(&mut self.args); let v = self.run(a); let was = seen_as(&v); if back(v) { return; }
        note_was(was()); let why = format!("the value it returned has an unexpected type{}", missed());
        if let Some(v) = self.over(&why) { if back(v) { return; } }
        finish_as(self.key, un(why), self.had); unreachable!()
    }
    /// From the start, as compiled code, if nobody could notice that we tried.
    #[cold]
    fn over(&mut self, why: &str) -> Option<V> {
        let (a, run) = (self.a.take()?, self.run.as_ref()?);
        if self.had || self.lazy || !run.clean() || !a.iter().all(intact) { return None; }
        let Some(n) = compiled(self.key, why) else {
            // Without a new version there is still the one from before the edit, until the app is built again.
            let p = current(); let f = &p.fns[*p.fnames.get(self.key)? as usize];
            let old = match local().and_then(|l| l.gens.get(self.key)?.iter().find(|s| s.full != "!" && s.n == a.len() && s.fit(&a)).map(|s| s.call)) { Some(c) => c, None if f.built.as_ref().map_or(false, |b| b.0 == f.sig) => reg().fns.iter().find(|x| x.0 == self.key)?.1, None => return None };
            f.live.set(false); let same = f.built.as_ref().map_or(false, |b| b.0 == f.sig && *b.1 == *f.body);
            self.again(why, if same { "compiled" } else { "as it was before the edit" });
            if !same { rebuild(&format!("{}: not supported: {why}", full(self.key))); }
            self.had = true; self.undo(&a);
            return give(old, a);
        };
        self.again(why, "compiled");
        self.had = true; self.undo(&a);
        give(n, a)
    }
    /// What it changed right in memory is as it was before.
    fn undo(&self, a: &[V]) {
        let Some(r) = self.run.as_ref().filter(|r| r.changed()) else { return };
        let _f = crate::again::Forget::new(); r.undo(); for v in a { if let V::Ext(x) = v { x.close(); } }
    }
    fn again(&self, why: &str, how: &str) {
        say_once(&format!("{}: not supported: {why}. It runs from the start, {how}", full(self.key)), "");
        if let Some(f) = std::env::var_os("LIVE_ERRORS") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(f) { let _ = f.write_all(format!("again: {}: {}\n", full(self.key), why.replace('\n', " ")).as_bytes()); } }
    }
    fn run(&mut self, a: Vec<V>) -> V { if room() { return self.run_in(a); } let a = Cell::new(Some(a)); roomy(|| self.run_in(a.take().unwrap())).unwrap_or_else(|| panic!("stack overflow")) }
    fn run_in(&mut self, a: Vec<V>) -> V {
        self.lent = None;
        let (p, key) = (current(), self.key);
        let id = p.fnames[key];
        self.had = p.fns[id as usize].over.get();
        let mut i = In::new(p, Rc::new(Auto::default())); i.live = true;
        let lent = a.clone();
        let _outer = Outer::new();
        self.a = if !self.had && !self.lazy && a.iter().all(crate::again::keeps) { Some(a.iter().map(crate::again::kept).collect()) } else { None };
        // A map whose keys have their own order cannot be copied here. That says nothing about the function.
        if crate::value::odd().is_some() { self.a = None; }
        self.run = Some(crate::again::Try::new());
        let r = { let _l = lend_to(None); i.direct = true; i.call(id, a) };
        // Something was compared or copied that has its own way to do it, and nobody has looked since.
        let mut r = match (r, crate::value::odd()) { (Ok(_), Some(w)) => un(w), (r, _) => r };
        if let Err(e) = &r { if let Ctl::Unsupported(why) = &**e { if self.a.is_some() && self.run.as_ref().unwrap().clean() {
            // What it has changed so far is only known here.
            { let _f = crate::again::Forget::new(); drop(i); for v in &lent { if let V::Ext(x) = v { x.close(); } } drop(_outer); }
            if let Some(v) = self.over(why) { return v; }
            return finish_as(key, r, self.had);
        } } }
        drop(i);
        if self.lazy && aliased() && r.is_ok() { settle_aliases(&[]); }
        if self.lazy { if r.is_ok() { if let Err(e) = write_all(&lent) { r = Err(e); } self.args = lent.into_iter().filter(|v| matches!(v, V::Ext(x) if !x.shared)).collect(); } } else { settle(key, &lent, r.as_mut().ok()); }
        finish_as(key, r, self.had)
    }
}
/// An iterator of the interpreter, for compiled code that goes through it.
pub struct Lazy<X> { key: &'static str, me: usize, now: RefCell<(In, It)>, from: fn(V) -> Option<X>, on: std::thread::ThreadId, /** The wrappers of the function that made it, for the types that it had. */ regs: Option<Rc<Reg>>, /** What that function was lent. It is changed whenever this goes on, and whoever has it wants to see that. */ lent: Vec<V> }
// Compiled code may ask for an iterator that can move to another thread. It works on this one.
unsafe impl<X> Send for Lazy<X> {}
unsafe impl<X> Sync for Lazy<X> {}
impl<X> Lazy<X> {
    pub fn new(key: &'static str, v: V, from: fn(V) -> Option<X>) -> Option<Lazy<X>> { Self::of(key, v, from, vec![]) }
    fn of(key: &'static str, v: V, from: fn(V) -> Option<X>, lent: Vec<V>) -> Option<Lazy<X>> {
        let mut i = In::new(current(), Rc::new(Auto::default())); i.live = true;
        let it = i.to_it(v, false).ok()?;
        Some(Lazy { key, me: cur(), now: RefCell::new((i, it)), from, on: std::thread::current().id(), regs: local(), lent })
    }
    fn with<Y>(&self, f: impl FnOnce(&mut In, &mut It) -> R<Y>) -> Y {
        let _in = within(self.me); let _regs = Local::new(self.regs.clone());
        if self.on != std::thread::current().id() { finish(self.key, un("an iterator that moved to another thread")); }
        let mut now = self.now.borrow_mut(); let (i, it) = &mut *now;
        let run = || { let _l = lend_to(None); f(i, it) };
        let r = if room() { run() } else { roomy(run).expect("a stack") };
        let r = r.and_then(|x| write_all(&self.lent).map(|_| x));
        match r { Ok(x) => x, Err(e) => { drop(now); finish(self.key, Err(e)); unreachable!() } }
    }
    /// All that is left, to look at it from the other end.
    fn rest<Y>(&self, f: impl FnOnce(&mut VecDeque<V>) -> Y) -> Y { self.with(|i, it| { if !matches!(it, It::Own(_)) { *it = It::Own(i.drain(it)?.into()); } let It::Own(l) = it else { unreachable!() }; Ok(f(l)) }) }
    fn give(&self, v: Option<V>) -> Option<X> { let v = { let i = &self.now.borrow().0; i.strip(v?) }; let _in = within(self.me); let _regs = Local::new(self.regs.clone()); match (self.from)(v) { Some(x) => Some(x), None => wrong(self.key) } }
}
impl<X> Iterator for Lazy<X> { type Item = X; fn next(&mut self) -> Option<X> { let v = self.with(|i, it| i.next(it)); self.give(v) } fn size_hint(&self) -> (usize, Option<usize>) { self.with(|_, it| Ok(In::hint(it))) } }
impl<X> DoubleEndedIterator for Lazy<X> { fn next_back(&mut self) -> Option<X> { let v = self.rest(|l| l.pop_back()); self.give(v) } }
impl<X> ExactSizeIterator for Lazy<X> { fn len(&self) -> usize { self.rest(|l| l.len()) } }
impl<X> std::iter::FusedIterator for Lazy<X> {}
impl<X> Clone for Lazy<X> { fn clone(&self) -> Self { let n = self.now.borrow(); let mut i = In::new(n.0.p.clone(), n.0.host.clone()); i.live = true; Lazy { key: self.key, me: self.me, now: RefCell::new((i, n.1.dup())), from: self.from, on: self.on, regs: self.regs.clone(), lent: self.lent.clone() } } }
/// What a function returns whose result is `impl Iterator`: what the compiled version makes, or ours.
#[derive(Clone)]
pub enum Either<A, B> { A(A), B(B) }
impl<A: Iterator, B: Iterator<Item = A::Item>> Iterator for Either<A, B> {
    type Item = A::Item;
    #[inline] fn next(&mut self) -> Option<A::Item> { match self { Either::A(x) => x.next(), Either::B(x) => x.next() } }
    #[inline] fn size_hint(&self) -> (usize, Option<usize>) { match self { Either::A(x) => x.size_hint(), Either::B(x) => x.size_hint() } }
}
impl<A: DoubleEndedIterator, B: DoubleEndedIterator<Item = A::Item>> DoubleEndedIterator for Either<A, B> { #[inline] fn next_back(&mut self) -> Option<A::Item> { match self { Either::A(x) => x.next_back(), Either::B(x) => x.next_back() } } }
impl<A: ExactSizeIterator, B: ExactSizeIterator<Item = A::Item>> ExactSizeIterator for Either<A, B> { fn len(&self) -> usize { match self { Either::A(x) => x.len(), Either::B(x) => x.len() } } }
impl<A: std::iter::FusedIterator, B: std::iter::FusedIterator<Item = A::Item>> std::iter::FusedIterator for Either<A, B> {}
/// So that a closure may give away what it was given.
#[inline(always)] pub fn once<X>(f: impl FnOnce() -> X) -> X { f() }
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
        let had = p.fns[id as usize].over.get();
        let stack = DefaultStack::new(16 << 20).expect("stack"); let ends = crate::stacks::ends(&stack);
        let mut co = Coroutine::with_stack(stack, move |y: &Yielder<Option<V>, Fut>, _: Option<V>| {
            crate::stacks::home_is(y);
            let mut i = In::new(p, Rc::new(Auto { y: Cell::new(Some(y)), last: RefCell::default() })); i.live = true;
            let lent = a.clone();
            let mut r = i.call(id, a);
            // The new version, compiled: a future like any other.
            if i.p.fns[id as usize].over.get() { if let Ok(V::Ext(x)) = &r { if x.is::<Fut>() { let f = x.take().unwrap(); r = i.host.clone().wait(f); } } }
            settle(key, &lent, r.as_mut().ok());
            r
        });
        let mut input = None;
        let r = loop { let next = { let _in = within(me); let _at = crate::stacks::Resumed::new(ends); co.resume(input) }; match next { CoroutineResult::Yield(f) => input = f.await, CoroutineResult::Return(r) => break r } };
        let _in = within(me);
        back(finish_as(key, r, had)).unwrap_or_else(|| wrong_as(key, had))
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
            if let Some(stay) = STAY.get() {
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
        let y = unsafe { &*y }; let r = y.suspend(f); crate::stacks::home_is(y);
        r.map_or_else(|| un(format!("passing these values to compiled code: {}", self.last.borrow())), Ok)
    }
    fn part(&self, of: &Ext, name: &str) -> Option<V> { reg().fields.get(name)?.iter().find_map(|f| of.part(f.1, f.2, f.3)) }
    fn put(&self, of: &Ext, name: &str, v: V) -> Option<bool> { let g = reg(); let (f, p) = g.fields.get(name)?.iter().find_map(|f| Some((f, of.find_as(f.1)?)))?; crate::again::did(); Some(!of.shared && unsafe { replace_at((p as *mut u8).add(f.2) as *mut (), v, f.3) }) }
    fn note(&self, s: &str) { *self.last.borrow_mut() = s.into(); }
    fn give(&self, i: &mut In, f: Native, a: Vec<V>) -> Option<V> { let _on = Active::new(i); give(f, a) }
    fn pauses(&self) -> bool { self.y.get().is_some() }
    fn undo(&self, id: &str, v: V) -> Option<Vec<V>> { let f = *reg().undo.get(id)?; f(v) }
    fn instance(&self, me: &mut In, id: u32, key: &str, a: &[V], which: Option<&str>) -> Option<R> {
        // It may call a closure that it is given.
        let _on = Active::new(me);
        // What we made ourselves does not say what its `T` is.
        fn unclear(v: &V, p: &Prog, deep: u32) -> bool {
            match v {
                V::D(d) => p.types.get(d.tid as usize).map_or(false, |t| match &t.src { Some(syn::Item::Struct(s)) => s.generics.type_params().next().is_some(), Some(syn::Item::Enum(s)) => s.generics.type_params().next().is_some(), _ => false }) || deep < 4 && d.f.borrow().iter().any(|v| unclear(v, p, deep + 1)),
                V::A(a) => deep < 4 && (0..3).any(|i| a.v.get(i).map_or(false, |v| unclear(&v, p, deep + 1))),
                V::M(m) => deep < 4 && m.m.borrow().iter().take(3).any(|(_, v)| unclear(v, p, deep + 1)),
                _ => false,
            }
        }
        if !reg().gens.contains_key(key) && !local().map_or(false, |l| l.gens.contains_key(key)) { return None; }
        // But what rustc said about this very call does.
        let which = which.map(crate::sure::version);
        let told = |g: &Reg| which.map_or(false, |w| g.gens.get(key).map_or(false, |l| l.iter().any(|s| s.ret == w)));
        if !told(&reg()) && !local().map_or(false, |l| told(&l)) { let p = current(); if a.iter().any(|v| unclear(v, &p, 0)) { return None; } }
        let find = |g: &Reg| { let l = g.gens.get(key)?;
            let ok = |s: &&Shim| s.n == a.len() && s.fit(a);
            let s = match which {
                Some(w) => l.iter().find(|s| s.ret == w && s.ready(a))?,
                // One that takes a `&T` leaves it where it is. If it should not have, nobody will miss it.
                _ => l.iter().rev().filter(|s| s.full != "!").filter(ok).max_by_key(|s| crate::sure::flat_args(s.args).split(',').filter(|a| a.starts_with('&')).count())?,
            };
            let loud = crate::again::calls_ours(&current(), id, a); let mut b = a.to_vec(); written_back(&mut b); let r = give(s.call, b); if loud && r.is_some() { crate::again::did(); } Some(match r { Some(_) if lost() => un(format!("what the compiled `{key}` changed")), Some(v) => Ok(v), /* We go on in there ourselves. */ None if a.iter().all(intact) => { missed(); return None; } None => un(format!("passing these values to the compiled `{key}`{}", missed())) }) };
        local().and_then(|l| find(&l)).or_else(|| find(&reg()))
    }
    fn may(&self, p: &Prog, id: usize, own: bool) -> Result<(), String> { check_for(p, id, &reg(), &mut vec![], Sight { own, ..Sight::default() }) }
    fn framed(&self, f: &str) -> bool { reg().frames.contains_key(f) || local().map_or(false, |l| l.frames.contains_key(f)) }
    fn frame(&self, f: Option<&str>) -> Option<Box<dyn std::any::Any>> {
        let Some(f) = f else { return if local().is_some() { Some(Box::new(Local::new(None))) } else { None } };
        let f = local().and_then(|l| l.frames.get(f).copied()).or_else(|| reg().frames.get(f).copied())?; Some(Box::new(Local::new(Some(made_by(f)))))
    }
    fn now(&self) -> Option<Rc<dyn std::any::Any>> { local().map(|l| l as Rc<dyn std::any::Any>) }
    fn again(&self, r: &Option<Rc<dyn std::any::Any>>) -> Option<Box<dyn std::any::Any>> {
        let l = r.clone().and_then(|r| r.downcast::<Reg>().ok()); let same = match (&l, &local()) { (Some(a), Some(b)) => Rc::ptr_eq(a, b), (None, None) => true, _ => false };
        if same { None } else { Some(Box::new(Local::new(l))) }
    }
    fn knows(&self, name: &str) -> bool { reg().methods.contains_key(name) || local().map_or(false, |r| r.methods.contains_key(name)) }
    fn missing(&self, what: &str) -> bool {
        let had = REG.with(|r| mine(&mut r.borrow_mut()).as_ref().map_or(0, |r| r.0));
        // rustc looked at this edit already. There is no wrapper that would do.
        if ASKED.load(Acquire) == EDITS.load(Relaxed) && COUNT.load(Acquire) == had { return false; }
        patch(&format!("uses {what}"), had, &[], || true)
    }
    fn call(&self, i: &mut In, path: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        // For this very place, if the wrappers here are those of this function.
        // `Arc::new(f)` of an `F`, and that is a closure of ours: it stays one, as it does where its type is written.
        if let ([V::Clo(_) | V::FnP(_) | V::Ctor(..)], "Box::new" | "Rc::new" | "Arc::new") = (&a[..], last_two(named(path.trim_start_matches(|c| c != '\n').trim_start()).0)) { return Some(Ok(a.remove(0))); }
        let path = match path.strip_prefix('~').and_then(|p| p.split_once('\n')) { Some((w, name)) => { if let Some(l) = local() { if l.statics.contains_key(format!("={w}").as_str()) { if let Some(r) = self.call_in(&l, i, &format!("={w}\n{name}"), a, h) { return Some(r); } } } name } None => path };
        if let Some(l) = local().filter(|_| !crate::sure::plain(h)) { if let Some(r) = self.call_in(&l, i, path, a, h) { return Some(r); } }
        self.call_in(&reg(), i, path, a, h)
    }
    fn bound_for(&self, i: &mut In, name: &str, r: &V) -> bool {
        let Some(l) = local() else { return false }; let Some(s) = l.methods.get(name).and_then(|l| l.first()) else { return false };
        let ok = |v: &V| match s.fits.first() { Some(Fit::Is(t, by_ref)) => fits_at(v, *by_ref, t), Some(Fit::There(t)) => matches!(v, V::Ext(x) if x.leads_to(t.id)), Some(Fit::By(f)) => f(v), _ => true };
        // The same that `method_in` does with it.
        let v = if matches!(r, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) { i.strip(r.clone()) } else { here(r.clone()) };
        ok(&v) || matches!(v, V::Ext(_)) && through(&v).map_or(false, |v| ok(&v))
    }
    fn fits(&self, name: &str, v: &V) -> bool { let one = |r: &Reg| r.methods.get(name).map_or(false, |l| l.iter().any(|s| match s.fits.first() { Some(Fit::Is(t, _) | Fit::There(t)) => matches!(v, V::Ext(x) if x.vt.id == t.id), _ => false })); local().map_or(false, |r| one(&r)) || one(&reg()) }
    fn bound(&self, name: &str) -> bool { local().map_or(false, |r| r.methods.contains_key(name)) }
    fn method_bound(&self, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> { local().and_then(|l| self.method_in(&l, i, r, name, a, h)) }
    fn method(&self, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        if let Some(l) = local().filter(|_| !crate::sure::plain(h)) { if let Some(x) = self.method_in(&l, i, r, name, a, h) { return Some(x); } }
        self.method_in(&reg(), i, r, name, a, h)
    }
    fn convert(&self, t: &str, e: &V) -> Option<V> { let a = [e.clone()]; let (of, all) = t.split_once('<').map_or((t, ""), |x| (x.0, &t[x.0.rfind("::").map_or(0, |i| i + 2)..])); let find = |g: &Reg| { let l: Vec<&Shim> = g.tries.iter().filter(|s| same_path(s.ret, of) && s.fit(&a)).collect(); let s = l.iter().find(|s| s.full == all).or_else(|| l.first().filter(|f| l.iter().all(|s| s.full == f.full)))?; give(s.call, vec![e.clone()]) }; local().and_then(|l| find(&l)).or_else(|| find(&reg())) }
}
/// `& 'static mut & str,usize`: what the first one points to, if it may be changed.
fn changed_by(args: &str) -> Option<&str> { let t = args.strip_prefix('&')?.trim_start(); let t = if t.starts_with('\'') { t.split_once(' ')?.1 } else { t }; t.strip_prefix("mut ") }
impl Auto {
    fn call_in(&self, g: &Reg, i: &mut In, path: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        if a.is_empty() && path.starts_with("static ") { if let Some(v) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0.0 == cur() && x.0.1 == path).map(|x| x.1.clone())) { return Some(Ok(v)); } }
        let (path, full) = named(path);
        let path = last_two(path);
        // Of those only we have something.
        if matches!((path, &a[..]), ("mem::drop" | "drop", [V::It(_) | V::Clo(_) | V::FnP(_) | V::Ctor(..)])) { return Some(Ok(V::Unit)); }
        if a.is_empty() { if let Some(l) = g.consts.get(path) { if let Some(p) = meant(full, l.iter().map(|x| x.0)) { let f = l.iter().find(|x| x.0 == p)?.1; return Some(Ok(at_home(|| f()))); } } }
        if aliased() { settle_aliases(a); }
        moved_in(); if went_any() { for v in a.iter_mut() { *v = here(v.clone()); } }
        let whole = a.clone(); let r = self.call_with(g, i, (path, full), a, &whole, h); if r.is_none() { *a = whole; } r
    }
    /// `whole`: what it is given, as it was.
    fn call_with(&self, g: &Reg, i: &mut In, (path, full): (&str, &str), a: &mut Vec<V>, whole: &[V], h: Option<&syn::Type>) -> Option<R> {
        let mut back = vec![]; for v in a.iter_mut() { *v = i.lend(here(v.clone()), &mut back); }
        if path == "anyhow!" { match look(a[0].clone()) { V::Str(_) | V::S(_) if g.statics.get(path).map_or(false, |l| l.iter().any(|s| s.args == ":: std :: string :: String")) => a[0] = string(str_arg(&a[0])?.to_string()), V::Str(_) | V::S(_) => return Some(Ok(error(str_arg(&a[0])?, "Error", V::Unit))), V::D(d) if d.tid == ERROR => return Some(Ok(V::D(d))), _ => {} } }
        let l = g.statics.get(path)?;
        let p = if path.starts_with('=') { named(l.first()?.name).1 } else { meant(full, l.iter().map(|s| named(s.name).1))? };
        let s = if path.starts_with('=') { let one = std::slice::from_ref(l.first()?); pick_through(a, |a| one.first().filter(|s| s.ready(a))) } else { pick_through(a, |a| pick_of(path, l, a, h, |s| named(s.name).1 == p)) }.or_else(|| { *a = whole.to_vec(); pick_of(path, l, a, h, |s| named(s.name).1 == p) })?;
        let loud = { let n = named(s.name); crate::again::calls(if n.1.is_empty() { n.0 } else { n.1 }, s.args, a) };
        let r = { let _on = Active::new(i); let mut a = std::mem::take(a); written_back(&mut a); give(s.call, a) }; if loud && r.is_some() { crate::again::did(); } if let Some(r) = &r { if let Err(e) = i.back(back, r) { return Some(Err(e)); } }
        Some(match r { Some(_) if lost() => un(format!("what {path} changed")), Some(v) => Ok(v), None => un(format!("these arguments for {path}{}", missed())) })
    }
    fn method_in(&self, g: &Reg, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        let l = g.methods.get(name)?;
        let given = |i: &In, back: &mut Vec<(V, V)>| -> Vec<V> { let me = if matches!(r, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) { i.strip(r.clone()) } else { here(r.clone()) }; std::iter::once(me).chain(a.iter().map(|v| i.lend(here(v.clone()), back))).collect() };
        let find = |all: &mut Vec<V>| if name.starts_with('=') { let one = std::slice::from_ref(l.first()?); pick_through(all, |a| one.first().filter(|s| s.ready(a))) } else { pick_through(all, |a| pick(name, l, a, h)) };
        // Without a wrapper for this one it is done by us, with what was evaluated already: nothing may go anywhere then.
        if aliased() || crate::value::puts_in() { find(&mut given(i, &mut vec![]))?; }
        moved_in(); let mut back = vec![]; let mut all = given(i, &mut back);
        if aliased() { settle_aliases(&all); }
        let s = find(&mut all)?;
        *self.last.borrow_mut() = format!(".{name}({})", s.args);
        // A number, or a `&str`, that is in a variable of ours: `n.eat()` changes it there.
        let (was, mut own, mut rest, mut lent) = (all[0].clone(), vec![], None, false);
        if crate::value::placed(r) { if let Some(t) = changed_by(s.args) {
            if t.starts_with('&') && t.contains('[') { if let V::A(l) = i.strip(r.clone()) { let c = arr(l.v.borrow().clone()); all[0] = c.clone(); rest = Some(c); } } else { all[0] = i.lend(here(r.clone()), &mut own); lent = true; }
        } }
        let loud = crate::again::calls(s.name, s.args, &all);
        let mut had = if !lent { None } else { let mut l = all.clone(); l[0] = was; Some(l) };
        let mut r_ = { let _on = Active::new(i); written_back(&mut all); give(s.call, all) };
        if let (None, Some(mut l)) = (&r_, had.take()) { if l.iter().all(intact) { own.clear(); let _on = Active::new(i); written_back(&mut l); r_ = give(s.call, l); } }
        if let Some(got) = &r_ { if let Err(e) = i.back(own, got) { return Some(Err(e)); } if let Some(c) = rest { if let Err(e) = i.write(r, c) { return Some(Err(e)); } } }
        let r = r_; if loud && r.is_some() { crate::again::did(); } if let Some(r) = &r { if let Err(e) = i.back(back, r) { return Some(Err(e)); } }
        Some(match r { Some(_) if lost() => un(format!("what .{}() changed", s.name)), Some(v) => Ok(v), None => un(format!("these arguments for .{}(){}", s.name, missed())) })
    }
}

// ---- can this function be interpreted? ----

/// For people.
pub fn said(p: &str) -> &str { let (n, f) = named(p); if f.is_empty() { n } else { f.rsplit('\n').next().unwrap() } }
/// What it is called, if the wrapper for this very place is not here: see `Site::exact`.
fn by_name(p: &str) -> &str { p.strip_prefix('~').and_then(|p| p.split_once('\n')).map_or(p, |p| p.1) }
/// Do we have a wrapper for this?
fn has(path: &str, g: &Reg) -> bool {
    let (n, full) = named(path); let n = last_two(n);
    n == "anyhow!" || g.known.contains(path) || g.statics.get(n).map_or(false, |l| meant(full, l.iter().map(|s| named(s.name).1)).is_some()) || g.consts.get(n).map_or(false, |l| meant(full, l.iter().map(|x| x.0)).is_some())
}

/// Looks at everything the function does before running any of it, so an edit
/// that needs new compiled code asks for a rebuild instead of failing halfway.
const NEW: &str = ", which no compiled code calls yet";
fn check(p: &Prog, id: usize, g: &Reg) -> Result<(), String> {
    if lends_plain(&p.fns[id].sig) { return Err("gives a `&mut` to a plain value, which the interpreter has no address for".into()); }
    check_in(p, id, g, &mut vec![]) }
fn lends_plain(s: &syn::Signature) -> bool {
    struct L(bool, bool);
    impl<'a> syn::visit::Visit<'a> for L { fn visit_type_reference(&mut self, r: &'a syn::TypeReference) { let n = ty_name(&r.elem); self.0 |= r.mutability.is_some() && matches!(&*r.elem, syn::Type::Path(_)) && (crate::value::int(&n) || matches!(n.as_str(), "bool" | "char" | "f64" | "f32") || n == "String" && !self.1); syn::visit::visit_type_reference(self, r); } }
    // A text inside of something is a copy here. One that came as a `&mut` itself is where it was.
    let mut given = s.inputs.iter().map(|a| match a { syn::FnArg::Receiver(_) => false, syn::FnArg::Typed(t) => matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_some() && ty_name(&r.elem) == "String") || !matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_some()) });
    let mut l = L(false, given.all(|g| g) && !s.inputs.is_empty()); syn::visit::Visit::visit_return_type(&mut l, &s.output); l.0
}
/// Everything of ours that `x.name()` may mean.
fn all_named(p: &Prog, name: &str) -> Vec<usize> {
    ALL.with(|a| { let mut a = a.borrow_mut(); let now = (p as *const Prog as usize, p.fns.len());
        if a.0 != now { let mut m: HashMap<String, Vec<usize>> = HashMap::new(); for (i, f) in p.fns.iter().enumerate() { let k = f.key.rsplit("::").next().unwrap().split(['@', '#']).next().unwrap(); if matches!(f.sig.inputs.first(), Some(syn::FnArg::Receiver(_))) { m.entry(k.to_string()).or_default().push(i); } } *a = (now, m); }
        a.1.get(name).cloned().unwrap_or_default() })
}
/// `ours`: whatever its type parameters stand for is of a type of ours, whose methods we have. `own`: it has the wrappers
/// for its types. `given`: the functions that it gets are closures of ours.
#[derive(Clone, Copy, Default)]
struct Sight { ours: bool, own: bool, given: bool }
type Seen = Vec<(usize, bool)>;
fn met(seen: &Seen, id: usize, own: bool) -> bool { seen.iter().any(|s| s.0 == id && (s.1 == own || !s.1)) }
fn check_in(p: &Prog, id: usize, g: &Reg, seen: &mut Seen) -> Result<(), String> { let own = seen.is_empty(); check_for(p, id, g, seen, Sight { own, given: !own, ..Sight::default() }) }
/// `ours`: whatever its type parameters stand for here is of a type of ours, whose methods we have.
/// Our maps are in the order of what is in the keys.
fn odd_keys(p: &Prog, t: &syn::Type) -> Result<(), String> {
    struct Keys<'a>(&'a Prog, Option<String>); impl<'a> syn::visit::Visit<'a> for Keys<'_> { fn visit_type(&mut self, t: &'a syn::Type) { if matches!(ty_name(t).as_str(), "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet") { struct In<'a>(&'a Prog, Option<String>); impl<'a> syn::visit::Visit<'a> for In<'_> { fn visit_type(&mut self, t: &'a syn::Type) { if let Some(k) = self.0.said(t) { if self.0.way(k, crate::prog::EQ) { self.1 = Some(self.0.types[k as usize].key.clone()); } } syn::visit::visit_type(self, t); } } if let Some(k) = crate::prog::generic(t, 0) { let mut i = In(self.0, None); syn::visit::Visit::visit_type(&mut i, k); if i.1.is_some() { self.1 = i.1; } } }
        if matches!(ty_name(t).as_str(), "BTreeMap" | "BTreeSet") { if let Some(k) = crate::prog::generic(t, 0).and_then(|k| self.0.said(k)) { if self.0.way(k, crate::prog::ORD | crate::prog::NO_ORD) && !self.0.way(k, crate::prog::FULL_ORD) { self.1 = Some(self.0.types[k as usize].key.clone()); } } } syn::visit::visit_type(self, t); } }
    let mut k = Keys(p, None); syn::visit::Visit::visit_type(&mut k, t);
    k.1.map_or(Ok(()), |k| Err(format!("keeps `{k}`, which has an order of its own, in that order")))
}
fn check_for(p: &Prog, id: usize, g: &Reg, seen: &mut Seen, how: Sight) -> Result<(), String> {
    // Without a `T` there is nothing that it could not know.
    let generic = crate::prog::is_generic(&p.fns[id]); let own_frame = how.own || !generic; let ours = how.ours;
    seen.push((id, own_frame && generic));
    if let Some(b) = &p.book {
        let f = &p.fns[id];
        // Only there for tests, say. Nobody has looked into it.
        if !b.has(&f.key) && f.built.is_some() && f.of_trait.is_none() && f.sig.asyncness.is_none() { return Err("was not there when the app was built".into()); }
        if f.built.as_ref().map_or(false, |b| *b.1 != *f.body) { if let Some(w) = &crate::sure::known(p, f).silent { return Err(format!("does {w}, and only rustc can tell where that is called")); } }
        let (facts, of) = (b.facts(&f.key), crate::prog::type_params(f));
        // The wrappers for the `T` at hand are those of the function that was called first.
        if !own_frame { let own: &[&str] = &[]; for m in facts.made(&of) { let mut m = m.to_string(); while let Some(i) = m.find("::<") { let mut d = 0; let Some(e) = m[i + 2..].char_indices().find(|(k, c)| { match c { '<' => d += 1, '>' if m[i + 2..i + 2 + k].ends_with(['-', '=']) => {} '>' => d -= 1, _ => {} } d == 0 }) else { break }; m.replace_range(i..i + 2 + e.0 + 1, ""); } if !own.iter().any(|x| last_two(named(x).0) == last_two(&m)) { return Err(format!("makes a value with `{m}` for a type that only its own caller knows")); } } }
        for (n, t) in facts.types() { let Ok(t) = syn::parse_str::<syn::Type>(t) else { continue };
            // `Option<&mut T>`, with a number for `T`.
            if n.is_empty() { struct M<'a>(&'a [String], bool); impl<'a> syn::visit::Visit<'a> for M<'_> { fn visit_type_reference(&mut self, r: &'a syn::TypeReference) { if r.mutability.is_some() { if let syn::Type::Path(p) = &*r.elem { self.1 |= p.path.get_ident().map_or(false, |i| self.0.iter().any(|g| i == g.as_str())); } } syn::visit::visit_type_reference(self, r); } } let mut m = M(&of, false); syn::visit::Visit::visit_type(&mut m, &t); if m.1 { return Err("gives a `&mut` to something that may be a plain value".into()); }
                // `&mut Self::Output`, which is one for certain.
                if let syn::Type::Reference(r) = &t { let e = crate::prog::ty_name(&r.elem); if r.mutability.is_some() && (crate::value::int(&e) || matches!(&*e, "bool" | "char" | "f32" | "f64")) { return Err(format!("gives a `&mut` to a {e}, which the interpreter has a copy of")); } } }
            odd_keys(p, &t)?;
            let mut t = &t; while let syn::Type::Reference(r) = t { t = &r.elem; }
            if let Some(t) = p.said(t).map(|i| &p.types[i as usize]).filter(|t| g.closed.contains(&*t.key)) { struct U<'a>(&'a crate::prog::Ty, bool); impl<'a> syn::visit::Visit<'a> for U<'_> { fn visit_expr_field(&mut self, f: &'a syn::ExprField) { match &f.member { syn::Member::Named(m) => self.1 |= self.0.variants.iter().any(|v| v.fields.iter().any(|x| **x == *m.to_string())), syn::Member::Unnamed(i) => self.1 |= self.0.variants.iter().any(|v| v.tuple && (i.index as usize) < v.ftypes.len()) } syn::visit::visit_expr_field(self, f); } } let mut u = U(t, false); syn::visit::Visit::visit_block(&mut u, &f.body); if u.1 { return Err(format!("uses a field of a `{}`, which cannot be looked into", t.key)); } }
        }
    }
    if let Some(b) = &p.book { for t in b.facts(&p.fns[id].key).trees() { odd_keys(p, &t)?; } }
    if p.book.as_ref().map_or(false, |b| b.facts(&p.fns[id].key).writes_dyn()) { return Err("writes into something behind a `dyn`".into()); }
    if let Some(w) = p.book.as_ref().and_then(|b| { let f = b.facts(&p.fns[id].key); f.lost.first().or_else(|| f.theirs.first().filter(|_| !how.given)).cloned() }) { return Err(format!("makes {w}")); }
    if let Some(w) = p.book.as_ref().filter(|_| how.given).and_then(|b| b.facts(&p.fns[id].key).closed.first().cloned()) { return Err(format!("makes {w} for a closure")); }
    // A range out of a field is a value here, and `Bound<&usize>` points into one.
    if let syn::ReturnType::Type(_, t) = &p.fns[id].sig.output { let t = crate::sure::flat(&quote::ToTokens::to_token_stream(t).to_string()); if t.contains("Bound<&") { return Err("returns a reference into a range".into()); } }
    // Whoever calls it knows which closure that is, and it is not one of ours.
    if let syn::ReturnType::Type(_, t) = &p.fns[id].sig.output { struct F(bool); impl<'a> syn::visit::Visit<'a> for F { fn visit_type_impl_trait(&mut self, t: &'a syn::TypeImplTrait) { self.0 |= t.bounds.iter().any(|b| if let syn::TypeParamBound::Trait(b) = b { b.path.segments.last().map_or(false, |s| matches!(s.ident.to_string().as_str(), "Fn" | "FnMut" | "FnOnce")) } else { false }); } } let mut f = F(false); syn::visit::Visit::visit_type(&mut f, t); if f.0 { return Err("returns a closure".into()); } }
    // What a generic function does with its `T` needs wrappers of its own.
    let (own, not) = g.locals.get(p.fns[id].key.as_str()).filter(|_| own_frame).copied().unwrap_or((&[], &[]));
    let generic = p.fns[id].of_trait.is_none() && !crate::prog::type_params(&p.fns[id]).is_empty();
    let own_has = |n: &str| own.iter().any(|x| last_two(named(x).0) == n || *x == n || x.starts_with("fn ") && x.rsplit("::").next() == Some(n));
    // Its own `F`s, if they are closures of ours, and who gets one: there is no compiled version for that.
    let fns: Vec<String> = if how.given { crate::prog::bounds(&p.fns[id]).into_iter().filter(|b| b.1.iter().any(|b| matches!(&**b, "Fn" | "FnMut" | "FnOnce"))).map(|b| b.0).collect() } else { vec![] };
    let hands = |k: usize| crate::prog::is_generic(&p.fns[k]) && p.book.as_ref().map_or(false, |b| b.facts(&p.fns[id].key).hands(&p.fns[k].key, &fns));
    let lends = |k: usize| p.book.as_ref().map_or(false, |b| b.facts(&p.fns[id].key).lends(&p.fns[k].key));
    let theirs = |k: usize| p.book.as_ref().map_or(Sight::default(), |b| { let f = b.facts(&p.fns[id].key); let k = &p.fns[k].key; let (own, given) = f.framed(k, own_frame, &fns); Sight { ours: f.only_ours(p, k, if ours { crate::prog::type_params(&p.fns[id]) } else { vec![] }), own, given } });
    // Those that nobody wrote down as a call do not get any.
    let bare = |k: usize| Sight { own: false, ..theirs(k) };
    // The interpreter goes over things itself.
    let missing = |n: &str| generic && !crate::lower::has_method("iter_method", n) && !own_has(n) && !(ours && p.fnames.keys().any(|k| k.rsplit("::").next().map_or(false, |k| k.split('@').next() == Some(n)))) && (not.contains(&n) || g.locals.values().any(|l| l.0.contains(&n)));
    let maps_iter = p.book.as_ref().map_or(false, |b| b.facts(&p.fns[id].key).sites().any(|s| s.kind == 'i' && crate::sure::of_a_map(&s.ret)));
    let closed = |t: &u32| p.types.get(*t as usize).map_or(false, |t| g.closed.contains(&*t.key));
    let me = p.fns[id].self_ty.as_ref().and_then(|t| p.tnames.get(t)).map_or(false, closed) && matches!(p.fns[id].sig.inputs.first(), Some(syn::FnArg::Receiver(_)));
    let mut c = lower_fn(p, &p.fns[id]);
    let mine = |name: &str| { if !matches!(p.fns[id].sig.inputs.first(), Some(syn::FnArg::Receiver(_))) { return None; } p.method(p.fns[id].self_ty.as_ref()?, name).map(|i| i as usize) };
    let mut bad = None;
    if p.book.is_some() { for s in crate::sure::known(p, &p.fns[id]).calls.values() {
        // Only the wrappers for the `T` at hand have it.
        if s.exact().is_some() && own_frame { continue; }
        if s.only() { return Err(format!("makes a value with `{}` for a type that only its own caller knows", said(&s.path))); }
        let has = |n: &str| own_has(n) || g.methods.get(n).map_or(false, |l| { 
            let want = crate::sure::flat(&s.params.join(","));
            // For a `dyn Source`, one that takes a `FileSource` is of no use.
            let dynamic = s.path.starts_with("<dyn ");
            l.iter().any(|x| (!dynamic || x.args.contains("dyn ")) && crate::sure::could(&want, &crate::sure::flat_args(x.args)))
        });
        if let Some(w) = crate::sure::beyond(p, s, &has) { return Err(format!("uses {w}, which only compiled code can do here")); }
    } }
    // And those that nobody wrote down as calls.
    if let Some(b) = &p.book { for k in b.facts(&p.fns[id].key).on_own(own_frame) { if let Some(&i) = p.fnames.get(k) { let i = i as usize; if crate::prog::is_generic(&p.fns[i]) && !met(seen, i, theirs(i).own) { if let Err(e) = check_for(p, i, g, seen, theirs(i)) { return Err(format!("calls {k}, which {e}")); } } } } }
    if let Some(b) = &p.book { for k in b.facts(&p.fns[id].key).bare(own_frame) { if let Some(&i) = p.fnames.get(k) { if !met(seen, i as usize, theirs(i as usize).own) { if let Err(e) = check_for(p, i as usize, g, seen, theirs(i as usize)) { return Err(format!("calls {k}, which {e}")); } } } } for k in b.facts(&p.fns[id].key).implied() { if let Some(&i) = p.fnames.get(k) { let i = i as usize; if p.fns[i].native.get().is_none() && !g.has_gen(k) && !met(seen, i, theirs(i).own) { if let Err(e) = check_for(p, i, g, seen, bare(i)) { return Err(format!("calls {k}, which {e}")); } } } } }
    let mut first = vec![]; for (_, q) in &c.pats { pat(q, &mut bad, &mut first); known(q, p, g, &mut bad); }
    // Constants it uses are made when it gets there.
    let (mut todo, mut had) = (vec![std::mem::replace(&mut c.body, N::Const(V::Unit))], vec![]);
    todo.extend(first.into_iter().map(|g| crate::lower::lower_global(p, &p.globals[g as usize]).0));
    while let (Some(body), None) = (todo.pop(), &bad) {
    let mut more = vec![];
    let mut makes: Vec<u32> = vec![];
    walk(&body, &mut |n| {
        if bad.is_some() { return; }
        match n {
            N::Global(g) => if p.globals[*g as usize].val.borrow().is_none() && !had.contains(g) { had.push(*g); more.push(*g); },
            // Rustc said which one it is.
            N::Method(_, _, _, _, _, w) if matches!(w.to, crate::lower::To::Ours(_)) => { let crate::lower::To::Ours(f) = w.to else { unreachable!() }; let (f, k) = (f as usize, p.fns[f as usize].key.as_str()); if (lends(f) || (hands(f) || !g.told(k, w.which.as_deref()) && !(own_frame && !crate::sure::version(w.which.as_deref().unwrap_or("?")).is_empty() && own.iter().any(|x| x.strip_prefix("fn ") == Some(k)))) && p.fns[f].native.get().is_none()) && !met(seen, f, theirs(f).own) { if let Err(e) = check_for(p, f, g, seen, theirs(f)) { bad = Some(format!("calls {k}, which {e}")); } } }
            // A method of its own type, which has no compiled version either.
            N::Method(b, _, name, ..) if matches!(&**b, N::Local(0)) && mine(name).map_or(false, |i| p.fns[i].native.get().is_none() && !g.has_gen(p.fns[i].key.as_str()) && !met(seen, i, theirs(i).own)) => { let i = mine(name).unwrap(); if let Err(e) = check_for(p, i, g, seen, theirs(i)) { bad = Some(format!("calls {}, which {e}", p.fns[i].key)); } }
            N::Unsupported(s) => bad = Some(format!("uses {s}")),
            N::Host(path, ..) if path.starts_with('=') || own_frame && path.starts_with('~') => {}
            // With a `~` it can go by its name if there is none, but then that has to be possible.
            N::Method(_, _, name, _, _, w) if w.which.as_ref().map_or(false, |x| x.starts_with('=') || own_frame && x.starts_with('~') && own_has(name)) => {}
            // A helper without a compiled wrapper (a generic one, say) runs interpreted too.
            N::Call(f, ..) if lends(*f as usize) => if !met(seen, *f as usize, theirs(*f as usize).own) { if let Err(e) = check_for(p, *f as usize, g, seen, theirs(*f as usize)) { bad = Some(format!("calls {}, which {e}", p.fns[*f as usize].key)); } },
            N::Call(f, _, w) if !hands(*f as usize) && (g.told(&p.fns[*f as usize].key, w.as_deref()) || own_frame && !crate::sure::version(w.as_deref().unwrap_or("?")).is_empty() && own.iter().any(|x| x.strip_prefix("fn ") == Some(&*p.fns[*f as usize].key))) => {}
            N::Call(f, ..) if p.fns[*f as usize].native.get().is_none() && !met(seen, *f as usize, theirs(*f as usize).own) => if let Err(e) = check_for(p, *f as usize, g, seen, theirs(*f as usize)) { bad = Some(format!("calls {}, which {e}", p.fns[*f as usize].key)); },
            // `opt(double)`: a function as a value is not a call of it.
            N::Host(path, a, h) => { let path = by_name(path); let n = last_two(named(path).0); if !has(path, g) && !(own_frame && own_has(n)) || missing(n) && !crate::sure::plain(h.as_deref()) || a.is_empty() && !path.starts_with("static ") && g.statics.get(n).map_or(false, |l| l.iter().all(|s| s.n > 0)) && !g.consts.contains_key(n) && !g.known.contains(path) { bad = Some(format!("uses `{}`{NEW}", said(path))); } }
            N::Method(_, _, name, ..) if name.contains('@') => {}
            // `impl<T: Named + ?Sized> Named for Box<T>`: what is in the box may be a `dyn Named`, and then
            // nothing here can tell it from the box.
            N::Method(_, _, name, _, _, w) if w.to == crate::lower::To::Bound && !own_has(name) && p.trait_fns.contains_key(&**name) && crate::prog::unsized_params(&p.fns[id]) => bad = Some(format!("uses `.{name}()` of a type that may have no size")),
            // The trait of somebody else, for a `T` that may be of any type.
            N::Method(_, m, name, _, _, w) if *m == crate::eval::M::Other && w.to == crate::lower::To::Bound && !own_has(name) && !ours && p.trait_fns.contains_key(&**name) && !p.had_here(name) => bad = Some(format!("uses `.{name}()` of a trait that no type in this crate has")),
            N::Method(_, m, name, _, _, w) if *m == crate::eval::M::Other && w.to == crate::lower::To::Bound && !own_has(name) && (!ours && !p.trait_fns.contains_key(&**name) || all_named(p, name).is_empty()) => bad = Some(format!("uses `.{name}()` of a type parameter")),
            // Only the value knows which one it is, and there is no compiled version to call. So all of them have to be fine.
            N::Method(_, m, name, _, _, w) if *m == crate::eval::M::Other && !own_has(name) && { let new = |i: &usize| p.fns[*i].native.get().is_none() && !g.has_gen(p.fns[*i].key.as_str()) && !met(seen, *i, theirs(*i).own); (w.to == crate::lower::To::Bound || !g.methods.contains_key(&**name)) && all_named(p, name).iter().any(new) } => for i in all_named(p, name) {
                if bad.is_some() || p.fns[i].native.get().is_some() || g.has_gen(p.fns[i].key.as_str()) || met(seen, i, theirs(i).own) { continue; }
                if let Err(e) = check_for(p, i, g, seen, theirs(i)) { bad = Some(format!("calls {}, which {e}", p.fns[i].key)); }
            },
            N::Method(_, _, name, _, _, w) if own_frame && !w.plain && not.contains(&&**name) => bad = Some(format!("uses `.{name}()` of a type that only compiled code knows")),
            N::Method(_, crate::eval::M::parse, _, _, h, _) if h.is_none() => bad = Some("uses `parse()`, and what comes out is not written there".into()),
            // No type of ours has one of that name.
            N::Field(_, f) if !f.name.starts_with(|c: char| c.is_ascii_digit()) && !matches!(&*f.name, "start" | "end") && !p.has_field(&f.name) && !g.fields.contains_key(&*f.name) => bad = Some(format!("uses `.{}` of a type that only compiled code knows", f.name)),
            // Those that have one are all of a kind that nobody can look into.
            // `self.inner.0`, where every `inner` is a type that only compiled code can look into.
            N::Field(b, f) if f.name.starts_with(|c: char| c.is_ascii_digit()) && matches!(&**b, N::Field(on, of) if { let own = Some(0).filter(|_| matches!(&**on, N::Local(0)) && matches!(p.fns[id].sig.inputs.first(), Some(syn::FnArg::Receiver(_)))).and(p.fns[id].self_ty.as_ref()); let mut l = p.types.iter().filter(|t| own.is_none_or(|o| *o == t.key)).flat_map(|t| t.variants.iter().filter_map(|v| Some(p.full_names(&t.module, &p.unfold(&t.module, v.ftypes.get(v.fields.iter().position(|x| **x == *of.name)?)?))))).peekable(); l.peek().is_some() && l.all(|t| p.said(&t).is_some_and(|t| closed(&t))) }) => bad = Some("looks into something that cannot be looked into".into()),
            N::Field(_, f) if !f.name.starts_with(|c: char| c.is_ascii_digit()) && !g.fields.contains_key(&*f.name) && { let mut l = p.types.iter().filter(|t| t.src.is_some() && t.variants.iter().any(|v| v.fields.iter().any(|x| **x == *f.name))).peekable(); l.peek().is_some() && l.all(|t| g.closed.contains(&*t.key)) } => bad = Some(format!("uses `.{}` of a type that cannot be looked into", f.name)),
            N::Field(b, f) if me && matches!(&**b, N::Local(0)) => bad = Some(format!("uses `self.{}` of a type that cannot be looked into", f.name)),
            N::Struct(t, ..) | N::Data(t, ..) if !makes.contains(t) && { makes.push(*t); false } => {}
            // `Keys { iter: self.map.keys() }`: what goes over a map is something else here, and nobody can make the real one of that.
            N::Struct(t, ..) | N::Data(t, ..) if maps_iter && { let t = &p.types[*t as usize]; t.variants.iter().any(|v| v.ftypes.iter().any(|x| crate::sure::of_a_map(&quote::ToTokens::to_token_stream(&p.unfold(&t.module, x)).to_string()))) } => bad = Some(format!("makes a `{}` that goes over a map", p.types[*t as usize].key)),
            N::Struct(t, ..) | N::Data(t, ..) if p.types[*t as usize].variants.iter().any(|v| v.ftypes.iter().any(|t| matches!(t, syn::Type::Ptr(_)))) => bad = Some(format!("makes a `{}`, which holds a raw pointer", p.types[*t as usize].key)),
            N::Assign(crate::lower::Pl::Field(_, f), _) if p.types.iter().any(|t| t.variants.iter().any(|v| v.fields.iter().zip(&v.ftypes).any(|(n, t)| **n == *f.name && matches!(t, syn::Type::Ptr(_))))) => bad = Some(format!("sets `.{}`, which is a raw pointer", f.name)),
            // `self.escape = plain;`: compiled code wants an address there, and an interpreted function has none.
            N::Assign(crate::lower::Pl::Field(_, f), e) if matches!(&**e, N::Closure(..) | N::Const(V::FnP(_) | V::Ctor(..))) && p.types.iter().any(|t| t.variants.iter().any(|v| v.fields.iter().zip(&v.ftypes).any(|(n, x)| **n == *f.name && matches!(p.unfold(t.key.rsplit_once("::").map_or("", |k| k.0), x), syn::Type::BareFn(_))))) => bad = Some(format!("sets `.{}`, which is a function", f.name)),
            N::Struct(t, v, ..) | N::Data(t, v, ..) if p.types.get(*t as usize).map_or(false, |t| !g.unmade.is_empty() && g.unmade.contains(&(&*t.key, *v))) => bad = Some(format!("makes a `{}`, which only compiled code can put together", p.types[*t as usize].key)),
            N::Struct(t, ..) | N::Data(t, ..) if closed(t) => bad = Some(format!("makes a `{}`, which cannot be looked into", p.types[*t as usize].key)),
            N::Method(_, m, name, ..) if *m == crate::eval::M::Other && own_has(name) => {}
            N::Method(_, m, name, _, _, w) if *m == crate::eval::M::Other && !w.plain && missing(name) => bad = Some(format!("uses `.{name}()` of a type that only compiled code knows")),
            N::Method(_, m, name, _, _, w) => if *m == crate::eval::M::Other && !g.methods.contains_key(&**name) && !matches!(&**name, "try_into" | "fmt" | "fmt Debug" | "source") && (w.to == crate::lower::To::Std || !p.fnames.keys().any(|k| k.rsplit("::").next() == Some(&**name))) { bad = Some(format!("uses `.{name}()`{NEW}")); },
            N::Let(q, ..) | N::LetCond(q, _) | N::For(_, q, ..) => { pat(q, &mut bad, &mut more); known(q, p, g, &mut bad) }
            N::Match(_, arms) => for a in arms { pat(&a.0, &mut bad, &mut more); known(&a.0, p, g, &mut bad) },
            _ => {}
        }
    });
    // Whoever goes over it has us run its `next`.
    for t in &makes { let t = &p.types[*t as usize]; if bad.is_none() && t.src.is_some() && t.traits.iter().any(|t| t == "Iterator") { if let Some(i) = p.method(&t.key, "next").map(|i| i as usize).filter(|i| p.fns[*i].native.get().is_none() && !g.has_gen(p.fns[*i].key.as_str()) && !met(seen, *i, theirs(*i).own)) { if let Err(e) = check_for(p, i, g, seen, theirs(i)) { bad = Some(format!("makes a `{}`, whose `next` {e}", t.key)); } } } }
    if let (None, Some(b), false) = (&bad, &p.book, makes.is_empty()) { for (t, m) in b.facts(&p.fns[id].key).on_made(p) { if !makes.contains(&t) { continue; } if let Some(i) = p.method(&p.types[t as usize].key, &m).map(|i| i as usize) { if p.fns[i].native.get().is_none() && !g.has_gen(p.fns[i].key.as_str()) && !met(seen, i, theirs(i).own) { if let Err(e) = check_for(p, i, g, seen, theirs(i)) { bad = Some(format!("calls {}, which {e}", p.fns[i].key)); break; } } } } }
    // What we have made ourselves does not say what its `T` is, so whoever gets it runs interpreted as well.
    if let (None, Some(b)) = (&bad, &p.book) {
        let f = b.facts(&p.fns[id].key); let mut l = f.vague(p, own_frame); l.extend(makes.iter().filter(|t| p.open(**t)));
        if !l.is_empty() { for k in f.given(p, &l, own_frame) { let Some(&i) = p.fnames.get(k) else { continue }; let i = i as usize; if crate::prog::is_generic(&p.fns[i]) && !met(seen, i, theirs(i).own) { if let Err(e) = check_for(p, i, g, seen, theirs(i)) { bad = Some(format!("calls {k}, which {e}")); break; } } } }
    }
    // `self.names.iter()` as a `btree_set::Iter`: only `std` can make one, and what we go over is our own.
    if let (None, Some(b)) = (&bad, &p.book) {
        let f = b.facts(&p.fns[id].key); let name = |t: &syn::Type| ty_name(t);
        let l: Vec<String> = f.sites().filter(|s| s.kind == 'i').filter_map(|s| crate::sure::parse(&s.ret)).filter(crate::sure::only_ours).map(|t| name(&t)).collect();
        if !l.is_empty() {
            if f.types().any(|t| t.0.is_empty() && crate::sure::parse(t.1).map_or(false, |t| crate::sure::only_ours(&t) && l.contains(&name(&t)))) { bad = Some(format!("returns a `{}`, which only compiled code can make", l[0])); }
            struct H<'a>(&'a [String], Option<String>); impl<'a> syn::visit::Visit<'a> for H<'_> { fn visit_type_path(&mut self, t: &'a syn::TypePath) { let n = t.path.segments.last().map_or(String::new(), |s| s.ident.to_string()); if self.0.contains(&n) { self.1 = Some(n); } syn::visit::visit_type_path(self, t); } }
            for t in &makes { let mut h = H(&l, None); for v in &p.types[*t as usize].variants { for t in &v.ftypes { syn::visit::Visit::visit_type(&mut h, t); } } if let (Some(n), true) = (h.1, p.types[*t as usize].src.is_some()) { bad = Some(format!("makes a `{}` with a `{n}`, which only compiled code can make", p.types[*t as usize].key)); } }
        }
    }
    todo.extend(more.into_iter().map(|g| crate::lower::lower_global(p, &p.globals[g as usize]).0));
    }
    bad.map_or(Ok(()), Err)
}
fn known(q: &P, p: &Prog, g: &Reg, bad: &mut Option<String>) {
    match q { P::Undo(id, _) => if !g.undo.contains_key(&**id) { *bad = Some("takes a parameter apart that cannot be".into()) }, P::Eq(n) => if !g.consts.contains_key(last_two(named(n).0)) || !has(n, g) { *bad = Some(format!("uses `{}` in a pattern{NEW}", said(n))) }, P::Bind(_, _, Some(q)) | P::Copy(_, Some(q)) => known(q, p, g, bad), P::Data(t, _, l) => { if p.types.get(*t as usize).map_or(false, |t| g.closed.contains(&*t.key)) { *bad = Some(format!("takes a `{}` apart, which cannot be looked into", p.types[*t as usize].key)); } l.iter().for_each(|q| known(&q.1, p, g, bad)) } P::Seq(l, ..) | P::Or(l) => l.iter().for_each(|q| known(q, p, g, bad)), _ => {} }
}
fn pat(q: &P, bad: &mut Option<String>, more: &mut Vec<u32>) {
    match q { P::Bad => *bad = Some("uses a pattern that is not supported".into()), P::Bind(_, _, Some(q)) | P::Copy(_, Some(q)) => pat(q, bad, more), P::Data(_, _, l) => l.iter().for_each(|q| pat(&q.1, bad, more)), P::Seq(l, ..) | P::Or(l) => l.iter().for_each(|q| pat(q, bad, more)), P::Is(n) => if let N::Global(g) = &**n { more.push(*g); }, P::Within(r, _) => for n in [&r.0, &r.1] { if let Some(N::Global(g)) = n { more.push(*g); } }, _ => {} }
}
