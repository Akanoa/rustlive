use std::sync::atomic::{AtomicU32, Ordering};
pub struct Known { pub a: u32 }
fn secret(k: &Known) -> u32 { k.a * 2 }

/// Two that have no order if one of them is no number.
#[derive(PartialEq, PartialOrd)] pub struct Pair(pub f64, pub f64);
/// Does nothing that anybody could notice.
pub fn calm(n: u32) -> String { format!("calm {n} {}", Pair(1.0, 2.0) < Pair(1.0, 3.0)) }
/// The same for any type.
pub fn any<T: std::fmt::Debug + PartialOrd>(a: T, b: T) -> String { format!("any {a:?} {}", a < b) }

static ALL: AtomicU32 = AtomicU32::new(0);
pub fn text(n: u32) -> String {
    // Both count the same calls. A second one of either would start again.
    static HERE: AtomicU32 = AtomicU32::new(0);
    let apart = HERE.fetch_add(1, Ordering::Relaxed) as i64 - ALL.fetch_add(1, Ordering::Relaxed) as i64;
    let _ = (apart, counter::out().put(n));
    format!("start {}", secret(&Known { a: n }))
}
