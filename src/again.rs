//! Starting over. When the interpreter meets something that it cannot do, the function can
//! still run from the start as compiled code, if nobody could have noticed the first try:
//! nothing outside of it was changed, printed or sent. So everything that can be noticed is
//! written down here while a function runs.
use crate::prog::{FnE, Prog};
use crate::value::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    /// The function that runs did something that cannot be taken back.
    static DID: Cell<bool> = const { Cell::new(false) };
    /// Memory that was made after this was made by the function that runs. Nobody else has it.
    static SINCE: Cell<u64> = const { Cell::new(0) };
    static BORN: Cell<u64> = const { Cell::new(0) };
    /// What the interpreter changed and has not written to memory yet is not worth anything.
    static FORGET: Cell<bool> = const { Cell::new(false) };
}
pub fn did() { DID.with(|d| d.set(true)); UNDO.with(|u| u.borrow_mut().clear()); }
/// How to take back what was changed right in memory.
enum Undo { Bytes(*mut (), unsafe fn(*const (), usize) -> *const (), usize, usize, [u8; 16]), Cut(*mut (), unsafe fn(*mut (), usize), usize), Add(*mut (), unsafe fn(*mut (), usize, V) -> bool, usize, V), Swap(*mut (), unsafe fn(*mut (), usize, usize), usize, usize), Do(*mut (), Box<dyn FnOnce()>) }
impl Undo { /** The list, map or text that it is about. */ fn of(&self) -> usize { match self { Undo::Bytes(p, ..) | Undo::Cut(p, ..) | Undo::Add(p, ..) | Undo::Swap(p, ..) | Undo::Do(p, _) => *p as usize } } }
thread_local!(static UNDO: RefCell<Vec<Undo>> = const { RefCell::new(vec![]) });
fn note(u: Undo) { if DID.with(|d| d.get()) { return; } if UNDO.with(|l| { let mut l = l.borrow_mut(); l.push(u); l.len() > 10_000 }) { did(); } }
/// The element `i` of this list, something plain of that size, is overwritten.
pub fn writes(p: *mut (), at: unsafe fn(*const (), usize) -> *const (), i: usize, n: usize) { if n > 16 { return did(); } let mut b = [0; 16]; unsafe { std::ptr::copy_nonoverlapping(at(p, i) as *const u8, b.as_mut_ptr(), n) }; note(Undo::Bytes(p, at, i, n, b)); }
/// What was in there is somewhere else now. If one of those that were changed was a part of that, nobody finds it any more.
pub fn moved(from: usize, to: usize) { if UNDO.with(|u| u.borrow().iter().any(|u| (from..to).contains(&u.of()))) { did(); } }
/// The same if nobody knows what moved.
pub fn moved_any() { if UNDO.with(|u| !u.borrow().is_empty()) { did(); } }
/// This list gets longer, or shorter by this one.
pub fn grows(p: *mut (), cut: unsafe fn(*mut (), usize), n: usize) { note(Undo::Cut(p, cut, n)); }
pub fn shrinks(p: *mut (), add: unsafe fn(*mut (), usize, V) -> bool, i: usize, v: &V) { note(Undo::Add(p, add, i, v.clone())); }
pub fn swaps(p: *mut (), swap: unsafe fn(*mut (), usize, usize), i: usize, j: usize) { note(Undo::Swap(p, swap, i, j)); }
pub fn undoes(p: *mut (), f: impl FnOnce() + 'static) { note(Undo::Do(p, Box::new(f))); }
pub fn born() -> u64 { BORN.with(|b| { b.set(b.get() + 1); b.get() }) }
pub fn since() -> u64 { SINCE.with(|s| s.get()) }
#[inline(always)]
pub fn forgetting() -> bool { FORGET.with(|f| f.get()) }

/// While one function runs. What it did counts for the one that called it as well.
pub struct Try(bool, u64, usize);
impl Try {
    pub fn new() -> Try { Try(DID.with(|d| d.replace(false)), SINCE.with(|s| s.replace(BORN.with(|b| b.get()))), UNDO.with(|u| u.borrow().len())) }
    /// Memory is as it was when it began.
    pub fn undo(&self) {
        loop {
            let Some(u) = UNDO.with(|u| { let mut u = u.borrow_mut(); if u.len() > self.2 { u.pop() } else { None } }) else { break };
            unsafe { match u { Undo::Bytes(p, at, i, n, b) => std::ptr::copy_nonoverlapping(b.as_ptr(), at(p, i) as *mut u8, n), Undo::Cut(p, f, n) => f(p, n), Undo::Add(p, f, i, v) => { f(p, i, v); } Undo::Swap(p, f, i, j) => f(p, i, j), Undo::Do(_, f) => f(), } }
        }
    }
    pub fn changed(&self) -> bool { UNDO.with(|u| u.borrow().len()) > self.2 }
    pub fn clean(&self) -> bool { !DID.with(|d| d.get()) }
}
// Who called it may be compiled code, and where that was changed is gone soon: from here on it cannot be taken back.
impl Drop for Try { fn drop(&mut self) { if self.0 || UNDO.with(|u| u.borrow().len()) > self.2 { did(); } SINCE.with(|s| s.set(self.1)); } }
/// While this lives, changes are not written back.
pub struct Forget;
impl Forget { pub fn new() -> Forget { FORGET.with(|f| f.set(true)); Forget } }
impl Drop for Forget { fn drop(&mut self) { FORGET.with(|f| f.set(false)); } }

/// The arguments as they are now: what the interpreter has of them, it may change in place.
pub fn kept(v: &V) -> V {
    match v {
        V::S(s) => string(s.borrow().clone()),
        V::A(a) => V::A(Rc::new(Arr { v: Items::new(a.v.borrow().iter().map(kept).collect()), copy: a.copy, part: false })),
        V::D(d) => V::D(Rc::new(Data { tid: d.tid, var: Cell::new(d.var.get()), f: RefCell::new(d.f.borrow().iter().map(kept).collect()) })),
        V::M(m) => V::M(Rc::new(MapV { m: Pairs::new(m.m.borrow().iter().map(|(k, v)| (K(k.0.clone()), kept(v))).collect()), set: m.set })),
        v => v.clone(),
    }
}
/// Can it be kept like that? Iterators and closures go on where they were.
pub fn keeps(v: &V) -> bool { match v { V::It(_) | V::Clo(_) | V::PStack(_) => false, V::A(a) => a.v.every(keeps), V::D(d) => d.f.borrow().iter().all(keeps), V::M(m) => m.m.every(keeps), _ => true } }
fn outside(v: &V) -> bool { match v { V::S(s) => s.outside(), V::Ext(x) => x.outside(), V::A(a) => a.v.place().map_or_else(|| a.v.any(outside), |x| x.outside()), V::D(d) => d.f.borrow().iter().any(outside), V::M(m) => m.m.place().map_or_else(|| m.m.any(outside), |x| x.outside()), V::It(_) | V::Clo(_) => true, _ => false } }

/// Compiled code with this name (`fs::write`, or a method of what comes first) gets these.
/// `args` are the types that it takes.
/// Would anybody notice that call?
pub fn calls(path: &str, args: &str, a: &[V]) -> bool {
    if DID.with(|d| d.get()) { return false; }
    let quiet = if path.contains("::") { std_path(path) && !noisy(path) } else {
        let t = args.trim_start_matches(['&', ' ']); let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t }; let t = t.trim_start().trim_start_matches("mut ").trim_start();
        let one = t.replace(' ', ""); let one = one.trim_start_matches("::");
        // To look at something, or to copy it.
        matches!(path, "clone" | "eq" | "ne" | "cmp" | "partial_cmp" | "lt" | "le" | "gt" | "ge" | "to_string" | "as_ref" | "deref" | "len" | "is_empty") || (std_path(one) || !one.contains("::") && !one.starts_with("dyn")) && !noisy(&format!("{one}::{path}"))
    };
    !quiet || changes(args) && a.iter().any(outside)
}
fn changes(args: &str) -> bool { args.contains("mut ") || args.contains("RefCell") || args.contains("sync :: ") && !args.contains("Arc") }
fn std_path(p: &str) -> bool { ["std::", "core::", "alloc::"].iter().any(|s| p.starts_with(s)) || p.split("::").next().map_or(false, |f| T::parse(f).is_some() || matches!(f, "f32" | "f64" | "bool" | "char" | "str" | "String" | "Vec" | "Option" | "Result" | "Box" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque" | "BinaryHeap" | "Rc" | "Arc" | "RefCell" | "Cow")) }
/// Something of `std` that others can notice.
fn noisy(p: &str) -> bool {
    let last = p.rsplit("::").next().unwrap_or(p); let last = last.split('<').next().unwrap();
    let look = || matches!(last, "new" | "default" | "clone" | "get" | "load" | "borrow" | "as_ref" | "fmt" | "eq" | "ne" | "cmp" | "partial_cmp" | "into_inner" | "deref" | "hash" | "kind" | "to_string" | "other" | "from" | "into" | "strong_count" | "ptr_eq" | "branch" | "from_residual" | "map" | "map_err" | "ok" | "err" | "unwrap" | "is_ok" | "is_err");
    if ["::fs::", "::net::", "::process::", "::thread::", "::mpsc::", "::os::"].iter().any(|m| p.contains(m)) { return true; }
    (["io::", "::cell::", "Cell::", "Cell<", "Mutex", "RwLock", "Once", "Lazy", "::atomic::", "Atomic", "::ops::Fn", "Condvar", "Weak"].iter().any(|m| p.contains(m)) || p.contains("env::")) && !look()
        || matches!(last, "_print" | "_eprint" | "set_var" | "remove_var" | "exit" | "abort" | "leak" | "set_hook")
}
/// Can nobody notice that this function of ours ran, unless by what it was given a `&mut` to?
pub fn quiet(p: &Prog, id: u32) -> bool {
    thread_local!(static SAID: RefCell<HashMap<(usize, u32), bool>> = RefCell::default());
    fn go(p: &Prog, f: &FnE, seen: &mut Vec<String>) -> bool {
        if seen.contains(&f.key) { return true; } seen.push(f.key.clone());
        let Some(b) = &p.book else { return false };
        if !b.has(&f.key) || seen.len() > 200 { return false; }
        let facts = b.facts(&f.key);
        facts.lost.is_empty() && facts.sites().all(|s| if let Some(i) = p.fnames.get(&s.path) { matches!(s.kind, 'f' | 'F') && go(p, &p.fns[*i as usize], seen) } else {
            // What rustc calls `<Vec<u8> as std::clone::Clone>::clone`.
            let (t, last) = s.path.strip_prefix('<').and_then(|r| r.split_once(" as ")).map_or((s.path.as_str(), s.path.as_str()), |(t, r)| (r, t));
            !t.starts_with("dyn ") && !last.starts_with("dyn ") && (std_path(t) || s.kind == 'f') && !noisy(&s.path)
        })
    }
    if p.fns[id as usize].sig.asyncness.is_some() { return false; }
    let k = (p as *const Prog as usize, id);
    if let Some(q) = SAID.with(|s| s.borrow().get(&k).copied()) { return q; }
    let q = go(p, &p.fns[id as usize], &mut vec![]); SAID.with(|s| s.borrow_mut().insert(k, q)); q
}
/// The compiled version of a function of ours gets these.
pub fn calls_ours(p: &Prog, id: u32, a: &[V]) -> bool {
    if DID.with(|d| d.get()) { return false; }
    let mutable = p.fns[id as usize].sig.inputs.iter().any(|a| match a { syn::FnArg::Receiver(r) => r.mutability.is_some() && r.reference.is_some(), syn::FnArg::Typed(t) => { let t = &t.ty; quote::quote!(#t).to_string().contains("mut ") } });
    mutable && a.iter().any(outside) || !quiet(p, id)
}
