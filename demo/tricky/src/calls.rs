//! Calls that look as if only compiled code could make them.
use std::char::from_digit; use std::cmp::{max, min}; use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet}; use std::hash::Hash; use std::iter::{from_fn, once, repeat, zip}; use std::mem::{replace, swap, take}; use std::path::{Component, Path};
// By a name of its own.
pub fn between(x: usize, low: usize, high: usize) -> usize { let m = max(x, low); min(m, high) }
pub fn highest(l: &[i32]) -> i32 { let mut r = 0; for x in l { r = max(r, *x); } r + l.iter().copied().fold(0, max) }
pub fn moved() -> (Vec<u8>, Vec<u8>, String, i32) { let (mut a, mut b) = (vec![1], vec![2, 3]); swap(&mut a, &mut b); let mut s = String::from("x"); let t = take(&mut s); let mut n = 4; let o = replace(&mut n, 9); (a, b, t + &s, o * n) }
pub fn made() -> (Vec<u32>, Option<char>) { let mut n = 0; (once(7).chain(repeat(1).take(2)).chain(from_fn(move || { n += 1; if n < 3 { Some(n) } else { None } })).chain(zip([1, 2], [3, 4]).map(|(a, b)| a * b)).collect(), from_digit(7, 10)) }
// Over a map, whatever is in it.
pub fn counted<T: Eq + Hash + Clone>(l: &[T]) -> HashMap<T, usize> { let mut m = HashMap::new(); for x in l { *m.entry(x.clone()).or_insert(0) += 1; } m }
pub fn most<T: Eq + Hash + Clone + Ord>(l: &[T]) -> Vec<T> { let m = counted(l); let top = *m.values().max().unwrap(); let mut l: Vec<T> = m.into_iter().filter(|(_, n)| *n == top).map(|(x, _)| x).collect(); l.sort(); l }
pub fn numbered<V: Ord + Clone>(m: &BTreeMap<V, Vec<V>>) -> Vec<(usize, Vec<usize>)> { let order: Vec<V> = m.keys().cloned().collect(); m.values().enumerate().map(|(i, l)| (i, l.iter().map(|x| order.binary_search(x).unwrap()).collect())).collect() }
pub fn both<T: Ord + Clone>(a: &BTreeSet<T>, b: BTreeSet<T>) -> (Vec<T>, usize, bool) { (a.iter().rev().cloned().collect(), b.iter().filter(|x| a.contains(x)).count(), b.into_iter().all(|x| a.contains(&x))) }
pub fn shares<N: Eq + Hash + Copy>(l: &HashSet<N>, of: f64) -> f64 { l.iter().map(|_| of / l.len() as f64).sum::<f64>() }
// A function within one of a trait.
pub trait Check { fn check(&self) -> Result<u32, String>; fn twice(&self) -> u32 { fn double(n: u32) -> u32 { n * 2 } self.check().map_or(0, double) } }
pub struct Even(pub u32);
impl Check for Even { fn check(&self) -> Result<u32, String> { fn fail(n: u32) -> Result<u32, String> { Err(format!("{n} is odd")) } fn half<T: Into<u32>>(n: T) -> u32 { n.into() / 2 } if self.0 % 2 == 1 { fail(self.0) } else { Ok(half(self.0)) } } }
impl std::fmt::Display for Even { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { fn name(n: u32) -> &'static str { if n == 2 { "two" } else { "more" } } write!(f, "{}", name(self.0)) } }
// A plain variant of somebody else's enum.
pub fn part(s: &str) -> Component<'_> { match s { ".." => Component::ParentDir, "." => Component::CurDir, "/" => Component::RootDir, s => Component::Normal(s.as_ref()) } }
pub fn cleaned(p: &str) -> Vec<String> { let mut l: Vec<Component<'_>> = vec![]; for c in Path::new(p).components() { if c == Component::ParentDir && l.last().is_some_and(|l| *l != Component::RootDir) { l.pop(); } else if c != Component::CurDir { l.push(c); } } l.iter().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect() }
// A text that is changed where it is.
pub fn loud(s: &str) -> (String, String) { let mut a = s.to_string(); a.make_ascii_uppercase(); let mut b = a.clone(); let n = 1.min(b.len()); b[n..].make_ascii_lowercase(); (a, b) }
pub fn louder(s: &mut String, from: usize) -> usize { s[from..].make_ascii_uppercase(); s.push('!'); s.len() }
// One for each thread, and what is in there is the same for compiled code.
std::thread_local! { static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(1) }; pub(crate) static SEEN: std::cell::RefCell<Vec<Even>> = std::cell::RefCell::new(vec![Even(0)]) }
pub fn deeper(n: usize) -> usize { let was = DEPTH.with(|d| d.replace(d.get() + n)); SEEN.with(|s| s.borrow_mut().push(Even(n as u32))); was }
pub fn depth() -> (usize, usize, u32) { (DEPTH.get(), SEEN.with(|s| s.borrow().len()), SEEN.with_borrow(|s| s.iter().map(|e| e.0).sum())) }
pub fn reset() -> usize { let l = SEEN.take(); DEPTH.set(1); l.len() }
// Several have a method of this name, and one is called without anybody knowing which.
pub struct Ctx<'a> { pub names: &'a [String], pub seen: u32 }
pub trait Output { fn put(&mut self, s: &str); }
impl Output for String { fn put(&mut self, s: &str) { self.push_str(s); } }
pub trait Helper: Send + Sync { fn call<'a>(&self, n: usize, c: &mut Ctx<'a>, out: &mut dyn Output) -> Result<&'a str, String>; fn first(&self) -> u32 { 1 } }
pub trait Source { fn call(&self) -> Result<String, String>; fn len(&self) -> usize { self.call().map_or(0, |s| s.len()) } }
pub struct Name; pub struct Twice(pub std::sync::Arc<dyn Helper>); pub struct Fixed(pub &'static str);
impl Helper for Name { fn call<'a>(&self, n: usize, c: &mut Ctx<'a>, out: &mut dyn Output) -> Result<&'a str, String> { c.seen += 1; let l: &'a [String] = c.names; let s = l.get(n).ok_or_else(|| format!("no {n}"))?; out.put(s); Ok(s) } }
impl Helper for Twice { fn call<'a>(&self, n: usize, c: &mut Ctx<'a>, out: &mut dyn Output) -> Result<&'a str, String> { self.0.call(n, c, out)?; out.put("-"); self.0.call(n, c, out) } fn first(&self) -> u32 { self.0.first() + 1 } }
impl Source for Fixed { fn call(&self) -> Result<String, String> { Ok(self.0.into()) } }
pub trait Decorator { fn call(&self, c: &mut Ctx) -> Result<(), String>; }
impl<F: Fn(&mut Ctx) -> Result<(), String>> Decorator for F { fn call(&self, c: &mut Ctx) -> Result<(), String> { self(c) } }
pub struct Registry { pub decorators: HashMap<String, std::sync::Arc<dyn Decorator + Send + Sync>> }
impl Registry { pub fn find(&self, k: &str) -> Option<&(dyn Decorator + Send + Sync)> { self.decorators.get(k).map(|d| &**d) } }
pub fn decorate(r: &Registry, l: &[&str], c: &mut Ctx) -> Result<u32, String> { for k in l { match r.find(k) { Some(d) => d.call(c)?, None => return Err(format!("no {k}")) } } Ok(c.seen) }
pub fn registry() -> Registry { let mut r = Registry { decorators: HashMap::new() }; r.decorators.insert("two".into(), std::sync::Arc::new(|c: &mut Ctx| { c.seen += 2; Ok(()) })); r.decorators.insert("stop".into(), std::sync::Arc::new(|c: &mut Ctx| Err(format!("at {}", c.seen)))); r }
pub fn helpers() -> HashMap<&'static str, std::sync::Arc<dyn Helper>> { let mut m: HashMap<&'static str, std::sync::Arc<dyn Helper>> = HashMap::new(); m.insert("name", std::sync::Arc::new(Name)); m.insert("twice", std::sync::Arc::new(Twice(std::sync::Arc::new(Name)))); m }
pub fn render(m: &HashMap<&'static str, std::sync::Arc<dyn Helper>>, l: &[(&str, usize)], names: &[String]) -> Result<(String, u32, usize), String> { let mut out = String::new(); let mut c = Ctx { names, seen: 0 }; let mut n = 0; for (k, i) in l { let h = m.get(k).ok_or("no such helper")?; n += h.call(*i, &mut c, &mut out)?.len() + h.first() as usize; out.push(' '); } Ok((out, c.seen, n)) }
pub fn sources(l: &[Box<dyn Source>]) -> (usize, Vec<String>) { (l.iter().map(|s| s.len()).sum(), l.iter().filter_map(|s| s.call().ok()).collect()) }
// What everybody puts in to have a look.
#[derive(Debug, Clone, PartialEq)] pub struct Seen { pub n: u32, pub names: Vec<String> }
pub fn looked(l: Vec<u32>) -> (u32, Seen) { dbg!(); let x = dbg!(l.len() * 2) + 1; let (a, b) = dbg!(x as u32, &l[0]); debug_assert_ne!(a, 0, "never {}", a); let s = dbg!(Seen { n: a + b, names: vec!["{}".into()] }); let l = dbg!(l); if dbg!(l.iter().any(|x| *x > 2)) { (dbg!(s.n, ).pow(2), s) } else { (0, s) } }
// An iterator of ours goes into one of `std` that only compiled code has.
pub fn utf16(c: u16, next: Option<u16>) -> Option<char> { match next { None => match char::decode_utf16(once(c)).next() { Some(Ok(c)) => Some(c), _ => None }, Some(n) => match char::decode_utf16(once(c).chain(once(n))).next() { Some(Ok(c)) => Some(c), _ => None } } }
// What is known of a number.
pub fn limits() -> (i32, i32, u32, u32, f64, f32, char) { (f64::MAX_EXP, f32::MIN_EXP, f64::MANTISSA_DIGITS, f32::DIGITS + f64::RADIX, f64::MIN_POSITIVE, f32::MIN_POSITIVE, if f64::MAX_10_EXP > 300 { char::MAX } else { char::REPLACEMENT_CHARACTER }) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn imported() { assert_eq!((between(3, 5, 7), between(9, 5, 7), highest(&[1, 5, 2])), (5, 7, 10)); assert_eq!(moved(), (vec![2, 3], vec![1], "x".to_string(), 36)); assert_eq!(made(), (vec![7, 1, 1, 1, 2, 3, 8], Some('7'))); }
    #[test] fn maps() { assert_eq!(most(&["a", "b", "b", "c", "c"]), ["b", "c"]); assert_eq!(most(&[3u8]), [3]); let m: BTreeMap<char, Vec<char>> = [('x', vec!['y', 'z']), ('y', vec![]), ('z', vec!['x'])].into(); assert_eq!(numbered(&m), [(0, vec![1, 2]), (1, vec![]), (2, vec![0])]); assert_eq!(both(&[1, 2, 3].into(), [2, 9].into()), (vec![3, 2, 1], 1, false)); assert_eq!(shares(&HashSet::from(['a', 'b']), 3.0), 3.0); }
    #[test] fn within() { assert_eq!((Even(6).check(), Even(7).check(), Even(8).twice()), (Ok(3), Err("7 is odd".to_string()), 8)); assert_eq!(format!("{} {}", Even(2), Even(4)), "two more"); }
    #[test] fn variants() { assert_eq!([part(".."), part("."), part("/"), part("a")].map(|c| format!("{c:?}")), ["ParentDir", "CurDir", "RootDir", "Normal(\"a\")"]); assert_eq!(cleaned("/a/./b/../../../c"), [std::path::MAIN_SEPARATOR_STR, "..", "c"]); }
    #[test] fn threads() { assert_eq!((deeper(4), deeper(2), depth()), (1, 5, (7, 3, 6))); std::thread::spawn(|| assert_eq!(depth(), (1, 1, 0))).join().unwrap(); assert_eq!((reset(), depth()), (3, (1, 0, 0))); }
    #[test] fn without_a_type() { let names = ["ab".to_string(), "c".to_string()]; let m = helpers(); assert_eq!(render(&m, &[("name", 1), ("twice", 0)], &names), Ok(("c ab-ab ".to_string(), 3, 6))); assert_eq!(render(&m, &[("twice", 5)], &names), Err("no 5".into())); assert_eq!(render(&m, &[("x", 5)], &names), Err("no such helper".into())); assert_eq!(sources(&[Box::new(Fixed("abc")), Box::new(Fixed(""))]), (3, vec!["abc".to_string(), String::new()])); }
    #[test] fn decorators() { let r = registry(); let mut c = Ctx { names: &[], seen: 0 }; assert_eq!(decorate(&r, &["two", "two"], &mut c), Ok(4)); assert_eq!(decorate(&r, &["two", "stop", "two"], &mut c), Err("at 6".into())); assert_eq!(decorate(&r, &["x"], &mut c), Err("no x".into())); }
    #[test] fn surrogates() { assert_eq!((utf16(97, None), utf16(0xD83D, Some(0xDE00)), utf16(0xD83D, None)), (Some('a'), Some('\u{1F600}'), None)); }
    #[test] fn dbg() { assert_eq!(looked(vec![1, 2, 3]), (64, Seen { n: 8, names: vec!["{}".into()] })); }
    #[test] fn constants() { assert_eq!(limits(), (1024, -125, 53, 8, f64::MIN_POSITIVE, f32::MIN_POSITIVE, '\u{10ffff}')); }
    #[test] fn in_place() { assert_eq!(loud("hAllo"), ("HALLO".into(), "Hallo".into())); assert_eq!(loud(""), ("".into(), "".into())); let mut s = "abc".to_string(); assert_eq!((louder(&mut s, 1), s.as_str()), (4, "aBC!")); }
}
pub mod slots {
    pub fn by_map(a: &mut Vec<Option<(i32, String)>>) -> bool { a[2].as_mut().map(|x| *x = (3, "c".to_string())).is_some() }
    pub fn by_map_field(a: &mut Vec<Option<(i32, String)>>) -> bool { a[2].as_mut().map(|x| x.1 = "d".to_string()).is_some() }
    pub fn by_let(a: &mut Vec<Option<(i32, String)>>) -> bool { if let Some(x) = a[2].as_mut() { *x = (4, "e".to_string()); true } else { false } }
    pub fn by_num(a: &mut Vec<Option<i32>>) -> bool { a[1].as_mut().map(|x| *x = 9).is_some() }
    pub fn by_field(a: &mut (Option<(i32, String)>, i32)) -> bool { a.0.as_mut().map(|x| *x = (5, "f".to_string())).is_some() }
    pub fn by_result(a: &mut Vec<Result<(i32, String), String>>) { a[0].as_mut().map(|x| *x = (6, "g".to_string())).unwrap_or(()); let _ = a[1].as_mut().map_err(|e| *e = "h".to_string()); }
    pub fn by_and_then(a: &mut Vec<Option<(i32, String)>>) -> Option<i32> { a[0].as_mut().and_then(|x| { let o = x.0; *x = (7, "i".to_string()); Some(o) }) }
    pub fn by_iter(a: &mut Vec<(i32, String)>) { a.iter_mut().for_each(|x| *x = (x.0 + 1, "j".to_string())); a.first_mut().map(|x| *x = (0, "k".to_string())); a.get_mut(1).map(|x| *x = (1, "l".to_string())); }
}
#[cfg(test)]
mod slot_tests {
    use super::slots::*;
    fn l() -> Vec<Option<(i32, String)>> { vec![Some((3, "c".into())), None, Some((1, "a".into()))] }
    fn of(a: &[Option<(i32, String)>]) -> String { format!("{a:?}") }
    #[test] fn by_map_() { let mut a = l(); assert!(by_map(&mut a)); assert_eq!(of(&a), r#"[Some((3, "c")), None, Some((3, "c"))]"#); }
    #[test] fn by_map_field_() { let mut a = l(); assert!(by_map_field(&mut a)); assert_eq!(of(&a), r#"[Some((3, "c")), None, Some((1, "d"))]"#); }
    #[test] fn by_let_() { let mut a = l(); assert!(by_let(&mut a)); assert_eq!(of(&a), r#"[Some((3, "c")), None, Some((4, "e"))]"#); }
    #[test] fn by_num_() { let mut a = vec![None, Some(1)]; assert!(by_num(&mut a)); assert_eq!(a, [None, Some(9)]); }
    #[test] fn by_field_() { let mut a = (Some((1, "a".to_string())), 2); assert!(by_field(&mut a)); assert_eq!(a, (Some((5, "f".to_string())), 2)); }
    #[test] fn by_result_() { let mut a = vec![Ok((1, "a".to_string())), Err("b".to_string())]; by_result(&mut a); assert_eq!(a, [Ok((6, "g".to_string())), Err("h".to_string())]); }
    #[test] fn by_and_then_() { let mut a = l(); assert_eq!(by_and_then(&mut a), Some(3)); assert_eq!(of(&a), r#"[Some((7, "i")), None, Some((1, "a"))]"#); }
    #[test] fn by_iter_() { let mut a = vec![(1, "a".to_string()), (2, "b".to_string()), (3, "c".to_string())]; by_iter(&mut a); assert_eq!(a, [(0, "k".to_string()), (1, "l".to_string()), (4, "j".to_string())]); }
}
pub mod pointed {
    use std::{cell::Cell, collections::BTreeMap};
    // Nobody can copy one of these.
    #[derive(Debug)] pub struct Info { pub size: usize, pub seen: Cell<u32> }
    pub struct Infos<'a> { pub root: &'a Info, pub by: BTreeMap<u8, &'a Info>, pub all: Vec<&'a Info> }
    impl<'a> Infos<'a> {
        pub fn of(&self, k: u8) -> Option<&'a Info> { if k == 0 { Some(self.root) } else { self.by.get(&k).copied() } }
        pub fn looked_at(&self, k: u8) -> usize { self.of(k).map_or(0, |i| { i.seen.set(i.seen.get() + 1); i.size }) }
        pub fn sum(&self) -> usize { let l: Vec<&Info> = self.all.iter().copied().filter(|i| i.size > 1).collect(); for i in self.all.iter().cloned() { i.seen.set(i.seen.get() + 10); } let first = self.all.first().cloned(); first.map_or((), |f| f.seen.set(f.seen.get() + 100)); l.iter().map(|i| i.size).sum() }
        pub fn last(&self) -> Result<&'a Info, String> { let r: Result<&&Info, String> = self.all.last().ok_or("none".to_string()); r.copied() }
    }
    #[test] fn references() {
        let (a, b) = (Info { size: 1, seen: Cell::new(0) }, Info { size: 2, seen: Cell::new(0) }); let i = Infos { root: &a, by: BTreeMap::from([(1, &b)]), all: vec![&a, &b] };
        assert_eq!((i.looked_at(0), i.looked_at(1), i.looked_at(1), i.looked_at(2)), (1, 2, 2, 0)); assert_eq!((a.seen.get(), b.seen.get()), (1, 2)); assert_eq!(i.sum(), 2); assert_eq!((a.seen.get(), b.seen.get()), (111, 12)); assert_eq!(i.last().map(|i| i.size), Ok(2));
    }
}
