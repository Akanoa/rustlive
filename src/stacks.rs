//! Room for calls in calls.
//!
//! The interpreter needs a lot more of the stack for a call than compiled code does. A thread of a
//! test has 2 MB, which is enough for thousands of those, but not of ours. So we have stacks of
//! our own. Compiled code goes back to the stack of its thread: some of it measures how much is
//! left there, and would find that it is nowhere.
use std::cell::{Cell, RefCell};
use corosensei::stack::{DefaultStack, Stack};
#[cfg(not(windows))] use corosensei::{stack::StackPointer, Coroutine, Yielder};

const STACK: usize = 64 << 20;
/// What a call may still need that does not ask first.
const SPARE: usize = 2 << 20;
/// Runs something on the stack that a coroutine was started from.
type Home = (*const (), unsafe fn(*const (), &mut dyn FnMut()));
thread_local! {
    /// The stack of ours that we are on, from its end to its top. Nothing if we are at home.
    static ON: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    /// What is free of the one that waits for us while we are at home.
    static LEFT: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    /// The way home from here.
    static HOME: Cell<Option<Home>> = const { Cell::new(None) };
    static FREE: RefCell<Vec<(DefaultStack, Told)>> = const { RefCell::new(vec![]) };
    static TAKEN: Cell<usize> = const { Cell::new(0) };
}
pub fn first() { FREE.with(|_| {}); }
#[inline(always)]
fn here() -> usize { let x = 0u8; std::hint::black_box(&x) as *const u8 as usize }
#[inline(always)]
pub fn room() -> bool { let (low, high) = ON.with(|w| w.get()); let here = here(); here < high && here > low + SPARE }

/// Where we were, for when this ends, in whatever way.
struct Was((usize, usize), (usize, usize), Option<Home>);
impl Was { fn now(on: (usize, usize), left: (usize, usize), home: Option<Home>) -> Was { Was(ON.with(|x| x.replace(on)), LEFT.with(|x| x.replace(left)), HOME.with(|x| x.replace(home))) } }
impl Drop for Was { fn drop(&mut self) { ON.with(|x| x.set(self.0)); LEFT.with(|x| x.set(self.1)); HOME.with(|x| x.set(self.2)); } }

/// For as long as this is there, valgrind knows of a stack. Without that it looks for the end of it on its own, reads over
/// it now and then, and crashes. These are the instructions that it asks for. For the processor they do nothing.
pub struct Told(usize);
impl Told { pub fn new((low, high): (usize, usize)) -> Told { Told(tell_valgrind(0x1501, low, high)) } }
impl Drop for Told { fn drop(&mut self) { tell_valgrind(0x1502, self.0, 0); } }
#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
fn tell_valgrind(what: usize, a: usize, b: usize) -> usize {
    let (l, mut r) = ([what, a, b, 0, 0, 0], 0usize);
    unsafe { std::arch::asm!("rol rdi, 3", "rol rdi, 13", "rol rdi, 61", "rol rdi, 51", "xchg rbx, rbx", in("rax") &l, inout("rdx") r) }; r
}
#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
fn tell_valgrind(_: usize, _: usize, _: usize) -> usize { 0 }

/// A stack of ours for as long as it is used.
struct Taken(Option<(DefaultStack, Told)>);
impl Taken {
    fn new() -> Option<Taken> {
        if TAKEN.with(|t| t.get()) >= 24 { return None; }
        let s = FREE.try_with(|f| f.borrow_mut().pop()).ok().flatten().or_else(|| { let s = DefaultStack::new(STACK).ok()?; let t = Told::new(ends(&s)); Some((s, t)) })?;
        TAKEN.with(|t| t.set(t.get() + 1)); Some(Taken(Some(s)))
    }
    fn at(&self) -> (usize, usize) { ends(&self.0.as_ref().unwrap().0) }
}
impl Drop for Taken { fn drop(&mut self) { TAKEN.with(|t| t.set(t.get() - 1)); let s = self.0.take().unwrap(); let _ = FREE.try_with(|f| { let mut f = f.borrow_mut(); if f.len() < 2 { f.push(s); } }); } }

/// Goes on with a stack that has room. `None` if it seems to never end.
#[cfg(windows)]
#[inline(never)]
pub fn roomy<R>(f: impl FnOnce() -> R) -> Option<R> { let mut s = Taken::new()?; let _was = Was::now(s.at(), (0, 0), None); Some(corosensei::on_stack(&mut s.0.as_mut().unwrap().0, f)) }
/// Runs compiled code.
#[cfg(windows)]
#[inline(always)]
pub fn at_home<R>(f: impl FnOnce() -> R) -> R { f() }

#[cfg(not(windows))]
struct Part { low: StackPointer, top: StackPointer }
#[cfg(not(windows))]
unsafe impl Stack for Part { fn base(&self) -> StackPointer { self.top } fn limit(&self) -> StackPointer { self.low } }
#[cfg(not(windows))]
struct Carry<'a>(&'a mut dyn FnMut());
#[cfg(not(windows))]
unsafe impl Send for Carry<'_> {} // It stays in this thread.
#[cfg(not(windows))]
unsafe fn go_home<I, Y>(y: *const (), f: &mut dyn FnMut()) { let c = Carry(f); (*(y as *const Yielder<I, Y>)).on_parent_stack(move || { let c = c; (c.0)() }) }
#[cfg(not(windows))]
#[inline(never)]
pub fn roomy<R>(f: impl FnOnce() -> R) -> Option<R> {
    unsafe fn run<F: FnOnce() -> R, R>(f: *mut (), r: *mut ()) { let f = (*(f as *mut Option<F>)).take().unwrap(); *(r as *mut Option<R>) = Some(f()); }
    fn both<F: FnOnce() -> R, R>(_: &Option<F>, _: &Option<R>) -> unsafe fn(*mut (), *mut ()) { run::<F, R> }
    // The one that called the compiled code that we are in still has room below that.
    let left = LEFT.with(|l| l.get());
    let own = if left.1 > left.0 + 2 * SPARE { None } else { Some(Taken::new()?) };
    let at = own.as_ref().map_or(left, |s| s.at());
    let home = HOME.with(|h| h.get());
    let _was = Was::now(at, (0, 0), home);
    let (mut f, mut r) = (Some(f), None);
    let run = both(&f, &r); let (pf, pr) = (&mut f as *mut _ as *mut (), &mut r as *mut _ as *mut ());
    let part = Part { low: StackPointer::new(at.0).unwrap(), top: StackPointer::new(at.1).unwrap() };
    let mut co: Coroutine<(), (), (), Part> = Coroutine::with_stack(part, move |y: &Yielder<(), ()>, _| { if HOME.with(|h| h.get()).is_none() { home_is(y); } unsafe { run(pf, pr) } });
    co.resume(());
    r
}
/// This coroutine runs now, and that is where it was started or resumed from.
#[cfg(not(windows))]
pub fn home_is<I, Y>(y: &Yielder<I, Y>) { HOME.with(|h| h.set(Some((y as *const Yielder<I, Y> as *const (), go_home::<I, Y>)))); }
#[cfg(windows)]
pub fn home_is<I, Y>(_: &corosensei::Yielder<I, Y>) {}
/// Runs compiled code.
#[cfg(not(windows))]
#[inline]
pub fn at_home<R>(f: impl FnOnce() -> R) -> R {
    let Some((y, go)) = HOME.with(|h| h.get()) else { return f() };
    let on = ON.with(|x| x.get());
    // Some space for what is on the way there.
    let _was = Was::now((0, 0), (on.0, (here() - (64 << 10)) & !15), None);
    let (mut f, mut r) = (Some(f), None);
    unsafe { go(y, &mut || r = Some(f.take().unwrap()())) };
    r.unwrap()
}
/// While a coroutine with this stack is resumed.
pub struct Resumed(#[allow(dead_code)] Was);
impl Resumed { pub fn new(at: (usize, usize)) -> Resumed { Resumed(Was::now(at, (0, 0), None)) } }
/// From its end to its top.
pub fn ends(s: &DefaultStack) -> (usize, usize) { (s.limit().get(), s.base().get()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let me = here();
        let near = |a: usize, b: usize| a.abs_diff(b) < 1 << 20;
        let r = roomy(|| { assert!(room()); let up = here(); assert!(!near(up, me));
            let n = at_home(|| { assert!(!room()); assert!(cfg!(windows) || near(here(), me)); roomy(|| { assert!(room()); assert!(near(here(), up) || cfg!(windows)); at_home(|| { assert!(near(here(), me) || cfg!(windows)); 5 }) }).unwrap() });
            assert!(near(here(), up)); n + 1 });
        assert_eq!(r, Some(6)); assert!(!room());
        // A panic comes through all of it, and leaves everything as it was.
        let p = std::panic::catch_unwind(|| roomy(|| at_home(|| roomy(|| if me > 0 { panic!("so") }))));
        assert_eq!(p.unwrap_err().downcast_ref::<&str>(), Some(&"so")); assert!(!room()); assert!(HOME.with(|h| h.get()).is_none()); assert_eq!(TAKEN.with(|t| t.get()), 0);
        fn deep(n: usize) -> usize { if n == 0 { 0 } else { roomy(|| at_home(|| deep(n - 1))).unwrap() + 1 } }
        assert_eq!(deep(200), 200);
    }
}
