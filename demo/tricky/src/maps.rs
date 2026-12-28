//! Maps and lists that the interpreter made, lent to compiled functions of ours, and used again.
#![allow(dead_code)]
use std::collections::{BTreeMap, HashMap, HashSet}; use std::path::{Path, PathBuf};
macro_rules! odd { ($n:ident, $v:expr) => { static ONCE: std::sync::OnceLock<usize> = std::sync::OnceLock::new(); let $n = *ONCE.get_or_init(|| $v); }; }
#[derive(Debug, Clone, PartialEq)] pub struct Tree<'a> { pub name: &'a str, pub l: Vec<String>, pub path: PathBuf }
fn a1(m: &HashMap<PathBuf, String>) -> usize { odd!(n, 1); m.len() + n }
fn a2(m: &HashMap<PathBuf, HashMap<String, String>>) -> usize { odd!(n, 1); m.values().map(|m| m.len()).sum::<usize>() + n }
fn a3(t: &mut [Tree<'_>], m: &HashMap<PathBuf, String>) -> usize { odd!(n, 1); for t in t.iter_mut() { t.l.push(m.len().to_string()); } n }
fn a4(l: &[PathBuf], p: &Path, d: Option<String>, g: &[String]) -> usize { odd!(n, 1); l.len() + p.as_os_str().len() + d.map_or(0, |d| d.len()) + g.len() + n }
fn a5(m: &BTreeMap<String, PathBuf>) -> usize { odd!(n, 1); m.len() + n }
fn a6(m: &HashSet<PathBuf>) -> usize { odd!(n, 1); m.len() + n }
fn a7(m: HashMap<PathBuf, Tree<'_>>) -> usize { odd!(n, 1); m.len() + n }
fn a8<'m>(m: &'m HashMap<PathBuf, String>, k: &str) -> Option<&'m String> { odd!(n, 1); let _ = n; m.get(Path::new(k)) }
fn a9<'m>(l: &'m [PathBuf], t: &'m BTreeMap<PathBuf, Tree<'m>>) -> (&'m Path, Option<&'m Tree<'m>>) { odd!(n, 0); (&l[n], t.values().next()) }
#[derive(Debug, Clone, PartialEq)] enum Part { Rule { name: String, on: Vec<Part>, at: PathBuf }, Set(BTreeMap<String, Vec<PathBuf>>), Nothing }
#[derive(Debug, Clone, PartialEq)] struct Ast { l: Vec<Part>, by: HashMap<PathBuf, Vec<Option<PathBuf>>>, last: Option<Box<Part>> }
fn a11(m: &HashMap<PathBuf, Ast>, more: &[Ast]) -> usize { odd!(n, 0); n + m.values().chain(more).map(|a| a.l.len() * 100 + a.by.len() * 10 + a.last.is_some() as usize).sum::<usize>() }
struct Leaf<'b> { of: &'b str, at: PathBuf, l: Vec<String> }
fn ids(t: &mut [Leaf<'_>]) -> (HashMap<PathBuf, HashMap<String, String>>, HashSet<String>) { odd!(n, 0); let mut m: HashMap<PathBuf, HashMap<String, String>> = HashMap::new(); let mut s = HashSet::new(); for t in t { m.entry(t.at.clone()).or_default().insert(t.of.into(), n.to_string()); s.insert(t.of.to_string()); } (m, s) }
fn roots(t: &mut [Leaf<'_>], s: &mut HashSet<String>) -> HashMap<PathBuf, String> { odd!(n, 0); t.iter().map(|t| { s.insert(format!("{}{n}", t.of)); (t.at.clone(), t.of.to_string()) }).collect() }
fn links(t: &mut [Leaf<'_>], a: &HashMap<PathBuf, HashMap<String, String>>, b: &HashMap<PathBuf, String>) { odd!(n, 1); for t in t { t.l.push(format!("{}{}{}", a[&t.at].len(), b[&t.at], n)); } }
fn made(l: &[&str]) -> HashMap<PathBuf, String> { let mut m = HashMap::new(); for x in l { m.insert(PathBuf::from(x), x.to_string()); } m }
pub fn b1(l: &[&str]) -> usize { let m = made(l); a1(&m) * 10 + a1(&m) }
pub fn b2(l: &[&str]) -> usize { let mut m: HashMap<PathBuf, HashMap<String, String>> = HashMap::new(); for x in l { let of: &mut HashMap<_, _> = m.entry(PathBuf::from(x)).or_default(); of.insert(x.to_string(), "a".into()); } a2(&m) * 10 + a2(&m) }
pub fn b3(l: &[&str]) -> Vec<String> { let mut t = vec![Tree { name: "a", l: vec![], path: "p".into() }]; let m = made(l); a3(&mut t, &m); a3(&mut t, &m); t[0].name.len(); t.remove(0).l }
pub fn b4(l: &[&str]) -> usize { let v: Vec<PathBuf> = l.iter().map(PathBuf::from).collect(); let g: Vec<String> = l.iter().map(|x| x.to_string()).collect(); a4(&v, &v[0], Some("abc".into()), &g) * 100 + a4(&v, Path::new("x"), None, &g[1..]) }
pub fn b5(l: &[&str]) -> usize { let mut m = BTreeMap::new(); for x in l { m.insert(x.to_string(), Path::new("a").join(x)); } a5(&m) * 10 + a5(&m) }
pub fn b6(l: &[&str]) -> usize { let m: HashSet<PathBuf> = l.iter().map(PathBuf::from).collect(); let k = made(l); a6(&m) * 10 + a6(&m) + a1(&k) }
pub fn b7<'a>(l: &[&'a str]) -> usize { let mut m = HashMap::new(); for x in l { m.insert(PathBuf::from(x), Tree { name: x, l: vec![], path: x.into() }); } a7(m.clone()) * 10 + a7(m) }
pub fn b8(l: &[&str]) -> usize { let p = PathBuf::from("root"); let mut m = HashMap::new(); m.insert(p.clone(), l.len().to_string()); let mut paths = HashMap::new(); paths.insert(p.clone(), "x".to_string()); a1(&m) * 100 + a4(&[], &p, None, &[]) + a1(&paths) }
pub fn b9(l: &[&str]) -> String { let m = made(l); let a = a8(&m, "a").cloned(); let b = a8(&m, "bc").unwrap(); let n = a1(&m); let mut ks: Vec<String> = m.keys().map(|k| k.display().to_string()).collect(); ks.sort(); format!("{a:?} {b} {n} {ks:?} {}", m[Path::new("def")]) }
pub fn b10(l: &[&str]) -> String { let v: Vec<PathBuf> = l.iter().map(PathBuf::from).collect(); let mut t = BTreeMap::new(); for x in l { t.insert(PathBuf::from(x), Tree { name: x, l: vec![x.to_string()], path: x.into() }); } let (p, q) = a9(&v, &t); let s = format!("{} {:?}", p.display(), q.map(|t| t.name)); let k = a4(&v, &v[1], None, &[]); let last = t.into_values().last().unwrap(); format!("{s} {k} {} {:?} {}", v.len(), last.path, v.into_iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("+")) }
pub fn c1(l: &[&str]) -> usize { let v: Vec<PathBuf> = l.iter().map(PathBuf::from).collect(); a4(&v, &v[0], None, &[]) }
pub fn c2(l: &[&str]) -> usize { let v: Vec<PathBuf> = l.iter().map(PathBuf::from).collect(); a4(&v, Path::new("x"), None, &[]) }
pub fn c3(l: &[&str]) -> usize { let g: Vec<String> = l.iter().map(|x| x.to_string()).collect(); a4(&[], Path::new("x"), None, &g[1..]) }
pub fn c4(l: &[&str]) -> usize { let v: Vec<PathBuf> = l.iter().map(PathBuf::from).collect(); a4(&v, Path::new("x"), None, &[]) + a4(&v, Path::new("x"), None, &[]) }
pub fn c5(l: &[&str]) -> usize { let m = made(l); a8(&m, "a").map_or(0, |a| a.len()) }
pub fn c6(l: &[&str]) -> usize { let m = made(l); a8(&m, "a").map_or(0, |a| a.len()) + a8(&m, "bc").map_or(0, |a| a.len()) }
pub fn b11(l: &[&str]) -> String {
    let mut m = HashMap::new(); let mut more = vec![];
    for x in l { let a = Ast { l: vec![Part::Rule { name: x.to_string(), on: vec![], at: x.into() }, Part::Set(BTreeMap::from([(x.to_string(), vec![PathBuf::from(x)])]))], by: HashMap::from([(PathBuf::from(x), vec![None, Some("p".into())])]), last: if x.len() > 1 { Some(Box::new(Part::Nothing)) } else { None } }; more.push(a.clone()); m.insert(PathBuf::from(x), a); }
    let n = a11(&m, &more[1..]); let k = a11(&m, &[]); format!("{n} {k} {:?}", more[0] == m[Path::new("a")])
}
fn b12(mut t: Vec<Leaf<'_>>) -> String { let (a, mut s) = ids(&mut t); let r = roots(&mut t, &mut s); links(&mut t, &a, &r); let mut o = String::new(); for Leaf { l, .. } in t { if !o.is_empty() { o.push('+'); } o.push_str(&l.join(",")); } format!("{o} {}", s.len()) }
fn b13(mut t: Vec<Leaf<'_>>) -> String { let (a, _) = ids(&mut t); let mut s = HashSet::new(); let r = roots(&mut t, &mut s); links(&mut t, &a, &r); links(&mut t, &a, &r); t.remove(0).l.join(",") }
#[cfg(test)] mod tests { use super::*; const L: &[&str] = &["a", "bc", "def"];
    #[test] fn b1() { assert_eq!(super::b1(L), 44); } #[test] fn b2() { assert_eq!(super::b2(L), 44); } #[test] fn b3() { assert_eq!(super::b3(L), ["3", "3"]); } #[test] fn b4() { assert_eq!(super::b4(L), 1107); }
    #[test] fn b9() { assert_eq!(super::b9(L), "Some(\"a\") bc 4 [\"a\", \"bc\", \"def\"] def"); } #[test] fn b10() { assert_eq!(super::b10(L), "a Some(\"a\") 6 3 \"def\" a+bc+def"); }
    #[test] fn c() { let mut o = vec![]; for f in [c1, c2, c3, c4, c5, c6] { o.push(f(L)); } assert_eq!(o, [5, 5, 4, 10, 1, 3]); }
    #[test] fn b11() { assert_eq!(super::b11(L), "1054 632 true"); }
    #[test] fn b12() { let t = || L.iter().map(|x| Leaf { of: x, at: x.into(), l: vec![] }).collect(); assert_eq!(super::b12(t()), "1a1+1bc1+1def1 6"); assert_eq!(super::b13(t()), "1a1,1a1"); }
    #[test] fn b5() { assert_eq!(super::b5(L), 44); } #[test] fn b6() { assert_eq!(super::b6(L), 48); } #[test] fn b7() { assert_eq!(super::b7(L), 44); } #[test] fn b8() { assert_eq!(super::b8(L), 207); }
}
