//! What rustc knows about a type: can it be cloned, printed, compared, what does it point to?
//!
//! Answered by specialization: the general `impl` says no, the one with the bound says yes.
//! That is not in stable Rust, so this file is only in the part that goes into apps, which
//! `ws.rs` compiles with `RUSTC_BOOTSTRAP`. It is worth it: every answer is a constant, made
//! once for a type, where macros would have to ask again wherever a value is handed over.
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
ask!(HasClone: unsafe fn(*const (), *mut ()), [Clone] |p: *const (), to: *mut ()|, (to as *mut X).write((*(p as *const X)).clone()));
ask!(HasDisplay: crate::value::Show, [std::fmt::Display] |p: *const (), f: &mut std::fmt::Formatter<'_>| std::fmt::Result, std::fmt::Display::fmt(&*(p as *const X), f));
ask!(HasDebug: crate::value::Show, [std::fmt::Debug] |p: *const (), f: &mut std::fmt::Formatter<'_>| std::fmt::Result, std::fmt::Debug::fmt(&*(p as *const X), f));
ask!(HasEq: unsafe fn(*const (), *const ()) -> bool, [PartialEq] |a: *const (), b: *const ()| bool, *(a as *const X) == *(b as *const X));
ask!(HasOrd: unsafe fn(*const (), *const ()) -> std::cmp::Ordering, [Ord] |a: *const (), b: *const ()| std::cmp::Ordering, (*(a as *const X)).cmp(&*(b as *const X)));
ask!(HasPart: unsafe fn(*const (), *const ()) -> Option<std::cmp::Ordering>, [PartialOrd] |a: *const (), b: *const ()| Option<std::cmp::Ordering>, (*(a as *const X)).partial_cmp(&*(b as *const X)));
ask!(IsError: unsafe fn(*const ()) -> V, [std::error::Error] |p: *const ()| V, match std::error::Error::source(&*(p as *const X)) { None => none(), Some(e) => some(dyn_error(e)) });
ask!(Notices: unsafe fn(*mut ()), [std::ops::DerefMut] |p: *mut ()|, { let _ = std::ops::DerefMut::deref_mut(&mut *(p as *mut X)); });
ask!(HasText: unsafe fn(*const ()) -> *const str, [Deref<Target = str>] |p: *const ()| *const str, &**(p as *const X) as *const str);
ask!(AsError: unsafe fn(*const ()) -> V, [AsRef<dyn std::error::Error>] |p: *const ()| V, match (*(p as *const X)).as_ref().source() { None => none(), Some(e) => some(dyn_error(e)) });

trait IsCopy { const F: bool; }
impl<X> IsCopy for X { default const F: bool = false; }
impl<X: Copy> IsCopy for X { const F: bool = true; }

/// The table of what it points to is asked for when it is needed, so types may point at each other.
pub fn table<X>() -> &'static Vt { <X as crate::any::Shape>::TABLE }
type Next = (unsafe fn(*const ()) -> *const (), fn() -> &'static Vt);
trait HasDeref { const F: Option<Next>; }
impl<X> HasDeref for X { default const F: Option<Next> = None; }
impl<X: Deref> HasDeref for X where X::Target: Sized { const F: Option<Next> = { unsafe fn f<X: Deref>(p: *const ()) -> *const () where X::Target: Sized { &**(p as *const X) as *const X::Target as *const () } Some((f::<X>, table::<X::Target>)) }; }

/// It is a list for whoever wants a `&[E]`: a `Cow<[E]>`, or one with room for a few.
trait HasRow { const F: Option<(unsafe fn(*const ()) -> (*const (), usize), std::any::TypeId)>; }
impl<X> HasRow for X { default const F: Option<(unsafe fn(*const ()) -> (*const (), usize), std::any::TypeId)> = None; }
impl<X: Deref<Target = [E]>, E> HasRow for X { const F: Option<(unsafe fn(*const ()) -> (*const (), usize), std::any::TypeId)> = { unsafe fn f<X: Deref<Target = [E]>, E>(p: *const ()) -> (*const (), usize) { let l: &[E] = &**(p as *const X); (l.as_ptr() as *const (), l.len()) } Some((f::<X, E>, id::<E>())) }; }

/// That list, to be changed where it is.
trait HasPlaces { const F: Option<unsafe fn(*mut ()) -> V>; }
impl<X> HasPlaces for X { default const F: Option<unsafe fn(*mut ()) -> V> = None; }
impl<X: std::ops::DerefMut<Target = [E]>, E> HasPlaces for X { const F: Option<unsafe fn(*mut ()) -> V> = { unsafe fn f<X: std::ops::DerefMut<Target = [E]>, E>(p: *mut ()) -> V { let l: &mut [E] = &mut **(p as *mut X); <&mut [E] as crate::any::Shape>::to_v(l) } Some(f::<X, E>) }; }

trait HasDerefMut { const F: Option<unsafe fn(*mut ()) -> *const ()>; }
impl<X> HasDerefMut for X { default const F: Option<unsafe fn(*mut ()) -> *const ()> = None; }
impl<X: std::ops::DerefMut> HasDerefMut for X where X::Target: Sized { const F: Option<unsafe fn(*mut ()) -> *const ()> = { unsafe fn f<X: std::ops::DerefMut>(p: *mut ()) -> *const () where X::Target: Sized { &mut **(p as *mut X) as *mut X::Target as *const () } Some(f::<X>) }; }

trait IsPlain { const F: Option<Plain>; }
impl<X> IsPlain for X { default const F: Option<Plain> = None; }
impl<X: Conv> IsPlain for X { const F: Option<Plain> = Some(X::PLAIN); }

/// One of the app's own types.
#[derive(Clone, Copy)]
struct Mine { me: fn() -> &'static Me, key: &'static str, app: crate::of::App }
trait IsMine { const F: Option<Mine>; }
impl<X> IsMine for X { default const F: Option<Mine> = None; }
impl<X: crate::rt::App> IsMine for X { const F: Option<Mine> = {
    unsafe fn build<X: crate::rt::App>(p: *mut (), k: u32, f: &mut Parts) -> bool { match X::build(k, f) { Some(x) => { (p as *mut X).write(x); true } None => false } }
    Some(Mine { me: X::me, key: X::KEY, app: crate::of::App { each: unsafe { std::mem::transmute::<fn(&X, &mut Fields) -> u32, unsafe fn(*const (), &mut Fields) -> u32>(X::each) }, build: build::<X> } })
}; }

impl<X> Known for X {
    const VT: &'static Vt = &{
        let (plain, mine) = (<X as IsPlain>::F, <X as IsMine>::F);
        Vt {
            copy: <X as IsCopy>::F,
            key: match mine { Some(m) => m.key, None => "" },
            me: match mine { Some(m) => Some(m.me), None => None },
            // `*x` of a `Copy` type runs no `clone`, which may be one of the app's.
            clone: if <X as IsCopy>::F { None } else { <X as HasClone>::F }, display: <X as HasDisplay>::F, debug: <X as HasDebug>::F, eq: <X as HasEq>::F, cmp: <X as HasOrd>::F, part: <X as HasPart>::F,
            source: match <X as IsError>::F { None => <X as AsError>::F, s => s },
            deref: <X as HasDeref>::F, deref_mut: <X as HasDerefMut>::F, notices: <X as Notices>::F, text: <X as HasText>::F, list: <X as HasRow>::F, places: <X as HasPlaces>::F,
            prim: matches!(plain, Some(Plain { text: false, .. })),
            open: match (plain, mine) { (Some(p), _) if p.text => Some(text_open), (_, Some(_)) => Some(by_table), _ => None },
            app: match (plain, mine) { (None, Some(m)) => Some(m.app), _ => None },
            store: match plain { Some(p) if p.text => Some(text_store), _ => None },
            see: match plain { Some(p) => Some(p.see), None => None }, to: match plain { Some(p) => Some(p.to), None => None },
            how: match (plain, mine) { (Some(p), _) => How { plain: true, from: Some(p.make), copy: None, ok: Some(p.ok) }, (_, Some(_)) => How { plain: false, from: Some(crate::of::app_make), copy: Some(crate::of::app_copy), ok: None }, _ => How::NONE },
            assign: Assign::Any, by: <X as crate::any::Shape>::BY,
            ..<X as Known>::BLANK
        }
    };
}

// Text is the only plain value that is looked into.
unsafe fn text_open(p: *const ()) -> V { <String as Conv>::ref_v(&*(p as *const String)) }
unsafe fn text_store(p: *mut (), v: &V) -> Option<bool> { let x = &mut *(p as *mut String); let gone = vacant(x); if !gone && same(&<String as Conv>::ref_v(x), v) { return Some(false); } let n = <String as Conv>::from_v(v.clone())?; if gone { std::ptr::write(x, n) } else { *x = n } Some(true) }
