use std::sync::atomic::{AtomicU32, Ordering};
pub struct Known { pub a: u32 }
fn secret(k: &Known) -> u32 { k.a * 2 }

static ALL: AtomicU32 = AtomicU32::new(0);
pub fn text(n: u32) -> String {
    // Both count the same calls. A second one of either would start again.
    static HERE: AtomicU32 = AtomicU32::new(0);
    let apart = HERE.fetch_add(1, Ordering::Relaxed) as i64 - ALL.fetch_add(1, Ordering::Relaxed) as i64;
    let _ = (apart, counter::out().put(n));
    format!("start {}", secret(&Known { a: n }))
}
