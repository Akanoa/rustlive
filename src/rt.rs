//! Run-time half of the hybrid mode. Generated code (see gen.rs) registers typed
//! wrappers here, and every compiled function asks `live()` on entry whether it
//! has been edited since the build. If so, its body is interpreted instead.
use crate::eval::{un, Ctl, Fut, Host, In, Native, R};
use crate::lower::{lower_fn, Pl, N, P};
use crate::prog::{ty_name, Prog};
use crate::value::*;
use crate::{files, module, parse, stamp, Stamp};
use corosensei::{stack::DefaultStack, Coroutine, CoroutineResult, Yielder};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

// ---- converting values ----

/// Types the interpreter can look into: plain ones here, the app's own in generated code.
pub trait Conv: Sized {
    fn to_v(self) -> V;
    fn ref_v(&self) -> V;
    fn from_v(v: V) -> Option<Self>;
    fn ok(v: &V) -> bool;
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
pub struct Dyn(pub V);
unsafe impl Send for Dyn {} // see `OneThread`
unsafe impl Sync for Dyn {}
impl Dyn { fn text(&self, debug: bool) -> String { let p = current(); let mut s = String::new(); let mut i = In::new(p.clone(), Rc::new(Auto::default())); if debug || i.show(&self.0, &mut s).is_err() { s = format!("{:?}", crate::eval::Dbg(&self.0, &p)); } s } }
impl std::fmt::Display for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.text(false)) } }
impl std::fmt::Debug for Dyn { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.text(true)) } }
impl std::error::Error for Dyn {}
impl Conv for Dyn { fn to_v(self) -> V { self.0 } fn ref_v(&self) -> V { self.0.clone() } fn from_v(v: V) -> Option<Dyn> { Some(Dyn(v)) } fn ok(_: &V) -> bool { true } }

pub fn str_arg(v: &V) -> Option<Rc<str>> { match v { V::Ext(x) => unsafe { x.find::<String>().map(|p| Rc::from((*p).as_str())) }, v => str_of(v) } }
pub fn str_ok(v: &V) -> bool { match v { V::Str(_) | V::S(_) => true, V::Ext(x) => x.find::<String>().is_some(), _ => false } }
/// For compiled code that wants a `&'static str`, or whose result borrows from a
/// string argument. Each distinct text is kept once.
pub fn leak(v: &V) -> Option<&'static str> {
    thread_local!(static KEPT: RefCell<std::collections::HashSet<&'static str>> = RefCell::default());
    let s = str_arg(v)?;
    Some(KEPT.with(|k| { let mut k = k.borrow_mut(); if let Some(x) = k.get(&*s) { return *x; } let x: &'static str = Box::leak(s.to_string().into_boxed_str()); k.insert(x); x }))
}
pub fn tid(key: &str) -> u32 { current().tnames.get(key).copied().unwrap_or(u32::MAX) }
pub fn is_type(key: &str, v: &V) -> bool { matches!(v, V::D(d) if d.tid == tid(key)) }
pub fn parts(key: &str, v: V) -> Option<(u32, std::vec::IntoIter<V>)> {
    let v = if let V::Ext(x) = &v { x.open()? } else { v };
    let V::D(d) = &v else { return None };
    if d.tid != tid(key) { return None; }
    let f = d.f.borrow().clone();
    Some((d.var.get(), f.into_iter()))
}
fn is_var(v: &V, t: u32, var: u32) -> Option<V> { if let V::D(d) = v { if d.tid == t && d.var.get() == var { return Some(d.f.borrow().first().cloned().unwrap_or(V::Unit)); } } None }
pub fn opt_from<X>(v: V, f: impl Fn(V) -> Option<X>) -> Option<Option<X>> { if is_var(&v, OPTION, 0).is_some() { return Some(None); } f(is_var(&v, OPTION, 1)?).map(Some) }
pub fn opt_ok(v: &V, f: impl Fn(&V) -> bool) -> bool { is_var(v, OPTION, 0).is_some() || is_var(v, OPTION, 1).map_or(false, |x| f(&x)) }
pub fn res_from<X, Y>(v: V, f: impl Fn(V) -> Option<X>, g: impl Fn(V) -> Option<Y>) -> Option<Result<X, Y>> { match is_var(&v, RESULT, 0) { Some(x) => f(x).map(Ok), None => g(is_var(&v, RESULT, 1)?).map(Err) } }
pub fn res_ok(v: &V, f: impl Fn(&V) -> bool, g: impl Fn(&V) -> bool) -> bool { match is_var(v, RESULT, 0) { Some(x) => f(&x), None => is_var(v, RESULT, 1).map_or(false, |x| g(&x)) } }
pub fn vec_from<X>(v: V, f: impl Fn(V) -> Option<X>) -> Option<Vec<X>> { let V::A(a) = &v else { return None }; let a = a.v.borrow().clone(); a.into_iter().map(f).collect() }
pub fn vec_ok(v: &V, f: impl Fn(&V) -> bool) -> bool { if let V::A(a) = v { a.v.borrow().first().map_or(true, f) } else { false } }
pub fn tup_from<const K: usize>(v: V) -> Option<[V; K]> { let V::D(d) = &v else { return None }; if d.tid != TUPLE { return None; } let f = d.f.borrow().clone(); f.try_into().ok() }
pub fn tup_ok(v: &V, fs: &[&dyn Fn(&V) -> bool]) -> bool { if let V::D(d) = v { let f = d.f.borrow(); d.tid == TUPLE && f.len() == fs.len() && f.iter().zip(fs).all(|(v, g)| g(v)) } else { false } }
pub fn map_v(it: impl Iterator<Item = (V, V)>, set: bool) -> V { map(it.map(|(k, v)| (K(k), v)).collect(), set) }
pub fn fut(f: impl std::future::Future<Output = Option<V>> + 'static) -> Option<V> { Some(Ext::own(Box::pin(f) as Fut, fut_vt())) }
fn fut_vt() -> &'static Vt { static S: OnceLock<Vt> = OnceLock::new(); S.get_or_init(|| blank::<Fut>()) }
/// Only the lifetime changes; the value is used no longer than the original borrow.
pub unsafe fn erase<A, B>(x: *const A) -> *const B { x as *const B }

/// The same for a value passed by itself.
pub unsafe fn recast<A, B>(x: A) -> B { let x = std::mem::ManuallyDrop::new(x); assert!(std::mem::size_of::<A>() == std::mem::size_of::<B>()); std::ptr::read(&*x as *const A as *const B) }
/// A `&T` or `&mut T` for compiled code. A value we had to rebuild goes back to
/// its owner afterwards, with whatever the call changed.
pub enum Arg<X> { Ptr(*mut X, #[allow(dead_code)] V), Own(Option<X>, V, fn(X) -> V) }
impl<X> std::ops::Deref for Arg<X> { type Target = X; fn deref(&self) -> &X { match self { Arg::Ptr(p, _) => unsafe { &**p }, Arg::Own(x, ..) => x.as_ref().unwrap() } } }
impl<X> std::ops::DerefMut for Arg<X> { fn deref_mut(&mut self) -> &mut X { match self { Arg::Ptr(p, _) => unsafe { &mut **p }, Arg::Own(x, ..) => x.as_mut().unwrap() } } }
impl<X> Drop for Arg<X> { fn drop(&mut self) { if let Arg::Own(x, v, f) = self { match (&*v, f(x.take().unwrap())) { (V::D(d), V::D(e)) => { d.var.set(e.var.get()); d.f.swap(&e.f); } (V::S(d), V::S(e)) => { d.swap(&e); } _ => {} } } } }

pub fn blank<X: 'static>() -> Vt { Vt { id: std::any::TypeId::of::<X>(), name: std::any::type_name::<X>(), drop: |p| unsafe { drop(Box::from_raw(p as *mut X)) }, clone: None, display: None, debug: None, eq: None, cmp: None, open: None, source: None, deref: None } }

/// Compile-time questions about a concrete type ("does it implement Clone?"),
/// answered by method resolution: the `Yes` impl needs one auto-ref less.
pub mod probe {
    use super::*;
    use std::fmt::Write;
    pub struct P<X>(PhantomData<fn(X) -> X>);
    impl<X> P<X> { pub fn new() -> P<X> { P(PhantomData) } pub fn of(_: &X) -> P<X> { P(PhantomData) } }
    macro_rules! ask { ($yes:ident $no:ident $m:ident: $ret:ty, [$($b:tt)*] $e:expr) => {
        pub trait $yes { fn $m(&self) -> Option<$ret>; }
        impl<X: 'static + $($b)*> $yes for P<X> { fn $m(&self) -> Option<$ret> { Some($e) } }
        pub trait $no { fn $m(&self) -> Option<$ret> { None } }
        impl<X> $no for &P<X> {}
    } }
    ask!(CloneY CloneN clone_: unsafe fn(*const ()) -> *mut (), [Clone] |p| unsafe { Box::into_raw(Box::new((*(p as *const X)).clone())) as *mut () });
    ask!(DispY DispN display_: unsafe fn(*const (), &mut String), [std::fmt::Display] |p, s| unsafe { let _ = write!(s, "{}", &*(p as *const X)); });
    ask!(DbgY DbgN debug_: unsafe fn(*const (), &mut String), [std::fmt::Debug] |p, s| unsafe { let _ = write!(s, "{:?}", &*(p as *const X)); });
    ask!(EqY EqN eq_: unsafe fn(*const (), *const ()) -> bool, [PartialEq] |a, b| unsafe { *(a as *const X) == *(b as *const X) });
    ask!(OrdY OrdN cmp_: unsafe fn(*const (), *const ()) -> std::cmp::Ordering, [Ord] |a, b| unsafe { (*(a as *const X)).cmp(&*(b as *const X)) });
    ask!(OpenY OpenN open_: unsafe fn(*const ()) -> V, [Conv] |p| unsafe { (*(p as *const X)).ref_v() });
    ask!(SrcY SrcN source_: unsafe fn(*const ()) -> V, [std::error::Error] |p| unsafe { std::error::Error::source(&*(p as *const X)).map_or_else(none, |e| some(dyn_error(e))) });
    ask!(AsErrY AsErrN as_err_: unsafe fn(*const ()) -> V, [AsRef<dyn std::error::Error>] |p| unsafe { (*(p as *const X)).as_ref().source().map_or_else(none, |e| some(dyn_error(e))) });
    pub trait DerefY { type To; fn target(&self) -> P<Self::To>; fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()>; }
    impl<X: std::ops::Deref> DerefY for P<X> where X::Target: Sized { type To = X::Target; fn target(&self) -> P<X::Target> { P::new() } fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()> { Some(|p| unsafe { &**(p as *const X) as *const X::Target as *const () }) } }
    pub trait DerefN { fn target(&self) -> P<()> { P::new() } fn step(&self) -> Option<unsafe fn(*const ()) -> *const ()> { None } }
    impl<X> DerefN for &P<X> {}

    pub trait OwnY<X> { fn own(&self, x: X, vt: &dyn Fn() -> &'static Vt) -> V; fn shared(&self, x: &X, vt: &dyn Fn() -> &'static Vt) -> V; fn take(&self, v: V) -> Option<X>; fn arg(&self, v: V) -> Option<Arg<X>>; fn fits(&self, v: &V, by_ref: bool) -> bool; fn copied(&self, v: V) -> Option<X>; fn back(&self, x: &mut X, v: V); }
    impl<X: Conv + 'static> OwnY<X> for P<X> {
        fn own(&self, x: X, _: &dyn Fn() -> &'static Vt) -> V { x.to_v() }
        fn shared(&self, x: &X, _: &dyn Fn() -> &'static Vt) -> V { x.ref_v() }
        fn take(&self, v: V) -> Option<X> { X::from_v(v) }
        fn arg(&self, v: V) -> Option<Arg<X>> { if let V::Ext(x) = &v { if let Some(p) = x.find::<X>() { return Some(Arg::Ptr(p, v)); } } X::from_v(v.clone()).map(|x| Arg::Own(Some(x), v, X::to_v)) }
        fn fits(&self, v: &V, _: bool) -> bool { if let V::Ext(x) = v { if x.find::<X>().is_some() { return true; } } X::ok(v) }
        fn copied(&self, v: V) -> Option<X> { X::from_v(v) }
        fn back(&self, x: &mut X, v: V) { if let Some(n) = X::from_v(v) { *x = n; } }
    }
    pub trait OwnN<X> { fn own(&self, x: X, vt: &dyn Fn() -> &'static Vt) -> V; fn shared(&self, x: &X, vt: &dyn Fn() -> &'static Vt) -> V; fn take(&self, v: V) -> Option<X>; fn arg(&self, v: V) -> Option<Arg<X>>; fn fits(&self, v: &V, by_ref: bool) -> bool; fn copied(&self, v: V) -> Option<X>; fn back(&self, _: &mut X, _: V) {} }
    impl<X: 'static> OwnN<X> for &P<X> {
        fn own(&self, x: X, vt: &dyn Fn() -> &'static Vt) -> V { Ext::own(x, vt()) }
        fn shared(&self, x: &X, vt: &dyn Fn() -> &'static Vt) -> V { let b = Ext::borrow(x as *const X as *const (), vt()); if let V::Ext(e) = &b { if let Some(c) = e.dup() { return c; } } b }
        fn take(&self, v: V) -> Option<X> { if let V::Ext(x) = &v { x.take::<X>() } else { None } }
        fn copied(&self, v: V) -> Option<X> { if let V::Ext(x) = &v { x.vt.clone?; x.take::<X>() } else { None } }
        fn arg(&self, v: V) -> Option<Arg<X>> { if let V::Ext(x) = &v { if let Some(p) = x.find::<X>() { return Some(Arg::Ptr(p, v)); } } None }
        fn fits(&self, v: &V, by_ref: bool) -> bool { if let V::Ext(x) = v { if by_ref { x.find::<X>().is_some() } else { x.is::<X>() } } else { false } }
    }
}
#[macro_export]
macro_rules! vt { ($p:expr) => {{
    use $crate::rt::probe::*;
    static S: ::std::sync::OnceLock<$crate::value::Vt> = ::std::sync::OnceLock::new();
    let p0 = &$p; let p1 = &p0.target(); let p2 = &p1.target(); let p3 = &p2.target();
    macro_rules! one { ($q:expr, $d:expr) => {{ let q = $q; $crate::rt::vt_of(q, q.clone_(), q.display_(), q.debug_(), q.eq_(), q.cmp_(), q.open_(), q.source_().or(q.as_err_()), $d) }} }
    macro_rules! leak { ($e:expr) => { &*::std::boxed::Box::leak(::std::boxed::Box::new($e)) } }
    S.get_or_init(|| one!(p0, p0.step().map(|f| (f, leak!(one!(p1, p1.step().map(|f| (f, leak!(one!(p2, p2.step().map(|f| (f, leak!(one!(p3, None))))))))))))))
}} }
#[allow(clippy::too_many_arguments)]
pub fn vt_of<X: 'static>(_: &probe::P<X>, clone: Option<unsafe fn(*const ()) -> *mut ()>, display: Option<unsafe fn(*const (), &mut String)>, debug: Option<unsafe fn(*const (), &mut String)>, eq: Option<unsafe fn(*const (), *const ()) -> bool>, cmp: Option<unsafe fn(*const (), *const ()) -> std::cmp::Ordering>, open: Option<unsafe fn(*const ()) -> V>, source: Option<unsafe fn(*const ()) -> V>, deref: Option<(unsafe fn(*const ()) -> *const (), &'static Vt)>) -> Vt {
    Vt { clone, display, debug, eq, cmp, open, source, deref, ..blank::<X>() }
}
/// Hand a value to the interpreter: opened up if it can look inside, opaque otherwise.
#[macro_export]
macro_rules! own { ($x:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(&x); p.own(x, &|| $crate::vt!(*p)) }} }
#[macro_export]
macro_rules! shared { ($x:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(x); p.shared(x, &|| $crate::vt!(*p)) }} }
/// A `&T` or `&mut T` argument, valid while the interpreted function runs.
#[macro_export]
macro_rules! lent { ($x:expr) => {{ use $crate::rt::probe::*; let x = $x; let p = &P::of(x); $crate::value::Ext::borrow(x as *const _ as *const (), $crate::vt!(*p)) }} }
#[macro_export]
macro_rules! take { ($t:ty; $v:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.take($v) }} }
#[macro_export]
macro_rules! copied { ($t:ty; $v:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.copied($v) }} }
#[macro_export]
macro_rules! arg { ($t:ty; $v:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.arg($v) }} }
#[macro_export]
macro_rules! fits { ($t:ty; $v:expr, $r:expr) => {{ use $crate::rt::probe::*; let p = &P::<$t>::new(); p.fits($v, $r) }} }

// ---- registry ----

/// One call the app makes to compiled code, with concrete types.
pub struct Shim { pub name: &'static str, pub args: &'static str, pub ret: &'static str, pub n: usize, pub loose: bool, pub fits: fn(&[V]) -> bool, pub call: Native }
#[derive(Default)]
pub struct Reg { pub methods: HashMap<&'static str, Vec<Shim>>, pub statics: HashMap<&'static str, Vec<Shim>>, pub consts: HashMap<&'static str, fn() -> V>, pub tries: Vec<Shim>, pub fns: Vec<(&'static str, Native)>, pub entries: std::collections::HashSet<&'static str> }
impl Reg {
    fn add(l: &mut Vec<Shim>, s: Shim) { if s.loose { l.push(s) } else { l.insert(0, s) } }
    pub fn method(&mut self, s: Shim) { Self::add(self.methods.entry(s.name).or_default(), s); }
    pub fn stat(&mut self, s: Shim) { Self::add(self.statics.entry(s.name).or_default(), s); }
    pub fn attempt(&mut self, s: Shim) { Self::add(&mut self.tries, s); }
}
pub const ANY: usize = usize::MAX;
fn pick<'a>(l: &'a [Shim], a: &[V], want: Option<&str>) -> Option<&'a Shim> {
    let ok = |s: &&Shim| (s.n == ANY || s.n == a.len()) && (s.fits)(a);
    if let Some(s) = want.and_then(|w| l.iter().filter(|s| s.ret == w).find(ok)) { return Some(s); }
    // `x.into()` means different things depending on who receives it. Never guess.
    l.iter().find(ok).filter(|s| !l.iter().any(|o| o.args == s.args && o.ret != s.ret))
}
/// `sqlx::Error` and `Error` may be the same type, `sqlx::Error` and `anyhow::Error` are not.
fn same_path(a: &str, b: &str) -> bool { let (l, s) = if a.len() >= b.len() { (a, b) } else { (b, a) }; l == s || l.strip_suffix(s).map_or(false, |r| r.ends_with("::")) }
fn last_two(p: &str) -> &str { match p.rmatch_indices("::").nth(1) { Some((i, _)) => &p[i + 2..], None => p } }

// ---- the program in memory, one copy per thread ----

pub struct Setup { pub src: &'static str, pub base: &'static str, pub register: fn(&mut Reg), /** Runs a task without letting it change threads, if this runtime would. */ pub stay: Option<fn(Task)> }
static SETUP: OnceLock<Setup> = OnceLock::new();
static GEN: AtomicU64 = AtomicU64::new(0);
/// The edited functions as of some generation, so that threads which never reach
/// one of them do not have to load the program.
static HOT: std::sync::RwLock<(u64, std::collections::BTreeSet<String>)> = std::sync::RwLock::new((0, std::collections::BTreeSet::new()));
struct Live { gen: u64, list: Vec<PathBuf>, root: PathBuf, prog: Rc<Prog>, seen: HashMap<PathBuf, Stamp>, broken: BTreeMap<PathBuf, String> }
thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static REG: RefCell<Option<Rc<Reg>>> = const { RefCell::new(None) };
}
fn reg() -> Rc<Reg> { REG.with(|r| r.borrow_mut().get_or_insert_with(|| { let mut g = Reg::default(); (SETUP.get().unwrap().register)(&mut g); Rc::new(g) }).clone()) }
fn list(root: &Path) -> Vec<PathBuf> { let mut l = vec![]; files(root, &mut l); l }
fn say(s: String) { eprintln!("[live] {s}"); }

pub fn init(s: Setup) {
    if SETUP.set(s).is_err() { return; }
    let s = SETUP.get().unwrap();
    if std::env::var_os("LIVE").is_some() { GEN.store(1, Relaxed); }
    // Edits made since the build count too, even if the app was not running.
    std::thread::spawn(move || {
        let (src, base) = (PathBuf::from(s.src), PathBuf::from(s.base));
        let l = list(&src);
        if l.iter().any(|f| std::fs::read(f).ok() != std::fs::read(base.join(f.strip_prefix(&src).unwrap())).ok()) { GEN.fetch_add(1, Relaxed); }
        let mut seen: Vec<Option<Stamp>> = l.iter().map(|f| stamp(f)).collect();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1));
            let now: Vec<Option<Stamp>> = l.iter().map(|f| stamp(f)).collect();
            if now != seen { seen = now; GEN.fetch_add(1, Relaxed); }
        }
    });
}
fn start() -> Live {
    let s = SETUP.get().unwrap();
    let (base, reg) = (PathBuf::from(s.base), reg());
    let mut p = Prog::new();
    p.provided = reg.statics.keys().chain(reg.consts.keys()).map(|s| s.to_string()).collect();
    for f in list(&base) { let m = module(&base, &f); p.dirs.insert(m.clone(), Path::new(s.src).join(f.strip_prefix(&base).unwrap()).parent().unwrap().into()); if let Ok(Some(t)) = parse(&f) { p.load(&m, t); } }
    p.finish(); p.stale.clear();
    for (k, f) in &reg.fns { if let Some(i) = p.fnames.get(*k) { p.fns[*i as usize].native.set(Some(*f)); } }
    for f in &mut p.fns { f.built = Some((f.sig.clone(), f.body.clone())); }
    if std::env::var("LIVE").map_or(false, |v| v == "all") {
        // Test mode: interpret everything that can be, edited or not.
        let (mut yes, mut no) = (0, vec![]);
        for i in 0..p.fns.len() { let f = &p.fns[i]; if p.is_test(&f.module) { continue; } match check(&p, i, &reg) { Ok(()) => { f.live.set(true); yes += 1; } Err(e) => no.push(format!("{}: {e}", f.key)) } }
        if std::env::var_os("LIVE_LOG").is_some() { say(format!("{yes} functions interpreted, {} stay compiled:\n  {}", no.len(), no.join("\n  "))); }
    }
    // LIVE=only:some::function pretends that this one was edited.
    if let Some(k) = std::env::var("LIVE").ok().and_then(|v| v.strip_prefix("only:").map(String::from)) {
        if let Some(&i) = p.fnames.get(&k) { match check(&p, i as usize, &reg) { Ok(()) => p.fns[i as usize].live.set(true), Err(e) => { eprintln!("[live] {k}: refused: {e}"); std::process::exit(9); } } }
    }
    if std::env::var_os("LIVE_LIST").is_some() { let mut l: Vec<_> = reg.entries.iter().collect(); l.sort(); for k in l { println!("{k}"); } std::process::exit(0); }
    let root = PathBuf::from(s.src);
    Live { gen: 0, list: list(&root), root, prog: Rc::new(p), seen: HashMap::new(), broken: BTreeMap::new() }
}
fn sync(l: &mut Live) {
    let g = GEN.load(Relaxed);
    if g == l.gen { return; }
    // Still running on the old code? Then the next call picks the edit up.
    let Some(p) = Rc::get_mut(&mut l.prog) else { return };
    l.gen = g;
    let t = std::time::Instant::now();
    for f in &l.list {
        let Some(s) = stamp(f) else { continue };
        if l.seen.insert(f.clone(), s) == Some(s) { continue; }
        match parse(f) { Ok(Some(t)) => { l.broken.remove(f); p.load(&module(&l.root, f), t) } Ok(None) => { l.seen.remove(f); } Err(e) => { say(format!("syntax error, keeping the previous version: {e}")); l.broken.insert(f.clone(), e); } }
    }
    let reg = reg();
    let mut why = vec![];
    for k in p.finish() {
        let Some(&i) = p.fnames.get(&k) else { continue };
        let f = &p.fns[i as usize];
        // Undoing an edit brings the compiled version back.
        if f.built.as_ref().map_or(false, |b| b.0 == f.sig && *b.1 == *f.body) { f.live.set(false); say(format!("{k}: back to the compiled version")); continue; }
        let r = if f.built.as_ref().map_or(false, |b| b.0 != f.sig) { Err(if f.built.is_none() { "it is new to compiled code" } else { "its signature changed" }.into()) } else if f.built.is_some() && !reg.entries.contains(&*f.key) { Err("compiled code cannot be redirected to it".into()) } else { check(p, i as usize, &reg) };
        match r { Ok(()) => { f.live.set(true); say(format!("{k}: updated in {:.1} ms", t.elapsed().as_secs_f64() * 1e3)); } Err(e) => { f.live.set(false); why.push(format!("{k}: {e}")); } }
    }
    for s in p.stale.drain(..) { why.push(format!("type {s} changed")); }
    if !why.is_empty() {
        rebuild(&why.join("; "));
    }
}
/// The program as of now.
pub fn current() -> Rc<Prog> { LIVE.with(|l| match l.try_borrow_mut() { Ok(mut l) => { let l = l.get_or_insert_with(start); sync(l); l.prog.clone() } Err(_) => panic!("rustlive is still loading") }) }
/// Asked by every compiled function on entry. Costs one atomic load until something is edited.
#[inline]
pub fn live(key: &'static str) -> bool { GEN.load(Relaxed) != 0 && is_live(key) }
#[cold]
fn is_live(key: &str) -> bool {
    { let h = HOT.read().unwrap(); if h.0 == GEN.load(Relaxed) && !h.1.contains(key) { return false; } }
    let p = current();
    LIVE.with(|l| if let Some(l) = &*l.borrow() { let mut h = HOT.write().unwrap(); if h.0 < l.gen { *h = (l.gen, p.fns.iter().filter(|f| f.live.get()).map(|f| f.key.clone()).collect()); } });
    p.fnames.get(key).map_or(false, |i| p.fns[*i as usize].live.get())
}

// ---- running interpreted functions ----

thread_local!(static ACTIVE: Cell<*mut In> = const { Cell::new(std::ptr::null_mut()) });
/// Compiled code runs an interpreted closure, during a call made by the interpreter.
pub fn callback<X>(f: &V, a: Vec<V>, back: impl FnOnce(V) -> Option<X>) -> X {
    let i = ACTIVE.with(|c| c.get());
    assert!(!i.is_null(), "rustlive: an interpreted closure outlived the call it was made for");
    // The interpreter below us on the stack is waiting for this very call.
    let r = unsafe { (*i).call_v(f, a) };
    back(finish("closure", r)).expect("rustlive: a closure returned a value of the wrong type")
}
struct Active(*mut In);
impl Active { fn new(i: &mut In) -> Active { Active(ACTIVE.with(|c| c.replace(i))) } }
impl Drop for Active { fn drop(&mut self) { ACTIVE.with(|c| c.set(self.0)); } }
#[derive(Default)]
struct Auto { y: Cell<Option<*const Yielder<Option<V>, Fut>>>, last: RefCell<String> }
/// Asks for a rebuild. `rustlive hybrid <dir> run` is waiting for this.
fn rebuild(why: &str) { say(format!("needs a rebuild: {why}")); if let Some(f) = std::env::var_os("LIVE_REBUILD") { let _ = std::fs::write(f, why); } }
fn finish(key: &str, r: R) -> V {
    match r {
        Ok(v) => v,
        Err(e) => match *e {
            Ctl::Panic(s) => panic!("{s}"),
            Ctl::Exit(c) => std::process::exit(c),
            Ctl::Unsupported(s) => {
                // From now on this thread uses the compiled version again.
                let p = current();
                if let Some(i) = p.fnames.get(key) { p.fns[*i as usize].live.set(false); }
                rebuild(&format!("{key}: not supported: {s}"));
                panic!("rustlive: {key}: not supported: {s}")
            }
            _ => panic!("rustlive: stray control flow"),
        },
    }
}
/// The interpreter's result does not convert to what compiled code expects.
fn wrong(key: &str) -> ! { finish(key, un("the value it returned has an unexpected type")); unreachable!() }
fn ran() { if let Some(f) = std::env::var_os("LIVE_RAN") { let _ = std::fs::write(f, ""); } }
pub fn enter<X>(key: &'static str, a: Vec<V>, back: impl FnOnce(V) -> Option<X>) -> X {
    ran();
    let p = current();
    let id = p.fnames[key];
    let mut i = In::new(p, Rc::new(Auto::default()));
    let r = i.call(id, a);
    drop(i);
    back(finish(key, r)).unwrap_or_else(|| wrong(key))
}
/// The interpreter runs on its own stack. When it reaches `.await` on compiled
/// code it hands us the future, we await it properly, and it carries on.
pub fn enter_async<X>(key: &'static str, a: Vec<V>, back: impl FnOnce(V) -> Option<X>) -> OneThread<impl std::future::Future<Output = X>> {
    ran();
    OneThread(async move {
        let p = current();
        let id = p.fnames[key];
        let mut co = Coroutine::with_stack(DefaultStack::new(16 << 20).expect("stack"), move |y: &Yielder<Option<V>, Fut>, _: Option<V>| {
            let mut i = In::new(p, Rc::new(Auto { y: Cell::new(Some(y)), last: RefCell::default() }));
            i.call(id, a)
        });
        let mut input = None;
        let r = loop { match co.resume(input) { CoroutineResult::Yield(f) => input = f.await, CoroutineResult::Return(r) => break r } };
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
            if let Some(stay) = SETUP.get().and_then(|s| s.stay) {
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
    fn call(&self, i: &mut In, path: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        let (g, path) = (reg(), last_two(path));
        if a.is_empty() { if let Some(c) = g.consts.get(path) { return Some(Ok(c())); } }
        for v in a.iter_mut() { if v.is_ptr() { *v = i.d(v.clone()); } }
        if path == "anyhow!" && !g.statics.contains_key(path) { return Some(Ok(error(str_arg(&a[0])?, "Error", V::Unit))); }
        let s = pick(g.statics.get(path)?, a, hint(h).as_deref())?;
        let _on = Active::new(i);
        Some((s.call)(std::mem::take(a)).map_or_else(|| un(format!("these arguments for {path}")), Ok))
    }
    fn method(&self, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&syn::Type>) -> Option<R> {
        let g = reg();
        let l = g.methods.get(name)?;
        let mut all = vec![r.clone()];
        for v in a.iter() { all.push(if v.is_ptr() { i.d(v.clone()) } else { v.clone() }); }
        let s = pick(l, &all, hint(h).as_deref())?;
        *self.last.borrow_mut() = format!(".{name}({})", s.args);
        let _on = Active::new(i);
        Some((s.call)(all).map_or_else(|| un(format!("these arguments for .{name}()")), Ok))
    }
    fn convert(&self, t: &str, e: &V) -> Option<V> { let g = reg(); let a = [e.clone()]; let s = g.tries.iter().find(|s| same_path(s.ret, t) && (s.fits)(&a))?; (s.call)(a.into()) }
}

// ---- can this function be interpreted? ----

/// Looks at everything the function does before running any of it, so an edit
/// that needs new compiled code asks for a rebuild instead of failing halfway.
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
            N::Host(path, ..) => { let q = last_two(path); if !g.statics.contains_key(q) && !g.consts.contains_key(q) && q != "anyhow!" { bad = Some(format!("uses `{path}`, which no compiled code calls yet")); } }
            N::Method(_, m, name, ..) => if *m == crate::eval::M::Other && !g.methods.contains_key(&**name) && !matches!(&**name, "try_into" | "fmt" | "source") && !p.fnames.keys().any(|k| k.rsplit("::").next() == Some(&**name)) { bad = Some(format!("uses `.{name}()`, which no compiled code calls yet")); },
            N::Let(q, ..) | N::LetCond(q, _) | N::For(_, q, ..) => pat(q, &mut bad),
            N::Match(_, arms) => for a in arms { pat(&a.0, &mut bad) },
            _ => {}
        }
    });
    bad.map_or(Ok(()), Err)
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
