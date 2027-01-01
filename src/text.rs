//! A text that does not change, a `&str` for example.
//!
//! One that is in the app's memory, or a part of another one, stays where it is: whoever has a
//! `&str` can rely on that. Only what outlives the reference needs a copy (`own`), and what keeps
//! its memory is kept here as well.
//!
//! And a `String`, see `Text`.
use crate::value::*;
use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

/// The size of an `Rc<str>`. It is one, or an `Rc<Part>` if the length says so.
pub struct Str { p: *const (), n: usize }
const PART: usize = 1 << (usize::BITS - 1);
struct Part { p: *const u8, keep: Keep }
/// What has to stay for that.
#[derive(Clone)]
pub enum Keep { /** Whoever called us, or the program itself. */ Caller, /** Something of ours. */ Ours(V), /** What it was borrowed from, or taken out of. */ Lent(Rc<Vec<V>>) }

/// `LIVE_SHORT=100`: those are copied, to find out what a difference comes from.
fn short() -> usize { static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new(); *N.get_or_init(|| std::env::var("LIVE_SHORT").ok().and_then(|n| n.parse().ok()).unwrap_or(0)) }

impl Str {
    pub fn own(s: &str) -> Str { Rc::<str>::from(s).into() }
    /// It is there as long as anybody can ask for it.
    pub fn at(s: &str, keep: Keep) -> Str {
        if s.len() <= short() { return Str::own(s); }
        Str { p: Rc::into_raw(Rc::new(Part { p: s.as_ptr(), keep })) as *const (), n: s.len() | PART }
    }
    fn part(&self) -> Option<&Part> { if self.n & PART != 0 { Some(unsafe { &*(self.p as *const Part) }) } else { None } }
    /// `s`, which is a part of this one.
    pub fn sub(&self, s: &str) -> Str {
        let (from, to) = (self.as_ptr() as usize, s.as_ptr() as usize);
        if s.len() <= short() || to < from || to + s.len() > from + self.len() { return Str::own(s); }
        Str::at(s, match self.part() { Some(p) => p.keep.clone(), None => Keep::Ours(V::Str(self.clone())) })
    }
    pub fn is_callers(&self) -> bool { matches!(self.part(), Some(Part { keep: Keep::Caller, .. })) }
    /// For compiled code, which gives something back that borrows from it.
    pub unsafe fn longer(&self) -> &'static str { std::mem::transmute(&**self) }
    /// As numbers, which are where the text is.
    pub fn bytes_v(&self) -> V {
        #[cfg(feature = "live")]
        if !self.is_empty() { let _l = lend_to(Some(Rc::new(vec![V::Str(self.clone())]))); return crate::any::Shape::to_v(unsafe { std::mem::transmute::<&[u8], &'static [u8]>(self.as_bytes()) }); }
        arr(self.bytes().map(|b| V::Int(b as i64, T::U8)).collect())
    }
    /// Whoever called us has it, or whoever called them. Then it is there as long as compiled code may
    /// look at it, also if that is after we are done.
    pub fn is_lent(&self) -> bool { match self.part().map(|p| &p.keep) { Some(Keep::Caller) => true, Some(Keep::Ours(V::Str(s))) => s.is_lent(), Some(Keep::Ours(v)) => lent(v), Some(Keep::Lent(l)) => l.iter().all(lent), None => false } }
    /// The same for as long as the program runs, if nothing has to be copied for that.
    pub fn lasts(&self) -> Option<&'static str> { if self.is_lent() { Some(unsafe { self.longer() }) } else { None } }
}
impl std::ops::Deref for Str {
    type Target = str;
    #[inline(always)]
    fn deref(&self) -> &str { let p = match self.part() { Some(p) => p.p, None => self.p as *const u8 }; unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, self.n & !PART)) } }
}
impl From<Rc<str>> for Str { fn from(s: Rc<str>) -> Str { let n = s.len(); Str { p: Rc::into_raw(s) as *const (), n } } }
impl From<&str> for Str { fn from(s: &str) -> Str { Str::own(s) } }
impl From<String> for Str { fn from(s: String) -> Str { Str::own(&s) } }
impl Str { /** The `Rc` that it is made of. */ fn rc(&self) -> *const str { std::ptr::slice_from_raw_parts(self.p as *const u8, self.n) as *const str } }
impl Clone for Str { fn clone(&self) -> Str { unsafe { if self.n & PART != 0 { Rc::increment_strong_count(self.p as *const Part) } else { Rc::increment_strong_count(self.rc()) } } Str { p: self.p, n: self.n } } }
impl Drop for Str { fn drop(&mut self) { unsafe { if self.n & PART != 0 { drop(Rc::from_raw(self.p as *const Part)) } else { drop(Rc::from_raw(self.rc())) } } } }
impl AsRef<str> for Str { fn as_ref(&self) -> &str { self } }
impl std::borrow::Borrow<str> for Str { fn borrow(&self) -> &str { self } }
impl PartialEq for Str { fn eq(&self, o: &Str) -> bool { self.len() == o.len() && (self.as_ptr() == o.as_ptr() || **self == **o) } }
impl std::fmt::Display for Str { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { std::fmt::Display::fmt(&**self, f) } }
impl std::fmt::Debug for Str { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { std::fmt::Debug::fmt(&**self, f) } }

/// A `String`: ours, or one that is in memory. That one is not copied until somebody changes it
/// here. Whoever overwrites the memory says so before (`all`).
#[derive(Default)]
pub struct Text { s: RefCell<String>, at: RefCell<Option<Spot>> }
/// Where it is, and what it is a part of.
struct Spot { p: *mut String, of: Ctx }
/// The same to change it.
pub enum Edit<'a> { Ours(RefMut<'a, String>), There(&'a mut String, Rc<Ext>) }
impl std::ops::Deref for Edit<'_> { type Target = String; fn deref(&self) -> &String { match self { Edit::Ours(s) => s, Edit::There(s, _) => s } } }
impl std::ops::DerefMut for Edit<'_> { fn deref_mut(&mut self) -> &mut String { match self { Edit::Ours(s) => s, Edit::There(s, _) => s } } }
impl Drop for Edit<'_> { fn drop(&mut self) { if let Edit::There(_, x) = self { x.wrote(); } } }
pub enum Look<'a> { Ours(Ref<'a, String>), There(&'a String) }
impl std::ops::Deref for Look<'_> { type Target = String; #[inline(always)] fn deref(&self) -> &String { match self { Look::Ours(s) => s, Look::There(s) => s } } }
impl Text {
    pub fn new(s: String) -> Text { Text { s: RefCell::new(s), at: RefCell::new(None) } }
    /// A `String` in memory, which is a part of what is looked into just now.
    pub fn at(x: &String, shared: bool) -> Text {
        if x.len() <= short() { return Text::new(x.clone()); }
        Text { s: RefCell::default(), at: RefCell::new(Some(Spot { p: x as *const String as *mut String, of: Ctx::now(shared) })) }
    }
    /// Another one with the same text, or in the same place.
    pub fn like(&self) -> Text { match &*self.at.borrow() { Some(a) => Text { s: RefCell::default(), at: RefCell::new(Some(Spot { p: a.p, of: a.of.clone() })) }, None => Text::new(self.s.borrow().clone()) } }
    pub fn is_view(&self) -> bool { self.at.borrow().is_some() }
    /// Nobody changed what is there, so there is nothing to write.
    pub fn is_at(&self, p: *const ()) -> bool { self.at.borrow().as_ref().map_or(false, |a| a.p as *const () == p) }
    pub fn borrow(&self) -> Look<'_> { if let Some(a) = &*self.at.borrow() { return Look::There(unsafe { &*a.p }); } Look::Ours(self.s.borrow()) }
    /// From now on it is ours, and what is in memory is an old one.
    pub fn all(&self) { let Some(a) = self.at.take() else { return }; *self.s.borrow_mut() = unsafe { (*a.p).clone() }; }
    /// To change it, where it is.
    pub fn borrow_mut(&self) -> Edit<'_> {
        if let Some((s, x)) = self.there() {
            if x.outside() { let (old, p) = (s.clone(), s as *mut String); crate::again::undoes(p as *mut (), move || unsafe { *p = old }); }
            return Edit::There(s, x);
        }
        self.all(); Edit::Ours(self.s.borrow_mut())
    }
    pub fn set(&self, s: String) {
        if let Some((t, x)) = self.there() {
            let old = std::mem::replace(t, s);
            if x.outside() { let p = t as *mut String; crate::again::undoes(p as *mut (), move || unsafe { *p = old }); }
            x.wrote(); return;
        }
        let old = self.at.take(); *self.s.borrow_mut() = s; drop(old);
    }
    pub fn swap(&self, o: &Text) { self.s.swap(&o.s); self.at.swap(&o.at); }
    /// Where it is, if it can be changed there.
    #[allow(clippy::mut_from_ref)]
    fn there(&self) -> Option<(&mut String, Rc<Ext>)> {
        let a = self.at.borrow(); let a = a.as_ref().filter(|a| !a.of.shared())?;
        if let V::Ext(x) = a.of.like(a.p as *mut (), <String as crate::rt::Known>::VT) { Some((unsafe { &mut *a.p }, x)) } else { None }
    }
    /// More at the end, right there if that is possible.
    pub fn push_str(&self, t: &str) {
        let Some((s, x)) = self.there() else { return self.borrow_mut().push_str(t) };
        if x.outside() { let (n, p) = (s.len(), s as *mut String); crate::again::undoes(p as *mut (), move || unsafe { (*p).truncate(n) }); }
        s.push_str(t); x.wrote();
    }
    /// And less.
    pub fn truncate(&self, n: usize) {
        let Some((s, x)) = self.there() else { return self.borrow_mut().truncate(n) }; if n >= s.len() { return; }
        if x.outside() { let (t, p) = (s.get(n..).unwrap_or("").to_string(), s as *mut String); crate::again::undoes(p as *mut (), move || unsafe { (*p).push_str(&t) }); }
        s.truncate(n); x.wrote();
    }
    /// Compiled code had a `&mut` to it.
    pub fn wrote(&self) { let x = self.at.borrow().as_ref().map(|a| a.of.like(a.p as *mut (), <String as crate::rt::Known>::VT)); if let Some(V::Ext(x)) = x { x.wrote(); } }
    /// For compiled code that wants a `&String`, or a `&mut String`.
    pub fn place(&self) -> *mut String { match &*self.at.borrow() { Some(a) => a.p, None => self.s.as_ptr() } }
    /// See `Str::is_lent`.
    pub fn is_lent(&self) -> bool { match self.at.borrow().as_ref().map(|a| a.of.like(a.p as *mut (), <String as crate::rt::Known>::VT)) { Some(v) => lent(&v), _ => false } }
    /// Somebody else sees what is written there.
    pub fn outside(&self) -> bool { self.at.borrow().as_ref().map_or(false, |a| matches!(a.of.like(a.p as *mut (), <String as crate::rt::Known>::VT), V::Ext(x) if x.outside())) }
}
