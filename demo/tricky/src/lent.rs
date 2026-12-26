//! Values that one function lends to another, when only one of them is interpreted.
use std::collections::BTreeMap;
use std::iter::Peekable;
use std::ops::{Deref, DerefMut};
use std::str::CharIndices;

#[derive(Clone, Debug, PartialEq)]
pub enum Part { Text(Chapter), Line }
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter { pub name: String, pub body: String, pub subs: Vec<Part> }

fn part(name: &str) -> Part { Part::Text(Chapter { name: name.into(), body: format!("{name}!"), subs: vec![] }) }

// ---- a closure that changes what it is given ----
fn each<F: FnMut(&mut Part)>(mut f: F, l: &mut Vec<Part>) { for p in l.iter_mut() { f(p); if let Part::Text(c) = p { each_dyn(&mut f, &mut c.subs); } } }
fn each_dyn(f: &mut dyn FnMut(&mut Part), l: &mut Vec<Part>) { for p in l { f(p); } }
fn upper(l: &mut Vec<Part>) -> usize {
    let mut n = 0;
    each(|p: &mut Part| { if let Part::Text(ref mut c) = *p { c.body = c.body.to_uppercase(); c.name.push('+'); n += 1; } else { *p = part("line"); } }, l);
    n
}
fn swap_in(l: &mut Vec<Part>) { each(|p| match p { Part::Text(c) => { let old = std::mem::take(&mut c.body); c.body = format!("<{old}>"); c.subs.push(Part::Line); } Part::Line => {} }, l) }

// ---- something of ours around an iterator ----
struct Tokens<'a> { text: &'a str, at: Peekable<CharIndices<'a>> }
impl<'a> Tokens<'a> {
    fn new(text: &'a str) -> Self { Self { text, at: text.char_indices().peekable() } }
    fn next(&mut self) -> Option<&'a str> {
        while self.at.next_if(|(_, c)| *c == ' ').is_some() {}
        let (a, _) = self.at.next()?;
        while self.at.next_if(|(_, c)| *c != ' ').is_some() {}
        let b = self.at.peek().map_or(self.text.len(), |(i, _)| *i);
        Some(&self.text[a..b])
    }
}
fn words(s: &str) -> Vec<String> { let mut t = Tokens::new(s); let mut out = vec![]; while let Some(w) = t.next() { out.push(w.to_string()); } out }
struct Back<'a> { l: &'a [u32], at: std::iter::Rev<std::ops::Range<usize>> }
impl<'a> Back<'a> { fn next(&mut self) -> Option<&'a u32> { let i = self.at.next()?; self.l.get(i) } }
fn back(l: &[u32]) -> Vec<u32> { let mut b = Back { l, at: (0..l.len()).rev() }; let mut out = vec![]; while let Some(x) = b.next() { out.push(*x); } out }

// ---- methods of what is inside ----
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct Token<'a> { src: &'a str, len: usize }
impl<'a> Token<'a> { fn lexeme(&self) -> &'a str { &self.src[..self.len] } fn grow(&mut self) -> usize { self.len += 1; self.len } }
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct Name<'a>(Token<'a>);
impl<'a> Deref for Name<'a> { type Target = Token<'a>; fn deref(&self) -> &Token<'a> { &self.0 } }
impl DerefMut for Name<'_> { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 } }
struct Bound<'a, T> { name: Name<'a>, value: T }
type Assigned<'a> = Bound<'a, Vec<u8>>;
fn lexemes(a: &Assigned<'_>, b: &mut Bound<'_, u8>) -> String { let n = b.name.grow(); format!("{} {} {n} {}", a.name.lexeme(), b.name.lexeme(), a.value.len() + b.value as usize) }

// ---- what an alias stands for ----
#[derive(Debug, PartialEq)]
struct Value(Vec<String>);
impl FromIterator<String> for Value { fn from_iter<I: IntoIterator<Item = String>>(i: I) -> Self { Value(i.into_iter().collect()) } }
type Answer<T = Value> = Result<T, String>;
fn split(s: &str, by: Option<&str>) -> Answer { Ok(match by { None => s.split_whitespace().map(str::to_string).collect(), Some("") => s.chars().map(String::from).collect(), Some(b) => s.split(b).map(str::to_string).collect() }) }
fn counted(s: &str) -> Answer<BTreeMap<char, usize>> { let mut m = BTreeMap::new(); for c in s.chars() { *m.entry(c).or_default() += 1; } if m.is_empty() { Err("empty".into()) } else { Ok(m) } }

// ---- one changes what another looked at ----
#[derive(Debug, PartialEq)]
struct Dir<'a> { path: std::borrow::Cow<'a, str>, rank: f64 }
pub struct Store<'a> { dirs: Vec<Dir<'a>>, dirty: bool, out: Vec<String> }
impl<'a> Store<'a> {
    fn is_out(&self, p: &str) -> bool { p.contains(['\n', '\r']) || self.out.iter().any(|o| o == p) }
    fn swap_remove(&mut self, i: usize) { self.dirs.swap_remove(i); self.dirty = true; }
    fn remove(&mut self, p: impl AsRef<str>) -> bool { match self.dirs.iter().position(|d| d.path == p.as_ref()) { Some(i) => { self.swap_remove(i); true } None => false } }
    fn add(&mut self, p: impl AsRef<str> + Into<String>, by: f64) -> Result<(), String> {
        if self.is_out(p.as_ref()) { self.remove(p); return Ok(()); }
        match self.dirs.iter().position(|d| d.path == p.as_ref()) {
            Some(i) => { let d = &mut self.dirs[i]; d.rank = (d.rank + by).max(0.0); self.dirty = true; }
            None => { self.dirs.push(Dir { path: p.into().into(), rank: by }); self.dirty = true; }
        }
        Ok(())
    }
}
fn stored() -> String {
    let mut s = Store { dirs: vec![Dir { path: "a".into(), rank: 1.0 }, Dir { path: "b".into(), rank: 2.0 }], dirty: false, out: vec!["a".into()] };
    if s.remove("nobody") { s.dirty = true; }
    s.add("a", 1.0).unwrap(); let one = format!("{:?} {}", s.dirs, s.dirty); s.dirty = false;
    s.add("b".to_string(), 0.5).unwrap(); s.add("c", 3.0).unwrap();
    format!("{one} {:?} {}", s.dirs, s.dirty)
}

// ---- locks, which have to be open again after ----
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, RwLock};
use std::collections::HashMap;
#[derive(Debug, PartialEq)]
pub struct Rules { of: u8, words: Vec<String> }
impl Rules {
    fn init(of: u8) -> Self { Rules { of, words: vec![format!("w{of}")] } }
    fn shared(of: u8) -> Arc<Self> {
        static ALL: LazyLock<Mutex<HashMap<u8, Arc<Rules>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
        ALL.lock().unwrap().entry(of).or_insert_with(|| Arc::new(Self::init(of))).clone()
    }
}
fn read(l: &RwLock<Vec<u8>>) -> u8 { let n = l.read().unwrap().iter().sum::<u8>(); l.write().unwrap().push(n); let g = l.write().unwrap(); let s = g.len() as u8; drop(g); s + l.read().unwrap()[0] }
fn guard(m: &Mutex<Vec<u8>>) -> MutexGuard<'_, Vec<u8>> { let mut g = m.lock().unwrap(); g.push(1); g }
fn first(m: &Mutex<Vec<u8>>) -> Option<u8> { guard(m).first().copied() }
fn locks() -> String {
    let (a, b) = (Rules::shared(1), Rules::shared(1));
    let (l, m) = (RwLock::new(vec![1, 2]), Mutex::new(vec![]));
    format!("{} {:?} {} {} {:?} {:?} {}", Arc::ptr_eq(&a, &b), Rules::shared(2).words, read(&l), read(&l), first(&m), first(&m), guard(&m).len())
}

fn edges(s: &str) -> bool { s.chars().next().is_none_or(char::is_whitespace) && s.chars().last().is_none_or(char::is_whitespace) && s.trim_end_matches(char::is_numeric).len() > 1 }
fn over(l: &[u32]) -> String {
    let mut seen = vec![];
    let a: Vec<u32> = l.iter().inspect(|x| seen.push(**x)).map_while(|x| x.checked_sub(1)).collect();
    let all = l.iter().try_fold(0u8, |a, x| a.checked_add(*x as u8)); let none: Result<(), String> = l.iter().try_for_each(|x| if *x < 200 { Ok(()) } else { Err(format!("{x}!")) });
    let empty: Option<u8> = [].iter().try_fold(1u8, |a, x: &u8| a.checked_add(*x));
    format!("{a:?} {seen:?} {all:?} {none:?} {empty:?} {:?} {:?} {:?} {} {:?} {}", l.iter().copied().reduce(|a, b| a.max(b)), l.iter().rposition(|x| *x < 3), l.iter().rfind(|x| **x < 3), l.iter().rfold(String::new(), |s, x| s + &x.to_string()), l.iter().cycle().take(5).collect::<Vec<_>>(), l.first().is_none_or(|x| *x > 1))
}
fn made_once(s: &str) -> (u32, usize, bool) {
    static N: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
    let n = N.get_or_init(|| { std::ffi::CString::new(["a", "b"].concat()).unwrap() });
    let w = std::sync::OnceLock::new(); let l: &std::path::PathBuf = w.get_or_init(|| { std::path::PathBuf::from_iter(["x", s]) });
    (u32::from_be_bytes([0, 0, 1, 2]), n.as_bytes().len(), l.ends_with(s))
}
// ---- fields of types that are not ours ----
fn ran() -> (String, bool, i64) {
    let mut o = std::process::Command::new("echo").arg("hi").output().unwrap();
    let ok = o.status.success(); o.stdout.extend_from_slice(b"!"); let n = o.stdout.len(); o.stderr = vec![1, 2, 3]; let e = std::mem::take(&mut o.stderr);
    let out = String::from_utf8(o.stdout).unwrap(); (out.replace('\n', ""), ok, (n + e.len()) as i64)
}
fn half(s: &str, odd: &mut bool) -> Option<(String, usize)> { let n = s.len(); if n % 2 == 1 { *odd = true; return Some((s.into(), n / 2)); } if n == 0 { return None; } Some((s.to_uppercase(), n / 2)) }
fn halves(mut from: impl std::io::BufRead) -> std::io::Result<(usize, bool, usize)> {
    let (mut sum, mut odd, mut line, mut empty) = (0, false, Vec::new(), 0);
    loop {
        line.clear(); if from.read_until(b'\n', &mut line)? == 0 { break; }
        let l = String::from_utf8_lossy(&line);
        if let Some((s, n)) = half(l.trim_end(), &mut odd) { sum += n + s.len(); } else { empty += 1; }
    }
    Ok((sum, odd, empty))
}
trait Reads { fn first<R: std::io::BufRead>(&mut self, r: &mut R) -> u8 { let mut l = Vec::new(); r.read_until(b' ', &mut l).unwrap(); l[0] } fn all<R: std::io::BufRead>(&mut self, mut r: R) -> (u8, String) { let n = self.first(&mut r); let mut s = String::new(); r.read_line(&mut s).unwrap(); (n, s) } }
struct Plain; impl Reads for Plain {}
#[derive(Default)] struct Times(HashMap<String, std::time::Duration>, std::collections::BTreeMap<String, std::time::Duration>);
impl Times { fn insert<S: ToString>(&mut self, of: S, t: std::time::Duration) -> Option<std::time::Duration> { let a = self.0.insert(of.to_string(), t); let b = self.1.insert(of.to_string(), t); if a == b { a } else { None } } }
fn same_bytes(a: &str, b: &str) -> bool { a.split("\\\n").flat_map(str::bytes).eq(b.bytes()) }
// ---- lists and texts behind a pointer ----
struct Marks { all: Option<Box<[Dir<'static>]>>, name: Arc<str>, some: std::rc::Rc<[u32]>, short: Box<str> }
fn at<'m>(l: &'m [Dir<'static>], r: u64) -> Option<impl Iterator<Item = &'m Dir<'static>>> { let i = l.binary_search_by_key(&r, |d| d.rank as u64).ok()?; Some(l[i..].iter().take_while(move |d| d.rank as u64 >= r)) }
impl Marks {
    fn new(l: Vec<(&'static str, f64)>) -> Self { let v: Vec<_> = l.into_iter().map(|(p, rank)| Dir { path: p.into(), rank }).collect(); Marks { name: format!("{} marks", v.len()).into(), some: v.iter().map(|d| d.rank as u32).collect(), short: "s".into(), all: if v.is_empty() { None } else { Some(v.into()) } } }
    fn first(&self, r: u64) -> Option<&Dir<'static>> { at(self.all.as_ref()?, r).and_then(|mut l| l.next()) }
    fn say(&self) -> String { format!("{} {} {:?} {}", self.name, self.name.len(), self.some, &*self.short) }
}
fn marks() -> String { let m = Marks::new(vec![("a", 1.0), ("b", 4.0), ("c", 9.0)]); let e = Marks::new(vec![]); format!("{:?} {:?} {:?} {} {}", m.first(4).map(|d| d.path.len()), m.first(5).is_none(), e.first(1).is_none(), m.say(), e.say()) }

#[cfg(test)]
mod tests {
    use super::*;
    fn list() -> Vec<Part> { vec![part("a"), Part::Line, part("b")] }
    #[test] fn a_closure_changes_what_it_is_given() {
        let mut l = list(); assert_eq!(upper(&mut l), 2);
        assert_eq!(l, vec![Part::Text(Chapter { name: "a+".into(), body: "A!".into(), subs: vec![] }), part("line"), Part::Text(Chapter { name: "b+".into(), body: "B!".into(), subs: vec![] })]);
        let mut l = vec![part("a")]; swap_in(&mut l); assert_eq!(l, vec![Part::Text(Chapter { name: "a".into(), body: "<a!>".into(), subs: vec![Part::Line] })]);
    }
    #[test] fn an_iterator_in_a_struct() { assert_eq!(words(" one  two three"), ["one", "two", "three"]); assert_eq!(back(&[1, 2, 3]), [3, 2, 1]); }
    #[test] fn methods_of_what_is_inside() { let n = |s, len| Name(Token { src: s, len }); assert_eq!(lexemes(&Bound { name: n("abc", 2), value: vec![1, 2] }, &mut Bound { name: n("xyz", 1), value: 5 }), "ab xy 2 7"); }
    #[test] fn an_alias() { assert_eq!(split("a b", None), Ok(Value(vec!["a".into(), "b".into()]))); assert_eq!(split("ab", Some("")), split("a,b", Some(","))); assert_eq!(counted("aab").map(|m| m[&'a']), Ok(2)); assert_eq!(counted(""), Err("empty".into())); }
    #[test] fn one_changes_what_another_looked_at() { assert_eq!(stored(), "[Dir { path: \"b\", rank: 2.0 }] true [Dir { path: \"b\", rank: 2.5 }, Dir { path: \"c\", rank: 3.0 }] true"); }
    #[test] fn locks_are_open_again() { assert_eq!(locks(), "true [\"w2\"] 4 5 Some(1) Some(1) 3"); }
    #[test] fn lists_and_texts_behind_a_pointer() { assert_eq!(marks(), "Some(1) true true 3 marks 7 [1, 4, 9] s 0 marks 7 [] s"); }
    #[test] fn a_function_as_a_value() { assert!(edges(" a ") && !edges(" a1") && !edges("  1 a") && !edges(" 12")); }
    #[test] fn iterators_gone_over() {
        assert_eq!(over(&[1, 2, 0, 4]), "[0, 1] [1, 2, 0] Some(7) Ok(()) Some(1) Some(4) Some(2) Some(0) 4021 [1, 2, 0, 4, 1] false");
        assert_eq!(over(&[250, 6]), "[249, 5] [250, 6] None Err(\"250!\") Some(1) Some(250) None None 6250 [250, 6, 250, 6, 250] true");
    }
    #[test] fn made_in_a_closure() { assert_eq!(made_once("y"), (258, 2, true)); }
    #[cfg(unix)] #[test] fn fields_of_others() { assert_eq!(ran(), ("hi!".into(), true, 7)); }
    #[test] fn changed_by_compiled_code() { assert_eq!(halves(&b"ab\nabc\n\nabcd"[..]).unwrap(), (13, true, 1)); assert_eq!(halves(std::io::Cursor::new("ab")).unwrap(), (3, false, 0)); }
    #[test] fn what_is_read_is_gone() { assert_eq!(Plain.all(&b"ab cd\nef"[..]), (b'a', "cd\n".into())); assert_eq!(Plain.all(std::io::Cursor::new("x y")), (b'x', "y".into())); }
    #[test] fn what_was_there() { let s = std::time::Duration::from_secs; let mut t = Times::default(); assert_eq!([t.insert("a", s(1)), t.insert('b', s(2)), t.insert("a", s(3)), t.insert("a", s(4))], [None, None, Some(s(1)), Some(s(3))]); }
    #[test] fn iterators_compared() { assert!(same_bytes("a\\\nb", "ab")); assert!(!same_bytes("ab", "b")); }
}
