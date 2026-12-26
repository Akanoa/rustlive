//! The app never calls any of this until it is edited.
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
static ALL: AtomicU32 = AtomicU32::new(100);
thread_local!(static MINE: Cell<u32> = const { Cell::new(500) });
pub fn add() -> u32 { ALL.fetch_add(1, SeqCst) }
pub fn look() -> u32 { ALL.load(SeqCst) }
pub mod here {
    pub fn add() -> u32 { super::MINE.with(|m| { m.set(m.get() + 1); m.get() }) }
    pub fn look() -> u32 { super::MINE.with(|m| m.get()) }
}
/// The app uses this with its own types, also with new ones.
pub fn show<T: std::fmt::Debug>(t: T) -> String { format!("{t:?}") }
/// The app has a call of this for a number. Whether another type would do, nobody knows before.
pub struct Out(());
pub fn out() -> Out { Out(()) }
impl Out { pub fn put<T: std::fmt::Debug>(self, t: T) -> String { format!("{t:?}") } }
