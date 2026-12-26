pub const LIMIT: u32 = 10; const TAG: &str = "a"; static NAMES: [&str; 1] = ["x"];
pub fn limit() -> String { format!("{TAG}{LIMIT}{}", NAMES[0]) }
static HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn seen() -> (u32, u32) { HITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst); (crate::same::hits().0, HITS.load(std::sync::atomic::Ordering::SeqCst)) }
