//! What compiled code needs for every type: out of a value, into a value, and back into
//! its place after an edit.
//!
//! rustc makes the machine code of a generic function anew for every type, in every crate, and
//! all of what is in one place again as soon as one of these types changes. So nothing here is
//! generic that does not have to be: a type is a table (`Vt`), and a value of it is an address.
//! What is at an address and who has it afterwards is said where it matters.
use crate::list::Tmp;
use crate::rt::*;
use crate::value::*;
use std::any::TypeId;
use std::marker::PhantomData;

// ---- by address ----

/// Out of there, and it is moved: nothing may look at that place again.
#[inline(never)]
pub unsafe fn own_at(p: *mut (), vt: &'static Vt) -> V { match vt.to { Some(f) => f(p, vt), None => Ext::moved(p, vt) } }
/// It stays where it is. `sh`: behind a `&`, so never written to.
#[inline(never)]
pub unsafe fn see_at(p: *const (), sh: bool, vt: &'static Vt) -> V { match vt.see { Some(f) => f(p, sh, vt), None => Ext::lend(p, vt, sh) } }
/// A new one there, where there is none.
#[inline(never)]
pub unsafe fn make_at(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if let Some(f) = vt.make { return f(p, v, vt); }
    let name = vt.rust();
    if let Some(k) = boxed_dyn(name) { return box_at(p, &k, v, vt); }
    if let Some(n) = lent_dyn(name) { return dyn_at(p, n, v, vt); }
    take_at(p, v, vt)
}
/// The thing itself, or made from it.
#[inline(never)]
pub unsafe fn take_at(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if let Some(g) = whole_as(&v, vt.how.plain, vt.id) { return g.into(p, vt); }
    if let Some(ok) = fn_at(p, &v, vt) { return ok; }
    let ok = match vt.how.from { Some(f) => f(p, if vt.how.plain { look(v.clone()) } else { v.clone() }, vt), None => false };
    if !ok { note_miss(&v, vt.rust()); } ok
}
/// The same, and the value stays as it is.
#[inline(never)]
pub unsafe fn copy_at(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if vt.shaped() && !matches!(v, V::Ext(_)) { return match v.twin() { Some(v) => make_at(p, v, vt), None if may_take() => make_at(p, v, vt), None => { note_miss(&v, vt.rust()); false } }; }
    if let Some(g) = copy_as(&v, vt.how.plain, vt.id) {
        if g.into(p, vt) { return true; } if !may_take() { return false; }
        if let V::Ext(x) = &v { if x.whole_or_kept() { return x.take_as(vt.id).into(p, vt); } } return false;
    }
    if vt.how.plain { return vt.how.from.unwrap()(p, look(v), vt); }
    let ok = match vt.how.copy { Some(f) => f(p, v.clone(), vt), None => false }; if !ok { note_miss(&v, vt.rust()); } ok
}
/// All of it at once, if it already is one.
pub unsafe fn whole_at(p: *mut (), v: &V, vt: &'static Vt) -> bool { let V::Ext(x) = v else { return false }; (if is_lent() { x.clone_as(vt.id) } else { x.take_as(vt.id) }).into(p, vt) }
pub fn is_a(v: &V, vt: &Vt) -> bool { matches!(v, V::Ext(x) if x.is_a(vt.id)) }
fn find(v: &V, id: TypeId) -> Option<*mut ()> { if let V::Ext(x) = v { x.find_as(id) } else { None } }
/// `*p = v`, for a value that is not only a changed part of what is there.
pub unsafe fn assign_at(p: *mut (), v: V, vt: &'static Vt) -> bool {
    let t = Tmp::of(vt);
    match vt.assign {
        Assign::No => return false,
        // A type we look into without its help is only replaced as a whole, and somebody may still point into the old one.
        Assign::Whole => { if !whole_at(t.0, &v, vt) { return false; } let gone = vacant_in(p as usize, vt.size); set_at(p, t.0, vt, gone, true); }
        // The old value is dropped, unlike that of a type we look into without its help.
        Assign::Any => { if !take_at(t.0, v, vt) { return false; } let gone = vacant_in(p as usize, vt.size); set_at(p, t.0, vt, gone, false); }
    }
    true
}
/// The same, with all that can become one.
pub unsafe fn replace_at(p: *mut (), v: V, vt: &'static Vt) -> bool { let t = Tmp::of(vt); if !make_at(t.0, v, vt) { return false; } let gone = vacant_in(p as usize, vt.size); set_at(p, t.0, vt, gone, false); true }
/// What is at `n` goes there. The old value is dropped only if nothing can still point into it.
unsafe fn set_at(p: *mut (), n: *const (), vt: &'static Vt, gone: bool, keep: bool) {
    let Some(d) = vt.drop.filter(|_| !gone && !keep) else { return copy(n, p, vt.size) };
    let old = Tmp::of(vt); copy(p, old.0, vt.size); copy(n, p, vt.size); d(old.0);
}
/// A field, or an element: `v` is what the interpreter now has in it. `Some(false)`: it does already.
#[inline(never)]
pub unsafe fn put_at(p: *mut (), v: &V, vt: &'static Vt) -> Option<bool> { put_by(p, v, vt, &|| see_at(p, false, vt), &|v, to| make_at(to, v, vt)) }
unsafe fn put_by(p: *mut (), v: &V, vt: &'static Vt, see: &dyn Fn() -> V, make: &dyn Fn(V, *mut ()) -> bool) -> Option<bool> {
    let was = match before(p, vt.size, v) { Before::Done(r) => return r, w => w };
    let fresh = matches!(was, Before::Vacant);
    let keep = if fresh { false } else { match after(see(), v) { Err(r) => return r, Ok(k) => k } };
    let t = Tmp::of(vt); if !make(v.clone(), t.0) { return None; }
    set_at(p, t.0, vt, fresh, keep); Some(true)
}
/// The whole value was replaced, by another variant for instance.
#[inline(never)]
pub unsafe fn renew_at(p: *mut (), v: &V, vt: &'static Vt, make: Make) -> Option<bool> { let gone = vacant_in(p as usize, vt.size); let t = Tmp::of(vt); if !make(t.0, v.clone(), vt) { return None; } set_at(p, t.0, vt, gone, true); Some(true) }
#[inline(never)]
pub fn fits_at(v: &V, by_ref: bool, vt: &'static Vt) -> bool {
    if let Some(f) = vt.fits { return f(v, by_ref, vt); }
    // Of a list or a map only the whole of it is one of a kind.
    if vt.shaped() { return match v { V::Ext(e) => e.vt.id == vt.id, V::A(_) | V::M(_) | V::D(_) => true, _ => false }; }
    let name = vt.rust();
    fits_as(v, vt, by_ref) || is_fn(v, vt) || !by_ref && boxed_dyn(name).map_or(false, |k| boxes(&k)) || lent_dyn(name).map_or(false, |n| dyn_ok(n, v))
}

/// What the interpreter has is the name of a function, and this is a pointer to one.
fn pointer_to<'a>(v: &V, vt: &Vt) -> Option<V> {
    let V::FnP(i) = v else { return None }; if !vt.copy || !(vt.rust().contains("fn(")) { return None; }
    let k = current().fns.get(*i as usize)?.key.clone(); let r = reg(); let x = r.ptrs.iter().filter(|p| p.0 == k).map(|p| (p.2)()).find(|x| is_a(x, vt)); x
}
fn is_fn(v: &V, vt: &Vt) -> bool { pointer_to(v, vt).is_some() }
unsafe fn fn_at(p: *mut (), v: &V, vt: &'static Vt) -> Option<bool> { let x = pointer_to(v, vt)?; Some(whole_at(p, &x, vt)) }
/// `Shape` for a `&dyn some::Shape`.
fn lent_dyn(t: &str) -> Option<&str> { let t = t.strip_prefix("&dyn ")?; let t = t.strip_prefix("for<").and_then(|t| t.split_once("> ")).map_or(t, |t| t.1); let t = t.split(['<', '(', ' ']).next().unwrap(); Some(t.rsplit("::").next().unwrap()) }
/// `&T` where `&dyn Trait` is needed.
unsafe fn dyn_at(p: *mut (), name: &str, v: V, vt: &'static Vt) -> bool {
    if !dyn_ok(name, &v) { return take_at(p, v, vt); }
    let g = reg();
    for d in g.dyns.iter().filter(|d| d.0 == name) { if let Some(x) = (d.1)(v.clone()) { if take_at(p, x, vt) { return true; } } }
    for b in g.unbox.iter().filter(|b| b.0 == name && (b.1)(&v)) { if let Some(x) = (b.2)(v.clone()) { if take_at(p, x, vt) { return true; } } }
    false
}
/// `Box<dyn Trait>`, by its name, also out of a value of ours that has the trait.
unsafe fn box_at(p: *mut (), name: &str, v: V, vt: &'static Vt) -> bool {
    if is_a(&v, vt) { return whole_at(p, &v, vt); }
    let g = reg();
    for d in g.boxes.iter().filter(|d| d.0 == name) { if let Some(x) = (d.1)(v.clone()) { if whole_at(p, &x, vt) { return true; } } }
    false
}

// ---- types whose shape we know ----

/// `Option` and `Result`: one of two, with or without something in it.
#[derive(Clone, Copy)]
pub struct Sum {
    pub tid: u32,
    pub parts: [Option<&'static Vt>; 2],
    /// Which one it is, and where what is in it is.
    pub get: unsafe fn(*const ()) -> (usize, *const ()),
    /// A new one, out of what is there.
    pub put: unsafe fn(*mut (), usize, *mut ()),
}
impl Sum {
    fn v(&self, k: usize, x: Option<V>) -> V { match (self.tid == OPTION, k, x) { (true, _, None) => none(), (true, _, Some(x)) => some(x), (_, 0, x) => ok(x.unwrap()), (_, _, x) => err(x.unwrap()) } }
    pub unsafe fn open(&self, p: *const ()) -> V { let (k, q) = (self.get)(p); self.v(k, self.parts[k].map(|t| see_at(q, false, t))) }
    pub unsafe fn store(&self, p: *mut (), v: &V, vt: &'static Vt) -> Option<bool> {
        let (k, q) = (self.get)(p); let q = q as *mut ();
        if let Some(x) = is_var(v, self.tid, k as u32) { return match self.parts[k] { None => Some(false), Some(t) => put_at(q, &x, t) }; }
        if self.tid != OPTION { return renew_at(p, v, vt, sum_make); }
        if k == 1 { is_var(v, OPTION, 0)?; let t = self.parts[1].unwrap(); let (gone, now) = (vacant_in(q as usize, t.size), see_at(q, false, t)); let deep = hollow(&now) || inside(&now); let n = Tmp::of(vt); (self.put)(n.0, 0, std::ptr::null_mut()); set_at(p, n.0, vt, gone, deep); return Some(true); }
        if sum_make(p, v.clone(), vt) { Some(true) } else { None }
    }
}
unsafe fn sum_to(p: *mut (), vt: &'static Vt) -> V { let s = vt.sum.as_ref().unwrap(); let (k, q) = (s.get)(p); s.v(k, s.parts[k].map(|t| own_at(q as *mut (), t))) }
unsafe fn sum_make(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if is_a(&v, vt) { return whole_at(p, &v, vt); }
    let s = vt.sum.as_ref().unwrap();
    for k in 0..2 { if let Some(x) = is_var(&v, s.tid, k as u32) {
        let Some(t) = s.parts[k] else { (s.put)(p, k, std::ptr::null_mut()); return true };
        let n = Tmp::of(t); if !make_at(n.0, x, t) { return false; } (s.put)(p, k, n.0); return true;
    } }
    false
}
pub unsafe fn tup_open(p: *const (), l: &[(usize, &'static Vt)]) -> V { tuple(l.iter().map(|x| see_at((p as *const u8).add(x.0) as *const (), false, x.1)).collect()) }
pub unsafe fn tup_store(p: *mut (), v: &V, l: &[(usize, &'static Vt)]) -> Option<bool> { let f = tup_of(v.clone(), l.len())?; let mut c = false; for (x, v) in l.iter().zip(&f) { c |= put_at((p as *mut u8).add(x.0) as *mut (), v, x.1)?; } Some(c) }
unsafe fn tup_to(p: *mut (), vt: &'static Vt) -> V { tuple(vt.tup.unwrap().iter().map(|x| own_at((p as *mut u8).add(x.0) as *mut (), x.1)).collect()) }
unsafe fn tup_make(p: *mut (), v: V, vt: &'static Vt) -> bool { let l = vt.tup.unwrap(); let Some(f) = tup_of(v, l.len()) else { return false }; all_at(l.iter().zip(f).map(|(x, v)| ((p as *mut u8).add(x.0) as *mut (), x.1, v))) }
/// All of these, or none.
unsafe fn all_at(l: impl Iterator<Item = (*mut (), &'static Vt, V)>) -> bool {
    let mut had: Vec<(*mut (), unsafe fn(*mut ()))> = vec![];
    for (p, t, v) in l { if !make_at(p, v, t) { for (p, d) in had { d(p); } return false; } if let Some(d) = t.drop { had.push((p, d)); } } true
}

unsafe fn list_to(p: *mut (), vt: &'static Vt) -> V { arr(taken_out(p, vt)) }
unsafe fn array_to(p: *mut (), vt: &'static Vt) -> V { array(arr(taken_out(p, vt))) }
unsafe fn taken_out(p: *mut (), vt: &'static Vt) -> Vec<V> { let l = vt.row.as_ref().unwrap().empty(p, &mut |x, t| own_at(x, t)); if vt.row.as_ref().unwrap().grows() { if let Some(d) = vt.drop { d(p); } } l }
unsafe fn list_make(p: *mut (), v: V, vt: &'static Vt) -> bool { if is_a(&v, vt) { return whole_at(p, &v, vt); } let Some(l) = list_of(v) else { return false }; list_at(p, l, vt) }
/// A new list of these.
pub unsafe fn list_at(p: *mut (), l: Vec<V>, vt: &'static Vt) -> bool { let r = vt.row.as_ref().unwrap(); r.fill(p, l.len()); for (i, v) in l.into_iter().enumerate() { if !r.add(p, i, v) { if let Some(d) = vt.drop { d(p); } return false; } } true }
unsafe fn array_make(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if is_a(&v, vt) { return whole_at(p, &v, vt); }
    let Some(l) = list_of(v) else { return false }; let (r, n) = (vt.row.as_ref().unwrap(), vt.row.as_ref().unwrap().len(p)); if l.len() != n { return false; }
    all_at(l.into_iter().enumerate().map(|(i, v)| (r.at(p, i) as *mut (), r.e.vt, v)))
}
unsafe fn book_to(p: *mut (), vt: &'static Vt) -> V { let b = vt.book.as_ref().unwrap(); let l = b.empty(p); if b.sorted { tree_v(l, b.set) } else { map_v(l, b.set) } }
unsafe fn book_make(p: *mut (), v: V, vt: &'static Vt) -> bool {
    if is_a(&v, vt) { return whole_at(p, &v, vt); }
    let b = vt.book.as_ref().unwrap();
    let l: Vec<(V, V)> = match (b.set, look(v.clone())) { (true, V::A(a)) => a.v.borrow().iter().map(|k| (k.clone(), V::Unit)).collect(), _ => match map_of(&v) { Some(l) => l, None => return false } };
    b.renew(p); for (k, x) in l { if b.add(p, k, if b.set { V::Unit } else { x }).is_none() { if let Some(d) = vt.drop { d(p); } return false; } } true
}
/// Parts of the tables in `any.rs`.
pub const SUM: (Give, Make) = (sum_to, sum_make);
pub const TUP: (Give, Make) = (tup_to, tup_make);
pub const LIST: (Give, Make) = (list_to, list_make);
pub const ARRAY: (Give, Make) = (array_to, array_make);
pub const BOOK: (Give, Make) = (book_to, book_make);

// ---- arguments ----

/// A `&T` or `&mut T` for compiled code: the real thing if it lives in memory.
/// A value we had to build goes back to its owner afterwards, with whatever the
/// call changed.
pub struct Raw { pub p: *mut (), pub v: V, how: Back, vt: &'static Vt }
#[derive(Clone, Copy)]
enum Back { /** That is where it lives. `true`: it may be changed. */ There(bool), /** It was made for this, and nobody would see what changes. */ No, By(Give), Open, /** It changed where it is, by way of a pointer. */ Seen, /** Somebody else has it now. */ Taken }
impl Drop for Raw { #[inline(never)] fn drop(&mut self) { unsafe { match self.how {
    Back::There(true) => match &self.v { V::Ext(x) => x.touched(), V::S(s) => s.wrote(), _ => {} },
    Back::By(f) => { let n = f(self.p, self.vt); self.vt.free(self.p); graft(&self.v, n); }
    // `n` is emptied into `v`. By then nobody else may have it, who would write that back.
    Back::Open => { let n = if let V::Ext(x) = Ext::owned(self.p, self.vt) { x.open() } else { None }; if let Some(n) = n { graft(&self.v, n) } }
    Back::Seen => { if let V::Ext(x) = &self.v { x.touched() } self.vt.end(self.p); }
    Back::No => self.vt.end(self.p),
    Back::There(false) | Back::Taken => {}
} } } }
impl Raw {
    pub fn there(p: *mut (), v: V, mutable: bool, vt: &'static Vt) -> Raw { Raw { p, v, how: Back::There(mutable), vt } }
    /// Made for this call.
    pub fn made(v: V, vt: &'static Vt, make: &mut dyn FnMut(*mut ()) -> bool) -> Option<Raw> { let p = vt.room(); if !make(p) { unsafe { vt.free(p) }; return None; } Some(Raw { p, v, how: Back::No, vt }) }
    fn back(mut self, how: Back) -> Raw { self.how = how; self }
    pub fn seen(self) -> Raw { self.back(Back::Seen) }
    fn is_there(&self) -> bool { matches!(self.how, Back::There(_)) }
    /// Ours, for good.
    fn out(mut self) -> *mut () { self.how = Back::Taken; self.p }
    /// One of ours that is lent for longer than a call gets a place for that.
    fn kept(self) -> Raw {
        let V::S(s) = &self.v else { return self };
        // In memory it has one already.
        if !self.is_there() || self.vt.id != id_of::<String>() || s.is_lent() { return self; }
        let (v, x) = (V::S(s.clone()), s.borrow().clone()); let mut x = Some(x);
        Raw::made(v, self.vt, &mut |p| unsafe { (p as *mut String).write(x.take().unwrap()); true }).unwrap().back(Back::By(<String as Conv>::PLAIN.to))
    }
    /// An argument the result may borrow from. What was built for this call is kept as long as the
    /// result is, see `housed`.
    #[inline(never)]
    pub fn hold(self, mutable: bool) -> Option<(*mut (), Touch)> {
        let mut a = if mutable { self.kept() } else { self };
        if a.is_there() { a.how = Back::There(false); let v = &a.v; return Some((a.p, Touch(match v { _ if mutable => Some(v.clone()), V::S(_) => Some(arr(vec![v.clone()])), _ => None }))); }
        // Nobody would see what changes in it.
        if mutable { return None; }
        if intact(&a.v) { let vt = a.vt; let p = a.out(); let e = Ext::owned(p, vt); if let V::Ext(o) = &e { o.made.set(true); } return Some((p, Touch(Some(arr(vec![e]))))); }
        Some((a.left(), Touch(None)))
    }
    /// The same for a `&mut` that the result may keep. What was built for this call stays where it is,
    /// and the value that it was built from shows what is in there from now on.
    #[inline(never)]
    pub fn house(self) -> Option<(*mut (), Touch)> {
        let a = self.kept(); if a.is_there() { return a.hold(true); }
        let (vt, name, v) = (a.vt, a.vt.rust(), look(a.v.clone()));
        // For a `S` that is a `&mut Names`: only the reference was made for this, and what it points to is where it was.
        if let (V::Ext(_), true) = (&v, name.starts_with("&mut ")) { return Some((a.out(), Touch(Some(v)))); }
        // A `S` that is a `&str`, or a `&Names`: the same, and it is looked at afterwards.
        if name.starts_with('&') && !matches!(v, V::A(_)) && vt.size <= 16 { let p = a.out(); watch(p, vt.size); return Some((p, Touch(None))); }
        // The address of a function: nothing changes in there, and nobody has to see it.
        if let V::FnP(_) = v { return Some((a.out(), Touch(None))); }
        if !matches!(v, V::D(_) | V::A(_) | V::M(_) | V::S(_)) { return None; }
        let p = a.out(); let e = Ext::owned(p, vt); let V::Ext(o) = &e else { return None };
        let e = if o.opens() { e.clone() } else { o.within(|| unsafe { see_at(p, false, vt) }) };
        let V::Ext(n) = &e else { return None };
        let seen = n.open()?;
        if std::mem::discriminant(&seen) != std::mem::discriminant(&v) { return None; }
        graft(&v, seen); n.shows(v);
        Some((p, Touch(Some(e))))
    }
    /// It stays there for good, and what was moved into it is seen in there from now on.
    pub fn left(mut self) -> *mut () {
        // Not the value that it was made from: that may be a lock.
        if self.is_there() { self.how = Back::There(false); return self.p; }
        let (vt, v) = (self.vt, self.v.clone()); let p = self.out();
        if !intact(&v) { let n = unsafe { see_at(p, false, vt) }; let n = if let V::Ext(x) = &n { x.open().unwrap_or(n) } else { n }; if std::mem::discriminant(&n) == std::mem::discriminant(&v) { graft(&v, n); } }
        p
    }
    /// And if nobody knows for how long.
    #[inline(never)]
    pub fn stays_there(self) -> Option<*mut ()> { let a = self.kept(); if a.is_there() { Some(a.stays()) } else { None } }
    #[inline(never)]
    pub fn stays(self) -> *mut () { let a = self.kept(); if a.is_there() { if let V::Ext(e) = &a.v { e.keep(); } return a.p; } a.left() }
}
pub struct Arg<X>(pub Raw, pub PhantomData<X>);
impl<X> Arg<X> { pub fn of(r: Option<Raw>) -> Option<Arg<X>> { match r { Some(r) => Some(Arg(r, PhantomData)), None => None } } }
impl<X> std::ops::Deref for Arg<X> { type Target = X; fn deref(&self) -> &X { unsafe { &*(self.0.p as *const X) } } }
impl<X> std::ops::DerefMut for Arg<X> { fn deref_mut(&mut self) -> &mut X { unsafe { &mut *(self.0.p as *mut X) } } }

/// For a plain value, or one of the app's own types.
#[inline(never)]
pub fn arg_at(v: V, mutable: bool, vt: &'static Vt) -> Option<Raw> {
    if let Some(p) = find(&v, vt.id) { return Some(Raw::there(p, v, mutable, vt)); }
    // Ours is one, too.
    if let (V::S(s), true) = (&v, vt.id == id_of::<String>()) { return Some(Raw::there(s.place() as *mut (), v, mutable, vt)); }
    let f = vt.how.from?; let a = if vt.how.plain { look(v.clone()) } else { v.clone() }; let mut a = Some(a);
    Some(Raw::made(v, vt, &mut |p| unsafe { f(p, a.take().unwrap(), vt) })?.back(if vt.how.plain { Back::By(vt.to?) } else { Back::Open }))
}
/// For `&Vec<T>`, `&mut Option<T>` and the like.
#[inline(never)]
pub fn arg_by(v: V, mutable: bool, vt: &'static Vt, from: &dyn Fn(V, *mut ()) -> bool, to: Give) -> Option<Raw> {
    if let Some(p) = find(&v, vt.id) { return Some(Raw::there(p, v, mutable, vt)); }
    let r = Raw::made(v.clone(), vt, &mut |p| from(v.clone(), p) || intact(&v) && { let _t = Taking::new(); let ok = from(v.clone(), p); if ok { missed(); } ok });
    if r.is_none() { note_miss(&v, vt.rust()); }
    let back = if mutable || !intact(&v) { Back::By(to) } else { Back::No }; Some(r?.back(back))
}
/// What the interpreter made is only good for that if nothing in it lives elsewhere: that
/// would be taken away from there.
#[inline(never)]
pub fn arg_in(v: V, mutable: bool, vt: &'static Vt) -> Option<Raw> {
    if let Some(f) = vt.arg { return f(v, mutable, vt); }
    arg_made(v, mutable, vt)
}
pub fn arg_made(v: V, mutable: bool, vt: &'static Vt) -> Option<Raw> {
    if !matches!(v, V::Ext(_)) && !entire(&v) { return None; }
    if matches!(v, V::Ext(_)) && find(&v, vt.id).is_none() { let r = Raw::made(v.clone(), vt, &mut |p| unsafe { copy_at(p, v.clone(), vt) }); return r.filter(|_| !mutable); }
    arg_by(v, mutable, vt, &|v, p| unsafe { make_at(p, v, vt) }, own_at)
}
/// Nothing in it lives elsewhere.
pub fn entire(v: &V) -> bool {
    match v { V::Ext(x) => x.whole(), V::A(a) => !a.v.is_view() && a.v.every(entire), V::D(d) => { let p = current(); /* What a reference points to is not taken. */ let refs: Vec<bool> = if d.tid > ERROR { p.types.get(d.tid as usize).and_then(|t| t.variants.get(d.var.get() as usize)).map_or(vec![], |v| v.ftypes.iter().map(|t| matches!(t, syn::Type::Reference(_))).collect()) } else { vec![] }; d.f.borrow().iter().enumerate().all(|(i, v)| refs.get(i).copied().unwrap_or(false) || entire(v)) } V::M(m) => m.m.borrow().iter().all(|(k, v)| entire(&k.0) && entire(v)), V::Range(r) => entire(&r.0) && entire(&r.1), _ => true }
}

// ---- lists ----

/// The types that a list of these may have. The first is that of one of them.
pub struct Rows { pub x: &'static Vt, pub vec: &'static Vt, pub shared: TypeId, pub part: TypeId, pub boxed: TypeId }
/// Elements that already lie next to each other in memory.
pub fn row_at(v: &V, id: TypeId, size: usize) -> Option<(*const (), usize)> {
    // Maybe behind a pointer to it.
    let v = look(v.clone());
    let V::A(a) = &v else { return None };
    if a.v.is_view() { return a.v.ends(id); }
    let a = a.v.borrow();
    let V::Ext(f) = a.first()? else { return None };
    let p = f.addr();
    if size == 0 || !a.iter().enumerate().all(|(i, v)| matches!(v, V::Ext(e) if e.at(unsafe { (p as *const u8).add(i * size) } as *const (), id))) { return None; }
    f.sync();
    // Writing back may have moved it.
    Some((f.addr(), a.len()))
}
/// An `[X; n]`, whatever the `n`.
fn array_of(v: &V, t: &Vt) -> Option<(*const (), usize)> {
    let V::Ext(x) = v else { return None };
    if t.size == 0 || x.vt.size % t.size != 0 || x.vt.align != t.align { return None; }
    let n: usize = x.vt.rust().strip_prefix('[')?.strip_prefix(t.rust())?.strip_prefix("; ")?.strip_suffix(']')?.parse().ok()?;
    if n == 0 || n * t.size != x.vt.size { return None; }
    Some((x.find_as(x.vt.id)?, n))
}
/// The same to be changed right there, and what has to look again afterwards.
fn row_mut(v: &V, id: TypeId, size: usize) -> Option<((*const (), usize), V)> {
    let l = look(v.clone()); let V::A(a) = &l else { return None };
    if let Some(x) = a.v.place() { if x.shared { return None; } return Some((a.v.ends(id)?, V::Ext(x))); }
    let top = { let a = a.v.borrow(); let V::Ext(f) = a.first()? else { return None }; let top = f.top()?; if !a.iter().all(|x| matches!(x, V::Ext(e) if e.top().map_or(false, |t| std::rc::Rc::ptr_eq(&t, &top)))) { return None; } top };
    Some((row_at(&l, id, size)?, V::Ext(top)))
}
/// Somebody has a reference to what is in it.
pub fn keep_list(v: &V) { if let V::A(a) = v { if let Some(x) = a.v.place() { x.keep(); } else if let Some(V::Ext(e)) = a.v.first() { e.keep(); } } }
/// For `&[T]`.
pub struct Slice { pub p: *const (), pub n: usize, how: Hold }
enum Hold { Vec(Raw), /** Of a `&mut [X]`. */ Part(#[allow(dead_code)] Touch), Ref(V), Lent(#[allow(dead_code)] Scattered) }
/// Values that lie here and there, next to each other for the time of a call. What somebody
/// changes behind the `&`, a counter, say, goes back.
struct Scattered(Tmp, Vec<*mut ()>, usize, #[allow(dead_code)] V);
impl Drop for Scattered { fn drop(&mut self) { for (i, p) in self.1.iter().enumerate() { unsafe { copy((self.0.0 as *const u8).add(i * self.2) as *const (), *p, self.2); } } } }
#[inline(never)]
pub fn slice_arg(v: V, mutable: bool, t: &'static Rows, from: &dyn Fn(V, *mut ()) -> bool, to: Give) -> Option<Slice> {
    let row = t.vec.row.as_ref().unwrap();
    let wide = |p: *mut ()| unsafe { let l = *(p as *const *const [()]); (l as *const (), l.len()) };
    let vec = |r: Raw| { let (p, n) = unsafe { row.ends(r.p) }; Some(Slice { p, n, how: Hold::Vec(r) }) };
    let part = |(p, n): (*const (), usize), v: V| Some(Slice { p, n, how: Hold::Part(Touch(if mutable { Some(v) } else { None })) });
    if let Some(q) = find(&v, t.shared) { let (p, n) = wide(q); return Some(Slice { p, n, how: Hold::Ref(v) }); }
    if let Some(p) = find(&v, t.vec.id) { return vec(Raw::there(p, v, mutable, t.vec)); }
    if let Some(p) = find(&v, t.part) { return part(wide(p), v); }
    if let Some(p) = find(&v, t.boxed) { return part(wide(p), v); }
    if let Some(l) = array_of(&v, t.x) { return part(l, v); }
    if !mutable { if let Some((p, n)) = row_at(&v, t.x.id, t.x.size) { return Some(Slice { p, n, how: Hold::Ref(v) }); } }
    else if let Some((l, top)) = row_mut(&v, t.x.id, t.x.size) { return part(l, top); }
    // What was moved into it for the call comes back afterwards, also from behind a `&`.
    let r = Raw::made(v.clone(), t.vec, &mut |p| vec_by(p, v.clone(), t.vec, from) || mutable && intact(&v) && { let _t = Taking::new(); let ok = vec_by(p, v.clone(), t.vec, from); if ok { missed(); } ok });
    if let Some(r) = r { let back = if mutable || !intact(&v) { Back::By(to) } else { Back::No }; return vec(r.back(back)); }
    if !mutable && intact(&v) {
        missed(); let V::A(a) = &look(v.clone()) else { return None }; let size = t.x.size;
        let at = a.v.borrow().iter().map(|v| { let p = find(v, t.x.id)?; if let V::Ext(e) = v { e.sync(); } Some(p) }).collect::<Option<Vec<*mut ()>>>()?;
        let l = Tmp::new(size, t.x.align, at.len()); for (i, p) in at.iter().enumerate() { unsafe { copy(*p, (l.0 as *mut u8).add(i * size) as *mut (), size); } }
        return Some(Slice { p: l.0, n: at.len(), how: Hold::Lent(Scattered(l, at, size, v)) });
    }
    note_miss(&v, &format!("[{}]", t.x.rust())); None
}
/// A `Vec`, and how to make what is in it.
fn vec_by(p: *mut (), v: V, vec: &'static Vt, from: &dyn Fn(V, *mut ()) -> bool) -> bool {
    if is_a(&v, vec) { return unsafe { whole_at(p, &v, vec) }; }
    let Some(l) = list_of(v) else { return false }; all_by(p, l, vec, from)
}
fn all_by(p: *mut (), l: Vec<V>, vec: &'static Vt, from: &dyn Fn(V, *mut ()) -> bool) -> bool { unsafe {
    let r = vec.row.as_ref().unwrap(); r.fill(p, l.len());
    for v in l { if !r.push_by(p, &mut |at| from(v.clone(), at)) { if let Some(d) = vec.drop { d(p); } return false; } } true
} }
impl Slice {
    #[inline(never)]
    pub fn hold(self, mutable: bool, t: &'static Rows) -> Option<(*const (), usize, Touch)> { match self.how { Hold::Part(k) => Some((self.p, self.n, k)), Hold::Ref(_) if !mutable => Some((self.p, self.n, Touch(None))), Hold::Vec(a) => { let (p, k) = a.hold(mutable)?; let (p, n) = t.ends(p); Some((p, n, k)) } _ => None } }
    /// The same for a list that is to be changed.
    #[inline(never)]
    pub fn house(self, t: &'static Rows) -> Option<(*const (), usize, Touch)> { match self.how { Hold::Vec(a) => { let (p, k) = a.house()?; let (p, n) = t.ends(p); Some((p, n, k)) } _ => self.hold(true, t) } }
    /// And if nobody knows for how long.
    #[inline(never)]
    pub fn stay(self, t: &'static Rows) -> Option<(*const (), usize)> { if let Hold::Vec(a) = self.how { return Some(t.ends(a.stays())); } if let Hold::Ref(v) = &self.how { stays_there(v); } self.hold(false, t).map(|x| (x.0, x.1)) }
}
impl Rows { fn ends(&self, p: *const ()) -> (*const (), usize) { unsafe { self.vec.row.as_ref().unwrap().ends(p) } } }
/// A reference that compiled code may keep: a new `&'static [X]` at `p`.
#[inline(never)]
pub fn slice_at(p: *mut (), v: V, t: &'static Rows, from: &dyn Fn(V, *mut ()) -> bool) -> bool {
    let set = |(at, n): (*const (), usize)| unsafe { (p as *mut *const [()]).write(std::ptr::slice_from_raw_parts(at as *const (), n)); true };
    let new = |v: V| { let l = t.vec.room(); if vec_by(l, v, t.vec, from) { set(t.ends(l)) } else { unsafe { t.vec.free(l) }; false } };
    if !stays_there(&v) { return new(v); }
    if let Some(q) = find(&v, t.shared) { unsafe { copy(q, p, std::mem::size_of::<&[()]>()) }; return true; }
    if let Some(q) = find(&v, t.vec.id) { if let V::Ext(e) = &v { e.keep(); } return set(t.ends(q)); }
    // All of them are in the same piece of memory, which has to stay.
    if let Some(l) = row_at(&v, t.x.id, t.x.size) { keep_list(&look(v.clone())); return set(l); }
    new(v)
}

// ---- and by type ----

/// A new `X`, if this makes one there.
#[macro_export]
macro_rules! made { (|$p:ident| $e:expr) => {{ let mut x = ::std::mem::MaybeUninit::uninit(); let $p = x.as_mut_ptr() as *mut (); #[allow(unused_unsafe)] if unsafe { $e } { Some(unsafe { x.assume_init() }) } else { None } }} }
/// Where it is, for the ones above.
fn at<X>(x: &X) -> *mut () { x as *const X as *mut () }
/// The same function for any `X`. It is a closure without anything in it.
pub fn by<X, F: Fn(X) -> V>(_: F) -> Give {
    unsafe fn go<X, F: Fn(X) -> V>(p: *mut (), _: &'static Vt) -> V { std::mem::transmute_copy::<(), F>(&())((p as *mut X).read()) }
    assert!(std::mem::size_of::<F>() == 0); go::<X, F>
}
/// `make` for what is made by a function of its own.
fn new<X>(f: &impl Fn(V) -> Option<X>, v: V, p: *mut ()) -> bool { match f(v) { Some(x) => { unsafe { (p as *mut X).write(x) }; true } None => false } }
/// `rustlive` itself has no compiled values.
#[cfg(not(feature = "live"))]
pub trait Of: Sized { fn ptr_to(v: &V) -> Option<*mut Self> { match find(v, id_of::<Self>()) { Some(p) => Some(p as *mut Self), None => None } }
    fn own(x: Self) -> V { Ext::own(x, Self::VT) } }
#[cfg(not(feature = "live"))]
impl<X> Of for X {}
/// All of it is written as methods of the type itself, for one reason. rustc puts the machine
/// code of a method next to what else belongs to its `Self`, and that of a function `f::<T>`
/// next to the function: all types in one place, which is made again as a whole as soon as one
/// of them changes.
#[cfg(feature = "live")]
pub trait Of: Sized {
    /// Hand a value to the interpreter: a plain one as it is, the rest by address.
    fn own(x: Self) -> V { let x = std::mem::ManuallyDrop::new(x); unsafe { own_at(at(&x), Self::VT) } }
    fn own_as(x: Self, next: fn() -> &'static Vt) -> V { Ext::own(x, pointing(Self::VT, next)) }
    fn shared(x: &Self) -> V { shared_at(at(x), Self::VT) }
    fn lend(x: &Self, shared: bool) -> V { unsafe { see_at(at(x), shared, Self::VT) } }
    fn lent(x: &Self, shared: bool) -> V { Ext::lend(at(x), Self::VT, shared) }
    /// And back.
    fn take(v: V) -> Option<Self> { made!(|p| take_at(p, v, Self::VT)) }
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>> { Arg::of(arg_at(v, mutable, Self::VT)) }
    fn ptr_to(v: &V) -> Option<*mut Self> { match find(v, id_of::<Self>()) { Some(p) => Some(p as *mut Self), None => None } }
    const ROWS: &'static Rows;
    /// For containers and maps: the value itself, or something we can build it from.
    fn or_whole(v: V, f: impl FnOnce(V) -> Option<Self>) -> Option<Self> { if is_a(&v, Self::VT) { return made!(|p| whole_at(p, &v, Self::VT)); } f(v) }
    fn opt_from(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Option<Self>> { if is_a(&v, <Option<Self> as Known>::VT) { return made!(|p| whole_at(p, &v, <Option<Self> as Known>::VT)); } if is_var(&v, OPTION, 0).is_some() { return Some(None); } match f(is_var(&v, OPTION, 1)?) { Some(x) => Some(Some(x)), None => None } }
    fn res_from<Y>(v: V, f: impl Fn(V) -> Option<Self>, g: impl Fn(V) -> Option<Y>) -> Option<Result<Self, Y>> { if is_a(&v, <Result<Self, Y> as Known>::VT) { return made!(|p| whole_at(p, &v, <Result<Self, Y> as Known>::VT)); } match is_var(&v, RESULT, 0) { Some(x) => match f(x) { Some(x) => Some(Ok(x)), None => None }, None => match g(is_var(&v, RESULT, 1)?) { Some(x) => Some(Err(x)), None => None } } }
    fn vec_from(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { made!(|p| vec_by(p, v, Self::ROWS.vec, &|v, p| new(&f, v, p))) }
    fn all(l: Vec<V>, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { made!(|p| all_by(p, l, Self::ROWS.vec, &|v, p| new(&f, v, p))) }
    /// A reference that compiled code may keep.
    fn slice_from(v: V, from: impl Fn(V) -> Option<Self>) -> Option<&'static [Self]> where Self: 'static { made!(|p| slice_at(p, v, Self::ROWS, &|v, p| new(&from, v, p))) }
    fn pairs<B>(v: V, f: impl Fn(V) -> Option<Self>, g: impl Fn(V) -> Option<B>) -> Option<Vec<(Self, B)>> { let l = map_of(&v)?; let mut out = Vec::with_capacity(l.len()); for (k, v) in l { match (f(k), g(v)) { (Some(k), Some(v)) => out.push((k, v)), _ => return None } } Some(out) }
    fn singles(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { if let V::A(a) = &look(v.clone()) { let l = a.v.borrow().clone(); return Of::all(l, f); } Of::all(map_of(&v)?.into_iter().map(|x| x.0).collect(), f) }
    /// A function pointer that compiled code can call.
    fn fn_from(v: V, ty: &str) -> Option<Self> {
        let v = match v { V::FnP(i) => { let k = current().fns.get(i as usize)?.key.clone(); (reg().ptrs.iter().find(|p| p.0 == k && p.1 == ty)?.2)() } v => v };
        if let Some(x) = made!(|p| whole_at(p, &v, Self::VT)) { return Some(x); } note_miss(&v, Self::VT.rust()); None
    }
    /// `&T` where `&dyn Trait` is needed.
    fn dyn_from(name: &str, v: V, whole: impl Fn(V) -> Option<Self>) -> Option<Self> {
        if !dyn_ok(name, &v) { return whole(v); }
        let g = reg();
        for d in g.dyns.iter().filter(|d| d.0 == name) { if let Some(x) = (d.1)(v.clone()) { if let Some(x) = whole(x) { return Some(x); } } }
        for b in g.unbox.iter().filter(|b| b.0 == name && (b.1)(&v)) { if let Some(x) = (b.2)(v.clone()) { if let Some(x) = whole(x) { return Some(x); } } }
        None
    }
    /// It is borrowed if it lives elsewhere.
    fn cow_from(v: V, from: impl Fn(V) -> Option<Self>) -> Option<std::borrow::Cow<'static, Self>> where Self: Clone + 'static {
        if is_a(&v, <std::borrow::Cow<'static, Self> as Known>::VT) { return Of::take(v); }
        if let V::Ext(e) = &v { if !e.whole() { if let Some(p) = <Self as Of>::ptr_to(&v) { e.keep(); return Some(std::borrow::Cow::Borrowed(unsafe { &*p })); } } }
        match from(v) { Some(x) => Some(std::borrow::Cow::Owned(x)), None => None }
    }
    /// `Box<dyn Trait>`, by its name, also out of a value of ours that has the trait.
    fn box_from(name: &str, v: V) -> Option<Self> { made!(|p| box_at(p, name, v, Self::VT)) }
    /// For `&Vec<T>`, `&mut Option<T>` and the like.
    fn arg_as(v: V, mutable: bool, from: impl Fn(V) -> Option<Self>, to: impl Fn(Self) -> V) -> Option<Arg<Self>> { Arg::of(arg_by(v, mutable, <Self as crate::any::Shape>::TABLE, &|v, p| new(&from, v, p), by(to))) }
    /// For `&[T]`.
    fn list_arg(v: V, mutable: bool, from: impl Fn(V) -> Option<Self>, to: impl Fn(Vec<Self>) -> V) -> Option<List<Self>> { match slice_arg(v, mutable, Self::ROWS, &|v, p| new(&from, v, p), by(to)) { Some(s) => Some(List(s, PhantomData)), None => None } }
    fn hold(a: Arg<Self>, mutable: bool) -> Option<(*mut Self, Touch)> { match a.0.hold(mutable) { Some((p, t)) => Some((p as *mut Self, t)), None => None } }
    fn house(a: Arg<Self>) -> Option<(*mut Self, Touch)> { match a.0.house() { Some((p, t)) => Some((p as *mut Self, t)), None => None } }
    fn hold_list(a: List<Self>, mutable: bool) -> Option<(*mut [Self], Touch)> { match a.0.hold(mutable, Self::ROWS) { Some((p, n, t)) => Some((std::ptr::slice_from_raw_parts_mut(p as *mut Self, n), t)), None => None } }
    fn house_list(a: List<Self>) -> Option<(*mut [Self], Touch)> { match a.0.house(Self::ROWS) { Some((p, n, t)) => Some((std::ptr::slice_from_raw_parts_mut(p as *mut Self, n), t)), None => None } }
    fn stay_list(a: List<Self>) -> Option<*mut [Self]> { match a.0.stay(Self::ROWS) { Some((p, n)) => Some(std::ptr::slice_from_raw_parts_mut(p as *mut Self, n)), None => None } }
    /// `&T` out of an argument, for good.
    fn stay(a: Arg<Self>) -> &'static mut Self where Self: 'static { unsafe { &mut *(a.0.stays() as *mut Self) } }
    /// `&mut T`: what is written there has to be seen by whoever has it, so a copy would not do.
    fn stay_there(a: Arg<Self>) -> Option<&'static mut Self> where Self: 'static { let r = a.0.stays_there()?; Some(unsafe { &mut *(r as *mut Self) }) }
    /// A field, or an element: `v` is what the interpreter now has in it.
    fn put(p: &mut Self, v: &V, see: impl Fn(&Self) -> V, from: impl Fn(V) -> Option<Self>) -> Option<bool> { let q = at(p); unsafe { put_by(q, v, Self::VT, &|| see(&*(q as *const Self)), &|v, p| new(&from, v, p)) } }
    /// The whole value was replaced, by another variant for instance.
    fn renew(p: &mut Self, v: &V, from: impl Fn(V) -> Option<Self>) -> Option<bool> { let gone = vacant_in(at(p) as usize, std::mem::size_of::<Self>()); let n = from(v.clone())?; unsafe { let n = std::mem::ManuallyDrop::new(n); set_at(at(p), at(&n), Self::VT, gone, true) }; Some(true) }
    /// Only the lifetime changes, as in `erase`; for a value passed by itself.
    unsafe fn recast<B>(x: Self) -> B { let x = std::mem::ManuallyDrop::new(x); assert!(std::mem::size_of::<Self>() == std::mem::size_of::<B>()); std::ptr::read(&*x as *const Self as *const B) }
}
#[cfg(feature = "live")]
impl<X> Of for X {
    const ROWS: &'static Rows = &Rows { x: <X as crate::any::Shape>::TABLE, vec: <Vec<X> as crate::any::Shape>::TABLE, shared: id_of::<&[X]>(), part: id_of::<&mut [X]>(), boxed: id_of::<Box<[X]>>() };
}
pub struct List<X>(pub Slice, pub PhantomData<X>);
impl<X> std::ops::Deref for List<X> { type Target = [X]; fn deref(&self) -> &[X] { unsafe { std::slice::from_raw_parts(self.0.p as *const X, self.0.n) } } }
impl<X> std::ops::DerefMut for List<X> { fn deref_mut(&mut self) -> &mut [X] { if matches!(self.0.how, Hold::Ref(_) | Hold::Lent(_)) { panic!("rustlive: a shared slice where a mutable one is needed") } unsafe { std::slice::from_raw_parts_mut(self.0.p as *mut X, self.0.n) } } }
/// A result that borrows: a copy if there can be one.
#[inline(never)]
fn shared_at(p: *const (), vt: &'static Vt) -> V { if vt.how.plain { if vt.prim { unsafe { see_at(p, true, vt) } } else { string(unsafe { &**(p as *const String) }) } } else { copy_of(p, vt) } }
