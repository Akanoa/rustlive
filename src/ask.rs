//! What rustc knows about a type: can it be cloned, printed, compared, what does it point to?
//!
//! Answered by specialization: the general `impl` says no, the one with the bound says yes.
//! That is not in stable Rust, so this file is only in the part that goes into apps, which
//! `ws.rs` compiles with `RUSTC_BOOTSTRAP`. It is worth it: every answer is a constant, made
//! once for a type, where macros would have to ask again wherever a value is handed over.
use crate::of::Of;
use crate::rt::*;
use crate::value::*;
use std::ops::Deref;

/// `TypeId::of` wants `X: 'static`, which a generic function cannot promise. When machine
/// code is made, lifetimes are gone, and it holds for every type.
trait Id { const I: std::any::TypeId; }
impl<X> Id for X { default const I: std::any::TypeId = std::any::TypeId::of::<Id0>(); }
struct Id0;
/// An `impl` for a lifetime only is no special case to rustc. So this has a second condition,
/// which is true for every type, but seen to be true only for a type that is known.
trait Real { type Is; }
impl<X> Real for X { default type Is = (); }
trait Unit {}
impl Unit for () {}
impl<X: 'static> Id for X where <X as Real>::Is: Unit { const I: std::any::TypeId = std::any::TypeId::of::<X>(); }
pub const fn id<X>() -> std::any::TypeId { <X as Id>::I }

macro_rules! ask { ($q:ident: $ret:ty, [$($b:tt)*] |$($a:ident: $t:ty),*| $($r:ty)?, $e:expr) => {
    trait $q { const F: Option<$ret>; }
    impl<X> $q for X { default const F: Option<$ret> = None; }
    impl<X: $($b)*> $q for X { const F: Option<$ret> = { unsafe fn f<X: $($b)*>($($a: $t),*) $(-> $r)? { $e } Some(f::<X>) }; }
} }
ask!(HasClone: unsafe fn(*const ()) -> *mut (), [Clone] |p: *const ()| *mut (), Box::into_raw(Box::new((*(p as *const X)).clone())) as *mut ());
ask!(HasDisplay: crate::value::Show, [std::fmt::Display] |p: *const (), f: &mut std::fmt::Formatter<'_>| std::fmt::Result, std::fmt::Display::fmt(&*(p as *const X), f));
ask!(HasDebug: crate::value::Show, [std::fmt::Debug] |p: *const (), f: &mut std::fmt::Formatter<'_>| std::fmt::Result, std::fmt::Debug::fmt(&*(p as *const X), f));
ask!(HasEq: unsafe fn(*const (), *const ()) -> bool, [PartialEq] |a: *const (), b: *const ()| bool, *(a as *const X) == *(b as *const X));
ask!(HasOrd: unsafe fn(*const (), *const ()) -> std::cmp::Ordering, [Ord] |a: *const (), b: *const ()| std::cmp::Ordering, (*(a as *const X)).cmp(&*(b as *const X)));
ask!(HasPart: unsafe fn(*const (), *const ()) -> Option<std::cmp::Ordering>, [PartialOrd] |a: *const (), b: *const ()| Option<std::cmp::Ordering>, (*(a as *const X)).partial_cmp(&*(b as *const X)));
ask!(IsError: unsafe fn(*const ()) -> V, [std::error::Error] |p: *const ()| V, match std::error::Error::source(&*(p as *const X)) { None => none(), Some(e) => some(dyn_error(e)) });
ask!(AsError: unsafe fn(*const ()) -> V, [AsRef<dyn std::error::Error>] |p: *const ()| V, match (*(p as *const X)).as_ref().source() { None => none(), Some(e) => some(dyn_error(e)) });

trait IsCopy { const F: bool; }
impl<X> IsCopy for X { default const F: bool = false; }
impl<X: Copy> IsCopy for X { const F: bool = true; }

/// `*x` of a `Copy` type runs no `clone`, which may be one of the app's.
unsafe fn bits<X>(p: *const ()) -> *mut () { let mut b = Box::new(std::mem::MaybeUninit::<X>::uninit()); std::ptr::copy_nonoverlapping(p as *const X, b.as_mut_ptr(), 1); Box::into_raw(b) as *mut () }
/// The table of what it points to is asked for when it is needed, so types may point at each other.
fn table<X>() -> &'static Vt { <X as crate::any::Shape>::TABLE }
type Next = (unsafe fn(*const ()) -> *const (), fn() -> &'static Vt);
trait HasDeref { const F: Option<Next>; }
impl<X> HasDeref for X { default const F: Option<Next> = None; }
impl<X: Deref> HasDeref for X where X::Target: Sized { const F: Option<Next> = { unsafe fn f<X: Deref>(p: *const ()) -> *const () where X::Target: Sized { &**(p as *const X) as *const X::Target as *const () } Some((f::<X>, table::<X::Target>)) }; }

trait IsPlain: Sized { const F: Option<Plain<Self>>; }
impl<X> IsPlain for X { default const F: Option<Plain<X>> = None; }
impl<X: Conv> IsPlain for X { const F: Option<Plain<X>> = Some(Plain { to: X::to_v, by: X::ref_v, from: X::from_v, ok: X::ok, text: X::TEXT, see: X::SEE }); }

trait IsMine: Sized { const F: Option<Mine<Self>>; }
impl<X> IsMine for X { default const F: Option<Mine<X>> = None; }
impl<X: App> IsMine for X { const F: Option<Mine<X>> = Some(Mine { me: X::me, key: X::KEY, view: X::view, store: X::store, build: X::build, copy: X::copy }); }

impl<X> Known for X {
    const PLAIN: Option<Plain<X>> = <X as IsPlain>::F;
    const MINE: Option<Mine<X>> = <X as IsMine>::F;
    const VT: &'static Vt = &Vt {
        copy: <X as IsCopy>::F,
        key: match <X as IsMine>::F { Some(m) => m.key, None => "" },
        me: match <X as IsMine>::F { Some(m) => Some(m.me), None => None },
        clone: if <X as IsCopy>::F { Some(bits::<X>) } else { <X as HasClone>::F }, display: <X as HasDisplay>::F, debug: <X as HasDebug>::F, eq: <X as HasEq>::F, cmp: <X as HasOrd>::F, part: <X as HasPart>::F,
        source: match <X as IsError>::F { None => <X as AsError>::F, s => s },
        deref: <X as HasDeref>::F,
        prim: match <X as IsPlain>::F { Some(p) if !p.text => Some(unsafe { opener(p.by) }), _ => None },
        open: match (<X as IsPlain>::F, <X as IsMine>::F) { (Some(p), _) if p.text => Some(text_open), (_, Some(m)) => Some(unsafe { opener(m.view) }), _ => None },
        store: match (<X as IsPlain>::F, <X as IsMine>::F) { (Some(p), _) if p.text => Some(text_store), (_, Some(m)) => Some(unsafe { storer(m.store) }), _ => None },
        make: Some(crate::any::make::<X>),
        assign: Some((<X as Of>::replace_field, <X as Known>::HOW)),
        ..<X as Known>::BLANK
    };
}

// Text is the only plain value that is looked into.
unsafe fn text_open(p: *const ()) -> V { <String as Conv>::ref_v(&*(p as *const String)) }
unsafe fn text_store(p: *mut (), v: &V) -> Option<bool> { let x = &mut *(p as *mut String); let gone = vacant(x); if !gone && same(&<String as Conv>::ref_v(x), v) { return Some(false); } let n = <String as Conv>::from_v(v.clone())?; Of::set(x, n, gone, false); Some(true) }
