//! A `Cow` that is made of a borrowed value, several `try_from` for one type, casts to a type that only
//! rustc can look up, and writing into a `dyn Write`.
use std::{borrow::Cow, fmt::Write, os::raw::c_long, path::{Path, PathBuf}};
pub trait Kind { type Big; type Small; fn big(x: &u32) -> Self::Big; fn small(x: u64) -> Self::Small; }
pub struct Std; impl Kind for Std { type Big = f64; type Small = u8; fn big(x: &u32) -> Self::Big { *x as Self::Big } fn small(x: u64) -> Self::Small { x as Self::Small } }
#[derive(Debug, PartialEq)] pub struct Plan(String, usize);
impl TryFrom<Cow<'_, str>> for Plan { type Error = String; fn try_from(s: Cow<'_, str>) -> Result<Self, String> { if s.is_empty() { return Err("empty".into()); } let n = s.len(); Ok(Plan(s.into_owned(), n)) } }
impl TryFrom<&str> for Plan { type Error = String; fn try_from(s: &str) -> Result<Self, String> { Self::try_from(Cow::Borrowed(s)) } }
impl TryFrom<String> for Plan { type Error = String; fn try_from(s: String) -> Result<Self, String> { Self::try_from(Cow::Owned(s)) } }
impl std::str::FromStr for Plan { type Err = String; fn from_str(s: &str) -> Result<Self, String> { Self::try_from(Cow::Borrowed(s)) } }
pub struct Out<'a> { w: &'a mut dyn Write, deep: usize }
impl Out<'_> { pub fn pad(&mut self) -> std::fmt::Result { for _ in 0..self.deep { write!(self.w, " ")?; } Ok(()) } pub fn item(&mut self, s: &str) -> std::fmt::Result { self.pad()?; self.deep += 1; writeln!(self.w, "- {s}") } }
pub fn list(l: &[&str]) -> String { let mut s = String::new(); let mut o = Out { w: &mut s, deep: 0 }; for x in l { o.item(x).unwrap(); } s }
pub fn casts(x: i64) -> (c_long, u16, f64, u8) { type Word = u16; (x as c_long, x as Word, Std::big(&(x as u32)), Std::small(x as u64)) }
fn into<'a>(p: Cow<'a, Path>) -> PathBuf { p.join("x") } pub fn paths(p: &Path) -> (PathBuf, PathBuf) { (into(Cow::Borrowed(p)), into(p.to_path_buf().into())) }
macro_rules! via { ($e:expr) => { $e } }
fn size(l: Cow<[Plan2]>, t: Cow<str>, p: Cow<Plan2>) -> usize { via!(l.iter().map(|p| p.0.len()).sum::<usize>() + t.len() + p.0.len()) }
#[derive(Debug, Clone, PartialEq)] pub struct Plan2(pub PathBuf2, pub Vec<String>); type PathBuf2 = String;
pub fn lends(q: &Path) -> (usize, Vec<Plan2>, String, bool) { let l = vec![Plan2("ab".into(), vec!["x".into()]), Plan2("c".into(), vec![])]; let t = String::from("four"); let own = q.join("y"); let n = size(Cow::Borrowed(&l), Cow::Borrowed(&t), Cow::Borrowed(&l[1])) + size(Cow::Owned(l.clone()), t.as_str().into(), Cow::Owned(l[0].clone())); let k = into(Cow::Borrowed(&own)); (n, l, t, k == own.join("x")) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_odd() {
        assert_eq!((Plan::try_from("ab"), Plan::try_from(String::from("abc")), "".parse::<Plan>()), (Ok(Plan("ab".into(), 2)), Ok(Plan("abc".into(), 3)), Err("empty".into())));
        assert_eq!(list(&["a", "b"]), "- a\n - b\n"); assert_eq!(casts(70000), (70000, 4464, 70000.0, 112)); assert_eq!(paths(Path::new("a")), ("a/x".into(), "a/x".into()));
    }
    #[test] fn t_lends() { assert_eq!(lends(Path::new("q")), (17, vec![Plan2("ab".into(), vec!["x".into()]), Plan2("c".into(), vec![])], "four".into(), true)); }
}
