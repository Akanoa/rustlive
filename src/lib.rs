//! rustlive: a small Rust interpreter that swaps in only the functions that
//! changed, and can call into compiled code through `Host`. See README.md.
#![cfg_attr(feature = "live", feature(specialization), allow(incomplete_features))]
#[cfg(feature = "live")] pub mod any;
#[cfg(feature = "live")] mod ask;
pub mod eval; #[cfg(feature = "cli")] pub mod gen; pub mod lower; pub mod of; #[cfg(feature = "cli")] pub mod patch; pub mod prog; #[macro_use] pub mod rt; pub mod value; #[cfg(feature = "cli")] pub mod wrap; #[cfg(feature = "cli")] pub mod ws;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// How the message starts if the reason is in your code, not in ours.
pub const BROKEN: &str = "the crate does not compile";

thread_local!(static T0: Instant = Instant::now());
pub fn t0() -> Instant { T0.with(|t| *t) }

pub fn files(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(p).unwrap().map(|e| e.unwrap().path()).collect(); v.sort(); for q in v { files(&q, out); } } else if p.extension().map_or(false, |e| e == "rs") { out.push(p.into()); }
}
/// `src/routes/login/post.rs` is module `routes::login::post`.
pub fn module(root: &Path, p: &Path) -> String {
    let rel = p.strip_prefix(root).ok().filter(|r| !r.as_os_str().is_empty()).map(|r| r.to_path_buf()).unwrap_or_else(|| p.file_name().unwrap().into());
    let mut v: Vec<String> = rel.with_extension("").iter().map(|s| s.to_string_lossy().into()).collect();
    if v.len() > 1 && v.last().map_or(false, |l| l == "mod") { v.pop(); }
    v.join("::")
}
pub type Stamp = (SystemTime, u64);
pub fn stamp_text(s: Stamp) -> String { format!("{} {}", s.0.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()), s.1) }
pub fn stamp(f: &Path) -> Option<Stamp> { let m = std::fs::metadata(f).ok()?; Some((m.modified().ok()?, m.len())) }
pub fn parse(f: &Path) -> Result<Option<syn::File>, String> {
    let src = std::fs::read_to_string(f).unwrap_or_default();
    if src.is_empty() { return Ok(None); } // caught mid-write: the next pass sees the rest
    parse_text(f, &src).map(Some)
}
pub fn parse_text(f: &Path, src: &str) -> Result<syn::File, String> { syn::parse_file(src).map_err(|e| { let s = e.span().start(); format!("{}:{}:{}: {e}", f.display(), s.line, s.column + 1) }) }
/// The file without the `#[cfg(test)] mod tests { ... }` at its end, which a
/// running program has no use for and which is often half of the text.
pub fn without_tests(src: &str) -> &str {
    let Some(i) = src.rfind("\n#[cfg(test)]\nmod ") else { return src };
    let rest = src[i + 1..].trim_end();
    // Its closing brace is the last line, and the only one that starts a line.
    let whole = rest.lines().nth(1).map_or(false, |m| m.trim_end().ends_with('{')) && rest.lines().skip(2).filter(|x| x.starts_with('}')).count() == 1 && rest.lines().last() == Some("}");
    if whole { &src[..i + 1] } else { src }
}
