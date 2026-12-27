//! Types and macros of other crates, in an older edition. `check.sh` runs these tests with
//! each function interpreted alone, and with all of them.
mod json;
mod pars;
use ahash::AHashMap;
use aho_corasick::{AhoCorasick, Input};
use anyhow::{anyhow, bail, Context};
use dashmap::DashMap;
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

// ---- maps that are a type of their own, and guards that point to a number ----
pub enum Counts { One(AHashMap<String, u64>), Many(Arc<DashMap<String, u64, ahash::RandomState>>) }
impl Counts {
    fn add(&mut self, k: String, n: u64) { use Counts::*; match self { One(m) => *m.entry(k).or_insert(0) += n, Many(m) => *m.entry(k).or_insert(0) += n } }
    fn all(&mut self) -> Vec<(String, u64)> {
        use Counts::*;
        match self {
            One(ref mut m) => { let mut l: Vec<_> = m.drain().collect(); l.sort(); l }
            Many(ref mut m) => { let m = Arc::get_mut(m).unwrap(); let l = m.iter().collect::<Vec<_>>(); let mut p = l.iter().map(|p| p.pair()).collect::<Vec<_>>(); p.sort(); p.into_iter().map(|(k, v)| (k.clone(), *v)).collect() }
        }
    }
}

// ---- arrays of a certain length, for a function that takes any ----
static HOLES: OnceLock<AhoCorasick> = OnceLock::new();
fn holes(s: &str) -> usize {
    let a = HOLES.get_or_init(|| AhoCorasick::new(["{{", "}}", "{}", "{/}", "{//}", "{.}", "{/.}"]).unwrap());
    let (mut n, mut rest) = (0, s);
    while let Some(m) = a.find(rest) { n += m.pattern().as_u32() as usize + 1; rest = &rest[m.end()..]; }
    n
}
fn after(s: &str) -> Vec<usize> { let a = AhoCorasick::new(["b"]).unwrap(); let at = |i: Input| a.find(i).map_or(0, |m| m.start()); vec![at(Input::new(s).range(2..)), at(Input::new(s).range(..2)), at(Input::new(s).range(..=4)), at(Input::new(s).range(..)), at(Input::new(s).range(3..5))] }
fn has(s: &str) -> bool { AhoCorasick::new(["b", "c"]).unwrap().is_match(s) || AhoCorasick::new(["x", "y", "z"]).unwrap().is_match(s) }
fn bytes(n: u32) -> u32 { u32::from_be_bytes(n.to_le_bytes()) }

// ---- iterators that we made, for compiled code to go over ----
fn said(first: &OsString, more: &[OsString]) -> String {
    let o = std::process::Command::new("echo").args(std::iter::once(first).chain(more)).args(more.iter().rev().map(|m| { let mut s = m.clone(); s.push("!"); s })).output().unwrap();
    String::from_utf8(o.stdout).unwrap().trim_end().into()
}
fn each(p: &String, more: &Option<Vec<String>>) -> usize { let mut n = 0; for p in std::iter::once(p).chain(more.iter().flatten()) { n = n * 10 + p.len(); } n }
fn name(p: &Path, whole: bool) -> Cow<'_, OsStr> { if whole { Cow::Owned(p.to_path_buf().into_os_string()) } else { match p.file_name() { Some(n) => Cow::Borrowed(n), None => Cow::Borrowed(p.as_os_str()) } } }

// ---- errors made of errors, with a macro that is called like its crate ----
#[derive(Debug, PartialEq)] pub struct Quiet { code: u8 }
impl std::fmt::Display for Quiet { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "code {}", self.code) } }
fn number(s: &str) -> anyhow::Result<u8> {
    if s.is_empty() { bail!(Quiet { code: 3 }); }
    let n = s.parse::<u16>().map_err(|e| anyhow!(e).context(format!("not a number: {}", s)))?;
    let text = "too much"; if n > 300 { return Err(anyhow!(text)); }
    u8::try_from(n).with_context(|| format!("{} is over {}", n, u8::MAX))
}
use std::convert::TryFrom;
fn shown(s: &str) -> String { match number(s) { Ok(n) => n.to_string(), Err(e) => match e.downcast_ref::<Quiet>() { Some(q) => format!("quiet {}", q.code), None => format!("{:#}", e) } } }

// ---- what it logs ----
struct Keep; static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
impl log::Log for Keep { fn enabled(&self, _: &log::Metadata) -> bool { true } fn log(&self, r: &log::Record) { LINES.lock().unwrap().push(format!("{} {}: {}", r.level(), r.target(), r.args())); } fn flush(&self) {} }
mod inside { use log::{info, warn}; pub fn work(n: u32) -> u32 { if n > 2 { warn!("{} is a lot", n); } info!(target: "mine", "n = {n:?}"); log::debug!("done"); n + 1 } }

// ---- what others print, in the way they were asked to ----
fn printed(d: std::time::Duration, p: &Path, q: &Quiet, a: std::net::Ipv4Addr) -> String { format!("[{:>8?}] [{:<6.1?}] [{:>5}] [{:*^9}] [{:?}] [{:#?}] [{:>12}] [{:<4}]", d, d, p.display(), a, p, Some(d), q, 7) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn open_ranges() { assert_eq!(after("abab b"), [3, 1, 1, 1, 3]); }
    #[test] fn maps_of_others() { for mut o in vec![Counts::One(AHashMap::default()), Counts::Many(Arc::new(DashMap::default()))] { o.add("a".into(), 1); o.add("b".into(), 2); o.add("a".into(), 3); assert_eq!(o.all(), [("a".to_string(), 4), ("b".to_string(), 2)]); } }
    #[test] fn arrays() { assert_eq!((holes("a{}b{/.}"), has("abc"), has("z"), has("n"), bytes(1)), (10, true, true, false, 1 << 24)); }
    #[cfg(unix)] #[test] fn our_iterators() { assert_eq!(said(&"a".into(), &["b".into(), "c".into()]), "a b c c! b!"); }
    #[test] fn lengths() { assert_eq!((each(&"a".into(), &None), each(&"ab".into(), &Some(vec!["abc".into(), "".into()]))), (1, 230)); }
    #[test] fn names() { assert_eq!((&*name(Path::new("a/b"), true), &*name(Path::new("a/b"), false), &*name(Path::new("/"), false)), (OsStr::new("a/b"), OsStr::new("b"), OsStr::new("/"))); }
    #[test] fn errors() { assert_eq!(["7", "", "x", "301", "300"].iter().map(|s| shown(s)).collect::<Vec<_>>(), ["7", "quiet 3", "not a number: x: invalid digit found in string", "too much", /* Rust 1.101 says it in other words. */ &format!("300 is over 255: {}", u8::try_from(300).unwrap_err())]); }
    #[test] fn ways_to_print() { assert_eq!(printed(std::time::Duration::from_millis(1500), Path::new("a/b"), &Quiet { code: 1 }, [1, 2, 3, 4].into()), "[    1.5s] [1.5s  ] [  a/b] [*1.2.3.4*] [\"a/b\"] [Some(\n    1.5s,\n)] [code 1] [7   ]"); }
    #[test] fn logged() { log::set_logger(&Keep).unwrap(); log::set_max_level(log::LevelFilter::Info); assert_eq!(inside::work(3), 4); assert_eq!(*LINES.lock().unwrap(), ["WARN others::inside: 3 is a lot", "INFO mine: n = 3"]); }
}
