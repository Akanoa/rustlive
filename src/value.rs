use std::any::TypeId;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
use std::rc::{Rc, Weak};
pub use crate::list::{Items, Pairs};
pub use crate::text::{Keep, Str, Text};

/// Integer types. `Lit` is an integer literal whose type is not pinned down yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum T { Lit, I8, I16, I32, I64, Isize, U8, U16, U32, U64, Usize }

impl T {
    pub fn parse(s: &str) -> Option<T> {
        Some(match s {
            "i8" => T::I8, "i16" => T::I16, "i32" => T::I32, "i64" => T::I64, "isize" => T::Isize,
            "u8" => T::U8, "u16" => T::U16, "u32" => T::U32, "u64" => T::U64, "usize" => T::Usize,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            T::I8 => "i8", T::I16 => "i16", T::I32 | T::Lit => "i32", T::I64 => "i64", T::Isize => "isize",
            T::U8 => "u8", T::U16 => "u16", T::U32 => "u32", T::U64 => "u64", T::Usize => "usize",
        }
    }
    pub fn big(self) -> bool { matches!(self, T::U64 | T::Usize) }
    pub fn signed(self) -> bool { !matches!(self, T::U8 | T::U16 | T::U32 | T::U64 | T::Usize) }
    pub fn bits(self) -> u32 {
        match self { T::I8 | T::U8 => 8, T::I16 | T::U16 => 16, T::I32 | T::U32 | T::Lit => 32, _ => 64 }
    }
    pub fn wide(self, x: i64) -> i128 { if self.big() { x as u64 as i128 } else { x as i128 } }
    pub fn min(self) -> i128 { if self.signed() { -(1i128 << (self.bits() - 1)) } else { 0 } }
    pub fn max(self) -> i128 { if self.signed() { (1i128 << (self.bits() - 1)) - 1 } else { (1i128 << self.bits()) - 1 } }
    pub fn fits(self, x: i128) -> bool {
        if self == T::Lit { return x >= i64::MIN as i128 && x <= i64::MAX as i128; }
        x >= self.min() && x <= self.max()
    }
    pub fn wrap(self, x: i128) -> i64 {
        match self {
            T::I8 => x as i8 as i64, T::I16 => x as i16 as i64, T::I32 | T::Lit => x as i32 as i64,
            T::U8 => x as u8 as i64, T::U16 => x as u16 as i64, T::U32 => x as u32 as i64,
            _ => x as i64,
        }
    }
}

/// What `!0` is depends on its type: all the bits that there are.
/// The name of a type of whole numbers, also of one with 128 bits.
pub fn int(name: &str) -> bool { T::parse(name).is_some() || crate::wide::is(name) }
impl V { #[inline] pub fn typed(&mut self, t: T) { if let (V::Int(n, k @ T::Lit), true) = (self, t != T::Lit) { *k = t; if *n < 0 { *n = t.wrap(*n as i128); } } } }
#[derive(Clone)]
pub enum V {
    Unit,
    Bool(bool),
    Char(char),
    Int(i64, T),
    /// The two types that have 128 bits.
    W(Rc<crate::wide::Wide>),
    F(f64),
    /// Every step with one of these is rounded, so it is not an `f64` that is printed shorter.
    F32(f32),
    Str(Str),
    S(Rc<Text>),
    A(Rc<Arr>),
    D(Rc<Data>),
    M(Rc<MapV>),
    It(Rc<RefCell<It>>),
    Clo(Rc<Clo>),
    FnP(u32),
    Ctor(u32, u32),
    Range(Rc<(V, V, bool)>),
    /// A value owned by compiled code: a pool, a response, a pending future...
    Ext(Rc<Ext>),
    // `&mut` to something that has no identity of its own (ints, bools, ...).
    // The borrow checker guarantees the target outlives the reference.
    PStack(u32),
    PField(Rc<Data>, u32),
    PIdx(Rc<Arr>, u32),
    PMap(Rc<(Rc<MapV>, V)>),
}

// The machine code for this is made for every type again. Whatever does not depend on
// the type is in functions of its own here, and there are no closures: each comes with
// several functions that call it.
pub type Open = unsafe fn(*const ()) -> V;
/// Writes an opened value back. `None`: cannot. `Some(true)`: something changed.
pub type Store = unsafe fn(*mut (), &V) -> Option<bool>;
/// What it is while it stays where it is. `true`: it is behind a `&`, so nobody writes there.
pub type See = unsafe fn(*const (), bool, &'static Vt) -> V;
/// Takes it out of there.
pub type Give = unsafe fn(*mut (), &'static Vt) -> V;
/// A new one there, where there is none.
pub type Make = unsafe fn(*mut (), V, &'static Vt) -> bool;
/// Could this become one? `true`: something that points to one is enough.
pub type Fits = fn(&V, bool, &'static Vt) -> bool;
/// How to make one of a plain value, or one of the app's own types. `copy` leaves the value as it is.
#[derive(Clone, Copy)]
pub struct How { pub plain: bool, pub from: Option<Make>, pub copy: Option<Make>, pub ok: Option<fn(&V) -> bool> }
impl How { pub const NONE: How = How { plain: false, from: None, copy: None, ok: None }; }
/// What `take` and the like found for a `T`: nothing, a box that is ours now, or a place
/// to read it from, which nobody else will.
pub enum Got { No, Boxed(*mut ()), Read(*const ()) }
impl Got {
    /// Moves it there.
    pub unsafe fn into(self, to: *mut (), vt: &Vt) -> bool { match self { Got::No => false, Got::Boxed(p) => { copy(p, to, vt.size); vt.free(p); true } Got::Read(p) => { copy(p, to, vt.size); true } } }
}
pub(crate) unsafe fn copy(from: *const (), to: *mut (), n: usize) { std::ptr::copy(from as *const u8, to as *mut u8, n) }
/// Tells types apart. Unlike `TypeId::of` it takes any type: how long its references live is
/// not a part of the answer, and where that matters, generated code is made to say so.
#[cfg(feature = "live")]
pub const fn id_of<X>() -> TypeId { crate::ask::id::<X>() }
#[cfg(not(feature = "live"))]
pub const fn id_of<X>() -> TypeId { TypeId::of::<()>() }
/// What we know about a compiled type `T` at run time: `Known::VT`, for which rustc says
/// which traits `T` implements.
/// Prints the value there, in the way that the formatter asks for.
pub type Show = unsafe fn(*const (), &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
pub struct Shown(pub *const (), pub Show);
impl std::fmt::Display for Shown { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unsafe { (self.1)(self.0, f) } } }
pub struct Vt {
    pub id: TypeId,
    pub ty: fn() -> &'static str,
    pub size: usize,
    pub align: usize,
    /// `T: Copy`
    pub copy: bool,
    /// Our name for it, if it is one of the app's own types.
    pub key: &'static str,
    /// And the crate that calls it so.
    pub me: Option<fn() -> &'static crate::rt::Me>,
    /// Right there, if that does something.
    pub drop: Option<unsafe fn(*mut ())>,
    /// Another one, to there. With `copy`, that is only what is in memory.
    pub clone: Option<unsafe fn(*const (), *mut ())>,
    pub display: Option<Show>,
    pub debug: Option<Show>,
    pub eq: Option<unsafe fn(*const (), *const ()) -> bool>,
    pub cmp: Option<unsafe fn(*const (), *const ()) -> Ordering>,
    pub part: Option<unsafe fn(*const (), *const ()) -> Option<Ordering>>,
    /// A number, `bool` or `char`.
    pub prim: bool,
    /// Look inside: fields as they are in memory, not copies.
    pub open: Option<Open>,
    /// It is a list.
    pub row: Option<crate::list::Row>,
    /// It is a map or a set.
    pub book: Option<crate::list::Book>,
    /// It is an `Option` or a `Result`, or a tuple.
    pub sum: Option<crate::of::Sum>,
    pub tup: Option<&'static [(usize, &'static Vt)]>,
    /// It is one of the app's own types, and that is how to find its parts and to make a new one of them.
    pub app: Option<crate::of::App>,
    pub store: Option<Store>,
    /// How to convert it, if that is not simply to say where it is: see `of.rs`.
    pub see: Option<See>,
    pub to: Option<Give>,
    pub make: Option<Make>,
    pub fits: Option<Fits>,
    pub arg: Option<fn(V, bool, &'static Vt) -> Option<crate::of::Raw>>,
    pub how: How,
    /// This table says nothing of its parts, but that one does.
    pub by: Option<fn() -> &'static Vt>,
    /// It can be replaced: by what can become one, or only by another one.
    pub assign: Assign,
    /// For errors: what caused it.
    pub source: Option<unsafe fn(*const ()) -> V>,
    /// `T: Deref`, with what it points to.
    pub deref: Option<(unsafe fn(*const ()) -> *const (), fn() -> &'static Vt)>,
    pub deref_mut: Option<unsafe fn(*mut ()) -> *const ()>,
    /// The same, only for what that does besides. Also for what has no size.
    pub notices: Option<unsafe fn(*mut ())>,
    /// It is a text for whoever wants one: an `Atom` with a `Deref<Target = str>`.
    pub text: Option<unsafe fn(*const ()) -> *const str>,
    /// The same for a list, and of what.
    pub list: Option<(unsafe fn(*const ()) -> (*const (), usize), TypeId)>,
    /// The same to be changed, by way of its `deref_mut`.
    pub places: Option<unsafe fn(*mut ()) -> V>,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Assign { No, Whole, Any }
impl Vt {
    /// What rustc calls it.
    pub fn rust(&self) -> &'static str { (self.ty)() }
    /// Dropping one does something.
    #[inline]
    pub fn drops(&self) -> bool { self.drop.is_some() }
    /// We know its parts, and it is not one of the app's own types.
    pub fn shaped(&self) -> bool { self.open.is_some() && self.key.is_empty() && !self.how.plain }
    pub fn clones(&self) -> bool { self.copy || self.clone.is_some() }
    /// `clone`, into a box.
    unsafe fn cloned(&self, p: *const ()) -> *mut () { let q = self.room(); match self.clone { Some(f) if !self.copy => f(p, q), _ => copy(p, q, self.size) } q }
    fn layout(&self) -> std::alloc::Layout { unsafe { std::alloc::Layout::from_size_align_unchecked(self.size, self.align) } }
    /// A place for one, as a `Box` has it.
    pub fn room(&self) -> *mut () { if self.size == 0 { return self.align as *mut (); } let p = unsafe { std::alloc::alloc(self.layout()) }; if p.is_null() { std::alloc::handle_alloc_error(self.layout()) } p as *mut () }
    /// Without what was in there.
    pub unsafe fn free(&self, p: *mut ()) { if self.size > 0 { std::alloc::dealloc(p as *mut u8, self.layout()) } }
    /// Like a `Box` that goes.
    pub unsafe fn end(&self, p: *mut ()) { struct Free<'a>(&'a Vt, *mut ()); impl Drop for Free<'_> { fn drop(&mut self) { unsafe { self.0.free(self.1) } } } let _f = Free(self, p); if let Some(d) = self.drop { d(p) } }
    /// There is a way to write what the interpreter has of it.
    fn stores(&self) -> bool { self.store.is_some() || self.row.is_some() || self.book.is_some() || self.sum.is_some() || self.tup.is_some() || self.app.is_some() }
    unsafe fn store_in(&'static self, p: *mut (), v: &V) -> Option<bool> { if let Some(s) = self.store { return s(p, v); } if let Some(r) = &self.row { return r.store(p, v); } if let Some(b) = &self.book { return b.store(p, v); } if let Some(s) = &self.sum { return s.store(p, v, self); } if let Some(a) = &self.app { return a.store(p, v, self); } crate::of::tup_store(p, v, self.tup?) }
    /// What the program at hand calls it.
    pub fn name(&self) -> &'static str { match self.me { Some(m) => m().name(self.key), None => self.key } }
    /// A crate may get values of types it cannot know: not its own, not of a crate it uses.
    fn known(&self) -> bool { self.me.map_or(true, |m| m().tid(self.key) != u32::MAX) }
}
/// Memory that belongs to us, freed when nothing points into it any more.
struct Mem { ptr: Cell<*mut ()>, own: Cell<bool>, /** It is ours, but never freed: somebody may still have a reference into it. */ kept: Cell<bool>, /** Something was moved out of it, and what is there now is not in it yet. */ left: Cell<bool>, /** A part of it was moved to somebody else, so it cannot be dropped as a whole. */ part: Cell<bool>, born: u64, vt: &'static Vt }
impl Drop for Mem { fn drop(&mut self) {
    if self.ptr.get().is_null() { return; }
    if self.own.get() { unsafe { self.vt.end(self.ptr.get()) } }
    // Who had the last of it was not the one that it was a part of.
    else if self.part.get() && !std::thread::panicking() { if let V::Ext(x) = Ext::make(self.vt, self.ptr.get(), None, Weak::new(), false, None) { x.rest(Some(x.home())); x.ptr.set(std::ptr::null_mut()); } }
} }
/// A value in compiled code's memory. Reading a field gives another of these that
/// points at the field, so nothing is copied and nothing needs to be cloneable.
/// Numbers, text and the shape of `Vec`s and enums are cached in `seen`, and
/// written back before compiled code looks at the memory again.
pub struct Ext {
    pub vt: &'static Vt,
    ptr: Cell<*mut ()>,
    mem: Option<Rc<Mem>>,
    seen: RefCell<Option<V>>,
    /// The list or map that is this one, if somebody has it. It keeps us, and not the other way round, as
    /// long as it has nothing itself. With its elements that somebody has.
    arr: RefCell<Weak<Arr>>,
    map: RefCell<Weak<MapV>>,
    pub(crate) kids: RefCell<crate::list::Kids>,
    /// Its fields that somebody asked for, if only compiled code can look into it.
    parts: RefCell<Vec<Rc<Ext>>>,
    /// The value this one is a part of, and itself.
    root: Weak<Ext>,
    /// Where it went, if that was into something in the app's memory: `l.push(x); l.sort()`, while
    /// `sort` still looks at `x`. It keeps nothing alive.
    went: RefCell<Weak<Ext>>,
    /// In which `flush` it was taken, if it was one.
    taken: Cell<u64>,
    me: Weak<Ext>,
    /// Behind a `&mut` that is there: this is not a part of what we were looking into.
    far: Cell<bool>,
    /// It was made of one of our values for a call. So nobody else has what is in there.
    pub made: Cell<bool>,
    /// Somebody still has the value of ours that went here, and finds this one by it: see `LEADS`.
    led: Cell<bool>,
    /// Behind a `&`: never written to.
    pub shared: bool,
    busy: Cell<bool>,
    /// The arguments of the call that returned this reference. They keep it valid.
    owner: Option<Rc<Vec<V>>>,
}
#[derive(Clone, Default)]
pub struct Ctx { mem: Option<Rc<Mem>>, root: Weak<Ext>, shared: bool, owner: Option<Rc<Vec<V>>> }
impl Ctx {
    pub fn now(shared: bool) -> Ctx { CTX.with(|c| match &*c.borrow() { Some(c) => Ctx { mem: c.mem.clone(), root: c.root.clone(), shared: shared || c.shared, owner: c.owner.clone() }, None => Ctx { shared, ..Ctx::default() } }) }
    pub fn shared(&self) -> bool { self.shared }
    /// Something that is in the same place.
    pub fn like(&self, p: *mut (), vt: &'static Vt) -> V { Ext::make(vt, p, self.mem.clone(), self.root.clone(), self.shared, self.owner.clone()) }
}
/// What is lent while `f` runs belongs to nobody (`None`) or to these values.
#[inline(always)]
pub fn lending<X>(owner: Option<Rc<Vec<V>>>, f: impl FnOnce() -> X) -> X { let _b = lend_to(owner); f() }
/// The same for as long as this lives.
pub struct Lent(Option<Ctx>);
impl Drop for Lent { fn drop(&mut self) { CTX.with(|c| *c.borrow_mut() = self.0.take()); } }
/// All that is used here has to be there before a value of the app that is dropped when the thread ends.
pub fn first() { CTX.with(|_| {}); MOVED.with(|_| {}); PLACES.with(|_| {}); ALIASES.with(|_| {}); WENT.with(|_| {}); LEADS.with(|_| {}); WATCHED.with(|_| {}); PUT_IN.with(|_| {}); SETTLING.with(|_| {}); WAYS.with(|_| {}); SEEN.with(|_| {}); }
/// The thread ends.
pub fn last() { let _ = CTX.try_with(|c| c.take()); }
pub fn lend_to(owner: Option<Rc<Vec<V>>>) -> Lent { Lent(CTX.with(|c| c.replace(owner.map(|o| Ctx { owner: Some(o), ..Default::default() })))) }
thread_local! {
    /// There have been values here for which it matters when they are dropped.
    pub static HELD: Cell<bool> = const { Cell::new(false) };
    static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
    /// Places in compiled memory whose value has been moved out and not yet replaced, and how much that was.
    static MOVED: RefCell<std::collections::BTreeMap<usize, usize>> = const { RefCell::new(std::collections::BTreeMap::new()) };
}
/// Was this place, or a part of it, moved out? Asking resets it: the caller writes a new value.
#[inline(always)]
pub fn vacant<X>(p: *const X) -> bool { vacant_in(p as usize, std::mem::size_of::<X>()) }
pub fn vacant_in(a: usize, n: usize) -> bool {
    MOVED.with(|m| { let mut m = m.borrow_mut(); if m.is_empty() { return false; } let l: Vec<(usize, usize)> = m.range(a..a + n.max(1)).map(|x| (*x.0, *x.1)).collect(); for x in &l { m.remove(&x.0); } if !l.is_empty() { FILLED.with(|f| if let Some(f) = &mut *f.borrow_mut() { f.extend(l.iter().copied()); }); } !l.is_empty() })
}
thread_local!(/** The empty places that were to be filled since `filling`. */ static FILLED: RefCell<Option<Vec<(usize, usize)>>> = const { RefCell::new(None) });
/// `f` writes into them. If it cannot, they are as empty as before.
pub fn filling(f: impl FnOnce() -> bool) -> bool {
    let was = FILLED.with(|x| x.replace(Some(vec![]))); let ok = f(); let l = FILLED.with(|x| x.replace(was)).unwrap_or_default();
    if ok { FILLED.with(|x| if let Some(x) = &mut *x.borrow_mut() { x.extend(l); }) } else { MOVED.with(|m| m.borrow_mut().extend(l)); }
    ok
}
/// Which one it is, for a value that the interpreter has made.
fn same_one(v: &V) -> usize { match v { V::D(x) => Rc::as_ptr(x) as usize, V::A(x) => Rc::as_ptr(x) as usize, V::M(x) => Rc::as_ptr(x) as usize, _ => 0 } }
thread_local!(/** Values of ours that got a place in memory, and which. */ static PLACES: RefCell<std::collections::HashMap<usize, Weak<Ext>>> = RefCell::default());
// ---- `&mut` that a function gave us ----
thread_local! {
    /// They point into something that we see as well, and what changes through them has to get there:
    /// no later than when the statement is over. After that it is whoever they borrow from who changes it.
    // Left alone at the end of a thread, when there is nothing to write back to.
    static ALIASES: RefCell<std::mem::ManuallyDrop<Vec<Rc<Ext>>>> = const { RefCell::new(std::mem::ManuallyDrop::new(vec![])) };
    static SOME: Cell<bool> = const { Cell::new(false) };
    /// Those that are being written just now. They can end while that happens, like all others.
    static SETTLING: RefCell<Vec<Weak<Ext>>> = const { RefCell::new(vec![]) };
}
#[inline(always)]
pub fn aliased() -> bool { SOME.with(|s| s.get()) }
impl V { fn hold(&self) { if let V::Ext(x) = self { ALIASES.with(|l| l.borrow_mut().push(x.clone())); SOME.with(|s| s.set(true)); } } }
/// Does somebody else have what is in it, or a part of that?
fn used(v: &V) -> bool { match v { V::A(x) => Rc::strong_count(x) > 1, V::D(x) => Rc::strong_count(x) > 1 || x.f.borrow().iter().any(|v| !matches!(v, V::Ext(_)) && used(v)), V::M(x) => Rc::strong_count(x) > 1, V::S(x) => Rc::strong_count(x) > 1, _ => false } }
/// The same, also of what is in the parts of it: the text in the second pair of a list.
fn in_use(v: &V) -> bool { match v { V::Ext(x) => Rc::strong_count(x) > 1 || busy_in(x), V::A(a) => used(v) || a.v.any(in_use), V::D(d) => used(v) || d.f.borrow().iter().any(in_use), V::M(m) => used(v) || m.m.any(in_use), _ => used(v) } }
fn busy_in(x: &Ext) -> bool { x.viewed() || x.kids.borrow().any(in_use) || x.seen.borrow().as_ref().map_or(false, in_use) }
fn settling() -> bool { SETTLING.with(|s| !s.borrow().is_empty()) }
/// Everything that was changed through one goes to memory, and whoever it was borrowed from sees it.
/// `now`: these are used again, so that nobody can use what was borrowed from them any more.
#[cold]
pub fn settle_aliases(now: &[V]) {
    let l = ALIASES.with(|l| std::mem::take(&mut **l.borrow_mut())); let mut stay = vec![];
    struct Done(usize); impl Drop for Done { fn drop(&mut self) { SETTLING.with(|s| s.borrow_mut().truncate(self.0)); } }
    let _done = SETTLING.with(|s| { let mut s = s.borrow_mut(); let n = s.len(); s.extend(l.iter().map(Rc::downgrade)); Done(n) });
    for x in l {
        // Whoever it is a part of does that.
        let part = x.root.upgrade().map_or(false, |r| r.knows());
        if !part && x.flush().is_none() { not_back(&x); panic!("rustlive: not supported: writing a changed {} back{}", x.vt.rust(), crate::rt::missed()); }
        let over = x.owner.iter().flat_map(|o| o.iter()).any(|o| if let V::Ext(o) = o { now.iter().any(|n| match n { V::Ext(n) => Rc::ptr_eq(n, o) || n.at(o.addr(), o.vt.id), n => same_one(n) != 0 && o.is_view(same_one(n)) }) } else { false });
        if over { x.close(); continue; }
        if part { stay.push(x); continue; }
        // Parts of it that somebody has go on without it.
        if !x.seen.borrow().as_ref().map_or(false, used) && !x.viewed() {
            let seen = x.seen.borrow_mut().take();
            for (_, k) in x.kids.take().all() { if let V::Ext(k) = k { if !k.shared && k.opens() && (Rc::strong_count(&k) > 1 || busy_in(&k)) { stay.push(k); } } }
            fn parts(v: &V, out: &mut Vec<Rc<Ext>>) { let mut one = |v: &V| if let V::Ext(x) = v { if !x.shared && x.opens() && (Rc::strong_count(x) > 1 || busy_in(x)) { out.push(x.clone()); } }; match v { V::A(a) => { a.v.any(|v| { one(v); false }); } V::D(d) => d.f.borrow().iter().for_each(&mut one), V::M(m) => { m.m.any(|v| { one(v); false }); } _ => {} } }
            if let Some(v) = &seen { parts(v, &mut stay); }
            if Rc::strong_count(&x) == 1 { continue; }
        }
        stay.push(x);
    }
    ALIASES.with(|l| { let mut l = l.borrow_mut(); l.append(&mut stay); SOME.with(|s| s.set(!l.is_empty())); });
}
/// Those of the function that called us, while this lives.
pub struct Outer(Vec<Rc<Ext>>);
impl Outer { pub fn new() -> Outer { Outer(if aliased() { SOME.with(|s| s.set(false)); ALIASES.with(|l| std::mem::take(&mut **l.borrow_mut())) } else { vec![] }) } }
impl Drop for Outer { fn drop(&mut self) { if !aliased() && self.0.is_empty() { return; } let mine = ALIASES.with(|l| std::mem::replace(&mut **l.borrow_mut(), std::mem::take(&mut self.0))); SOME.with(|s| s.set(ALIASES.with(|l| !l.borrow().is_empty()))); if std::thread::panicking() { std::mem::forget(mine); } } }
/// Its memory is not what they have seen of it any more: whatever they were borrowed from was changed, there
/// or in a part of it, and not through one of them. So nobody can use them again, and what was in a list
/// may be somewhere else by now.
#[cold]
fn over_for(x: &Ext) {
    let from = |a: &Ext, f: &dyn Fn(&Ext) -> bool| a.owner.iter().flat_map(|o| o.iter()).any(|o| matches!(o, V::Ext(o) if f(o)));
    let (at, to) = (x.addr() as usize, x.addr() as usize + x.vt.size);
    let changed = |o: &Ext| std::ptr::eq(o, x) || o.at(x.addr(), x.vt.id) || {
        let start = o.addr() as usize;
        (x.root.as_ptr() == o.me.as_ptr() || start != 0 && start <= at && to <= start + o.vt.size) && !from(x, &|b| std::ptr::eq(b, o))
    };
    let l: Vec<Rc<Ext>> = ALIASES.with(|l| l.borrow().iter().cloned().collect::<Vec<_>>()).into_iter().chain(SETTLING.with(|s| s.borrow().iter().filter_map(|a| a.upgrade()).collect::<Vec<_>>())).collect();
    for a in l { if from(&a, &changed) { a.end(); } }
}
// ---- Whose is it? ----
// An `Ext` stands for a value in its place as well as for a reference to one. Whoever takes one out
// of a list, or puts something else there, has to know: the value is moved or dropped, and what a
// reference points to is not.
/// What the value that this is or that this is a part of is called: see `at_home`.
///
/// Its parts say what they are a part of: this one, or what this one is a part of itself. That may be
/// gone by now, and then parts seen before that say one thing, and later ones the other.
pub type Home = [*const Ext; 2];
pub fn home(v: &V) -> Option<Home> { if let V::Ext(x) = v { Some(x.home()) } else { None } }
/// It is a part of that, where it was from the start.
fn at_home(v: &V, home: Option<Home>) -> bool { matches!((v, home), (V::Ext(x), Some(h)) if !x.shared && !x.far.get() && !x.alone() && h.contains(&x.root.as_ptr()) && !x.ptr.get().is_null()) }
/// Nobody else has it, or a part of it.
pub(crate) fn lone(v: &V) -> bool {
    match v {
        V::A(a) => Rc::strong_count(a) == 1 && a.v.lone(), V::D(d) => Rc::strong_count(d) == 1 && d.f.borrow().iter().all(lone), V::M(m) => Rc::strong_count(m) == 1 && m.m.lone(), V::S(s) => Rc::strong_count(s) == 1,
        V::Ext(x) => x.shared || x.far.get() || lone_part(x),
        _ => true,
    }
}
/// The same for one that a list has.
pub(crate) fn lone_part(x: &Rc<Ext>) -> bool { Rc::strong_count(x) == 1 && x.lone_in() }
/// Memory is about to be overwritten or to go. Texts that somebody else has (`had`: how many we have
/// ourselves) are still in there.
pub(crate) fn stays(v: &V, had: usize) {
    match v {
        V::S(s) => if s.is_view() && Rc::strong_count(s) > had { s.all(); },
        V::D(d) => { let had = if Rc::strong_count(d) > had { 0 } else { 1 }; if let Ok(f) = d.f.try_borrow() { f.iter().for_each(|v| stays(v, had)) } }
        V::A(a) if !a.v.is_view() => { let had = if Rc::strong_count(a) > had { 0 } else { 1 }; if let Ok(l) = a.v.try_borrow() { l.iter().for_each(|v| stays(v, had)) } }
        V::M(m) if !m.m.is_view() => { let had = if Rc::strong_count(m) > had { 0 } else { 1 }; if let Ok(l) = m.m.try_borrow() { l.values().for_each(|v| stays(v, had)) } }
        _ => {}
    }
}
/// It was taken out of where it was: it gets a place of its own.
pub fn out(v: V, home: Option<Home>) -> V { stays(&v, 0); if at_home(&v, home) { if let V::Ext(x) = &v { if x.vt.drops() { if let Some(n) = x.ended() { return n; } } } } v }
/// The same for a key of a set. While it is in there, nobody can change it.
pub fn out_key(v: V, home: Option<Home>) -> V {
    let v = match (&v, home) { (V::Ext(x), Some(h)) if x.shared && !x.whole() && h.contains(&x.root.as_ptr()) && !x.ptr.get().is_null() => Ext::make(x.vt, x.ptr.get(), x.mem.clone(), x.root.clone(), false, x.owner.clone()), _ => v };
    out(v, home)
}
/// Something else takes its place, or nothing: it is dropped now, unless somebody has a part of it.
pub fn over(v: V, home: Option<Home>) { stays(&v, 1); if at_home(&v, home) && lone(&v) { if let V::Ext(x) = v { if x.vt.drops() { drop(x.ended()); } } } }
/// The same as `out`, for a place that is filled again at once.
pub fn leave(v: V, home: Option<Home>) -> V { stays(&v, 0); if at_home(&v, home) { if let V::Ext(x) = &v { if let Some(n) = x.move_out() { return n; } } } v }
/// It is in memory that somebody else will free, and not before they are done with whatever we give them.
pub fn lent(v: &V) -> bool { match v { V::Ext(x) => x.mem.as_ref().map_or(true, |m| m.kept.get()) && x.owner.iter().flat_map(|o| o.iter()).all(lent), V::Str(s) => s.is_lent(), V::S(s) => s.is_lent(), _ => true } }
/// It is no part of a text of ours, which goes when we are done with it.
/// From here on, nothing that was made for a call goes either.
pub fn stays_there(v: &V) -> bool { match v { V::Ext(x) => x.owner.iter().flat_map(|o| o.iter()).all(|o| match o { V::Str(s) => s.is_lent(), V::S(s) => s.is_lent(), V::Ext(e) => { if e.made.get() { e.keep(); } stays_there(o) } _ => true }), _ => true } }
/// Those are not only texts, in which nothing changes.
fn lent_by(o: &[V]) -> bool { o.iter().any(|v| matches!(v, V::Ext(_))) }
/// A `&mut` that compiled code gave, into something that we have as well. What changes in there is seen at once.
pub fn lasts(v: V) -> V { if let V::Ext(x) = &v { if x.owner.as_ref().map_or(false, |o| lent_by(o)) && !x.shared { v.hold(); } } v }
/// What a `&mut` in a value points to.
///
/// It is no part of who has it, and can be taken out of there: `self.next.take()`. So it brings what
/// changed in it by itself.
pub fn far(v: V) -> V {
    let v = match &v { V::Ext(x) if !x.shared && x.has_root() => Ext::make(x.vt, x.ptr.get(), x.mem.clone(), Weak::new(), false, x.owner.clone()), _ => v };
    if let V::Ext(x) = &v { x.far.set(true); if x.owner.as_ref().map_or(false, |o| lent_by(o)) && !x.shared && x.opens() && x.alone() { v.hold(); } } v
}
/// Where a value was moved out of, that is not in the place that we look at but behind a `Box`.
/// Asking resets it, as with `vacant`: see `hole` for a question only.
pub fn hollow(v: &V) -> bool { matches!(v, V::Ext(x) if vacant_in(x.ptr.get() as usize, x.vt.size)) }
impl Drop for Ext { fn drop(&mut self) { if self.ptr.get().is_null() { self.gone(); return; } if let Some(m) = &self.mem { if m.part.get() && !m.own.get() && m.ptr.get() == self.ptr.get() && !std::thread::panicking() { self.rest(Some(self.home())); return; } } if !self.shared && self.knows() && !self.has_root() && !OLD.with(|o| o.get()) && (self.owner.is_some() || self.far.get() || !self.opens() || self.mem.as_ref().map_or(false, |m| m.own.get() && (Rc::strong_count(m) > 1 || m.left.get()))) && !std::thread::panicking() {
        // Its parts go with it, and what they were changed to is in memory then.
        let _e = Ending(ENDING.with(|e| e.replace(self.me.as_ptr())));
        if self.flush().is_none() { if let Some(m) = self.mem.as_ref().filter(|m| m.left.get()) { if m.own.replace(false) && m.ptr.get() == self.ptr.get() { self.rest(Some(self.home())); } } }
        drop((self.seen.borrow_mut().take(), std::mem::take(&mut *self.parts.borrow_mut()), self.kids.take()));
    }
    // A `Splice` changes the list that it borrows when it goes.
    if let (Some(l), Some(m), true, false) = (&self.owner, &self.mem, self.vt.drops() && !self.shared && borrows(self.vt), std::thread::panicking()) { if m.own.get() && Rc::strong_count(m) == 1 && !m.ptr.get().is_null() { let _ = self.owners_first(); m.own.set(false); unsafe { m.vt.end(m.ptr.get()) }; for o in l.iter() { if let V::Ext(o) = o { o.touched(); } } } } } }
thread_local!(/** The one that is being dropped, and writes back what changed in it for the last time. */ static ENDING: Cell<*const Ext> = const { Cell::new(std::ptr::null()) });
struct Ending(*const Ext);
thread_local!(/** What is dropped now was replaced by what is in memory, and has nothing to write there. */ static OLD: Cell<bool> = const { Cell::new(false) });
struct Older(bool);
impl Drop for Older { fn drop(&mut self) { OLD.with(|o| o.set(self.0)); } }
impl Drop for Ending { fn drop(&mut self) { ENDING.with(|e| e.set(self.0)); } }
/// While something of ours goes into memory. Whoever has a part of it is told where that is when it is looked at again, see `follow`.
pub(crate) fn moving<X>(f: impl FnOnce() -> X) -> (X, u64) {
    let id = FLUSHES.with(|n| { n.set(n.get() + 1); n.get() }); let _back = Stored(FLUSH.with(|f| f.replace((id, 0)))); (f(), id)
}
/// And now it is looked at, as long as somebody has this.
pub(crate) fn moved(id: u64) -> Stored { FLUSH.with(|f| { let was = f.get(); if id != 0 { f.set((was.0, id)); } Stored(was) }) }
/// Until it was read again, that was the last time that something was written.
pub(crate) struct Stored((u64, u64));
impl Drop for Stored { fn drop(&mut self) { FLUSH.with(|f| f.set(self.0)); } }
impl Ext {
    /// It is a part of something that is still there, maybe for the last time.
    fn has_root(&self) -> bool { self.root.strong_count() > 0 || !self.alone() && ENDING.with(|e| e.get()) == self.root.as_ptr() }
    fn make(vt: &'static Vt, ptr: *mut (), mem: Option<Rc<Mem>>, root: Weak<Ext>, shared: bool, owner: Option<Rc<Vec<V>>>) -> V { V::Ext(Rc::new_cyclic(|me| Ext { vt, ptr: Cell::new(ptr), mem, seen: RefCell::default(), arr: RefCell::default(), map: RefCell::default(), kids: RefCell::default(), parts: RefCell::default(), root, went: RefCell::default(), taken: Cell::new(0), me: me.clone(), far: Cell::new(false), made: Cell::new(false), led: Cell::new(false), shared, busy: Cell::new(false), owner })) }
    fn boxed(vt: &'static Vt, p: *mut (), owner: Option<Rc<Vec<V>>>) -> V { HELD.with(|h| h.set(true)); Self::make(vt, p, Some(Rc::new(Mem { ptr: Cell::new(p), own: Cell::new(true), kept: Cell::new(false), left: Cell::new(false), part: Cell::new(false), born: crate::again::born(), vt })), Weak::new(), false, owner) }
    pub fn own<X>(x: X, vt: &'static Vt) -> V { let x = std::mem::ManuallyDrop::new(x); unsafe { Self::moved(&x as *const _ as *const (), vt) } }
    /// What is there is ours from now on, at another place.
    #[inline(never)]
    pub unsafe fn moved(p: *const (), vt: &'static Vt) -> V { let q = vt.room(); copy(p, q, vt.size); Self::owned(q, vt) }
    pub fn owned(p: *mut (), vt: &'static Vt) -> V { Self::boxed(vt, p, CTX.with(|c| c.borrow().as_ref().and_then(|c| c.owner.clone()))) }
    /// Points at a value somebody else owns: a caller, or the value we are looking into.
    pub fn lend(p: *const (), vt: &'static Vt, shared: bool) -> V {
        let (mem, root, up, owner) = CTX.with(|c| c.borrow().as_ref().map_or((None, Weak::new(), false, None), |c| (c.mem.clone(), c.root.clone(), c.shared, c.owner.clone())));
        let alias = owner.as_ref().map_or(false, |o| lent_by(o)) && !shared && !up && vt.open.is_some() && root.strong_count() == 0 && ENDING.with(|e| e.get().is_null() || e.get() != root.as_ptr());
        let v = Self::make(vt, p as *mut (), mem, root, shared || up, owner);
        if alias { v.hold(); }
        v
    }
    /// `v` is what the interpreter sees of it. If it was in another place before, that is over: what is
    /// still around of it would write what it was then.
    pub fn shows(&self, v: V) {
        let me = same_one(&v);
        PLACES.with(|p| { let mut p = p.borrow_mut();
            if p.len() > 64 { p.retain(|_, x| x.strong_count() > 0); }
            if let Some(old) = p.insert(me, self.me.clone()).and_then(|x| x.upgrade()) { if !std::ptr::eq(&*old, self) && old.is_view(me) { *old.seen.borrow_mut() = None; *old.arr.borrow_mut() = Weak::new(); *old.map.borrow_mut() = Weak::new(); } }
        });
        self.sees(v);
    }
    /// Two places for one value of ours.
    /// `v` is a part of it, where it was from the start.
    pub fn has(&self, v: &V) -> bool { at_home(v, Some(self.home())) }
    pub fn sees_same(&self, o: &Ext) -> bool { self.now().map_or(false, |n| n.sees_same(o)) || o.seen().map_or(false, |v| same_one(&v) != 0 && self.is_view(same_one(&v))) }
    fn is_view(&self, of: usize) -> bool { self.seen().map_or(false, |v| same_one(&v) == of) }
    fn seen(&self) -> Option<V> { self.seen.borrow().clone().or_else(|| self.arr.borrow().upgrade().map(V::A)).or_else(|| self.map.borrow().upgrade().map(V::M)) }
    /// Somebody has it as a list or map, and that is only the place.
    fn viewed(&self) -> bool { self.arr.borrow().strong_count() > 0 || self.map.borrow().strong_count() > 0 }
    /// `v` is nothing but the place where this is.
    fn is_seen_by(&self, v: &V) -> bool { match v { V::A(a) => a.v.views(self), V::M(m) => m.m.views(self), _ => false } }
    /// From now on, that is what the interpreter sees of it.
    fn sees(&self, v: V) {
        let me = self.is_seen_by(&v);
        *self.arr.borrow_mut() = match &v { V::A(a) if me => Rc::downgrade(a), _ => Weak::new() }; *self.map.borrow_mut() = match &v { V::M(m) if me => Rc::downgrade(m), _ => Weak::new() };
        let old = if me { self.seen.borrow_mut().take() } else { self.seen.replace(Some(v)) }; drop(old);
    }
    /// The list or map that is this one has everything itself now.
    pub fn asks(&self, l: *const ()) {
        let v = if let Some(a) = self.arr.borrow().upgrade() { if &a.v as *const Items as *const () != l { return; } V::A(a) } else if let Some(m) = self.map.borrow().upgrade() { if &m.m as *const Pairs as *const () != l { return; } V::M(m) } else { return };
        let k = self.kids.take(); self.sees(v); drop(k);
    }
    /// The interpreter knows something that is in there, or knew it a moment ago.
    fn knows(&self) -> bool { self.seen.borrow().is_some() || !self.parts.borrow().is_empty() || !self.kids.borrow().is_empty() }
    /// Nobody has anything that is in there.
    fn lone_in(&self) -> bool { !self.viewed() && self.parts.borrow().iter().all(lone_part) && !self.kids.borrow().any(|k| !lone(k)) && self.seen.borrow().as_ref().map_or(true, lone) }
    pub fn within<X>(&self, f: impl FnOnce() -> X) -> X {
        let root = if self.has_root() { self.root.clone() } else { self.me.clone() };
        struct Back(Option<Ctx>);
        impl Drop for Back { fn drop(&mut self) { CTX.with(|c| *c.borrow_mut() = self.0.take()); } }
        let _b = Back(CTX.with(|c| c.replace(Some(Ctx { mem: self.mem.clone(), root, shared: self.shared, owner: self.owner.clone() }))));
        f()
    }
    /// What `f` makes of it, or of what it derefs to, which has to be of this type.
    /// The same one each time, so that everybody sees what changed in it.
    pub fn part(&self, id: TypeId, at: usize, vt: &'static Vt) -> Option<V> {
        if let Some(n) = self.now() { return n.part(id, at, vt); }
        let p = self.find_as(id)?;
        let v = self.within(|| unsafe { crate::of::see_at((p as *const u8).add(at) as *const (), self.shared, vt) });
        let V::Ext(x) = &v else { return Some(v) };
        let mut l = self.parts.borrow_mut();
        if let Some(o) = l.iter().find(|o| o.ptr.get() == x.ptr.get() && o.vt.id == x.vt.id) { return Some(V::Ext(o.clone())); }
        l.push(x.clone()); Some(v)
    }
    pub fn addr(&self) -> *const () { match self.now() { Some(n) => n.addr(), None => self.ptr.get() } }
    pub fn at(&self, p: *const (), id: TypeId) -> bool { self.addr() == p && self.vt.id == id }
    #[inline(always)]
    pub fn is<X>(&self) -> bool { self.is_a(id_of::<X>()) }
    pub fn is_a(&self, id: TypeId) -> bool { self.vt.id == id && !self.addr().is_null() }
    /// The interpreter can look into it where it is.
    #[inline]
    pub fn opens(&self) -> bool { self.vt.open.is_some() }
    /// Nobody frees it before the program ends. For handing out a reference.
    pub fn keep(&self) { if let Some(m) = &self.mem { if m.own.replace(false) { m.kept.set(true); } } self.keep_owners(); }
    fn keep_owners(&self) { for o in self.owner.iter().flat_map(|o| o.iter()) { match o { V::Ext(o) => o.keep(), /* A text of ours, as numbers. */ V::Str(s) => if !s.is_lent() { std::mem::forget(s.clone()) }, V::S(s) => if !s.is_lent() { std::mem::forget(s.clone()) }, _ => {} } } }
    /// By value: moves it if all of it is ours or it cannot be cloned.
    /// Another one like it.
    pub fn clone_as(&self, id: TypeId) -> Got {
        if let Some(n) = self.now() { return n.clone_as(id); }
        if !self.is_a(id) || !self.vt.clones() { return Got::No; }
        self.sync();
        if borrows(self.vt) { self.keep_owners(); }
        Got::Boxed(unsafe { self.vt.cloned(self.ptr.get()) })
    }
    /// By value: moves it if all of it is ours or it cannot be cloned.
    pub fn take<X>(&self) -> Option<X> { crate::made!(|p| self.take_as(id_of::<X>()).into(p, <X as crate::rt::Known>::VT)) }
    pub fn take_as(&self, id: TypeId) -> Got {
        if let Some(n) = self.now() { return n.take_as(id); }
        if !self.is_a(id) { return Got::No; }
        self.sync();
        // From here on nobody knows how long it borrows from them, if it does.
        if borrows(self.vt) { self.keep_owners(); }
        let p = self.ptr.get();
        // All of it is ours, and Rust would move it: a copy would leave one too many behind.
        // Nothing happens when one of these goes, so what is in it can stay as well. Its `clone` may be the one that we run.
        if self.vt.copy || !self.vt.drops() { return Got::Read(p); }
        if self.vt.clones() && !self.whole() && !(crate::rt::may_take() && self.whole_or_kept()) { return Got::Boxed(unsafe { self.vt.cloned(p) }); }
        if self.shared { return Got::No; }
        self.leave(); self.ptr.set(std::ptr::null_mut()); self.taken.set(FLUSH.with(|f| f.get().0));
        let Some(m) = self.mem.as_ref().filter(|m| m.own.get()) else {
            // Out of a `Vec` or the like that has let go of it.
            MOVED.with(|m| m.borrow_mut().insert(p as usize, self.vt.size));
            return Got::Read(p);
        };
        m.own.set(false);
        if p != m.ptr.get() { m.part.set(true); MOVED.with(|m| m.borrow_mut().insert(p as usize, self.vt.size)); }
        // The first field is where all of it is, and the others are still in there.
        else if self.vt.id != m.vt.id && Rc::strong_count(m) > 1 { m.part.set(true); MOVED.with(|m| m.borrow_mut().insert(p as usize, self.vt.size)); }
        // Others still point into it: leave the memory where it is.
        if p == m.ptr.get() && Rc::strong_count(m) == 1 { Got::Boxed(p) } else { Got::Read(p) }
    }
    /// `mem::take` and friends: the value gets a place of its own, and the old
    /// place waits for a new value.
    pub fn move_out(&self) -> Option<V> {
        if let Some(n) = self.now() { return n.move_out(); }
        if self.ptr.get().is_null() || self.shared { return None; }
        if self.outside() { crate::again::did(); }
        self.flush()?; self.texts();
        if let Some(m) = &self.mem { m.left.set(true); }
        let p = self.ptr.get();
        let q = self.vt.room(); unsafe { copy(p, q, self.vt.size) };
        MOVED.with(|m| m.borrow_mut().insert(p as usize, self.vt.size));
        Some(Self::boxed(self.vt, q, self.owner.clone()))
    }
    /// Pointer to `X`, following `Deref` like the compiler would.
    #[inline(always)]
    pub fn find<X>(&self) -> Option<*mut X> { match self.find_as(id_of::<X>()) { Some(p) => Some(p as *mut X), None => None } }
    /// It is one of those, or `Deref`s to one.
    pub fn leads_to(&self, id: TypeId) -> bool { let mut vt = self.vt; if self.addr().is_null() { return false; } while vt.id != id { let Some((_, next)) = &vt.deref else { return false }; vt = next(); } true }
    pub fn find_as(&self, id: TypeId) -> Option<*mut ()> {
        if let Some(n) = self.now() { return n.find_as(id); }
        let (mut vt, mut n) = (self.vt, 0);
        if self.ptr.get().is_null() { return None; }
        while vt.id != id { vt = (vt.deref.as_ref()?.1)(); n += 1; }
        // Only now: it may be somewhere else afterwards.
        self.sync();
        let (mut p, mut vt) = (self.ptr.get() as *const (), self.vt);
        for _ in 0..n { let (f, next) = vt.deref.as_ref()?; p = unsafe { f(p) }; vt = next(); }
        Some(p as *mut ())
    }
    /// `*name` where a `Token` is needed and `Name` derefs to one. Only copies come out of a `Deref`.
    pub fn copy_as(&self, id: TypeId) -> Got {
        if let Some(n) = self.now() { return n.copy_as(id); }
        if self.ptr.get().is_null() { return Got::No; }
        self.sync();
        let (mut p, mut vt) = (self.ptr.get() as *const (), self.vt);
        while let Some((f, next)) = &vt.deref { p = unsafe { f(p) }; vt = next(); if vt.id == id { return if vt.copy { Got::Read(p) } else { Got::No }; } }
        Got::No
    }
    /// Where along the `Deref`s it can be looked into, e.g. `T` in `web::Form<T>`.
    fn level(&self) -> Option<(*const (), &'static Vt)> {
        let (mut p, mut vt) = (self.ptr.get() as *const (), self.vt);
        if p.is_null() { return None; }
        loop { if vt.open.is_some() { return Some((p, vt)); } let (f, next) = vt.deref.as_ref()?; p = unsafe { f(p) }; vt = next(); }
    }
    pub fn open(&self) -> Option<V> {
        if let Some(n) = self.now() { return n.open(); }
        if let Some(v) = self.seen() { return Some(v); }
        let (p, vt) = self.level()?;
        if !vt.known() { return None; }
        let v = self.fresh(p, vt); self.sees(v.clone());
        Some(v)
    }
    /// What is in there now. A list is not read, only where it is.
    fn fresh(&self, p: *const (), vt: &'static Vt) -> V {
        // If it is about to go, there is no place any more.
        if let Some(b) = &vt.book { let m = match self.me.upgrade() { Some(me) => Pairs::of(me), None => Pairs::new(self.within(|| unsafe { b.map(p) })) }; return V::M(Rc::new(MapV { m, set: b.set })); }
        if let Some(r) = &vt.row { let v = match self.me.upgrade() { Some(me) => Items::of(me), None => Items::new(self.within(|| unsafe { r.list(p) })) }; return V::A(Rc::new(Arr { v, copy: vt.copy && vt.rust().starts_with('['), part: r.part })); }
        self.within(|| unsafe { if let Some(a) = &vt.app { a.open(p, vt) } else if let Some(s) = &vt.sum { s.open(p) } else if let Some(t) = vt.tup { crate::of::tup_open(p, t) } else { vt.open.unwrap()(p) } })
    }
    /// It is a list, and what is in memory is all there is to know.
    #[inline]
    pub fn plain_row(&self) -> bool { self.vt.row.is_some() && self.seen.borrow().is_none() && !self.ptr.get().is_null() }
    /// Where the list is that this is, or that it leads to.
    pub fn row(&self) -> Option<(*const (), &'static crate::list::Row)> { if let Some(n) = self.now() { return n.row(); } let (p, vt) = self.level()?; Some((p, vt.row.as_ref()?)) }
    /// The same for a map.
    pub fn book(&self) -> Option<(*const (), &'static crate::list::Book)> { if let Some(n) = self.now() { return n.book(); } let (p, vt) = self.level()?; Some((p, vt.book.as_ref()?)) }
    /// The same element, which may be somewhere else now.
    pub fn is_at(&self, n: &Ext) { if self.ptr.get().is_null() { return; } if self.ptr.get() != n.ptr.get() { self.ptr.set(n.ptr.get()); } self.refresh(); }
    /// Something in here was changed right in memory.
    pub fn wrote(&self) { if aliased() || settling() { over_for(self); } for o in self.owner.iter().flat_map(|o| o.iter()) { if let V::Ext(o) = o { if !std::ptr::eq(&**o, self) { o.touched(); } } } }
    /// Those that somebody has are his now.
    fn texts(&self) { if let Ok(s) = self.seen.try_borrow() { if let Some(s) = &*s { stays(s, 1); } } let l = if let Ok(k) = self.kids.try_borrow() { k.held() } else { return }; for (_, k) in l { stays(&k, 2); } }
    /// What is here goes, and who still has the list keeps what is in it.
    fn leave(&self) { self.texts(); let (a, m) = (self.arr.borrow().upgrade(), self.map.borrow().upgrade()); if let Some(a) = a { if a.v.views(self) { a.v.all(); } } if let Some(m) = m { if m.m.views(self) { m.m.all(); } } }
    /// What a guard or smart pointer of another crate points to.
    pub fn inner(&self) -> Option<V> {
        if let Some(n) = self.now() { return n.inner(); }
        let p = self.ptr.get();
        if p.is_null() || self.opens() || !self.vt.key.is_empty() { return None; }
        let (f, next) = self.vt.deref.as_ref()?;
        Some(self.within(|| Self::lend(unsafe { f(p) }, next(), false)))
    }
    /// The same for a type of ours. The `deref` of another crate is not something that we could run, but it may well be edited there.
    /// `change`: with its `deref_mut`, which may want to know.
    pub fn derefs(&self, change: bool) -> Option<V> {
        if let Some(n) = self.now() { return n.derefs(change); }
        let (f, next) = self.vt.deref.as_ref()?; let p = self.addr(); if p.is_null() || change && self.shared { return None; }
        self.sync(); let to = if change { let f = self.vt.deref_mut?; let to = unsafe { f(p as *mut ()) }; self.touched(); to } else { unsafe { f(p) } };
        let v = self.within(|| Self::lend(to, next(), self.shared));
        let V::Ext(x) = &v else { return Some(v) }; Some(self.keeps(x))
    }
    /// The same one each time, as in `part`. What changed in it is written when this is.
    fn keeps(&self, x: &Rc<Ext>) -> V {
        let mut l = self.parts.borrow_mut();
        if let Some(o) = l.iter().find(|o| o.ptr.get() == x.ptr.get() && o.vt.id == x.vt.id) { return V::Ext(o.clone()); }
        l.push(x.clone()); V::Ext(x.clone())
    }
    /// Somebody comes to change what a type of others derefs to. Where that is, we know, but it may want to know as well.
    pub fn notices(&self) -> bool {
        if let Some(n) = self.now() { return n.notices(); }
        let p = self.addr(); let Some(f) = self.vt.notices.filter(|_| !p.is_null() && !self.shared) else { return false };
        self.sync(); unsafe { f(p as *mut ()) }; self.touched(); true
    }
    /// The list that it derefs to, to be changed.
    pub fn places(&self) -> Option<V> {
        if let Some(n) = self.now() { return n.places(); }
        let f = self.vt.places?; let p = self.addr(); if p.is_null() || self.shared { return None; }
        self.sync(); let v = self.within(|| unsafe { f(p as *mut ()) }); self.touched();
        match &v { V::Ext(x) => Some(self.keeps(x)), V::A(a) => match a.v.place() { Some(x) => { let _ = self.keeps(&x); Some(v.clone()) } None => Some(v) }, _ => Some(v) }
    }
    /// The list of these that it derefs to.
    pub fn list_of(&self, id: TypeId) -> Option<(*const (), usize)> {
        if let Some(n) = self.now() { return n.list_of(id); }
        let (f, _) = self.vt.list.filter(|l| l.1 == id)?; let p = self.addr(); if p.is_null() { return None; }
        self.sync(); Some(unsafe { f(p) })
    }
    /// The text that a type of others derefs to.
    pub fn text(&self) -> Option<*const str> {
        if let Some(n) = self.now() { return n.text(); }
        let f = self.vt.text?; let p = self.addr(); if p.is_null() { return None; }
        self.sync(); Some(unsafe { f(p) })
    }
    pub fn prim(&self) -> Option<V> { if !self.vt.prim { return None; } let p = self.addr(); if p.is_null() { None } else { Some(unsafe { crate::of::see_at(p, false, self.vt) }) } }
    /// The same for a `Range` of numbers.
    pub fn span(&self) -> Option<V> {
        if !self.vt.rust().starts_with("core::ops::range::Range<") { return None; }
        let p = self.addr(); if p.is_null() { return None; }
        macro_rules! of { ($($t:ident $k:ident)*) => { $(if self.vt.id == id_of::<std::ops::Range<$t>>() { let r = unsafe { &*(p as *const std::ops::Range<$t>) }; return Some(crate::rt::range(V::Int(r.start as i64, T::$k), V::Int(r.end as i64, T::$k), false)); })* } }
        of!(usize Usize u8 U8 u16 U16 u32 U32 u64 U64 isize Isize i8 I8 i16 I16 i32 I32 i64 I64); None
    }
    /// What was there is gone, and nothing took its place yet.
    pub fn hole(&self) -> bool { emptied(self.ptr.get() as usize, self.vt.size) }
    /// `*self = v`
    pub fn put(&self, v: V) -> bool {
        if let Some(n) = self.now() { return n.put(v); }
        if self.shared || self.ptr.get().is_null() { return false; }
        if self.outside() { crate::again::did(); }
        if !vacant_at(self.ptr.get() as usize, self.vt.size) { self.sync(); }
        self.texts(); let p = self.ptr.get();
        let whole = matches!(&v, V::Ext(x) if x.vt.id == self.vt.id) && self.vt.assign != Assign::No;
        // There is nothing left in there that its parts could be compared with.
        if let (false, true, Some(make)) = (whole, emptied(p as usize, self.vt.size), if self.vt.assign == Assign::No { None } else { Some(crate::of::make_at) }) { let ok = self.within(|| unsafe { make(p, v, self.vt) }); if ok { vacant_in(p as usize, self.vt.size); } self.refresh(); if ok { self.owners_after(); } return ok; }
        let old = if !whole { self.shed() } else if self.vt.drops() && !vacant_at(p as usize, self.vt.size) && self.lone_in() { self.move_out().into_iter().collect() } else { vec![] };
        // It points into those: `*pos.x() += 1`. They are written first, and read again after that.
        if self.owner.is_some() && self.owners_first().is_none() { std::mem::forget(old); return false; }
        let ok = if !whole && self.vt.stores() { self.within(|| unsafe { self.vt.store_in(p, &v) }).is_some() } else { unsafe { crate::of::assign_at(p, v, self.vt) } };
        self.refresh();
        if ok { self.owners_after(); drop(old); } else { std::mem::forget(old); }
        ok
    }
    fn owners_after(&self) { for o in self.owner.iter().flat_map(|o| o.iter()) { if let V::Ext(o) = o { if !std::ptr::eq(&**o, self) { o.touched(); } } } }
    /// Somebody else sees what is written there: it was not made by the function that runs.
    pub fn outside(&self) -> bool {
        if self.far.get() { return true; }
        // Only the reference would be ours, and not what it points to.
        if let Some(m) = &self.mem { if m.born <= crate::again::since() { return true; } if !self.vt.rust().starts_with("&mut ") { return false; } }
        self.owner.as_ref().map_or(true, |o| !lent_by(o) || o.iter().any(|v| match v { V::Ext(x) => std::ptr::eq(&**x, self) || x.outside(), _ => false }))
    }
    /// What it is a part of, or itself.
    /// Not a part of anything.
    fn alone(&self) -> bool { self.root.ptr_eq(&Weak::new()) }
    /// What it is a part of, if that is still there and may be changed.
    pub fn top(&self) -> Option<Rc<Ext>> { if self.shared || self.far.get() || self.ptr.get().is_null() { return None; } self.root.upgrade().filter(|r| !r.shared && !r.ptr.get().is_null() && !r.busy.get()) }
    pub fn home(&self) -> Home { [self.me.as_ptr(), self.root.as_ptr()] }
    /// What is in a value that is about to be overwritten, as far as nobody else has it.
    fn shed(&self) -> Vec<V> {
        if !self.vt.drops() || !self.opens() || self.busy.get() || vacant_at(self.ptr.get() as usize, self.vt.size) { return vec![]; }
        let Some(o) = self.open() else { return vec![] };
        let (home, mut l) = (Some(self.home()), vec![]);
        let one = |v: &mut V| if at_home(v, home) && lone(v) { if let V::Ext(x) = v { if x.vt.drops() { let V::Ext(x) = std::mem::replace(v, V::Unit) else { unreachable!() }; l.push(x); } } };
        match &o { V::D(d) => d.f.borrow_mut().iter_mut().for_each(one), V::A(a) => if let Some(V::Ext(_)) = a.v.first() { a.v.borrow_mut().iter_mut().for_each(one) }, V::M(m) => if m.m.borrow().values().any(|v| matches!(v, V::Ext(_))) { m.m.borrow_mut().values_mut().for_each(one) }, _ => {} }
        l.into_iter().filter_map(|x| x.ended()).collect()
    }
    /// All of a value that belongs to us.
    pub fn whole(&self) -> bool { !self.shared && !self.ptr.get().is_null() && self.alone() && self.mem.as_ref().map_or(false, |m| m.own.get() && m.ptr.get() == self.ptr.get()) }
    /// The same, or it would be, but somebody could have a reference into it. When it is lent as `&mut`,
    /// Rust has made sure that nobody has.
    pub fn whole_or_kept(&self) -> bool { self.whole() || self.left_over() || !self.shared && !self.ptr.get().is_null() && self.alone() && self.mem.as_ref().map_or(false, |m| m.kept.get() && !m.part.get() && m.ptr.get() == self.ptr.get()) }
    /// A list went into memory for a call, and that is over. Only our list has its elements now.
    fn left_over(&self) -> bool { !self.shared && !self.far.get() && !self.ptr.get().is_null() && !self.has_root() && self.mem.as_ref().map_or(false, |m| !self.alone() && m.own.get() || m.part.get()) }
    /// The one that this went into.
    #[inline]
    fn now(&self) -> Option<Rc<Ext>> { if !self.ptr.get().is_null() { return None; } let n = self.went.borrow().upgrade()?; n.now().or(Some(n)) }
    pub(crate) fn follow(&self, to: &Rc<Ext>) {
        self.ptr.set(std::ptr::null_mut()); *self.went.borrow_mut() = Rc::downgrade(to);
        let (seen, parts, kids) = (self.seen.borrow_mut().take(), std::mem::take(&mut *self.parts.borrow_mut()), self.kids.take());
        if self.led.get() { lead_on(self, to); }
        if let Some(o) = seen.filter(|o| !let_go(o)) { if let Some(n) = to.open() { follow(&o, &n, true); } }
        if kids.any(|k| !let_go(k)) { match to.open() {
            Some(V::A(n)) => for (i, k) in kids.all() { if let_go(&k) { continue; } if let Some(n) = n.v.get(i) { follow(&k, &n, true); } },
            Some(V::M(n)) => for (key, k) in kids.known() { if let_go(&k) { continue; } if let Some(n) = n.m.get(&key) { follow(&k, &n, true); } },
            _ => {}
        } }
        let Some(base) = self.mem.as_ref().map(|m| m.ptr.get() as usize) else { return };
        for p in parts { let d = (p.ptr.get() as usize).wrapping_sub(base); if d >= self.vt.size.max(1) || lone_part(&p) && !led(&V::Ext(p.clone())) { continue; }
            let root = if to.root.strong_count() > 0 { to.root.clone() } else { to.me.clone() };
            if let V::Ext(n) = Self::make(p.vt, (to.ptr.get() as usize + d) as *mut (), to.mem.clone(), root, to.shared, to.owner.clone()) { p.follow(&n); to.parts.borrow_mut().push(n); } }
    }
    /// Somebody else has all of it now, and nobody knows where. A reference into it cannot be in use any
    /// more, but a handle can still be around, as the owner of something for example. What it points to may
    /// be freed already, so it does not write anything back.
    pub fn gone(&self) {
        if !self.ptr.get().is_null() || self.went.borrow().strong_count() > 0 { return; }
        let me = Some(self.home());
        fn all(v: &V, home: Option<Home>) {
            match v {
                V::Ext(x) => if !x.shared && !x.ptr.get().is_null() && x.far.get() || at_home(v, home) { x.ptr.set(std::ptr::null_mut()); x.gone(); },
                V::D(d) => if let Ok(f) = d.f.try_borrow() { f.iter().for_each(|v| all(v, home)) },
                V::A(a) => { a.v.any(|v| { all(v, home); false }); }
                V::M(m) => { m.m.any(|v| { all(v, home); false }); }
                _ => {}
            }
        }
        let (seen, parts) = (self.seen.borrow_mut().take(), std::mem::take(&mut *self.parts.borrow_mut()));
        for (_, k) in self.kids.take().all() { all(&k, me); }
        if let Some(v) = seen { all(&v, me); }
        for x in parts { all(&V::Ext(x), me); }
    }
    /// Somebody looked into it, so there can be handles to what is in there.
    pub fn looked(&self) -> Option<Weak<Ext>> { if !self.shared && self.knows() { Some(self.me.clone()) } else { None } }
    /// It was moved out of here, and now that is it again.
    fn back(&self, now: &Ext) -> bool {
        let (Some(m), Some(n)) = (&self.mem, &now.mem) else { return false };
        if self.vt.id != now.vt.id || !self.ptr.get().is_null() || !self.alone() || m.own.get() || m.part.get() || !now.whole() || Rc::strong_count(n) > 1 { return false; }
        m.ptr.set(n.ptr.get()); m.own.set(true); n.own.set(false); self.ptr.set(now.ptr.get()); self.refresh(); true
    }
    /// Drops what is left of a value that a part was moved out of.
    fn rest(&self, home: Option<Home>) {
        if let Some(m) = &self.mem { m.part.set(false); }
        if MOVED.with(|m| m.borrow().get(&(self.ptr.get() as usize)).map_or(false, |n| *n >= self.vt.size)) { return; }
        let had = self.seen.borrow_mut().take(); let Some(o) = had.or_else(|| if self.opens() { self.open() } else { None }) else { return };
        // What is left of a list, unless somebody still has some of it.
        let list = matches!(o, V::A(_)) && self.kids.borrow().held().iter().all(|(_, k)| match k { V::Ext(x) => x.ptr.get().is_null() || Rc::strong_count(x) <= 2 && x.lone_in(), _ => false });
        drop(self.kids.take()); drop(self.seen.borrow_mut().take());
        let mut l = vec![];
        let one = |v: &mut V| if at_home(v, home) && lone(v) { if let V::Ext(_) = v { let V::Ext(x) = std::mem::replace(v, V::Unit) else { unreachable!() }; l.push(x); } };
        if let V::D(d) = &o { d.f.borrow_mut().iter_mut().for_each(one) }
        else if list { for i in 0..crate::list::length(self) { if let Some(V::Ext(x)) = crate::list::get(self, i) { if !x.ptr.get().is_null() && !vacant_at(x.ptr.get() as usize, x.vt.size) { l.push(x); } } } drop(self.kids.take()); }
        for x in l { if !x.vt.drops() { continue; } if hole_in(&V::Ext(x.clone())) { x.rest(Some(x.home())); } else { drop(x.ended()); } }
    }
    /// The value, out of its place for good.
    fn ended(&self) -> Option<V> { self.flush()?; if self.ptr.get().is_null() || vacant_at(self.ptr.get() as usize, self.vt.size) { return None; } self.move_out() }
    /// It points into those, and they are read again when it was changed or is gone. What waits to
    /// be written in there would be forgotten: `ch.text = ..`, next to something made of `&ch.path`.
    fn owners_first(&self) -> Option<()> {
        for o in self.owner.iter().flat_map(|o| o.iter()) { if let V::Ext(o) = o { if !std::ptr::eq(&**o, self) {
            let now = o.now(); let o = now.as_ref().unwrap_or(o); let top = o.root.upgrade(); let o = top.as_deref().unwrap_or(o); if o.busy.get() || std::ptr::eq(o, self) { continue; }
            /* In the middle of a `mem::swap` nothing is there. */ if o.knows() && !emptied(o.ptr.get() as usize, o.vt.size) { o.flush()?; }
            // What it was made from is read again as well, see `touched`, though this one may be gone.
            if !o.shared { o.owners_first()?; }
        } } }
        Some(())
    }
    /// While `f` writes something in here. `Some(false)`: it was there already.
    /// `new`: nobody here knew it before, and who calls this says what it did.
    pub(crate) fn storing(&self, new: bool, f: impl FnOnce() -> Option<bool>) -> (Option<bool>, Option<Stored>) {
        self.busy.set(true);
        if self.owners_first().is_none() { self.busy.set(false); return (None, None); }
        // That was the end of it.
        if !new && !self.knows() { self.busy.set(false); return (Some(false), None); }
        let id = FLUSHES.with(|n| { n.set(n.get() + 1); n.get() });
        // What goes to where it belongs is moved, whatever we do that for.
        let _l = crate::rt::Looks::set(false);
        let was = FLUSH.with(|f| f.replace((id, 0)));
        let r = self.within(f);
        FLUSH.with(|f| f.set((was.0, id)));
        self.busy.set(false);
        if !new && r != Some(false) && self.outside() { crate::again::did(); }
        (r, Some(Stored(was)))
    }
    /// Memory gets what the interpreter changed. `None` if that is not possible.
    pub fn flush(&self) -> Option<()> {
        if self.shared || self.busy.get() || crate::again::forgetting() { return Some(()); }
        for x in self.parts.borrow().iter() { x.flush()?; }
        if !self.kids.borrow().is_empty() { let l = self.kids.borrow().held(); crate::list::write(self, l)?; }
        let Some(v) = self.seen.borrow().clone() else { return Some(()) };
        let Some((p, vt)) = self.level() else { return Some(()) };
        if !vt.stores() { return Some(()); }
        let (r, _end) = self.storing(false, || unsafe { vt.store_in(p as *mut (), &v) });
        // Nobody has to have all of it any more.
        if let (Some(false), Some(me)) = (r, self.me.upgrade()) { if matches!(&v, V::A(_) | V::M(_)) {
            let had = self.seen.borrow_mut().take();
            let ok = match &v { V::A(a) => if Rc::strong_count(a) <= 2 { a.v.lone() } else { a.v.back(me) }, V::M(m) => if Rc::strong_count(m) <= 2 { m.m.lone() } else { m.m.back(me) }, _ => false };
            if !ok { *self.seen.borrow_mut() = had; } else if self.is_seen_by(&v) { drop(had); self.sees(v.clone()); }
        } }
        if r? { self.refresh(); if aliased() || settling() { over_for(self); } for o in self.owner.iter().flat_map(|o| o.iter()) { if let V::Ext(o) = o { o.touched(); } } }
        Some(())
    }
    /// Called before compiled code can see this value.
    pub fn sync(&self) {
        if let Some(n) = self.now() { return n.sync(); }
        if self.shared { return; }
        let top = self.root.upgrade();
        let x = top.as_deref().unwrap_or(self);
        // What it was a part of is being written just now, or was taken apart. Then it has to bring what changed in it itself.
        let done = if !std::ptr::eq(x, self) && (x.busy.get() || x.ptr.get().is_null()) { self.flush() } else { x.flush() };
        if done.is_none() { not_back(x); panic!("rustlive: not supported: writing a changed {} back{}", x.vt.rust(), crate::rt::missed()); }
    }
    /// The interpreter sees what compiled code changed.
    pub fn refresh(&self) {
        for x in self.parts.borrow().iter() { x.refresh(); }
        crate::list::refresh(self);
        let Some(old) = self.seen.borrow().clone() else { return };
        let Some((p, vt)) = self.level() else { return };
        graft(&old, self.fresh(p, vt));
        // A list may be nothing but the place where it is again.
        if self.is_seen_by(&old) { self.sees(old); }
    }
    /// The memory behind it is about to go away.
    pub fn close(&self) { self.leave(); self.forget(); }
    /// We are done with it, and it stays where it is.
    pub fn forget(&self) { let k = (self.seen.borrow_mut().take(), self.kids.take()); drop(k); if let Ok(mut p) = self.parts.try_borrow_mut() { p.clear(); } }
    /// The same for a reference that is over, and for all that is known of what is in there.
    fn end(&self) { if let Ok(p) = self.parts.try_borrow() { for x in p.iter() { x.end(); } } self.close(); }
    /// Compiled code had a `&mut` to it.
    pub fn touched(&self) {
        if let Some(n) = self.now() { return n.touched(); }
        if self.shared { return; }
        let top = self.root.upgrade(); let x = top.as_deref().unwrap_or(self);
        x.refresh();
        // It points into those, and they look at the same memory: `pos.set_byte(1).set_line(2)`.
        for o in x.owner.iter().flat_map(|o| o.iter()) { if let V::Ext(o) = o { if !std::ptr::eq(&**o, x) { o.touched(); } } }
    }
    pub fn dup(&self) -> Option<V> {
        if let Some(n) = self.now() { return n.dup(); }
        if self.ptr.get().is_null() { return None; }
        if !self.vt.clones() { return None; }
        self.sync();
        // A copy of an `Arc` that was behind a lock does not need the lock any more.
        Some(Self::boxed(self.vt, unsafe { self.vt.cloned(self.ptr.get()) }, if borrows(self.vt) { self.owner.clone() } else { None }))
    }
    pub fn show(&self, debug: bool, out: &mut String) -> bool { self.shown(debug).map(|s| { let _ = std::fmt::Write::write_fmt(out, format_args!("{s}")); }).is_some() }
    pub fn shown(&self, debug: bool) -> Option<Shown> {
        if let Some(n) = self.now() { return n.shown(debug); }
        if self.ptr.get().is_null() { return None; }
        self.sync();
        let (mut p, mut vt) = (self.ptr.get() as *const (), self.vt);
        loop {
            if let Some(f) = if debug { vt.debug } else { vt.display } { return Some(Shown(p, f)); }
            let (f, next) = vt.deref.as_ref()?;
            p = unsafe { f(p) }; vt = next();
        }
    }
    pub fn source(&self) -> Option<V> { if self.addr().is_null() { return None; } self.sync(); let p = self.addr(); self.vt.source.map(|f| unsafe { f(p) }) }
    /// Where two of a kind are. Writing the one back may be what moves the other.
    fn both(&self, o: &Ext) -> Option<(*const (), *const ())> { self.sync(); o.sync(); let (a, b) = (self.addr(), o.addr()); if self.vt.id != o.vt.id || a.is_null() || b.is_null() { None } else { Some((a, b)) } }
    /// `partial_cmp`, for a type that has it. `Some(None)`: neither is less, nor are they equal.
    pub fn partly(&self, o: &Ext) -> Option<Option<Ordering>> { let f = self.vt.part?; let (a, b) = self.both(o)?; Some(unsafe { f(a, b) }) }
    /// `==`, for a type that has it.
    pub fn same(&self, o: &Ext) -> bool { match (self.vt.eq, self.both(o)) { (Some(f), Some((a, b))) => unsafe { f(a, b) }, _ => false } }
    pub fn cmp(&self, o: &Ext) -> Option<Ordering> {
        let (a, b) = self.both(o)?;
        if let Some(f) = self.vt.cmp { return Some(unsafe { f(a, b) }); }
        if unsafe { self.vt.eq?(a, b) } { return Some(Ordering::Equal); }
        // No order of its own; any consistent one will do for our maps.
        let f = self.vt.debug?;
        let (mut x, mut y) = (String::new(), String::new());
        { use std::fmt::Write; let _ = write!(x, "{}", Shown(a, f)); let _ = write!(y, "{}", Shown(b, f)); }
        Some(x.cmp(&y).then(Ordering::Less))
    }
}
/// All of it went at once, not only what comes first in it.
fn emptied(a: usize, n: usize) -> bool { n > 0 && MOVED.with(|m| m.borrow().get(&a).map_or(false, |s| *s >= n)) }
/// It could not be written back. If something was taken out of there, or out of a list in it, and what is to be there
/// instead is of another type, whoever has it would use or drop what is gone. There is no way to go on then.
pub fn not_back(x: &Ext) {
    if x.shared || MOVED.with(|m| m.borrow().is_empty()) { return; }
    // A test would keep `eprintln!` for itself.
    use std::io::Write; let _ = writeln!(std::io::stderr(), "rustlive: not supported: writing a changed {} back{}. A part of it is gone, so the program ends here.", x.vt.rust(), crate::rt::missed()); std::process::exit(101);
}
/// Something was moved out of it, or out of what it owns: one of the elements of a list, or what is in a `Box`.
fn hole_in(v: &V) -> bool {
    if MOVED.with(|m| m.borrow().is_empty()) { return false; }
    match v {
        V::Ext(x) => !x.shared && (x.ptr.get().is_null() || vacant_at(x.ptr.get() as usize, x.vt.size) || x.vt.drops() && if x.vt.book.is_some() { crate::list::in_map(x, &mut hole_in) } else { x.open().is_some_and(|o| hole_in(&o)) }),
        V::D(d) => d.f.borrow().iter().any(hole_in),
        V::A(a) => (0..a.v.len()).any(|i| a.v.get(i).is_some_and(|v| hole_in(&v))),
        // One that is a place in memory was looked at there.
        V::M(m) => !m.m.is_view() && m.m.borrow().values().any(hole_in),
        _ => false,
    }
}
fn vacant_at(a: usize, n: usize) -> bool { MOVED.with(|m| m.borrow().range(a..a + n.max(1)).next().is_some()) }
/// Something of ours that is in memory of somebody else since, and where. Neither is kept alive:
/// a variable that was moved from still has the old one, and that must not matter.
enum Old { S(Weak<Text>), A(Weak<Arr>), D(Weak<Data>), M(Weak<MapV>), Ext(Weak<Ext>) }
impl Old {
    /// Its address, and how many have it.
    fn of(v: &V) -> Option<(usize, usize, Old)> {
        fn at<X: ?Sized>(x: &Rc<X>) -> (usize, usize) { (Rc::as_ptr(x) as *const () as usize, Rc::strong_count(x)) }
        let ((p, n), o) = match v { V::S(x) => (at(x), Old::S(Rc::downgrade(x))), V::A(x) => (at(x), Old::A(Rc::downgrade(x))), V::D(x) => (at(x), Old::D(Rc::downgrade(x))), V::M(x) => (at(x), Old::M(Rc::downgrade(x))), V::Ext(x) => (at(x), Old::Ext(Rc::downgrade(x))), _ => return None };
        Some((p, n, o))
    }
    fn up(&self) -> Option<V> { Some(match self { Old::S(x) => V::S(x.upgrade()?), Old::A(x) => V::A(x.upgrade()?), Old::D(x) => V::D(x.upgrade()?), Old::M(x) => V::M(x.upgrade()?), Old::Ext(x) => V::Ext(x.upgrade()?) }) }
}
thread_local! {
    static FLUSHES: Cell<u64> = const { Cell::new(0) };
    /// The `flush` that writes just now, and the one that has written and reads it again.
    static FLUSH: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    /// The last one: it is `Copy`, so another variable with the same one has a copy, and only a reference that
    /// is given back is surely this one.
    static WENT: RefCell<std::collections::HashMap<usize, (Old, Old, bool)>> = RefCell::default();
    static WENT_ANY: Cell<bool> = const { Cell::new(false) }; static WENT_LEFT: Cell<usize> = const { Cell::new(0) };
}
/// `let a = l.last_mut()`, and before `a` is used something had to write `l` back: this is `a` now.
#[inline(always)]
pub fn here(v: V) -> V { if went_any() { now_at(&v, false).unwrap_or(v) } else { v } }
#[inline(always)]
pub fn went_any() -> bool { WENT_ANY.with(|w| w.get()) }
/// The same for what is in an `Option`, a tuple or a list of references.
pub fn here_in(v: V) -> V {
    match now_at(&v, true).unwrap_or(v) {
        V::D(d) if d.tid <= ERROR => { let l: Vec<V> = d.f.borrow().iter().map(|x| here_in(x.clone())).collect(); *d.f.borrow_mut() = l; V::D(d) }
        V::A(a) if !a.copy => { let l: Vec<V> = a.v.borrow().iter().map(|x| now_at(x, true).unwrap_or_else(|| x.clone())).collect(); *a.v.borrow_mut() = l; V::A(a) }
        v => v,
    }
}
thread_local!(/** Who leads to this one, in `WENT`. Both are known by their address, which nobody else gets as long as they are in there. */ static LEADS: RefCell<std::collections::HashMap<usize, Vec<usize>>> = RefCell::default());
/// What led to `x` leads to `to` from now on.
fn lead_on(x: &Ext, to: &Rc<Ext>) {
    x.led.set(false); let Some(l) = LEADS.with(|m| m.borrow_mut().remove(&(x as *const Ext as usize))) else { return };
    let l: Vec<usize> = WENT.with(|w| { let mut w = w.borrow_mut(); l.into_iter().filter(|p| match w.get_mut(p) { Some(e) if matches!(&e.1, Old::Ext(n) if std::ptr::eq(n.as_ptr(), x)) => { e.1 = Old::Ext(Rc::downgrade(to)); true } _ => false }).collect() });
    if !l.is_empty() { to.led.set(true); LEADS.with(|m| m.borrow_mut().entry(Rc::as_ptr(to) as usize).or_default().extend(l)); }
}
/// Somebody finds it, or a part of it, by what it was before.
pub(crate) fn led(v: &V) -> bool {
    if !went_any() { return false; }
    match v {
        V::Ext(x) => x.led.get() && LEADS.with(|m| m.borrow().get(&(Rc::as_ptr(x) as usize)).is_some_and(|l| WENT.with(|w| { let w = w.borrow(); l.iter().any(|p| w.get(p).is_some_and(|e| e.0.up().is_some() && matches!(&e.1, Old::Ext(n) if std::ptr::eq(n.as_ptr(), Rc::as_ptr(x))))) })))
            || x.kids.borrow().any(led) || x.seen.borrow().as_ref().is_some_and(led) || x.parts.borrow().iter().any(|p| led(&V::Ext(p.clone()))),
        V::D(d) => d.f.borrow().iter().any(led), V::A(a) if !a.v.is_view() => a.v.borrow().iter().any(led), V::M(m) if !m.m.is_view() => m.m.borrow().values().any(led), _ => false,
    }
}
/// `b` is the same place as `a`, and stays: a list went somewhere else, and what is in it did not.
fn pass_on(a: &Rc<Ext>, b: &Rc<Ext>) {
    if a.led.get() { lead_on(a, b); }
    let seen = a.seen.borrow().clone(); if let Some(o) = seen.filter(led) { if let Some(n) = b.open() { follow(&o, &n, true); } }
    let l: Vec<(usize, V)> = a.kids.borrow().held().into_iter().filter(|k| led(&k.1)).collect();
    if !l.is_empty() { match b.open() {
        Some(V::A(n)) => for (i, k) in l { if let Some(n) = n.v.get(i) { follow(&k, &n, true); } },
        Some(V::M(n)) => { let l = a.kids.borrow().pairs(); for (key, k) in l { if let Some(n) = Some(&k).filter(|k| led(k)).and_then(|_| n.m.get(&key)) { follow(&k, &n, true); } } }
        _ => {}
    } }
}
/// Nobody has it, and nobody would look for it.
fn let_go(v: &V) -> bool { lone(v) && !led(v) }
fn went_tidy() { LEADS.with(|m| WENT.with(|w| { let w = w.borrow(); m.borrow_mut().retain(|_, l| { l.retain(|p| w.contains_key(p)); !l.is_empty() }); })) }
/// Where it is, if that is not here any more.
#[inline(never)]
pub fn now_at(v: &V, copies: bool) -> Option<V> {
    let inside = |v: V| if let V::Ext(x) = &v { x.open() } else { Some(v) };
    match v {
        V::Ext(x) => x.now().map(V::Ext),
        V::PField(d, i) => if let V::D(d) = inside(now_at(&V::D(d.clone()), copies)?)? { Some(V::PField(d, *i)) } else { None },
        V::PIdx(a, i) => if let V::A(a) = inside(now_at(&V::A(a.clone()), copies)?)? { Some(V::PIdx(a, *i)) } else { None },
        V::S(_) | V::A(_) | V::D(_) | V::M(_) => { let p = Old::of(v)?.0; let n = WENT.with(|w| w.borrow().get(&p).filter(|w| copies || !w.2).and_then(|w| w.1.up()))?; Some(now_at(&n, copies).unwrap_or(n)) }
        _ => None,
    }
}
/// `false`: it is the same one.
fn note_went(old: &V, new: &V, copy: bool) -> bool {
    let (Some((p, held, o)), Some((q, _, n))) = (Old::of(old), Old::of(new)) else { return false };
    if p == q { return false; }
    if held > 1 { WENT.with(|w| { let mut w = w.borrow_mut(); if w.len() > 32 && w.len().is_power_of_two() { w.retain(|_, x| x.0.up().is_some()); } w.insert(p, (o, n, copy)); }); WENT_ANY.with(|w| w.set(true)); if let V::Ext(x) = new { x.led.set(true); LEADS.with(|m| m.borrow_mut().entry(q).or_default().push(p)); } }
    true
}
/// `v` has a place in memory now, for good.
pub(crate) fn has_place(v: &V, at: &V) { let _v = v.clone(); note_went(v, at, false); }
/// It was not only taken out of here some time ago: this `flush` has put it there.
fn put_now(v: &V) -> bool {
    let id = FLUSH.with(|f| f.get().1);
    match v { V::Ext(x) => !x.ptr.get().is_null() || id != 0 && x.taken.get() == id, V::D(d) => d.f.borrow().iter().all(put_now), _ => true }
}
/// `old` went to where `new` is, and somebody still has it, or a part of it. `part`: of something that did.
fn follow(old: &V, new: &V, part: bool) {
    match (old, new) {
        (V::Ext(a), V::Ext(b)) if !Rc::ptr_eq(a, b) && a.at(b.addr(), b.vt.id) && led(old) => { if !b.shared && !b.far.get() { pass_on(a, b); } return; }
        (V::Ext(a), V::Ext(b)) => { if !Rc::ptr_eq(a, b) && a.vt.id == b.vt.id && !a.vt.copy && !a.shared && !b.shared && !a.at(b.addr(), b.vt.id) && (part || a.ptr.get().is_null() && put_now(old)) { a.follow(b); note_went(old, new, false); } return; }
        (_, V::Ext(b)) if b.shared => return,
        (_, V::Ext(b)) if b.vt.copy => { note_went(old, new, true); return; }
        (V::A(a), _) if a.copy => { note_went(old, new, true); return; }
        _ => {}
    }
    if !part && !put_now(old) { return; }
    // It had a place of its own before, which is empty now. Whoever has that finds it here.
    if let (V::Ext(b), Some(V::Ext(a))) = (new, if went_any() { now_at(old, false) } else { None }) { if !Rc::ptr_eq(&a, b) && a.vt.id == b.vt.id && a.ptr.get().is_null() && a.now().is_none() && !a.shared { a.follow(b); } }
    if !note_went(old, new, false) { return; }
    let open = if let V::Ext(b) = new { b.open() } else { None };
    match (old, open.as_ref().unwrap_or(new)) {
        (V::D(a), V::D(b)) if a.tid == b.tid && a.var.get() == b.var.get() => for (a, b) in a.f.borrow().iter().zip(b.f.borrow().iter()) { follow(a, b, part); },
        (V::A(a), V::A(b)) => a.v.pairs(&b.v, |a, b| follow(a, b, part)),
        (V::M(a), V::M(b)) => for (k, a) in a.m.borrow().iter() { if let Some(b) = b.m.get(&k.0) { follow(a, &b, part); } },
        _ => {}
    }
}
/// A function has ended, and with it whoever looked at one of those.
#[inline]
pub fn went_by() { if went_any() { went_over(); } }
/// Going through all of them is only worth it after as many calls as there are: a table with a thousand parts in use does
/// not make each call slower.
fn went_over() {
    if WENT_LEFT.with(|l| { let n = l.get(); l.set(n.saturating_sub(1)); n > 0 }) { return; }
    WENT.with(|w| { let mut w = w.borrow_mut(); w.retain(|_, x| x.0.up().is_some()); WENT_ANY.with(|a| a.set(!w.is_empty())); WENT_LEFT.with(|l| l.set(if w.len() < 16 { 0 } else { w.len() })); });
    went_tidy();
}
/// Puts new contents into objects the interpreter already holds.
pub fn graft(old: &V, new: V) {
    let _o = Older(OLD.with(|o| o.replace(true)));
    graft_in(old, new)
}
// Someone may hold a pointer to this very field: it stays the same pointer.
pub fn kept_as(o: &V, n: V) -> V {
    match (o, &n) {
        (V::Ext(a), V::Ext(b)) if a.at(b.addr(), b.vt.id) => { a.refresh(); o.clone() }
        // A list that grew when it was written back is somewhere else now, and so is what is in
        // it. Whoever has one of its elements has to know.
        (V::Ext(a), V::Ext(b)) if a.vt.id == b.vt.id && !a.addr().is_null() && !a.alone() && a.root.ptr_eq(&b.root) => { a.ptr.set(b.ptr.get()); a.refresh(); o.clone() }
        // It was lent to compiled code as a part of something, and is back.
        (V::Ext(a), V::Ext(b)) if a.back(b) => o.clone(),
        (V::S(_), V::S(_)) | (V::A(_), V::A(_)) | (V::M(_), V::M(_)) | (V::D(_), V::D(_)) => { graft(o, n); o.clone() }
        // It went there. Somebody may still look at it, as `sort` does in `l.push(x); l.sort()`.
        _ => { if matches!((o, &n), (V::Ext(a), V::Ext(_)) if a.ptr.get().is_null()) || matches!((o, &n), (V::S(_) | V::A(_) | V::D(_) | V::M(_), V::Ext(_))) { if !let_go(o) { follow(o, &n, false); } } n }
    }
}
fn graft_in(old: &V, new: V) {
    // Compiled code only put them in another order: these are the very same ones.
    fn moved(o: &[V], n: &[V]) -> bool {
        let id = |v: &V| match v { V::D(x) => Rc::as_ptr(x) as *const () as usize, V::A(x) => Rc::as_ptr(x) as *const () as usize, V::S(x) => Rc::as_ptr(x) as *const () as usize, V::M(x) => Rc::as_ptr(x) as *const () as usize, V::Ext(x) => Rc::as_ptr(x) as *const () as usize, _ => 0 };
        if o.iter().zip(n).all(|(o, n)| id(n) == 0 || id(o) == id(n)) && o.len() >= n.len() { return false; }
        let had: std::collections::HashSet<usize> = o.iter().map(id).filter(|i| *i != 0).collect();
        n.iter().any(|n| had.contains(&id(n)))
    }
    // Built for one call, and now it is taken apart again. By then nobody else may have it, who would write that back.
    let new = match (old, &new) { (V::A(_) | V::M(_) | V::S(_) | V::D(_), V::Ext(b)) if b.whole() => match b.open() { Some(n) if std::mem::discriminant(&n) == std::mem::discriminant(old) => { drop(new); n } _ => new }, _ => new };
    let mix = |o: Vec<V>, n: Vec<V>| -> Vec<V> { if moved(&o, &n) { return n; } n.into_iter().enumerate().map(|(i, n)| match o.get(i) { Some(o) => kept_as(o, n), None => n }).collect() };
    let list = |a: &RefCell<Vec<V>>, b: &RefCell<Vec<V>>| { let r = mix(a.take(), b.take()); *a.borrow_mut() = r; };
    match (old, &new) {
        (V::D(a), V::D(b)) if Rc::ptr_eq(a, b) => {}
        (V::D(a), V::D(b)) => { if a.var.get() == b.var.get() { list(&a.f, &b.f) } else { a.var.set(b.var.get()); a.f.swap(&b.f) } }
        // Somebody may look at a part of it.
        (V::S(a), V::S(b)) if !Rc::ptr_eq(a, b) => if a.is_view() || *a.borrow() != *b.borrow() { a.swap(b) },
        (V::A(a), V::A(b)) if !Rc::ptr_eq(a, b) => if a.v.become_(&b.v) { if let Some(x) = a.v.place() { x.sees(old.clone()); } } else { let r = mix(a.v.take(), b.v.take()); *a.v.borrow_mut() = r; },
        (V::M(a), V::M(b)) if !Rc::ptr_eq(a, b) => if a.m.become_(&b.m) { if let Some(x) = a.m.place() { x.sees(old.clone()); } } else {
            let o = a.m.take(); let n = b.m.take();
            let r = n.into_iter().map(|(k, n)| { let v = match o.get(&k) { Some(o) => kept_as(o, n), None => n }; (k, v) }).collect();
            *a.m.borrow_mut() = r;
        }
        (V::S(_), V::S(_)) | (V::A(_), V::A(_)) | (V::M(_), V::M(_)) => {}
        (V::Ext(a), V::Ext(b)) if Rc::ptr_eq(a, b) || a.at(b.addr(), b.vt.id) => {}
        // It goes into its memory when somebody looks there.
        (V::Ext(a), V::A(_)) if !a.shared && a.vt.key.is_empty() && matches!(a.open(), Some(V::A(_))) => graft(&a.open().unwrap(), new),
        // The same, but in memory of others now.
        (V::D(a), V::Ext(b)) if matches!(b.open(), Some(V::D(b)) if b.tid == a.tid) => graft(old, b.open().unwrap()),
        // An argument that was only to look at.
        (_, V::Unit) => {}
        // It has no place where the change could go. Nobody may believe that it did.
        _ => if !same(&new, old) { LOST.with(|l| l.set(true)) }
    }
}
thread_local!(static LOST: Cell<bool> = const { Cell::new(false) });
/// Where a plain value is, and not the value.
pub fn placed(v: &V) -> bool { matches!(v, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) || matches!(v, V::Ext(x) if x.vt.prim && !x.shared) }
/// Did compiled code change something that could not be handed back?
pub fn lost() -> bool {
    let at = GIVEN.with(|g| g.get());
    let moved = WATCHED.with(|w| { let mut w = w.borrow_mut(); let mut any = false; w.retain(|x| if x.0 <= at { true } else { any |= unsafe { words(x.1, x.2) } != x.3; false }); any });
    LOST.with(|l| l.replace(false)) || moved
}
thread_local!(/** How many calls of compiled code we are in. */ static GIVEN: Cell<usize> = const { Cell::new(0) });
thread_local!(/** References that were made for a call, and what they were: which call, where, how many words. */ static WATCHED: RefCell<Vec<(usize, *const usize, usize, [usize; 2])>> = const { RefCell::new(vec![]) });
unsafe fn words(p: *const usize, n: usize) -> [usize; 2] { let mut w = [0; 2]; for i in 0..n.min(2) { w[i] = *p.add(i); } w }
/// `&mut &str`: compiled code may let it point to something else, and nobody would see that.
pub fn watch(p: *const (), size: usize) { let (p, n) = (p as *const usize, size / std::mem::size_of::<usize>()); let at = GIVEN.with(|g| g.get()); WATCHED.with(|w| w.borrow_mut().push((at, p, n, unsafe { words(p, n) }))); }
pub struct Given;
impl Given { pub fn new() -> Given { GIVEN.with(|g| g.set(g.get() + 1)); Given } }
impl Drop for Given { fn drop(&mut self) { GIVEN.with(|g| g.set(g.get() - 1)); } }
/// Is `old`, which the interpreter may have changed, still what memory says?
/// Only for plain values; what lives in memory is compared by address.
pub fn same(new: &V, old: &V) -> bool {
    match (new, old) {
        (V::Unit, V::Unit) => true,
        (V::Int(a, _), V::Int(b, _)) => a == b, (V::W(a), V::W(b)) => a == b, (V::Bool(a), V::Bool(b)) => a == b, (V::Char(a), V::Char(b)) => a == b, (V::F(a), V::F(b)) => a.to_bits() == b.to_bits(), (V::F32(a), V::F32(b)) => a.to_bits() == b.to_bits(), (V::F32(a), V::F(b)) | (V::F(b), V::F32(a)) => a.to_bits() == (*b as f32).to_bits(),
        (V::Str(_) | V::S(_), V::Str(_) | V::S(_)) => str_of(new) == str_of(old),
        (V::Range(a), V::Range(b)) => a.2 == b.2 && same(&a.0, &b.0) && same(&a.1, &b.1),
        _ => false,
    }
}
pub struct Arr { pub v: Items, pub copy: bool, /** Of a `&mut [T]`, so it stays as long as it is. */ pub part: bool }
pub struct Data { pub tid: u32, pub var: Cell<u32>, pub f: RefCell<Vec<V>> }
pub struct MapV { pub m: Pairs, pub set: bool }
pub struct Clo { /** What its function knows about its types, see `Host::frame`. */ pub regs: Option<Rc<dyn std::any::Any>>, pub code: Rc<crate::lower::CloCode>, pub base: usize, pub env: Option<RefCell<Vec<V>>>, /** Its function returned already. This is what was in there. */ pub frame: RefCell<Option<Rc<RefCell<Vec<V>>>>> }

pub const TUPLE: u32 = 0;
pub const OPTION: u32 = 1;
pub const RESULT: u32 = 2;
pub const ORDERING: u32 = 3;
pub const ENTRY: u32 = 4;
pub const ERROR: u32 = 5; // message, kind, cause


/// Where a text is taken apart: `lines()`, `split_whitespace()`, `split(..)`.
#[derive(Clone)]
pub enum Cut { Lines, White, At(V) }
pub enum It {
    Range(i64, i64, T),
    RevRange(i64, i64, T),
    /// The same with 128 bits, and if it is that from the back.
    Wide(crate::wide::Wide, crate::wide::Wide, bool),
    Arr(Rc<Arr>, usize, bool),
    Own(VecDeque<V>),
    Chars(Str, usize),
    /** `char_indices()` */ Indices(Str, usize),
    /** Parts of a text, and where the next one begins, if there is one. */ Parts(Str, Option<usize>, Cut),
    Map(Box<It>, V),
    Filter(Box<It>, V),
    FilterMap(Box<It>, V),
    FlatMap(Box<It>, Option<V>, Option<Box<It>>),
    Enumerate(Box<It>, i64),
    Zip(Box<It>, Box<It>),
    Take(Box<It>, usize),
    Skip(Box<It>, usize),
    Chain(Box<It>, Box<It>, bool),
    TakeWhile(Box<It>, V, bool),
    SkipWhile(Box<It>, V, bool),
    MapWhile(Box<It>, V, bool), Inspect(Box<It>, V),
    /** `cycle()`: as it was, and where it is. */ Cycle(Box<It>, Box<It>),
    StepBy(Box<It>, usize, bool),
    Peek(Box<It>, Option<Option<V>>),
    Cloned(Box<It>),
    Dyn(V),
    RepeatWith(V),
    /// `from_fn`; `successors`, with the next value.
    FromFn(V), After(Option<V>, V), Repeat(V),
}

// ---- Moved in, but not written yet ----
thread_local! {
    /// Something was put into these that can be borrowed from where it is, like a `RefCell`. In Rust it is
    /// in there from then on. Here it would move when that is written back, and that may be in the middle
    /// of somebody's `borrow()`. So it moves before compiled code can borrow from it.
    static PUT_IN: RefCell<Vec<Weak<Ext>>> = const { RefCell::new(vec![]) };
    static PUT_ANY: Cell<bool> = const { Cell::new(false) };
}
/// Does a part of it lie in memory of its own, and not only point to some?
pub fn lends(v: &V) -> bool {
    fn deep(v: &V, n: u32) -> bool {
        match v {
            V::Ext(x) => x.whole() && x.vt.size > 0 && !x.vt.prim && !["alloc::", "std::path::", "std::ffi::", "std::collections::"].iter().any(|s| x.vt.rust().starts_with(s)),
            V::D(d) if n > 0 => d.f.borrow().iter().any(|v| deep(v, n - 1)), V::A(a) if n > 0 && !a.v.is_view() => a.v.borrow().iter().take(4).any(|v| deep(v, n - 1)), _ => false,
        }
    }
    deep(v, 5)
}
pub fn put_in(me: &V) { if let V::Ext(x) = me { PUT_IN.with(|p| p.borrow_mut().push(x.me.clone())); PUT_ANY.with(|p| p.set(true)); } }
pub fn puts_in() -> bool { PUT_ANY.with(|p| p.get()) }
/// Called before compiled code gets anything.
#[inline(always)]
pub fn moved_in() { if PUT_ANY.with(|p| p.get()) { move_in() } }
#[cold]
fn move_in() {
    // What changed through a reference into it comes first: afterwards it may be somewhere else.
    if aliased() { settle_aliases(&[]); }
    PUT_ANY.with(|p| p.set(false)); for x in PUT_IN.with(|p| std::mem::take(&mut *p.borrow_mut())) { if let Some(x) = x.upgrade() { x.sync(); } }
}

/// Before a call: writing back the list that one argument is from may move another one into it.
/// So that happens before anybody asks where they are.
pub fn written_back(a: &mut [V]) {
    // A list or map that is in memory already goes as it is.
    for v in a.iter_mut() { let x = match &*v { V::A(l) => l.v.place(), V::M(m) => m.m.place(), _ => None }; if let Some(x) = x { *v = V::Ext(x); } }
    // `f(&list, &list[0])`: the one argument is in the other, which will be moved into something that is made for this call.
    if a.len() > 1 && a.iter().any(|v| matches!(v, V::A(_) | V::M(_) | V::D(_))) {
        fn within(x: &Rc<Ext>, v: &V) -> bool { match v { V::Ext(y) => Rc::ptr_eq(x, y), V::A(a) => a.v.any(|v| within(x, v)), V::D(d) => d.f.borrow().iter().any(|v| within(x, v)), V::M(m) => if m.m.is_view() { m.m.any(|v| within(x, v)) } else { m.m.borrow().iter().any(|(k, v)| within(x, &k.0) || within(x, v)) }, _ => false } }
        for i in 0..a.len() { let c = match &a[i] { V::Ext(x) if x.whole() && Rc::strong_count(x) > 1 && a.iter().any(|v| !matches!(v, V::Ext(_)) && within(x, v)) => x.dup(), _ => None }; if let Some(c) = c { a[i] = c; } }
    }
    // One that the interpreter has made may be waiting in that list, too: `l.push(x); l[0].cmp(&l[1])`.
    if a.len() < 2 || !a.iter().any(|v| match v { V::Ext(x) => x.whole(), v => same_one(v) != 0 }) { return; }
    fn sync(v: &V) { match v { V::Ext(x) => if !x.whole() { x.sync(); }, /* What changes when one of them is written may be this very list. */ V::D(d) => { let n = d.f.borrow().len(); for i in 0..n { let v = d.f.borrow().get(i).cloned(); if let Some(v) = v { sync(&v); } } } V::A(a) => if let Some(x) = a.v.place() { if !x.whole() { x.sync(); } } else if a.v.first().map_or(false, |v| !matches!(v, V::Int(..) | V::F(_) | V::Bool(_) | V::Char(_) | V::Str(_))) { for i in 0..a.v.len() { if let Some(v) = a.v.get(i) { sync(&v); } } } V::M(m) => if let Some(x) = m.m.place() { if !x.whole() { x.sync(); } } else { let l: Vec<(V, V)> = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect(); for (k, v) in &l { sync(k); sync(v); } }, _ => {} } }
    a.iter().for_each(sync);
    if went_any() { for v in a { *v = here(v.clone()); } }
}
pub struct K(pub V);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { same_v(&self.0, &o.0) } }
impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> Ordering { let (was, same) = (SORTS.with(|s| s.replace(true)), SAME.with(|s| s.replace(false))); let r = cmp_v(&self.0, &o.0); SORTS.with(|s| s.set(was)); SAME.with(|s| s.set(same)); r } }
// A map of ours needs an order, whatever its keys have.
thread_local!(static SORTS: Cell<bool> = const { Cell::new(false) });
// They are out of a map of compiled code already, so no two of them are the same: any order will do.
thread_local!(static APART: Cell<bool> = const { Cell::new(false) });
/// Keys of a map that has them already, whatever `==` they have.
pub fn apart<X>(f: impl FnOnce() -> X) -> X { let was = APART.with(|a| a.replace(true)); let x = f(); APART.with(|a| a.set(was)); x }
// `==` was asked, which may say something else than an order that finds nothing between the two.
thread_local!(static SAME: Cell<bool> = const { Cell::new(false) });
/// Are they the same? Whether that is known for sure says `plainly`.
pub fn same_v(a: &V, b: &V) -> bool { let was = SAME.with(|s| s.replace(true)); let r = cmp_v(a, b); SAME.with(|s| s.set(was)); r == Ordering::Equal }
fn asks_same() -> bool { SAME.with(|s| s.get()) }

/// What is in a `String` of ours can be looked at where it is: while anybody does that, it does not change.
pub fn str_of(v: &V) -> Option<Str> {
    match v { V::Str(s) => Some(s.clone()), V::S(s) => Some(Str::at(s.borrow().as_str(), Keep::Ours(v.clone()))), _ => None }
}

thread_local! {
    /// For each crate's program, what its types do in their own way.
    static WAYS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(vec![]) };
    /// `cmp_v` or `deep` came across one of those, so what it gave may be wrong.
    /// The third is about an order that we have not seen, which matters if one was asked for.
    static ODD: Cell<(bool, bool, bool)> = const { Cell::new((false, false, false)) };
}
pub fn ways(w: &[u8]) { WAYS.with(|l| { let (mut l, i) = (l.borrow_mut(), crate::rt::cur()); if l.len() <= i { l.resize(i + 1, vec![]); } l[i] = w.to_vec(); }) }
fn way(t: u32, what: u8) -> bool { t > ERROR && WAYS.with(|w| w.borrow().get(crate::rt::cur()).and_then(|w| w.get(t as usize)).map_or(false, |w| w & what != 0)) }
/// The result of `cmp_v` or `deep`, if only derived code was asked for.
pub fn plainly<X>(f: impl FnOnce() -> X) -> Option<X> { let was = ODD.with(|o| o.replace((false, false, false))); let x = f(); let now = ODD.with(|o| o.replace(was)); if now.0 || now.1 { None } else { Some(x) } }
/// Keys of a map that is in their order, which is not ours.
pub fn ranked(k: &V) { let k = if let V::Ext(x) = k { x.open() } else { Some(k.clone()) }; if let Some(V::D(d)) = k { if way(d.tid, crate::prog::ORD | crate::prog::NO_ORD) && !way(d.tid, crate::prog::FULL_ORD) { ODD.with(|o| o.set((true, o.get().1, true))); } } }
/// Is this a key that a map of ours would not find, or not have in its place?
pub fn own_key(k: &V, sorted: bool) -> bool {
    if matches!(k, V::Int(..) | V::W(_) | V::Str(_) | V::S(_) | V::Char(_) | V::Bool(_)) { return false; }
    plainly(|| { if sorted { ranked(k); } let k = K(k.clone()); let _ = k.cmp(&k); }).is_none()
}
/// The order of two values, if all of it is derived.
pub fn ordered(a: &V, b: &V) -> Option<Ordering> { let was = ODD.with(|o| o.replace((false, false, false))); let x = cmp_v(a, b); let now = ODD.with(|o| o.replace(was)); if now == (false, false, false) { Some(x) } else { None } }
thread_local!(static UNSEEN: Cell<bool> = const { Cell::new(false) });
/// Something was printed that is not there, so the text is wrong.
pub fn unseen() { UNSEEN.with(|u| u.set(true)); }
/// Only for a message.
pub fn glance<X>(f: impl FnOnce() -> X) -> X { let was = UNSEEN.with(|u| u.get()); let x = f(); UNSEEN.with(|u| u.set(was)); x }
/// Did that happen where nobody looked?
#[inline]
pub fn odd() -> Option<&'static str> { if UNSEEN.with(|u| u.replace(false)) { return Some("printing a value that the interpreter cannot see"); } let o = ODD.with(|o| o.get()); if !o.0 && !o.1 { return None; } ODD.with(|o| o.set((false, false, false))); Some(if o.0 { "comparing values of a type that does it in its own way" } else { "cloning values of a type that does it in its own way" }) }

/// Nothing of what is asked for further down on the stack is while this is alive. What went unnoticed is still told.
pub struct Calm { sorts: bool, same: bool, odd: (bool, bool, bool), unseen: bool, old: bool, _copy: crate::of::Copying }
impl Calm { pub fn new() -> Calm { Calm { sorts: SORTS.with(|s| s.replace(false)), same: SAME.with(|s| s.replace(false)), odd: ODD.with(|o| o.replace((false, false, false))), unseen: UNSEEN.with(|u| u.replace(false)), old: OLD.with(|o| o.replace(false)), _copy: crate::of::Copying::new(false) } } }
impl Drop for Calm { fn drop(&mut self) { SORTS.with(|s| s.set(self.sorts)); SAME.with(|s| s.set(self.same)); ODD.with(|o| { let (n, w) = (o.get(), self.odd); o.set((n.0 || w.0, n.1 || w.1, w.2)); }); UNSEEN.with(|u| u.set(u.get() || self.unseen)); OLD.with(|o| o.set(self.old)); } }

/// Structural comparison, i.e. what `#[derive(PartialOrd)]` gives.
pub fn cmp_v(a: &V, b: &V) -> Ordering {
    match (a, b) {
        (V::Int(x, t), V::Int(y, u)) => if t.big() || u.big() { (*x as u64).cmp(&(*y as u64)) } else { x.cmp(y) },
        (V::W(x), y) if x.with(y).is_some() => x.with(y).map_or(Ordering::Less, |y| x.order(y)), (V::Int(..), V::W(_)) => cmp_v(b, a).reverse(),
        (V::F32(x), V::F(y)) => cmp_v(&V::F32(*x), &V::F32(*y as f32)), (V::F(x), V::F32(y)) => cmp_v(&V::F32(*x as f32), &V::F32(*y)),
        (V::F32(x), V::F32(y)) => cmp_v(&V::F(*x as f64), &V::F(*y as f64)),
        (V::F(x), V::F(y)) => x.partial_cmp(y).unwrap_or_else(|| { if asks_same() { return Ordering::Less; } ODD.with(|o| o.set((true, o.get().1, true))); Ordering::Less }),
        (V::Bool(x), V::Bool(y)) => x.cmp(y),
        (V::Char(x), V::Char(y)) => x.cmp(y),
        (V::Str(x), V::Str(y)) => if x.as_ptr() == y.as_ptr() { x.len().cmp(&y.len()) } else { (**x).cmp(&**y) },
        (V::Str(x), V::S(y)) => (**x).cmp(y.borrow().as_str()),
        (V::S(x), V::Str(y)) => x.borrow().as_str().cmp(&**y),
        (V::S(x), V::S(y)) => if Rc::ptr_eq(x, y) { Ordering::Equal } else { { let (x, y) = (x.borrow(), y.borrow()); if x.as_ptr() == y.as_ptr() { x.len().cmp(&y.len()) } else { (**x).cmp(&**y) } } },
        (V::A(x), V::A(y)) => { let (a, b) = (x.v.borrow().to_vec(), y.v.borrow().to_vec()); cmp_s(&a, &b) },
        // Keys that only have another order: a `HashMap` has none, and for others see `ranked`.
        (V::D(x), V::D(y)) if way(x.tid, crate::prog::EQ) && !APART.with(|a| a.get()) || way(x.tid, crate::prog::ORD) && !asks_same() && !SORTS.with(|s| s.get()) => { ODD.with(|o| o.set((true, o.get().1, true))); Ordering::Less }
        (V::D(x), V::D(y)) if way(x.tid, crate::prog::NO_ORD) && !asks_same() && !ODD.with(|o| o.replace((o.get().0, o.get().1, true)).2) => cmp_v(a, b),
        (V::D(x), V::D(y)) => x.var.get().cmp(&y.var.get()).then_with(|| cmp_l(&x.f, &y.f)),
        (V::M(x), V::M(y)) => {
            let all = |m: &MapV| m.m.borrow().iter().map(|(k, v)| (K(k.0.clone()), v.clone())).collect::<Vec<_>>();
            let (x, y) = (all(x), all(y));
            for ((k1, v1), (k2, v2)) in x.iter().zip(y.iter()) {
                let o = if asks_same() { cmp_v(&k1.0, &k2.0) } else { k1.cmp(k2) }.then_with(|| cmp_v(v1, v2));
                if o != Ordering::Equal { return o; }
            }
            x.len().cmp(&y.len())
        }
        (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.eq.is_some() && asks_same() => if x.same(y) { Ordering::Equal } else { Ordering::Less },
        // The one order for all keys of a map, wherever they are.
        (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.cmp.is_some() && !x.vt.key.is_empty() && x.opens() && SORTS.with(|s| s.get()) && matches!(x.open(), Some(V::D(d)) if way(d.tid, crate::prog::ORD)) => cmp_v(&x.open().unwrap(), &y.open().unwrap_or(V::Unit)),
        (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.cmp.is_some() => x.cmp(y).unwrap_or(Ordering::Less),
        // Equal or not is no order. What we can look into has one.
        (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && SORTS.with(|s| s.get()) && x.open().is_some() && y.open().is_some() => cmp_v(&x.open().unwrap(), &y.open().unwrap()),
        (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.eq.is_some() => { let o = x.cmp(y).unwrap_or(Ordering::Less); if o != Ordering::Equal { let no = SORTS.with(|s| s.get()) && x.vt.debug.is_none(); ODD.with(|o| { let was = o.get(); o.set((was.0 || no, was.1, true)) }); } o }
        (V::Ext(x), _) if x.opens() => x.open().map_or(Ordering::Less, |x| cmp_v(&x, b)),
        (_, V::Ext(y)) if y.opens() => y.open().map_or(Ordering::Less, |y| cmp_v(a, &y)),
        (V::Unit, V::Unit) => Ordering::Equal,
        // `map.get("a")` with a `Cow<str>` or an `Arc<str>` for a key.
        (V::Ext(_), _) | (_, V::Ext(_)) => match (crate::rt::str_arg(a), crate::rt::str_arg(b)) { (Some(x), Some(y)) => x.cmp(&y), _ => unlike() },
        (V::Range(x), V::Range(y)) => cmp_v(&x.0, &y.0).then_with(|| cmp_v(&x.1, &y.1)),
        // Rust compares nothing with something else, so one of them is not what we take it for.
        _ => unlike(),
    }
}
/// It went on with something that may be wrong: whoever looks next stops.
pub fn doubt() { ODD.with(|o| o.set((true, o.get().1, true))); }
fn unlike() -> Ordering { ODD.with(|o| o.set((true, o.get().1, true))); Ordering::Less }
/// To compare something, compiled code gets it, and before that everything that waits is written back. That
/// may put something new into these very lists.
fn cmp_l(a: &RefCell<Vec<V>>, b: &RefCell<Vec<V>>) -> Ordering {
    let deep = |l: &RefCell<Vec<V>>| l.borrow().iter().any(|v| matches!(v, V::Ext(_) | V::D(_) | V::A(_) | V::M(_)));
    if !deep(a) && !deep(b) { return cmp_s(&a.borrow(), &b.borrow()); }
    let (a, b) = (a.borrow().clone(), b.borrow().clone()); cmp_s(&a, &b)
}
fn cmp_s(a: &[V], b: &[V]) -> Ordering {
    for (x, y) in a.iter().zip(b) { let o = cmp_v(x, y); if o != Ordering::Equal { return o; } }
    a.len().cmp(&b.len())
}

pub fn some(v: V) -> V { data(OPTION, 1, vec![v]) }
pub fn none() -> V { data(OPTION, 0, vec![]) }
pub fn opt(v: Option<V>) -> V { match v { Some(v) => some(v), None => none() } }
pub fn ok(v: V) -> V { data(RESULT, 0, vec![v]) }
pub fn err(v: V) -> V { data(RESULT, 1, vec![v]) }
pub fn tuple(v: Vec<V>) -> V { data(TUPLE, 0, v) }
pub fn data(tid: u32, var: u32, f: Vec<V>) -> V { V::D(Rc::new(Data { tid, var: Cell::new(var), f: RefCell::new(f) })) }
pub fn string(s: impl Into<String>) -> V { V::S(Rc::new(Text::new(s.into()))) }
/// One that is in what we look into.
pub fn string_at(s: &String, shared: bool) -> V { V::S(Rc::new(Text::at(s, shared))) }
pub fn sstr(s: &str) -> V { V::Str(Str::own(s)) }
/// It becomes something that owns it: an `Rc<str>`, say.
pub fn own_text(v: V) -> V { match &v { V::Str(s) => sstr(s), _ => v } }
/// A `&str` that we were given, or that is in something.
pub fn text(s: &str) -> V { V::Str(Str::at(s, CTX.with(|c| c.borrow().as_ref().and_then(|c| c.owner.clone())).map_or(Keep::Caller, Keep::Lent))) }
/// The same for a result: if it may borrow from what the call was given, that is kept with it.
pub fn given(s: &str) -> V { if CTX.with(|c| c.borrow().as_ref().map_or(false, |c| c.owner.is_some())) { text(s) } else { sstr(s) } }
pub fn arr(v: Vec<V>) -> V { V::A(Rc::new(Arr { v: Items::new(v), copy: false, part: false })) }
pub fn us(n: usize) -> V { V::Int(n as i64, T::Usize) }
pub fn map(m: BTreeMap<K, V>, set: bool) -> V { V::M(Rc::new(MapV { m: Pairs::new(m), set })) }
pub fn ord(o: Ordering) -> V { data(ORDERING, match o { Ordering::Less => 0, Ordering::Equal => 1, _ => 2 }, vec![]) }
pub fn it(i: It) -> V { V::It(Rc::new(RefCell::new(i))) }

impl V {
    /// A number or the like: whoever has it has all of it.
    pub fn is_plain(&self) -> bool { !self.is_obj() && !matches!(self, V::Ext(_)) }
    pub fn is_ptr(&self) -> bool { matches!(self, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) || matches!(self, V::Ext(x) if x.vt.prim || x.vt.open.is_some()) }
    /// Has its own identity, so `&mut` can just share it.
    pub fn is_obj(&self) -> bool { matches!(self, V::S(_) | V::A(_) | V::D(_) | V::M(_) | V::It(_) | V::Ext(_)) }
    /// The same again, and nothing of it is shared. `None` if something in there has no `clone`.
    pub fn twin(&self) -> Option<V> {
        Some(match self {
            V::A(a) => { let l = a.v.borrow().iter().map(V::twin).collect::<Option<Vec<V>>>()?; V::A(Rc::new(Arr { v: Items::new(l), copy: a.copy, part: false })) }
            V::D(d) => data(d.tid, d.var.get(), d.f.borrow().iter().map(V::twin).collect::<Option<Vec<V>>>()?),
            V::M(m) => map(m.m.borrow().iter().map(|(k, v)| Some((K(k.0.twin()?), v.twin()?))).collect::<Option<BTreeMap<K, V>>>()?, m.set),
            V::Ext(x) => match x.dup() { Some(v) => v, None if x.opens() && x.vt.key.is_empty() => x.open()?.twin()?, None => return None },
            v => v.deep(),
        })
    }
    pub fn deep(&self) -> V {
        match self {
            V::S(s) => string(s.borrow().clone()),
            V::A(a) => V::A(Rc::new(Arr { v: Items::new(a.v.borrow().iter().map(V::deep).collect()), copy: a.copy, part: false })),
            V::D(d) => { if way(d.tid, crate::prog::CLONE) { ODD.with(|o| o.set((o.get().0, true, o.get().2))); } data(d.tid, d.var.get(), d.f.borrow().iter().map(V::deep).collect()) }
            V::M(m) => map(m.m.borrow().iter().map(|(k, v)| (K(k.0.deep()), v.deep())).collect(), m.set),
            V::It(i) => it(i.borrow().dup()),
            V::Ext(x) => x.dup().or_else(|| if x.opens() && x.vt.key.is_empty() { x.open().map(|v| v.deep()) } else { None }).unwrap_or_else(|| self.clone()),
            v => v.clone(),
        }
    }
}
impl It {
    pub fn dup(&self) -> It {
        let b = |i: &Box<It>| Box::new(i.dup());
        match self {
            It::Range(a, e, t) => It::Range(*a, *e, *t),
            It::RevRange(a, e, t) => It::RevRange(*a, *e, *t), It::Wide(a, e, r) => It::Wide(*a, *e, *r),
            It::Arr(a, i, m) => It::Arr(a.clone(), *i, *m),
            It::Own(q) => It::Own(q.clone()),
            It::Chars(s, i) => It::Chars(s.clone(), *i), It::Indices(s, i) => It::Indices(s.clone(), *i), It::Parts(s, i, c) => It::Parts(s.clone(), *i, c.clone()),
            It::Map(i, f) => It::Map(b(i), f.clone()),
            It::Filter(i, f) => It::Filter(b(i), f.clone()),
            It::FilterMap(i, f) => It::FilterMap(b(i), f.clone()),
            It::FlatMap(i, f, c) => It::FlatMap(b(i), f.clone(), c.as_ref().map(b)),
            It::Enumerate(i, n) => It::Enumerate(b(i), *n),
            It::Zip(x, y) => It::Zip(b(x), b(y)),
            It::Take(i, n) => It::Take(b(i), *n),
            It::Skip(i, n) => It::Skip(b(i), *n),
            It::Chain(x, y, d) => It::Chain(b(x), b(y), *d),
            It::TakeWhile(i, f, d) => It::TakeWhile(b(i), f.clone(), *d),
            It::SkipWhile(i, f, d) => It::SkipWhile(b(i), f.clone(), *d),
            It::MapWhile(i, f, d) => It::MapWhile(b(i), f.clone(), *d), It::Inspect(i, f) => It::Inspect(b(i), f.clone()), It::Cycle(x, y) => It::Cycle(b(x), b(y)),
            It::StepBy(i, n, d) => It::StepBy(b(i), *n, *d),
            It::Peek(i, p) => It::Peek(b(i), p.clone()),
            It::Cloned(i) => It::Cloned(b(i)),
            It::Dyn(v) => It::Dyn(v.deep()),
            It::RepeatWith(f) => It::RepeatWith(f.clone()), It::FromFn(f) => It::FromFn(f.clone()), It::Repeat(v) => It::Repeat(v.deep()), It::After(x, f) => It::After(x.as_ref().map(|x| x.deep()), f.clone()),
        }
    }
}

/// A borrowed `dyn Error`, with its causes.
pub fn dyn_error(e: &(dyn std::error::Error + 'static)) -> V { error(e.to_string(), "Error", e.source().map_or(V::Unit, dyn_error)) }
/// Errors coming from compiled code (sqlx, anyhow, parse errors...).
pub fn error(msg: impl AsRef<str>, kind: &str, cause: V) -> V { data(ERROR, 0, vec![sstr(msg.as_ref()), sstr(kind), cause]) }

/// Types of the app that have no lifetime.
pub static FREE: std::sync::Mutex<Option<std::collections::HashSet<String>>> = std::sync::Mutex::new(None);
thread_local!(static SEEN: RefCell<std::collections::HashMap<TypeId, bool>> = RefCell::default());
/// Could there be something borrowed in it? What we do not know may well have.
fn borrows(vt: &'static Vt) -> bool {
    if let Some(b) = SEEN.with(|s| s.borrow().get(&vt.id).copied()) { return b; }
    let n = (vt.ty)();
    let known = FREE.lock().unwrap_or_else(|e| e.into_inner());
    let b = n.contains(['&', '*', '{']) || n.contains("dyn ") || n.split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').filter(|w| !w.is_empty()).any(|w| match w.split_once("::") {
        None => false,
        Some(("std" | "core" | "alloc", r)) => !matches!(r.rsplit("::").next().unwrap(), "Arc" | "Rc" | "Box" | "Vec" | "String" | "Option" | "Result" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "VecDeque" | "PathBuf" | "OsString" | "Duration" | "Instant" | "SystemTime" | "Mutex" | "RwLock" | "RefCell" | "Cell" | "Ordering" | "RandomState" | "Global"),
        Some((_, r)) => !known.as_ref().map_or(false, |k| k.contains(r)),
    });
    SEEN.with(|s| s.borrow_mut().insert(vt.id, b)); b
}

/// For generated code, see `mangled` in `gen.rs`.
pub mod names {
    pub use super::{ERROR as ERROR__l, Ext as Ext__l, Vt as Vt__l, V as V__l, arr as arr__l, data as data__l, err as err__l, error as error__l, lend_to as lend_to__l, none as none__l, ok as ok__l, opt as opt__l, ord as ord__l, some as some__l, sstr as sstr__l, text as text__l, string as string__l, tuple as tuple__l, us as us__l};
}
