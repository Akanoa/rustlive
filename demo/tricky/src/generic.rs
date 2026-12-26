//! Generic functions and methods of generic types: what `T` is, only the compiled code knows.
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::{Debug, Display};
#[derive(Debug, Clone, PartialEq)] pub struct Alias<'s> { name: &'s str, to: u32 }
pub trait Keyed<'s> { fn key(&self) -> &'s str; fn weight(&self) -> u32 { 1 } }
impl<'s> Keyed<'s> for Alias<'s> { fn key(&self) -> &'s str { self.name } }
pub struct Hidden(std::cell::Cell<u32>);
impl Keyed<'static> for Hidden { fn key(&self) -> &'static str { "hidden" } fn weight(&self) -> u32 { self.0.get() } }
#[derive(Debug)] pub struct Table<'s, V: Keyed<'s>> { map: BTreeMap<&'s str, V>, last: Option<V>, all: Vec<V>, tag: PhantomTag<'s>, count: usize }
#[derive(Debug, Default, Clone, Copy)] pub struct PhantomTag<'s>(std::marker::PhantomData<&'s str>);
impl<'s, V: Keyed<'s>> Table<'s, V> {
    fn new() -> Self { Table { map: BTreeMap::new(), last: None, all: vec![], tag: PhantomTag::default(), count: 0 } }
    fn add(&mut self, v: V) -> usize { self.count += 1; self.map.insert(v.key(), v); self.count }
    fn push(&mut self, v: V) { self.all.push(v); }
    fn keep(&mut self, v: V) -> Option<V> { let old = self.last.take(); self.last = Some(v); old }
    fn get(&self, k: &str) -> Option<&V> { self.map.get(k) }
    fn len(&self) -> usize { self.map.len() + self.all.len() }
    fn keys(&self) -> String { let mut s = String::new(); for (k, v) in &self.map { s.push_str(k); s += &v.weight().to_string(); } s }
    fn sum(&self) -> u32 { self.all.iter().map(|v| v.weight()).sum() }
    fn first(&self) -> Result<&V, String> { match self.all.first() { Some(v) => Ok(v), None => Err(format!("none of {}", self.count)) } }
}
#[derive(Debug, Clone, PartialEq)] pub enum Tree<T, const N: usize> { Leaf(T), Node { l: Vec<Tree<T, N>>, pad: [u8; N] } }
impl<T: Clone + PartialEq, const N: usize> Tree<T, N> {
    fn deep(&self) -> usize { match self { Tree::Leaf(_) => 1, Tree::Node { l, .. } => 1 + l.iter().map(|x| x.deep()).max().unwrap_or(0) } }
    fn has(&self, x: &T) -> bool { match self { Tree::Leaf(y) => x == y, Tree::Node { l, .. } => l.iter().any(|t| t.has(x)) } }
    fn grow(&mut self, t: Tree<T, N>) { if let Tree::Node { l, pad } = self { l.push(t); pad[0] += 1; } }
}
fn message(m: impl Into<String>) -> String { let mut m: String = m.into(); m.push('!'); m }
fn show<T: Debug + ?Sized, U: Display>(t: &T, u: U) -> String { format!("{t:?} {u}") }
fn pick<T>(l: Vec<T>, n: usize) -> Option<T> { l.into_iter().nth(n) }
fn same<T: PartialEq>(a: &T, b: &T) -> bool { a == b }
fn both<A: Clone, B: Clone>(p: &(A, B)) -> (B, A) { (p.1.clone(), p.0.clone()) }
fn swap<T>(a: &mut T, b: &mut T) { std::mem::swap(a, b) }
fn put<T>(l: &mut Vec<T>, x: T) -> usize { l.push(x); l.len() }
fn longest<'a, T: AsRef<str>>(l: &'a [T]) -> &'a T { let mut m = &l[0]; for x in l { if x.as_ref().len() > m.as_ref().len() { m = x; } } m }
fn made<T: Default>() -> T { T::default() }
fn count<K: Eq + std::hash::Hash + Ord + Clone, V>(m: &HashMap<K, V>) -> usize { m.len() }
pub fn tables(s: &str) -> String {
    let own = s.to_string();
    let mut t = Table::new();
    let a = t.add(Alias { name: &own, to: 1 }) + t.add(Alias { name: "b", to: 2 }) + t.add(Alias { name: "b", to: 3 });
    let none = t.first().unwrap_err();
    t.push(Alias { name: "c", to: 4 });
    let old = t.keep(Alias { name: "d", to: 5 }).is_none(); let old2 = t.keep(Alias { name: "e", to: 6 });
    let mut h: Table<Hidden> = Table::new();
    h.add(Hidden(std::cell::Cell::new(5))); h.push(Hidden(std::cell::Cell::new(6))); h.push(Hidden(std::cell::Cell::new(7)));
    format!("{a} {:?} {:?} {} {} {none} {:?} {old} {old2:?} {} {} {} {}", t.get(&own), t.get("b").map(|x| x.to), t.len(), t.keys(), t.first(), h.keys(), h.sum(), h.len(), h.get("hidden").unwrap().weight())
}
fn inside<T: PartialOrd + Display>(r: &std::ops::Range<T>, i: std::ops::RangeInclusive<T>, x: T) -> String { format!("{} {} {}..{}", r.contains(&x), i.contains(&x), r.start, i.end()) }
pub fn ranges() -> String { inside(&(1..4), 1..=4, 4) + &inside(&('a'..'c'), 'b'..='c', 'a') + &inside(&(1.0..2.5), 0.5..=1.0, 1.0) }
/// The values do the work, and only rustc knows what they are: `S` can be `&mut &mut Names`.
pub trait Sink { type Error: Display; fn begin(&mut self, n: usize) -> Result<bool, Self::Error>; fn line(&mut self, s: &str) -> Result<(), Self::Error>; fn done(&self) -> String; }
impl<'a, S: Sink> Sink for &'a mut S { type Error = S::Error; fn begin(&mut self, n: usize) -> Result<bool, S::Error> { (**self).begin(n) } fn line(&mut self, s: &str) -> Result<(), S::Error> { (**self).line(s) } fn done(&self) -> String { (**self).done() } }
#[derive(Default)] pub struct Names { l: Vec<String>, more: Option<Box<u32>> }
impl Sink for Names { type Error = String; fn begin(&mut self, n: usize) -> Result<bool, String> { self.l.push(format!("begin {n}")); Ok(n > 0) } fn line(&mut self, s: &str) -> Result<(), String> { if s == "bad" { return Err("no".into()); } self.l.push(s.to_uppercase()); Ok(()) } fn done(&self) -> String { self.l.join(",") + &self.more.as_ref().map_or(0, |f| **f).to_string() } }
pub struct Core<'s, S, W> { sink: S, out: W, text: &'s str, seen: HashMap<String, usize, std::hash::BuildHasherDefault<std::collections::hash_map::DefaultHasher>> }
impl<'s, S: Sink, W: std::io::Write> Core<'s, S, W> {
    fn new(text: &'s str, sink: S, out: W) -> Core<'s, S, W> { Core { sink, out, text, seen: Default::default() } }
    fn begin(&mut self) -> Result<bool, S::Error> { self.sink.begin(self.text.len()) }
    fn run(&mut self) -> Result<usize, S::Error> {
        if !self.begin()? { return Ok(0); }
        for l in self.text.lines() { self.one(l)?; }
        Ok(self.seen.len())
    }
    fn one(&mut self, l: &str) -> Result<(), S::Error> { *self.seen.entry(l.to_string()).or_insert(0) += 1; self.sink.line(l)?; self.out.write_all(l.as_bytes()).unwrap(); let _ = self.out.flush(); Ok(()) }
    fn finish(self) -> (S, W) { (self.sink, self.out) }
}
pub fn sinks() -> String {
    let mut n = Names::default(); n.more = Some(Box::new(7));
    let mut out = vec![];
    let a = Core::new("x\ny\nx", &mut n, &mut out).run();
    let b = { let mut m = &mut n; Core::new("z\nbad\nq", &mut m, std::io::sink()).run() };
    let mut c = Core::new("", Names::default(), Vec::new()); let d = c.run(); let (s, w) = c.finish();
    format!("{a:?} {b:?} {d:?} {} {} {} {}", n.done(), String::from_utf8(out).unwrap(), s.done(), w.len())
}
pub fn trees() -> String {
    let mut t: Tree<String, 3> = Tree::Node { l: vec![], pad: [0; 3] };
    t.grow(Tree::Leaf("x".into())); t.grow(Tree::Node { l: vec![Tree::Leaf("y".to_string())], pad: [9; 3] });
    let mut n: Tree<(u8, char), 1> = Tree::Node { l: vec![Tree::Leaf((1, 'a'))], pad: [0] }; n.grow(Tree::Leaf((2, 'b')));
    format!("{} {} {} {t:?} {} {} {n:?}", t.deep(), t.has(&"y".to_string()), t.has(&"z".to_string()), n.has(&(2, 'b')), n.has(&(2, 'c')))
}
pub fn small() -> String {
    let (mut a, mut b) = (vec![1u8], vec![2, 3]); swap(&mut a, &mut b);
    let (mut c, mut d) = (Alias { name: "c", to: 1 }, Alias { name: "d", to: 2 }); swap(&mut c, &mut d);
    let mut l = vec![Hidden(std::cell::Cell::new(1))]; let n = put(&mut l, Hidden(std::cell::Cell::new(2)));
    let mut m = HashMap::new(); m.insert("k", 1); m.insert("l", 2);
    format!("{} {} {} {} {:?} {:?} {} {} {:?} {a:?} {b:?} {c:?} {d:?} {n} {} {} {} {} {}", message("a"), message(String::from("b")), message(Cow::from("c")), show("str", 1.5) + &show(&[1, 2][..], 'c') + &show(&Some(c.clone()), "x"),
        pick(vec!["a", "b"], 1), pick(vec![Alias { name: "z", to: 9 }], 0), same(&1, &1), same(&vec![Some("a")], &vec![None]), both(&(1u8, String::from("s"))), l[1].0.get(), longest(&["a", "ccc", "bb"]), longest(&vec![String::from("only")]), made::<u32>(), count(&m))
}
// ---- `impl Trait` is a type parameter without a name ----
use std::io::{BufRead, BufReader, Read, Write};
#[derive(Clone, Debug)]
pub struct Options<'a> { width: usize, before: &'a str }
impl From<usize> for Options<'_> { fn from(width: usize) -> Self { Options { width, before: "" } } }
impl<'a> From<&Options<'a>> for Options<'a> { fn from(o: &Options<'a>) -> Self { o.clone() } }
fn table(out: &mut impl Write, rows: &[(&str, u32)]) -> std::io::Result<()> { for (n, v) in rows { writeln!(out, "{n:>3}|{v}")?; } write!(out, "{} rows", rows.len()) }
fn lines(from: impl Read, out: &mut impl Write) -> std::io::Result<usize> { let mut n = 0; for l in BufReader::new(from).lines() { let l = l?; n += l.len(); writeln!(out, "> {l}")?; } out.flush()?; Ok(n) }
fn cut<'a, O>(s: &str, o: O) -> String where O: Into<Options<'a>> { let o: Options = o.into(); format!("{}{}", o.before, &s[..o.width.min(s.len())]) }
fn pairs<K: AsRef<str>, V: AsRef<str>>(l: &mut Vec<String>, k: K, v: V) { l.push(format!("{}={}", k.as_ref(), v.as_ref())); }
fn is_it(p: &std::path::Path) -> bool { p.file_name().is_some_and(|n| n == "it") || p.extension() == Some("rs".as_ref()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_tables() { assert_eq!(tables("own"), "6 Some(Alias { name: \"own\", to: 1 }) Some(3) 3 b1own1 none of 3 Ok(Alias { name: \"c\", to: 4 }) true Some(Alias { name: \"d\", to: 5 }) hidden5 13 3 5"); }
    #[test] fn t_trees() { assert_eq!(trees(), "3 true false Node { l: [Leaf(\"x\"), Node { l: [Leaf(\"y\")], pad: [9, 9, 9] }], pad: [2, 0, 0] } true false Node { l: [Leaf((1, 'a')), Leaf((2, 'b'))], pad: [1] }"); }
    #[test] fn t_ranges() { assert_eq!(ranges(), "false true 1..4true false a..ctrue true 1..1"); }
    #[test] fn t_sinks() { assert_eq!(sinks(), "Ok(2) Err(\"no\") Ok(0) begin 5,X,Y,X,begin 7,Z7 xyx begin 00 0"); }
    #[test] fn t_small() { assert_eq!(small(), "a! b! c! \"str\" 1.5[1, 2] cSome(Alias { name: \"d\", to: 2 }) x Some(\"b\") Some(Alias { name: \"z\", to: 9 }) true false (\"s\", 1) [2, 3] [1] Alias { name: \"d\", to: 2 } Alias { name: \"c\", to: 1 } 2 2 ccc only 0 2"); }
    #[test] fn a_type_without_a_name() {
        let mut v = Vec::new(); table(&mut v, &[("a", 1), ("bc", 20)]).unwrap(); assert_eq!(String::from_utf8(v).unwrap(), "  a|1\n bc|20\n2 rows");
        let mut c = std::io::Cursor::new(Vec::new()); table(&mut c, &[]).unwrap(); assert_eq!(c.into_inner(), b"0 rows");
        let mut v = std::io::BufWriter::new(Vec::new()); assert_eq!(lines(&b"one\ntwo"[..], &mut v).unwrap(), 6); assert_eq!(v.into_inner().unwrap(), b"> one\n> two\n");
        assert_eq!(lines(std::io::Cursor::new("x"), &mut std::io::sink()).unwrap(), 1);
    }
    #[test] fn options_of_somebody() { let s = String::from("> "); let o = Options { width: 2, before: &s }; assert_eq!((cut("abc", 1), cut("abc", &o), cut("abc", o)), ("a".into(), "> ab".into(), "> ab".into())); }
    #[test] fn a_parameter_called_v() { let mut l = vec![]; pairs(&mut l, "a", String::from("b")); pairs(&mut l, String::from("c"), "d"); assert_eq!(l, ["a=b", "c=d"]); }
    #[test] fn a_path_and_a_text() { assert!(is_it("a/it".as_ref()) && is_it("b.rs".as_ref()) && !is_it("c/d.r".as_ref())); }
}
