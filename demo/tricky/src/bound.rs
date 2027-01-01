//! What a generic function does with its types, and nobody but its caller knows them.
use std::collections::BTreeMap;
use std::fmt::{self, Display, Write};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Add, Sub};
use std::str::FromStr;

pub trait Unit { const NAME: &'static str; const MOST: u32; type Word: Copy + Into<u64>; fn least() -> u32; fn one() -> Self where Self: Sized;
    fn all() -> Vec<u32> { (Self::least()..Self::MOST + 1).collect() }
    fn last() -> u32 { Self::all().into_iter().last().unwrap_or(0) }
    fn title(&self) -> String { format!("{} to {} {}", Self::least(), Self::last(), Self::NAME) }
}
#[derive(Debug, PartialEq, Clone, Copy, Default)] pub struct Hour(pub u32);
#[derive(Debug, PartialEq, Clone, Copy, Default)] pub struct Day(pub u32);
impl Unit for Hour { const NAME: &'static str = "hours"; const MOST: u32 = 3; type Word = u8; fn least() -> u32 { 0 } fn one() -> Hour { Hour(1) } }
impl Unit for Day { const NAME: &'static str = "days"; const MOST: u32 = 5; type Word = u16; fn least() -> u32 { 1 } fn one() -> Day { Day(1) } fn last() -> u32 { 28 } }
impl FromStr for Hour { type Err = String; fn from_str(s: &str) -> Result<Hour, String> { s.trim_end_matches('h').parse().map(Hour).map_err(|e: std::num::ParseIntError| e.to_string()) } }
impl FromStr for Day { type Err = u8; fn from_str(s: &str) -> Result<Day, u8> { s.trim_end_matches('d').parse().map(Day).map_err(|_| 7) } }
impl From<Hour> for u32 { fn from(h: Hour) -> u32 { h.0 * 3600 } }

pub fn both<A: Default, B: Default>() -> (B, A) { (B::default(), A::default()) }
pub fn read<A: FromStr, B: FromStr>(s: &str, t: &str) -> (Option<A>, Option<B>) { let b = t.parse::<B>().ok(); (s.parse().ok(), b) }
pub fn mean<U: Unit>() -> String { format!("{} {} {}", U::NAME, U::MOST, U::least()) }
pub fn wide<U: Unit>(w: U::Word) -> u64 { let n: u64 = w.into(); n * U::MOST as u64 }
pub fn turned<A, B: From<A>>(l: Vec<A>) -> Vec<B> { l.into_iter().map(|a| a.into()).collect() }
pub fn total<S: std::iter::Sum<u32>>(l: &[u32]) -> S { l.iter().map(|n| n + 1).sum() }
pub fn gathered<B: FromIterator<char>>(s: &str) -> B { s.chars().filter(|c| c.is_alphabetic()).collect() }
pub fn apart<T: Copy + Sub<Output = T> + Add<Output = T>>(a: T, b: T) -> (T, T) { (a - b, a + b) }

pub fn each<F: FnMut(&str) -> usize>(l: &[&str], mut f: F) -> Vec<usize> { let mut out = vec![]; for s in l { out.push(f(s)); } out }
pub fn once<F>(f: F) -> String where F: FnOnce(u8, &str) -> String { let s = f(3, "x"); s + "!" }
pub fn either(f: impl Fn(i32) -> i32, g: &dyn Fn(i32) -> i32, n: i32) -> i32 { if n > 2 { f(n) } else { g(n) } }
pub struct Rule<F> { pub name: String, pub test: F }
impl<F: Fn(u32) -> bool> Rule<F> { pub fn new(name: &str, test: F) -> Rule<F> { Rule { name: name.to_string(), test } } pub fn says(&self, n: u32) -> String { if (self.test)(n) { format!("{n} is {}", self.name) } else { format!("{n} is not {}", self.name) } } }

pub fn longest<I: Iterator<Item = String>>(l: I) -> Option<String> { let mut best: Option<String> = None; for s in l { if best.as_ref().map_or(true, |b| b.len() < s.len()) { best = Some(s); } } best }
pub fn joined<I>(l: I, by: &str) -> String where I: IntoIterator, I::Item: AsRef<str> { let mut out = String::new(); for (i, s) in l.into_iter().enumerate() { if i > 0 { out.push_str(by); } out.push_str(s.as_ref()); } out }
pub struct Words<I: Iterator<Item = char>> { of: std::iter::Peekable<I>, seen: usize }
impl<I: Iterator<Item = char>> Words<I> {
    pub fn new(i: I) -> Self { Words { of: i.peekable(), seen: 0 } }
    pub fn word(&mut self) -> Option<String> { while self.of.peek().map_or(false, |c| *c == ' ') { self.of.next(); } let mut out = String::new(); while let Some(c) = self.of.peek().copied() { if c == ' ' { break; } out.push(c); self.of.next(); self.seen += 1; } if out.is_empty() { None } else { Some(out) } }
    pub fn few(&mut self, n: usize) -> String { self.of.by_ref().take(n).collect() }
}
impl<I: Iterator<Item = char>> Iterator for Words<I> { type Item = String; fn next(&mut self) -> Option<String> { self.word() } }

pub struct Name(pub String);
impl Hash for Name { fn hash<H: Hasher>(&self, h: &mut H) { self.0.to_lowercase().hash(h); h.write_u8(9); } }
fn number<T: Hash>(t: &T) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

pub fn told(out: &mut dyn Write, n: i32) -> fmt::Result { out.write_str("n is ")?; write!(out, "{n}")?; if n > 9 { out.write_char('!')?; } Ok(()) }
pub fn twice(out: &mut dyn Write, n: i32) -> fmt::Result { told(out, n)?; told(out, n + 1) }
pub struct Pen<'a> { to: &'a mut dyn Write, deep: usize }
impl<'a> Pen<'a> { pub fn new(to: &'a mut dyn Write) -> Pen<'a> { Pen { to, deep: 1 } } pub fn line(&mut self, s: &str) -> fmt::Result { for _ in 0..self.deep { self.to.write_char(' ')?; } writeln!(self.to, "{s}")?; self.deep += 1; Ok(()) } }
pub fn add_to(f: &mut dyn FnMut(i32), n: i32) { for i in 0..n { f(i); } }
pub fn first_two(l: &mut dyn Iterator<Item = u32>) -> u32 { l.next().unwrap_or(0) * 10 + l.next().unwrap_or(0) }

pub struct Table<K = u8, V = String> { l: Vec<(K, V)>, _of: PhantomData<fn() -> K> }
impl<K: Ord + Clone, V: Clone> Table<K, V> {
    pub fn new() -> Self { Table { l: Vec::new(), _of: PhantomData } }
    pub fn with<Q: Into<V>>(mut self, k: K, v: Q) -> Self { self.l.push((k, v.into())); self }
    pub fn tree(&self) -> BTreeMap<K, V> { self.l.iter().cloned().collect() }
    pub fn mapped<U, F: Fn(&V) -> U>(&self, f: F) -> Table<K, U> { Table { l: self.l.iter().map(|(k, v)| (k.clone(), f(v))).collect(), _of: PhantomData } }
}
pub trait Shape { type Item; fn many(&self) -> Vec<Self::Item>; }
impl Shape for Hour { type Item = char; fn many(&self) -> Vec<char> { vec!['h'; self.0 as usize] } }
pub struct Wrap<Item, S>(pub S, pub Item);
impl<Item: Clone, S: Shape<Item = Item>> Wrap<Item, S> { pub fn more<T: From<u8>>(&self, n: u8) -> (Vec<Item>, T) { let mut l = self.0.many(); l.push(self.1.clone()); (l, T::from(n)) } }
pub fn shown<T: ?Sized + Display>(t: &T) -> String { format!("<{t}>") }
pub fn length<T: AsRef<[u8]>>(t: T) -> usize { let b = t.as_ref(); b.len() + b.iter().filter(|b| **b == b'a').count() }
pub trait Tally { fn add(&mut self, n: u32) -> u32; fn two(&mut self, n: u32) -> u32 { self.add(n); self.add(n + 1) } }
impl Tally for Vec<u32> { fn add(&mut self, n: u32) -> u32 { self.push(n); self.len() as u32 } }
impl Tally for u32 { fn add(&mut self, n: u32) -> u32 { *self += n; *self } }
impl<T: Tally + ?Sized> Tally for &mut T { fn add(&mut self, n: u32) -> u32 { (**self).add(n) * 2 } }
pub fn tally<T: Tally>(mut t: T, n: u32) -> u32 { t.add(n) + t.two(n) }
pub fn tallies() -> (u32, u32, u32, Vec<u32>, u32) { let (mut l, mut k) = (vec![9], 5); let a = tally(&mut l, 1); let b = tally(&mut k, 1); let c = tally(&mut &mut l, 3); Tally::two(&mut k, 1); (a, b, c, l, k) }
pub fn sorted<K: Ord + Clone, T>(l: &[T], key: impl Fn(&T) -> K) -> Vec<K> { fn take<T, K>(l: &[T], f: &dyn Fn(&T) -> K) -> Vec<K> { l.iter().map(f).collect() } let mut out = take(l, &key); out.sort(); out }
pub fn has(l: &[u32], f: impl Fn(u32) -> bool) -> bool { fn go(l: &[u32], f: &impl Fn(u32) -> bool) -> bool { match l { [] => false, [a, rest @ ..] => f(*a) || go(rest, f) } } go(l, &f) }
pub struct Grid<const W: usize, T>(pub Vec<T>);
impl<const W: usize, T: Copy + Default> Grid<W, T> { pub fn row(&self, y: usize) -> [T; W] { let mut out = [T::default(); W]; for x in 0..W { out[x] = self.0.get(y * W + x).copied().unwrap_or_default(); } out } pub fn high(&self) -> usize { self.0.len().div_ceil(W) } }
pub struct V { pub n: Vec<i32>, pub at: i32 }
impl std::ops::Index<i32> for V { type Output = i32; fn index(&self, i: i32) -> &i32 { &self.n[(i + self.at) as usize] } }
pub fn at<F: Fn(i32) -> i32>(v: &mut V, f: F) -> i32 { v.at += 1; f(v[0]) + v[1] }
pub struct Spot<'a, I: ?Sized> { of: &'a I, at: usize }
impl<I: ?Sized + std::ops::Index<usize>> PartialEq for Spot<'_, I> where I::Output: PartialEq { fn eq(&self, o: &Self) -> bool { self.of[self.at] == o.of[o.at] } }
pub fn spots<I: ?Sized + std::ops::Index<usize>>(l: &I, n: std::ops::Range<usize>) -> Vec<Spot<'_, I>> { n.map(|at| Spot { of: l, at }).collect() }
pub fn alike<A: ?Sized + std::ops::Index<usize>, B: ?Sized + std::ops::Index<usize>>(a: &A, r: &mut std::ops::Range<usize>, b: &B) -> usize where B::Output: PartialEq<A::Output> { let mut n = 0; while r.start < r.end && b[r.start] == a[r.start] { n += 1; r.start += 1; } n }
pub fn twins<I: ?Sized + std::ops::Index<usize>>(l: &I, k: &I, n: usize) -> (usize, usize) where I::Output: PartialEq { let (a, b) = (spots(l, 0..n), spots(k, 0..n)); let mut r = 0..n; let x = alike(&a, &mut r, &b); (x + alike(&a[..], &mut (0..1), &b[..]), r.start) }
pub struct Items<T, U> { of: T, seen: Vec<U> }
impl<T: AsRef<[U]>, U: Clone> Items<T, U> { pub fn head(&self) -> &[U] { let (a, _) = (&self.of.as_ref()[..1], 0); a } }
pub struct Marked<'a, T: PartialEq> { all: &'a [Mark<T>], again: usize }
#[derive(PartialEq, Debug)] pub struct Mark<T: PartialEq>(T, std::cell::Cell<u32>);
/// The marks are looked at through the slice as well as through the list.
pub fn marks<T: PartialEq + Clone>(l: &[T]) -> (usize, u32) { let v: Vec<Mark<T>> = l.iter().map(|x| Mark(x.clone(), Default::default())).collect(); let m = Marked { all: &v, again: 0 }; let m = again(m, &v); (m.again, m.all.iter().map(|m| m.1.get()).sum()) }
fn again<'a, T: PartialEq>(mut m: Marked<'a, T>, l: &Vec<Mark<T>>) -> Marked<'a, T> { for x in l { x.1.set(x.1.get() + 1); } m.again = l.iter().filter(|x| m.all[0].0 == x.0).count(); m }
#[derive(Default)] pub struct Told { n: usize, last: String }
impl Told { pub fn one(&mut self, f: impl FnOnce() -> String) -> &str { self.n += 1; self.last = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())); &self.last } }
pub fn thrice<X: Into<i64>>(x: X) -> i64 { let n: i64 = x.into(); if n > 9 { panic!("{n} is too much") } n * 3 }
#[derive(Debug)] pub enum Tree { Leaf(i32), Many(Vec<Tree>), Not(Box<Tree>) }
pub struct Under<'a>(Vec<&'a Tree>);
impl<'a> Iterator for Under<'a> { type Item = &'a Tree; fn next(&mut self) -> Option<&'a Tree> { self.0.pop() } }
impl Tree {
    pub fn under(&self) -> Under<'_> { Under(match self { Tree::Leaf(_) => vec![], Tree::Many(l) => l.iter().rev().collect(), Tree::Not(t) => vec![t.as_ref()] }) }
    pub fn any_of(&self, like: impl Fn(&Tree) -> bool) -> bool {
        fn go(t: &Tree, like: &dyn Fn(&Tree) -> bool) -> bool { if like(t) { return true; } t.under().any(|c| go(c, like)) }
        go(self, &like)
    }
}
pub trait Voice { fn say(&self, n: usize) -> String; fn learn(&mut self, _: &str) {} }
impl<F: Fn(usize) -> String> Voice for F { fn say(&self, n: usize) -> String { self(n) } }
pub struct Bird(pub String);
impl Voice for Bird { fn say(&self, n: usize) -> String { self.0.repeat(n) } fn learn(&mut self, s: &str) { self.0 += s; } }
#[derive(Default)] pub struct Choir { all: Vec<(String, Box<dyn Voice>)>, shared: Vec<std::rc::Rc<dyn Voice>> }
fn taught(v: &mut dyn Voice, s: &str) -> String { v.learn(s); v.say(1) }
fn heard(v: &dyn Voice, n: usize) -> String { let mut s = v.say(n); s.push('.'); s }
impl Choir {
    pub fn add<V: Voice + 'static>(&mut self, name: impl Into<String>, mut v: V) -> &mut Self { let first = heard(&v, 1); let now = taught(&mut v, "!"); self.all.push((format!("{} {first} {now}", name.into()), Box::new(v))); self }
    pub fn share<V: Voice + 'static>(&mut self, v: std::rc::Rc<V>) -> usize { self.shared.push(v); self.shared.len() }
    pub fn sing(&self) -> String { self.all.iter().map(|(n, v)| format!("{n}: {}", v.say(2))).chain(self.shared.iter().map(|v| heard(&**v, 3))).collect::<Vec<_>>().join(", ") }
}
pub fn safely<T, F: FnMut(&T, &T) -> std::cmp::Ordering>(l: &mut [T], f: F) -> bool { std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| l.sort_by(f))).is_ok() }
pub fn chosen<'a, T, O>(l: &'a [T], f: impl Fn(&'a T) -> Option<O>, or: impl FnOnce() -> O) -> O { l.iter().find_map(f).unwrap_or_else(or) }
pub struct Named { pub name: &'static str, run: std::sync::Arc<dyn Fn(&[i64]) -> Result<i64, String> + Send + Sync> }
pub trait Works<A>: Send + Sync + 'static { fn work(&self, a: &[i64]) -> Result<i64, String>; }
impl<F: Fn(i64) -> R + Send + Sync + 'static, R: Into<i64>> Works<(i64,)> for F { fn work(&self, a: &[i64]) -> Result<i64, String> { if let [a] = a { Ok(self(*a).into()) } else { Err(format!("1, not {}", a.len())) } } }
impl<F: Fn(i64, i64) -> R + Send + Sync + 'static, R: Into<i64>> Works<(i64, i64)> for F { fn work(&self, a: &[i64]) -> Result<i64, String> { if let [a, b] = a { Ok(self(*a, *b).into()) } else { Err(format!("2, not {}", a.len())) } } }
impl Named { pub fn new<F: Works<A>, A>(name: &'static str, f: F) -> Named { Named { name, run: std::sync::Arc::new(move |a| f.work(a)) } } pub fn run(&self, a: &[i64]) -> String { match (self.run)(a) { Ok(n) => format!("{}: {n}", self.name), Err(e) => format!("{}: {e}", self.name) } } }
fn twofold(n: i64) -> i64 { n * 2 }
fn sooner(a: i64, b: i64) -> bool { a < b }
pub fn all_named() -> Vec<Named> { vec![Named::new("twofold", twofold), Named::new("sooner", sooner)] }
use std::borrow::Borrow;
pub struct Mix<'a> { key: &'a [u8], at: usize }
impl<'a> Mix<'a> {
    pub fn new<K: AsRef<[u8]> + ?Sized>(key: &'a K) -> Mix<'a> { Mix { key: key.as_ref(), at: 0 } }
    pub fn mixed<'b, D>(&'b mut self, data: D) -> impl Iterator<Item = u8> + 'b where D: IntoIterator + 'b, D::Item: Borrow<u8>, D::IntoIter: 'b { data.into_iter().map(move |d| { let k = self.key[self.at % self.key.len()]; self.at += 1; d.borrow() ^ k }) }
}
impl Mix<'_> { pub fn plain(&mut self, data: Vec<u8>) -> impl Iterator<Item = u8> + '_ { data.into_iter().map(move |d| { let k = self.key[self.at % self.key.len()]; self.at += 1; d ^ k }) } }
impl Mix<'_> { pub fn steps(&mut self, by: usize) -> Box<dyn FnMut() -> usize + '_> { Box::new(move || { self.at += by; self.at }) } }
pub trait Input { fn edge(&self, i: usize) -> bool; fn size(&self) -> usize; }
impl Input for str { fn edge(&self, i: usize) -> bool { self.is_char_boundary(i) } fn size(&self) -> usize { self.len() } }
impl Input for [u8] { fn edge(&self, i: usize) -> bool { self.get(i).map_or(true, |b| b & 0xC0 != 0x80) } fn size(&self) -> usize { self.len() } }
fn long_at<S: Input + ?Sized>(s: &S, i: usize) -> usize { (i + 1..=s.size()).find(|&k| s.edge(k)).map_or(1, |k| k - i) }
pub fn before<S: Input + ?Sized>(s: &S, i: usize) -> usize { (i.saturating_sub(4)..i).rfind(|&p| s.edge(p)).filter(|&p| p + long_at(s, p) == i).unwrap_or(i - 1) }
type Text = std::borrow::Cow<'static, str>;
pub struct Pages { pub ends: Vec<Text>, pub all: std::collections::HashMap<String, bool>, by: std::collections::HashMap<Text, Named>, first: Option<Text> }
impl Pages {
    pub fn new() -> Pages { let mut p = Pages { ends: vec![".html".into()], all: Default::default(), by: Default::default(), first: None }; for n in ["a.html", "b.txt"] { p.all.insert(n.into(), false); } p.by.insert("two".into(), Named::new("two", twofold)); p.mark(); p }
    fn mark(&mut self) { for (n, on) in self.all.iter_mut() { *on = self.ends.iter().any(|e| n.ends_with(e.as_ref())); } }
    pub fn ending(&mut self, l: impl IntoIterator<Item = impl Into<Text>>) { self.ends = l.into_iter().map(Into::into).collect(); self.mark(); }
    pub fn ending_in(&mut self, l: Vec<&'static str>) { self.ends = l.into_iter().map(Into::into).collect(); self.mark(); }
    pub fn ending_with(&mut self, l: Vec<String>) { self.ends = l.into_iter().map(Into::into).collect(); self.mark(); }
    pub fn start(&mut self, s: impl Into<Text>) -> Result<(), String> { if self.first.is_some() { return Err("again".into()); } self.first = Some(s.into()); Ok(()) }
    pub fn add<F: Works<A>, A>(&mut self, name: impl Into<Text>, f: F) { self.by.insert(name.into(), Named::new("added", f)); }
    pub fn shown(&self) -> String { let mut l: Vec<_> = self.all.iter().filter(|x| *x.1).map(|x| x.0.as_str()).collect(); l.sort(); let mut k: Vec<_> = self.by.iter().map(|(k, f)| format!("{k}={}", f.run(&[1]))).collect(); k.sort(); format!("{} {:?} {}", l.join(","), self.first, k.join(" ")) }
}
fn padded(f: &mut fmt::Formatter<'_>, show: impl FnOnce(&mut fmt::Formatter<'_>) -> fmt::Result, len: impl FnOnce() -> usize) -> fmt::Result { let min = match f.width() { Some(n) => n, None => return show(f) }; let n = len(); if n >= min { return show(f); } show(f)?; for _ in n..min { f.write_char('.')?; } Ok(()) }
pub struct Short(pub u32, pub u32);
impl Display for Short { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { padded(f, |f| { write!(f, "{}", self.0)?; if self.1 > 0 { write!(f, "-{}", self.1)?; } Ok(()) }, || self.0.to_string().len() + if self.1 > 0 { 1 + self.1.to_string().len() } else { 0 }) } }
pub struct Scene<'a> { words: &'a [String], at: usize }
pub trait Acts { fn act<'s: 'a, 'a>(&'s self, on: &mut Scene<'a>, with: &'a str) -> Option<&'a str>; }
impl<F: for<'s, 'a> Fn(&'s mut Scene<'a>, &'a str) -> Option<&'a str>> Acts for F { fn act<'s: 'a, 'a>(&'s self, on: &mut Scene<'a>, with: &'a str) -> Option<&'a str> { on.at += 1; (*self)(on, with) } }
fn longer_word<'a>(s: &mut Scene<'a>, w: &'a str) -> Option<&'a str> { let l = s.words.iter().find(|x| x.len() > w.len())?; s.at += 10; Some(l) }
fn no_word<'a>(s: &mut Scene<'a>, w: &'a str) -> Option<&'a str> { if s.at > 1 { None } else { Some(w) } }
pub fn acted(all: &[Box<dyn Acts>], words: &[String], w: &str) -> (Vec<Option<String>>, usize) { let mut s = Scene { words, at: 0 }; let l = all.iter().map(|a| a.act(&mut s, w).map(String::from)).collect(); (l, s.at) }
pub struct Code(pub Vec<u8>);
fn sized<T: std::fmt::Display>(n: usize, t: &T) -> usize { n + t.to_string().len() }
fn given<T: std::fmt::Display>(f: impl FnOnce(usize, &T) -> usize, t: &T) -> usize { f(3, t) * 10 }
pub fn given_name<T: std::fmt::Display>(t: &T) -> usize { given(sized, t) }
#[derive(Debug, PartialEq, Clone)] pub struct Amount { whole: u64, half: bool }
impl From<u64> for Amount { fn from(whole: u64) -> Self { Amount { whole, half: false } } }
#[derive(Debug, PartialEq)] pub struct Power { of: String, by: Amount }
impl Power { pub fn new(of: &str, by: impl Into<Amount>) -> Self { Power { of: of.into(), by: by.into() } } }
pub fn powers(l: std::collections::BTreeMap<String, Amount>) -> Vec<Power> { l.into_iter().map(|(k, a)| Power::new(&k, a)).collect() }
pub fn first_power(k: &str) -> Power { Power::new(k, 1) }
/// Comparing one of these asks for the order of its parts, which is not that of the variants.
#[derive(Clone, Debug)] pub enum Count { Few(u8), Many(Vec<u8>) }
impl Count { fn len(&self) -> usize { match self { Count::Few(n) => *n as usize, Count::Many(l) => l.len() } } pub fn over(&self, o: &Count) -> bool { if self < o { return false; } !(self == o) } }
impl PartialEq for Count { fn eq(&self, o: &Count) -> bool { self.len() == o.len() } }
impl Eq for Count {} impl Ord for Count { fn cmp(&self, o: &Count) -> std::cmp::Ordering { self.len().cmp(&o.len()) } }
impl PartialOrd for Count { fn partial_cmp(&self, o: &Count) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
#[derive(Clone, Debug)] pub struct Share(Count, Count);
impl PartialEq for Share { fn eq(&self, o: &Share) -> bool { !self.0.over(&o.0) && !o.0.over(&self.0) && !self.1.over(&o.1) && !o.1.over(&self.1) } }
impl From<u8> for Share { fn from(n: u8) -> Share { Share(Count::Many(vec![0; n as usize]), Count::Many(vec![0])) } }
pub fn is_two(s: &Share) -> bool { s.0.len() > 100 || s == &2.into() }
#[derive(Debug, PartialEq)] pub struct Portion { of: String, by: Share }
impl Portion { pub fn new(of: String, by: impl Into<Share>) -> Self { Portion { of, by: by.into() } } }
pub fn portions(l: std::collections::HashMap<String, Share>) -> Vec<Portion> { let mut l: Vec<_> = l.into_iter().map(|(k, a)| Portion::new(k, a)).collect(); l.sort_by(|a, b| a.of.cmp(&b.of)); l }
pub fn portion(n: u8) -> Portion { Portion::new("n".into(), n) }
#[derive(Clone, Debug)] pub struct Label { front: std::borrow::Cow<'static, str>, name: std::borrow::Cow<'static, str>, of: std::collections::HashMap<String, Share> }
impl Label { pub fn new(n: String) -> Label { let of = [(n.clone(), 1.into())].into(); Label { front: std::borrow::Cow::Borrowed(""), name: n.to_string().into(), of } } }
#[derive(Clone, Debug)] pub struct Boxed { label: Label, by: Share, exact: bool }
impl Boxed { pub fn new(label: Label, by: impl Into<Share>) -> Boxed { Boxed { label, by: by.into(), exact: true } } }
#[derive(Clone, Debug)] pub struct Shelf { items: Vec<Boxed> }
#[derive(Clone, Debug)] pub struct Told2 { value: String, exact: bool }
impl Shelf { pub fn format<T: std::fmt::Display>(&self, empty: &str, sep: &T) -> Result<Told2, String> { if self.items.is_empty() { return Err(empty.into()); } Ok(Told2 { exact: self.items.iter().all(|b| b.exact), value: self.items.iter().map(|b| format!("{}{}{}{sep}", b.label.front, b.label.name, b.by.0.len() + b.label.of.len())).collect() }) }
    pub fn all<T: std::fmt::Display>(l: std::collections::HashMap<String, Share>, sep: &T) -> Result<String, String> { let mut v: Vec<_> = l.into_iter().map(|(k, a)| Boxed::new(Label::new(k), a)).collect(); v.sort_by(|a, b| a.label.name.cmp(&b.label.name)); Ok(Self { items: v }.format("none", sep)?.value) } }
/// A key that is equal in its own way.
#[derive(Clone, Debug)] pub enum Key2 { Num(u32), Text(String) }
impl Key2 { fn text(&self) -> String { match self { Key2::Num(n) => n.to_string(), Key2::Text(t) => t.to_lowercase() } } }
impl PartialEq for Key2 { fn eq(&self, o: &Key2) -> bool { self.text() == o.text() } } impl Eq for Key2 {}
impl std::hash::Hash for Key2 { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.text().hash(h) } }
pub fn by_key(l: &[&str]) -> Result<std::collections::HashMap<Key2, usize>, String> { let mut m = std::collections::HashMap::new(); for t in l { if t.is_empty() { return Err("empty".into()); } *m.entry(t.parse().map_or_else(|_| Key2::Text(t.to_string()), Key2::Num)).or_insert(0) += 1; } Ok(m) }
pub fn keyed<F: Fn(&[&str]) -> R, R>(f: F, l: &[&str]) -> R { f(l) }
pub fn found(l: &[&str]) -> Result<(usize, Option<usize>), String> { let mut m = by_key(l)?; m.insert(Key2::Text("7".into()), 70); let n = m.get(&Key2::Text("AB".into())).copied(); Ok((m.len(), n)) }
/// Goes over a map that has such keys: no two of them are the same, however that is asked.
pub fn listed(m: &std::collections::HashMap<Key2, usize>) -> Vec<(String, usize)> { let mut l = vec![]; for (k, n) in m { l.push((k.text(), *n)); } for (k, _) in m.iter().filter(|x| *x.1 > 1) { l.push((k.text(), 0)); } l.sort(); l }
/// Collects into something of ours, which goes through whatever iterator that is.
#[derive(Debug, PartialEq, Default)] pub struct Bag(Vec<(String, u64)>);
impl<K: Into<String>, V: Into<u64>> FromIterator<(K, V)> for Bag { fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self { let mut l = vec![]; for (k, v) in iter { l.push((k.into(), v.into())); } l.sort(); Bag(l) } }
#[derive(Debug, PartialEq)] pub enum Holds { Bag(Bag), Nothing }
impl<K: Into<String>, V: Into<u64>> FromIterator<(K, V)> for Holds { fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self { let b: Bag = iter.into_iter().collect(); if b.0.is_empty() { Holds::Nothing } else { Holds::Bag(b) } } }
pub fn bagged<T: Copy + Into<u64>>(l: &[(&str, T)]) -> Bag { l.iter().filter(|x| !x.0.is_empty()).map(|x| (x.0.trim(), x.1)).collect() }
/// Taken apart step by step, by functions that each take their part of it.
#[derive(Debug, PartialEq)] pub enum Cbor { Num(u64), Text(String), Arr(Vec<Cbor>), Pairs(Vec<(Cbor, Cbor)>), Tag(u64, Box<Cbor>) }
#[derive(Debug, PartialEq)] pub struct Leaf(String);
impl Leaf { pub fn read(value: Cbor) -> Result<Leaf, String> { match value { Cbor::Num(n) => Ok(Leaf(n.to_string())), Cbor::Text(t) => Ok(Leaf(t)), Cbor::Tag(30, inner) => if let Cbor::Arr(l) = *inner { let mut l = l.into_iter(); let (a, b) = (Leaf::read(l.next().unwrap())?, Leaf::read(l.next().unwrap())?); Ok(Leaf(format!("{}/{}", a.0, b.0))) } else { Err("30".into()) }, _ => Err("leaf".into()) } } }
#[derive(Debug, PartialEq)] pub struct Twin { real: Leaf, imag: Leaf }
impl Twin { pub fn read(value: Cbor) -> Result<Twin, String> { Ok(match value { Cbor::Tag(43, inner) => { if let Cbor::Arr(arr) = *inner && arr.len() == 2 { let mut arr = arr.into_iter(); let real = Leaf::read(arr.next().unwrap())?; let imag = Leaf::read(arr.next().unwrap())?; Self { real, imag } } else { return Err("43".into()); } } value => { let real = Leaf::read(value)?; Self { real, imag: Leaf("0".into()) } } }) } }
#[derive(Debug, PartialEq)] pub struct Twins { parts: Vec<(Twin, Leaf)> }
impl From<Twin> for Twins { fn from(t: Twin) -> Twins { Twins { parts: vec![(t, Leaf("1".into()))] } } }
impl Twins { pub fn read(value: Cbor) -> Result<Twins, String> { Ok(match value { Cbor::Tag(80, inner) => { if let Cbor::Pairs(arr) = *inner { let mut parts = vec![]; for (k, v) in arr { parts.push((Twin::read(k)?, Leaf::read(v)?)); } Self { parts } } else { return Err("80".into()); } } value => Twin::read(value)?.into() }) } }
fn cbor(l: &mut Vec<Cbor>) -> Result<Cbor, String> { l.pop().ok_or("none".to_string()) }
#[derive(Debug, PartialEq)] pub struct Whole3 { value: Twins, exact: bool }
impl Whole3 { pub fn read(l: &mut Vec<Cbor>) -> Result<Whole3, String> { Ok(Self { value: Twins::read(cbor(l)?)?, exact: cbor(l)? == Cbor::Num(1) }) } }
thread_local!(static WENT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(vec![]) });
#[derive(Debug, PartialEq)] pub struct Egg(u8); impl Drop for Egg { fn drop(&mut self) { WENT.with(|w| w.borrow_mut().push(self.0)) } }
pub enum Crate { Full(Vec<Egg>), Lid(u8, Box<Crate>), One(Egg, Egg) }
fn crate_of(n: u8) -> Result<Crate, String> { Ok(match n { 0 => Crate::One(Egg(1), Egg(2)), n => Crate::Lid(n, Box::new(Crate::Full((1..=n).map(Egg).collect()))) }) }
pub fn an_egg(c: Crate, from: u8) -> Option<Egg> { match c { Crate::Lid(_, inner) => if let Crate::Full(l) = *inner { for e in l { if e.0 >= from { return Some(e); } } None } else { None }, Crate::One(a, b) => if a.0 >= from { Some(a) } else { Some(b) }, c => { let Crate::Full(l) = c else { return None }; l.into_iter().next() } } }
pub fn egg_of(n: u8, from: u8) -> Result<Option<Egg>, String> { Ok(an_egg(crate_of(n)?, from)) }
/// What two lists have in common at their start and end, which leaves less of both.
pub fn anchor<A: std::ops::Index<usize> + ?Sized, B: std::ops::Index<usize> + ?Sized>(a: &A, ra: &mut std::ops::Range<usize>, b: &B, rb: &mut std::ops::Range<usize>) -> usize where B::Output: PartialEq<A::Output> {
    let was = ra.len(); while !ra.is_empty() && !rb.is_empty() && b[rb.start] == a[ra.start] { ra.start += 1; rb.start += 1; } while ra.len() > 0 && rb.len() > 0 && b[rb.end - 1] == a[ra.end - 1] { ra.end -= 1; rb.end = rb.end.saturating_sub(1); } was - ra.len() }
pub fn anchored(a: &[u8], b: &[u8]) -> (usize, std::ops::Range<usize>, std::ops::Range<usize>) { let (mut x, mut y) = (0..a.len(), 0..b.len()); let n = anchor(a, &mut x, b, &mut y); (n, x, y) }
pub fn both_ways<A: std::ops::Index<usize> + ?Sized>(a: &A, mut r: std::ops::Range<usize>, b: &A, mut s: std::ops::Range<usize>) -> (usize, usize, usize) where A::Output: PartialEq { r.start += 1; let n = anchor(a, &mut r, b, &mut s); (n, r.start + r.end, s.end) }
#[derive(Debug, PartialEq)] pub struct Span2 { at: std::ops::Range<usize>, n: u8 }
impl Span2 { pub fn cut(&mut self, a: &[u8]) -> usize { let mut other = 0..a.len(); self.n += 1; anchor(a, &mut self.at, a, &mut other) + other.start } }
#[derive(Default)] pub struct PlainHash(u64); impl std::hash::Hasher for PlainHash { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { for b in b { self.0 = self.0.wrapping_mul(31) + *b as u64; } } fn write_usize(&mut self, n: usize) { self.0 = n as u64; } }
use crate::numbers::NumMap;
#[derive(Debug, PartialEq)] pub struct Few<T> { first: T, rest: Vec<T> }
impl<T> Few<T> { pub fn new(first: T) -> Self { Few { first, rest: Vec::new() } } pub fn push(&mut self, t: T) { self.rest.push(t); } pub fn len(&self) -> usize { self.rest.len() + 1 } pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> { std::iter::once(&self.first).chain(self.rest.iter()) } }
pub fn places<L: std::ops::Index<usize, Output = usize> + ?Sized>(l: &L, r: std::ops::Range<usize>) -> Option<NumMap<usize, Few<usize>>> { let mut m = NumMap::<usize, Few<usize>>::with_capacity_and_hasher(r.len(), Default::default()); for i in r { if l[i] == 0 { return None; } if let Some(p) = m.get_mut(&l[i]) { p.push(i); } else { m.insert(l[i], Few::new(i)); } } Some(m) }
pub fn pairs_of<L: std::ops::Index<usize, Output = usize> + ?Sized>(l: &L, r: std::ops::Range<usize>, m: &NumMap<usize, Few<usize>>) -> (usize, Vec<usize>) { let mut n = r.len(); let mut last = vec![]; for i in r.clone() { if let Some(f) = m.get(&l[i]) { n = n.saturating_add(f.len()); for x in f.iter().rev().take(1) { last.push(*x); } } } (n, last) }
pub struct Chest { name: String, by: std::collections::HashMap<Key2, Vec<Egg>>, egg: Egg }
fn chest(n: u8) -> Chest { Chest { name: "chest".into(), by: (1..=n).map(|i| (Key2::Num(i as u32), vec![Egg(i)])).collect(), egg: Egg(0) } }
/// Only a part of it goes on, and the rest is dropped here.
pub fn name_of(c: Chest) -> (String, usize) { let n = c.by.len(); (c.name, n) }
pub fn egg_in(n: u8) -> Egg { let c = chest(n); if c.name.is_empty() { return Egg(99); } c.egg }
/// What went wrong, and why, down to the first reason.
pub fn chain_fmt(e: &impl std::error::Error, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { writeln!(f, "{}\n", e)?; let mut current = e.source(); while let Some(cause) = current { writeln!(f, "Caused by:\n\t{}", cause)?; current = cause.source(); } Ok(()) }
pub enum Failed { Wrong(String), Deep(Box<dyn std::error::Error + Send + Sync>) }
impl std::fmt::Display for Failed { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { match self { Failed::Wrong(s) => write!(f, "{s}"), Failed::Deep(_) => write!(f, "deep") } } }
impl std::fmt::Debug for Failed { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { chain_fmt(self, f) } }
impl std::error::Error for Failed { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { match self { Failed::Wrong(_) => None, Failed::Deep(e) => Some(&**e) } } }
pub struct Thrown(Failed);
impl std::fmt::Display for Thrown { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "thrown") } }
impl std::fmt::Debug for Thrown { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { chain_fmt(self, f) } }
impl std::error::Error for Thrown { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { Some(&self.0) } }
/// Goes on with an iterator that somebody else began.
fn quoted<I: Iterator<Item = char>>(mut iter: &mut I) -> Result<String, usize> { let mut out = String::new(); while let Some(c) = iter.next() { match c { '"' => return Ok(out), '\\' => out.push(escaped(&mut iter)?), c => out.push(c) } } Err(out.len()) }
fn escaped<I: Iterator<Item = char>>(iter: &mut I) -> Result<char, usize> { match iter.next() { Some('n') => Ok('\n'), Some(c) => Ok(c), None => Err(0) } }
pub fn quotes(t: &str) -> Result<Vec<String>, usize> { let mut iter = t.chars().peekable(); let mut l = vec![]; while let Some(c) = iter.next() { if c == '"' { l.push(quoted(&mut iter)?); } else if iter.peek().is_none() { l.push(c.to_string()); } } Ok(l) }
/// Says in `whole` what it has seen, which is a number of whoever made it.
pub struct Counter<'a> { whole: &'a mut bool, n: &'a mut u32, by: u32 }
pub trait Counted { fn count(&self, c: Counter<'_>) -> Result<u32, String>; }
impl Counted for f64 { fn count(&self, c: Counter<'_>) -> Result<u32, String> { *c.whole = self.fract() == 0.0; *c.n += c.by; Ok(*self as u32) } }
impl Counted for str { fn count(&self, c: Counter<'_>) -> Result<u32, String> { *c.n += c.by * 2; self.parse().map_err(|_| self.to_string()) } }
pub fn count_it<T: ?Sized + Counted>(t: &T, by: u32) -> Option<(u32, bool, u32)> { let mut whole = false; let mut n = 1; let r = t.count(Counter { whole: &mut whole, n: &mut n, by }).ok()?; Some((r, whole, n)) }
#[derive(Debug, PartialEq)] pub struct Around { by: isize, v: Vec<usize> }
impl std::ops::Index<isize> for Around { type Output = usize; fn index(&self, i: isize) -> &usize { &self.v[(i + self.by) as usize] } }
impl std::ops::IndexMut<isize> for Around { fn index_mut(&mut self, i: isize) -> &mut Self::Output { &mut self.v[(i + self.by) as usize] } }
pub fn put_around(a: &mut Around, i: isize) -> usize { a[i] = 7; a[i + 1] += 2; a[i] + a[i + 1] }
pub struct Env2<'e: 't, 't> { of: &'t Runs2<'e>, n: usize } pub struct Runs2<'e>(&'e str);
impl<'e, 't> Env2<'e, 't> { pub fn inside<R>(&mut self, of: &'t Runs2<'e>, f: impl FnOnce(&mut Env2<'e, 't>) -> R) -> R { let had = std::mem::replace(&mut self.of, of); self.n += 1; let r = f(self); self.of = had; r } }
pub struct Runs<'t> { code: &'t Code, name: Option<&'t str>, by: &'t str, out: Vec<String> }
impl<'t> Runs<'t> {
    pub fn within<R>(&mut self, code: &'t Code, by: &'t str, f: impl FnOnce(&mut Runs<'t>) -> R) -> R { let had = std::mem::replace(&mut self.code, code); let name = std::mem::replace(&mut self.name, Some(by)); let was = std::mem::replace(&mut self.by, by); let r = f(self); self.code = had; self.name = name; self.by = was; r }
    pub fn note(&mut self) -> usize { self.out.push(format!("{}{:?}{}", self.by, self.name, self.code.0.len())); self.code.0.len() }
    pub fn turned(&mut self, other: &mut &'t Code) { let mut mine = self.code; std::mem::swap(&mut mine, other); self.code = mine; }
}
pub fn ranged<T: std::str::FromStr>(s: &str) -> Option<std::ops::Range<T>> { let (a, b) = s.split_once("..")?; Some(a.parse().ok()?..b.parse().ok()?) }
pub fn both_ends<T: std::str::FromStr>(s: &str) -> Result<(std::ops::Range<T>, std::ops::RangeInclusive<T>), String> { match (ranged(s), ranged(s)) { (Some(a), Some(r)) => { let _ = vec![0u8; 64]; Ok((a, r.start..=r.end)) } _ => Err("no".into()) } }
pub trait Piece { fn weight(&self) -> usize; }
impl Piece for str { fn weight(&self) -> usize { self.len() } } impl Piece for [u8] { fn weight(&self) -> usize { self.len() * 10 } }
pub enum Side<'a, T: Piece + ?Sized> { Lent(&'a [&'a T]), Own(Vec<Box<T>>) }
impl<T: Piece + ?Sized> Side<'_, T> { fn get(&self, i: usize) -> Option<&T> { match self { Side::Lent(l) => l.get(i).copied(), Side::Own(l) => l.get(i).map(|x| &**x) } } pub fn len(&self) -> usize { match self { Side::Lent(l) => l.len(), Side::Own(l) => l.len() } } }
impl<T: Piece + ?Sized> std::ops::Index<usize> for Side<'_, T> { type Output = T; fn index(&self, i: usize) -> &T { self.get(i).expect("not there") } }
pub struct Parts<'d, T: Piece + ?Sized> { from: &'d Side<'d, T>, at: usize, end: usize }
impl<'d, T: Piece + ?Sized> Iterator for Parts<'d, T> { type Item = (usize, &'d T); fn next(&mut self) -> Option<Self::Item> { if self.at >= self.end { return None; } self.at += 1; self.from.get(self.at - 1).map(|t| (self.at, t)) } }
pub struct Whole2<'d, T: Piece + ?Sized> { side: Side<'d, T>, cuts: Vec<usize> }
impl<'d, T: Piece + ?Sized> Whole2<'d, T> {
    fn part(&self, k: usize) -> Parts<'_, T> { let at = if k == 0 { 0 } else { self.cuts[k - 1] }; Parts { from: &self.side, at, end: self.cuts[k] } }
    pub fn all(&self) -> impl Iterator<Item = (usize, &T)> + '_ { (0..self.cuts.len()).flat_map(|k| self.part(k)) }
    pub fn heavy(&self) -> usize { weigh(&self.side, self.side.len(), |t: &T| t.weight()) + self.all().map(|(n, t)| n * t.weight()).sum::<usize>() }
}
fn weigh<S: std::ops::Index<usize> + ?Sized>(s: &S, n: usize, f: impl Fn(&S::Output) -> usize) -> usize { let mut w = 0; for i in 0..n { w += f(&s[i]); } w }
pub struct Delta<'a, T: ToOwned + ?Sized> { was: Option<&'a T>, now: Option<&'a T>, note: Vec<T::Owned> } 
impl<T: Display + ToOwned + ?Sized> Display for Delta<'_, T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { if let Some(w) = self.was { write!(f, "-{w}")?; } if let Some(n) = &self.now { write!(f, "+{:>3}", n)?; } write!(f, " ({})", self.note.len()) } }
impl<T: fmt::Debug + ToOwned + ?Sized> fmt::Debug for Delta<'_, T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct("Delta").field("was", &self.was).field("n", &self.note.len()).finish() } }
#[derive(Debug, PartialEq)] pub struct Shifted<T> { l: Vec<T>, by: isize }
impl<T> std::ops::Index<isize> for Shifted<T> { type Output = T; fn index(&self, i: isize) -> &Self::Output { &self.l[(i + self.by) as usize] } }
impl<T> std::ops::IndexMut<isize> for Shifted<T> { fn index_mut(&mut self, i: isize) -> &mut Self::Output { let at = (i + self.by) as usize; &mut self.l[at] } }
pub fn shift(l: Vec<u32>) -> Shifted<u32> { let mut s = Shifted { by: l.len() as isize / 2, l }; s[-1] += s[0]; s[1] = 7; s }
#[derive(Clone, Copy, Debug)] pub struct Mod<T, const P: u64>(T);
impl<T: Copy + Into<u64> + TryFrom<u64>, const P: u64> std::ops::Add for Mod<T, P> { type Output = Self; fn add(self, o: Self) -> Self { let n = (self.0.into() + o.0.into()) % P; Mod(T::try_from(n).ok().unwrap()) } }
impl<T: Copy + Into<u64> + TryFrom<u64>, const P: u64> std::ops::Neg for Mod<T, P> { type Output = Self; fn neg(self) -> Self { Mod(T::try_from((P - self.0.into()) % P).ok().unwrap()) } }
impl<T: Copy + Into<u64>, const P: u64> PartialEq for Mod<T, P> { fn eq(&self, o: &Self) -> bool { self.0.into() % P == o.0.into() % P } }
impl<T: Copy + Into<u64> + TryFrom<u64>, const P: u64> std::ops::AddAssign for Mod<T, P> { fn add_assign(&mut self, o: Self) { *self = *self + o; } }
pub struct Every<const P: u64>(u64); impl<const P: u64> Iterator for Every<P> { type Item = Mod<u64, P>; fn next(&mut self) -> Option<Mod<u64, P>> { if self.0 >= P { return None; } self.0 += 1; Some(Mod(self.0 - 1)) } }
pub fn around(n: u8) -> (Mod<u8, 7>, Vec<bool>, u64) { let mut a = Mod::<u8, 7>(n); let b = a + Mod(5); a += b; let c = -a; let mut t = 0; for x in Every::<5>(0) { t += x.0; if x == Mod(8) { t += 100; } } (c, vec![a == b, a + c == Mod(0), b != a], t) }
pub fn counted<const Q: u64>(from: u64) -> (u64, usize) { let mut t = Mod::<u64, Q>(0); for x in Every::<Q>(from) { t += x; } (t.0, Every::<Q>(from).filter(|x| *x == -*x).count()) }
pub trait Hears<'i> { fn hear(&mut self, w: Cow2<'i>) -> Result<usize, String>; fn done(&mut self) {} }
type Cow2<'i> = std::borrow::Cow<'i, str>;
pub struct Notes<'i> { from: Source2<'i>, all: Vec<Cow2<'i>>, last: Option<Cow2<'i>>, counts: Vec<usize>, tag: Tag2<'i> }
pub struct Source2<'i> { text: &'i str, limit: usize } #[derive(Clone, Copy)] pub struct Tag2<'i>(&'i str, usize);
impl<'i> Hears<'i> for Notes<'i> { fn hear(&mut self, w: Cow2<'i>) -> Result<usize, String> { if self.all.len() == self.from.limit { return Err(format!("only {} of {:?}", self.from.limit, self.from.text)); } self.last = Some(w.clone()); self.all.push(w); self.tag.1 += 1; Ok(self.all.len()) } fn done(&mut self) { self.counts.push(self.all.len()); } }
fn words2<'i>(s: &'i str, to: &mut impl Hears<'i>) -> Result<(), String> { for w in s.split(' ') { word2(w, to)?; } to.done(); Ok(()) }
fn word2<'i>(w: &'i str, to: &mut impl Hears<'i>) -> Result<(), String> { if let Some(r) = w.strip_prefix('!') { to.hear(Cow2::Owned(r.to_uppercase()))?; } to.hear(Cow2::Borrowed(w))?; Ok(()) }
pub fn noted(s: &str, limit: usize) -> Result<String, String> { let mut n = Notes { from: Source2 { text: s, limit }, all: vec![], last: None, counts: vec![], tag: Tag2("t", 0) }; words2(s, &mut n)?; n.hear("end".into())?; words2("x", &mut n)?; Ok(format!("{} {:?} {:?} {}{}", n.all.join("|"), n.last, n.counts, n.tag.0, n.tag.1)) }
type Test<T> = Box<dyn Fn(&T) -> bool>;
pub struct Fizz<T>(Vec<(Test<T>, String)>);
impl<T: Display> Fizz<T> {
    pub fn with<F: Fn(&T) -> bool + 'static, S: ToString>(mut self, f: F, s: S) -> Self { self.0.push((Box::new(f), s.to_string())); self }
    pub fn apply<I: Iterator<Item = T>>(self, i: I) -> impl Iterator<Item = String> { i.map(move |x| { let s: String = self.0.iter().filter(|m| (m.0)(&x)).map(|m| m.1.as_str()).collect(); if s.is_empty() { x.to_string() } else { s } }) }
}
pub fn swapped(s: &str, n: usize) -> String { let mut l = s.match_indices(',').enumerate().peekable(); if l.peek().is_none() { return "-".into(); } let (mut out, mut last) = (String::new(), 0); for (i, (at, _)) in l { if n > 0 && i >= n { break; } out.push_str(&s[last..at]); out.push(';'); last = at + 1; } out.push_str(&s[last..]); out }
pub struct Row { pub n: usize, pub l: Vec<u8> }
impl Row { fn next(&mut self) { self.l.push(b','); } pub fn field<T: AsRef<[u8]>>(&mut self, t: T) -> usize { if self.n > 0 { self.next(); } let mut t = t.as_ref(); while !t.is_empty() { self.l.push(t[0]); t = &t[1..]; } self.n += 1; self.n } }
pub fn sink<W: ?Sized + Write>(w: &mut W, s: &str) -> fmt::Result { w.write_str(s)?; w.write_char('.') }
pub trait Whole { type As; fn part(self) -> Self::As; }
impl Whole for f64 { type As = i32; fn part(self) -> i32 { (self * 10.0) as Self::As } }
#[derive(Debug)] pub enum Line2 { Name(String), Rule }
impl Line2 { fn name_mut(&mut self) -> Option<&mut String> { match self { Line2::Name(n) => Some(n), Line2::Rule => None } } }
pub fn last_name(l: &mut [Line2]) -> Result<(usize, &mut String), String> { l.iter_mut().enumerate().filter_map(|(i, x)| x.name_mut().map(|n| (i, n))).next_back().ok_or_else(|| "no name in there".to_string()) }
pub enum Lines2 { Both(std::ops::Range<usize>), From(std::ops::RangeFrom<usize>), To(std::ops::RangeTo<usize>), All(std::ops::RangeFull) }
impl std::ops::RangeBounds<usize> for Lines2 {
    fn start_bound(&self) -> std::ops::Bound<&usize> { match self { Lines2::Both(r) => r.start_bound(), Lines2::From(r) => r.start_bound(), Lines2::To(r) => r.start_bound(), Lines2::All(r) => r.start_bound() } }
    fn end_bound(&self) -> std::ops::Bound<&usize> { match self { Lines2::Both(r) => r.end_bound(), Lines2::From(r) => r.end_bound(), Lines2::To(r) => r.end_bound(), Lines2::All(r) => r.end_bound() } }
}
pub fn first_of<R: std::ops::RangeBounds<usize>>(r: &R) -> usize { match r.start_bound() { std::ops::Bound::Included(n) => *n, std::ops::Bound::Excluded(n) => *n + 1, std::ops::Bound::Unbounded => 0 } }
pub fn within2<R: std::ops::RangeBounds<usize>>(l: &[u8], r: R) -> Vec<u8> { let from = first_of(&r); l.iter().enumerate().skip(from).filter(|x| r.contains(&x.0)).map(|x| *x.1).collect() }
pub fn plus_between<I: IntoIterator<Item = G>, G: AsRef<str>>(l: I) -> Option<String> { let mut it = l.into_iter().peekable(); if it.peek().is_none() { return None; } let mut out = String::new(); while let Some(x) = it.next() { out += x.as_ref(); if it.peek().is_some() { out.push('+'); } } Some(out) }
pub struct Path2<'a> { pub all: std::borrow::Cow<'a, [u8]>, pub name: std::borrow::Cow<'a, [u8]> }
impl Path2<'_> { pub fn part(&self, name: bool) -> &[u8] { if name { &self.name } else { &self.all } } pub fn longer(&self, n: usize) -> bool { let l: &[u8] = &self.all; l.len() > n && self.name.iter().all(|b| l.contains(b)) } }
pub fn nested<T: Unit + Copy + Default + Into<u32>>(l: &[T]) -> (u32, T) { fn sum<A: Copy + Into<u32>>(l: &[A]) -> u32 { l.iter().map(|a| (*a).into()).sum() } (sum(l), T::default()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn made() { assert_eq!(both::<u8, String>(), (String::new(), 0)); assert_eq!(both::<Vec<u8>, Option<i64>>(), (None, vec![])); }
    #[test] fn parsed() { assert_eq!(read::<Hour, Day>("4h", "6d"), (Some(Hour(4)), Some(Day(6)))); assert_eq!(read::<u8, f64>("300", "2.5"), (None, Some(2.5))); }
    #[test] fn constants() { assert_eq!(mean::<Hour>() + &mean::<Day>(), "hours 3 0days 5 1"); assert_eq!((wide::<Hour>(200), wide::<Day>(300)), (600, 1500)); }
    #[test] fn defaults() { assert_eq!((Hour::all(), Day::all()), (vec![0, 1, 2, 3], vec![1, 2, 3, 4, 5])); assert_eq!((Hour(1).title(), Day(1).title()), ("0 to 3 hours".into(), "1 to 28 days".into())); }
    #[test] fn into() { assert_eq!(turned::<Hour, u32>(vec![Hour(1), Hour(2)]), [3600, 7200]); assert_eq!(turned::<&str, String>(vec!["a"]), ["a".to_string()]); }
    #[test] fn added() { assert_eq!(total::<u32>(&[1, 2]), 5); assert_eq!(gathered::<String>("a1b"), "ab"); assert_eq!(gathered::<Vec<char>>("a1b"), ['a', 'b']); assert_eq!(gathered::<std::collections::BTreeSet<char>>("baab").len(), 2); }
    #[test] fn signs() { assert_eq!(apart(7u8, 2), (5, 9)); assert_eq!(apart(std::time::Duration::from_secs(3), std::time::Duration::from_secs(1)), (std::time::Duration::from_secs(2), std::time::Duration::from_secs(4))); }
    #[test] fn called() { let mut n = 0; assert_eq!(each(&["a", "bcd"], |s| { n += s.len(); n }), [1, 4]); assert_eq!(n, 4); let s = String::from("moved"); assert_eq!(once(move |n, x| format!("{s}{n}{x}")), "moved3x!"); assert_eq!((either(|n| n * 2, &|n| n - 1, 5), either(|n| n * 2, &|n| n - 1, 1)), (10, 0)); }
    #[test] fn in_fields() { let r = Rule::new("even", |n| n % 2 == 0); assert_eq!((r.says(4), r.says(5)), ("4 is even".into(), "5 is not even".into())); }
    #[test] fn gone_over() { assert_eq!(longest(["ab", "abc", "b"].iter().map(|s| s.to_string())).unwrap(), "abc"); assert_eq!(longest(std::iter::empty()), None); assert_eq!(joined(["a", "b"], "-"), "a-b"); assert_eq!(joined(&vec!["x".to_string(), "y".to_string()], ""), "xy"); assert_eq!(joined("p q".split(' '), "+"), "p+q"); }
    #[test] fn peeked() { let mut w = Words::new("one two  three".chars()); assert_eq!((w.word(), w.few(3), w.seen), (Some("one".into()), " tw".into(), 3)); assert_eq!(w.collect::<Vec<_>>(), ["o", "three"]); }
    #[test] fn hashed() { assert_eq!(number(&Name("Ab".into())), number(&Name("aB".into()))); assert_ne!(number(&Name("Ab".into())), number(&Name("b".into()))); let mut h = std::collections::hash_map::DefaultHasher::new(); "ab".to_string().hash(&mut h); h.write_u8(9); assert_eq!(number(&Name("AB".into())), h.finish()); }
    #[test] fn written() { let mut s = String::from("> "); twice(&mut s, 9).unwrap(); assert_eq!(s, "> n is 9n is 10!"); let mut p = Pen::new(&mut s); p.line("a").unwrap(); p.line("b").unwrap(); assert!(s.ends_with("! a\n  b\n"), "{s}"); let mut out = String::new(); sink(&mut out, "x").unwrap(); sink(&mut out as &mut dyn Write, "y").unwrap(); assert_eq!(out, "x.y."); }
    #[test] fn lent() { let mut l = vec![]; add_to(&mut |i| l.push(i * i), 4); assert_eq!(l, [0, 1, 4, 9]); let mut i = [4u32, 2, 7].into_iter(); assert_eq!((first_two(&mut i), i.next()), (42, Some(7))); assert_eq!(first_two(&mut (1..9).filter(|n| n % 3 == 0)), 36); }
    #[test] fn tables() { let t = Table::new().with(2, "b").with(1, "a"); assert_eq!(t.tree().into_iter().collect::<Vec<_>>(), [(1, "a".to_string()), (2, "b".to_string())]); let t = Table::<char, u64>::new().with('x', 3u32).with('a', 4u8).mapped(|n| n * 2); assert_eq!(t.tree().values().sum::<u64>(), 14); let u: Table = Table::new(); assert_eq!(u.tree().len(), 0); }
    #[test] fn same_names() { assert_eq!(Wrap(Hour(2), 'x').more::<u64>(7), (vec!['h', 'h', 'x'], 7u64)); assert_eq!(Wrap(Hour(0), 'x').more::<char>(65), (vec!['x'], 'A')); }
    #[test] fn no_size() { assert_eq!((shown("a"), shown(&5), shown(&"b" as &dyn Display)), ("<a>".into(), "<5>".into(), "<b>".into())); assert_eq!((length("aab"), length(vec![1u8]), length([b'a']), length(String::from("ab").as_mut_str())), (5, 1, 2, 3)); }
    #[test] fn fields() { let mut r = Row { n: 0, l: vec![] }; r.field("a"); r.field(String::from("bc")); r.field('d'.encode_utf8(&mut [0; 4])); r.field(&[b'e', b'f']); r.field(&vec![b'g']); assert_eq!(String::from_utf8(r.l).unwrap(), "a,bc,d,ef,g"); }
    #[test] fn of_a_pointer() { let (mut l, mut k) = (vec![9], 5); let a = tally(&mut l, 1); let b = tally(&mut k, 1); let c = tally(&mut &mut l, 3); assert_eq!((a, b, c, &l, k), (12, 30, 48, &vec![9, 1, 1, 2, 3, 3, 4], 9)); assert_eq!(tallies(), (a, b, c, l, 12)); }
    #[test] fn functions_in_one() { assert_eq!(sorted(&["b", "aa"], |s| s.len()), [1, 2]); assert_eq!(sorted(&[3, 1], |n| n * 2), [2, 6]); let k = 2; assert_eq!((has(&[1, 2], |n| n == k), has(&[1], |n| n == k)), (true, false)); }
    #[test] fn sizes() { let g = Grid::<2, u8>(vec![1, 2, 3]); assert_eq!((g.row(1), g.high()), ([3, 0], 2)); assert_eq!(Grid::<3, char>(vec!['x']).row(0), ['x', '\0', '\0']); assert_eq!(at(&mut V { n: vec![1, 2, 3], at: 0 }, |n| n * 10), 23); }
    #[test] fn indexed() { assert_eq!(twins(&[1, 2, 3][..], &[1, 2, 4], 3), (3, 2)); assert_eq!(twins(&vec!["a"], &vec!["b"], 1), (0, 0)); let mut r = 1..3; assert_eq!((alike(&[1u8, 2, 3], &mut r, &vec![9u8, 2, 3]), r), (2, 3..3)); }
    #[test] fn marked() { assert_eq!(marks(&["a", "b", "a"]), (2, 3)); assert_eq!(marks(&[7]), (1, 1)); assert_eq!(Items { of: vec![1, 2], seen: vec![] }.head(), [1]); }
    #[test] fn caught() { let mut t = Told::default(); assert_eq!(t.one(|| format!("{}", thrice(3u8))), "9"); assert_eq!(t.one(|| thrice(12u32).to_string()), "PANIC 12 is too much"); assert_eq!(t.one(|| if thrice(true) == 3 { panic!("no") } else { String::new() }), "PANIC no"); assert_eq!(t.n, 3); }
    #[test] fn deeper() { let t = Tree::Many(vec![Tree::Leaf(1), Tree::Not(Box::new(Tree::Many(vec![Tree::Leaf(5)])))]); let n = std::cell::Cell::new(0); assert!(t.any_of(|t| { n.set(n.get() + 1); matches!(t, Tree::Leaf(5)) })); assert_eq!(n.get(), 5); assert!(!t.any_of(|t| matches!(t, Tree::Leaf(2)))); }
    #[test] fn sung() { let mut c = Choir::default(); c.add("tit", Bird("ti".into())).add(String::from("n"), |n| format!("<{n}>")); assert_eq!(c.share(std::rc::Rc::new(Bird("o".into()))), 1); assert_eq!(c.sing(), "tit ti. ti!: ti!ti!, n <1>. <1>: <2>, ooo."); }
    #[test] fn sorted_with() { let mut l = vec!["b", "a", "c"]; assert!(safely(&mut l, |a, b| b.cmp(a))); assert_eq!(l, ["c", "b", "a"]); assert!(!safely(&mut l, |_, _| panic!("no order"))); assert_eq!(chosen(&[1, 2, 3], |n| (*n > 1).then(|| n * 10), || 0), 20); assert_eq!(chosen(&["a"], |s| s.strip_prefix("b"), || "none"), "none"); }
    #[test] fn by_name() { let l = all_named(); assert_eq!(l.iter().map(|n| n.run(&[4])).collect::<Vec<_>>(), ["twofold: 8", "sooner: 2, not 1"]); assert_eq!(l[1].run(&[4, 5]), "sooner: 1"); }
    #[test] fn later() {
        let mut m = Mix::new("ab"); assert_eq!(m.mixed(&[1u8, 2, 3]).collect::<Vec<_>>(), [96, 96, 98]); assert_eq!(m.mixed(vec![1u8, 2]).map(|b| b as u32).sum::<u32>(), 99 + 99); assert_eq!(Mix::new(&[1u8]).mixed(vec![1u8, 2].iter().rev()).last(), Some(0));
        let f = Fizz(vec![]).with(|n: &i32| n % 3 == 0, "fizz").with(|n| n % 5 == 0, "buzz"); assert_eq!(f.apply(4..7).collect::<Vec<_>>(), ["4", "buzz", "fizz"]); let f = Fizz(vec![]).with(|n: &u64| *n > 2, '+'); assert_eq!(f.apply(std::iter::successors(Some(1u64), |n| (*n < 5).then(|| n * 2)).skip(1)).collect::<String>(), "2++");
        assert_eq!((swapped("a,b,c", 1), swapped("a,b,c", 0), swapped("a", 0)), ("a;b,c".into(), "a;b;c".into(), "-".into()));
    }
    #[test] fn later_plain() { let mut m = Mix::new("ab"); assert_eq!(m.plain(vec![1, 2, 3]).collect::<Vec<_>>(), [96, 96, 98]); assert_eq!(m.at, 3); m.plain(vec![1, 2]).next(); assert_eq!(m.at, 4); { let mut f = m.steps(2); f(); assert_eq!(f(), 8); } assert_eq!(m.at, 8); }
    #[test] fn edges() { assert_eq!((before("aéb", 3), before("aéb", 1), before("aéb".as_bytes(), 3), before(&[0x80u8, 0x80][..], 2)), (1, 0, 1, 1)); }
    #[test] fn pages() {
        let mut p = Pages::new(); assert_eq!(p.shown(), "a.html None two=two: 2"); p.ending(vec![".txt"]); assert_eq!(p.shown(), "b.txt None two=two: 2"); p.ending([".txt".to_string(), "l".to_string()]); assert_eq!(p.shown(), "a.html,b.txt None two=two: 2");
        p.ending_in(vec![".html", ".md"]); assert_eq!(p.ends.len(), 2); p.ending_with(vec!["b.txt".into()]); assert_eq!(p.shown(), "b.txt None two=two: 2"); p.ending(Vec::<String>::new()); assert!(p.ends.is_empty()); p.ending(Some(Text::from("tml"))); p.start("x").unwrap(); assert_eq!(p.start(String::from("y")), Err("again".into())); p.add("half", |n: i64| n / 2); p.add(format!("sooner{}", 1), sooner);
        assert_eq!(p.shown(), "a.html Some(\"x\") half=added: 0 sooner1=added: 2, not 1 two=two: 2"); let q = p.ends.clone(); drop(p); assert_eq!(q, ["tml"]);
    }
    #[test] fn wide_enough() { assert_eq!(format!("{} {:6} {:2}", Short(1, 20), Short(1, 20), Short(100, 0)), "1-20 1-20.. 100"); }
    #[test] fn scenes() { let l: Vec<Box<dyn Acts>> = vec![Box::new(longer_word), Box::new(no_word)]; assert_eq!(acted(&l, &["a".into(), "bcd".into()], "xy"), (vec![Some("bcd".into()), None], 12)); }
    #[test] fn replaced() { let (a, b) = (Code(vec![1]), Code(vec![1, 2])); let mut r = Runs { code: &a, name: None, by: "-", out: vec![] }; r.note(); assert_eq!(r.within(&b, "b", |r| r.note() + r.within(&a, "a", |r| r.note())), 3); r.note(); let mut c = &b; r.turned(&mut c); r.note(); assert_eq!(c.0.len(), 1); assert_eq!(r.out, ["-None1", "bSome(\"b\")2", "aSome(\"a\")1", "-None1", "-None2"]); }
    #[test] fn ranges() { assert_eq!(both_ends::<String>("a..z"), Ok(("a".to_string().."z".into(), "a".to_string()..="z".into()))); assert_eq!(both_ends::<f32>("0.5..2"), Ok((0.5..2.0, 0.5..=2.0))); let r = both_ends::<String>("bc..d").unwrap(); let r = (r.0.clone(), r); assert_eq!(r.0.start + &r.1.0.end + r.1.1.end(), "bcdd"); }
    #[test] fn sides() { let w = Whole2 { side: Side::Lent(&["a", "bcd", "ef"]), cuts: vec![1, 3] }; assert_eq!(w.all().collect::<Vec<_>>(), [(1, "a"), (2, "bcd"), (3, "ef")]); assert_eq!(w.heavy(), 6 + 13); let w = Whole2::<[u8]> { side: Side::Own(vec![Box::new([1, 2]), Box::new([])]), cuts: vec![0, 2] }; assert_eq!((w.heavy(), w.all().count()), (40, 2)); }
    #[test] fn deltas() { let d = Delta { was: Some("a"), now: Some("b"), note: vec!["n".into()] }; assert_eq!((d.to_string(), format!("{d:?}")), ("-a+  b (1)".into(), "Delta { was: Some(\"a\"), n: 1 }".into())); let d = Delta { was: None, now: Some(&5u8), note: vec![] }; assert_eq!(format!("{d}{d:?}"), "+  5 (0)Delta { was: None, n: 0 }"); assert_eq!(shift(vec![1, 2, 3]), Shifted { l: vec![3, 2, 7], by: 1 }); }
    #[test] fn modulo() { let (c, l, t) = around(6); assert_eq!((c.0, l, t), (4, vec![false, true, true], 110)); assert_eq!((counted::<5>(0), counted::<6>(2)), ((0, 1), (2, 1))); }
    #[test] fn heard_all() { assert_eq!(noted("a !bc", 9).unwrap(), "a|BC|!bc|end|x Some(\"x\") [3, 5] t5"); assert_eq!(noted("a b", 1), Err("only 1 of \"a b\"".into())); }
    #[test] fn heard_many() { let n: usize = std::env::var("HEARD").ok().and_then(|n| n.parse().ok()).unwrap_or(300); let s = vec!["w"; n].join(" "); let r = noted(&s, usize::MAX).unwrap(); assert!(r.starts_with("w|w|w") && r.ends_with(&format!("[{n}, {}] t{}", n + 2, n + 2)), "{}", &r[r.len() - 40..]); }
    #[test] fn in_an_env() { let (a, b) = (Runs2("a"), Runs2("bc")); let mut e = Env2 { of: &a, n: 0 }; assert_eq!(e.inside(&b, |e| e.of.0.len() + e.inside(&a, |e| e.n * 10)), 22); assert_eq!((e.of.0, e.n), ("a", 2)); }
    #[test] fn a_function_by_name() { struct Two(u8); impl std::fmt::Display for Two { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{0}{0}", self.0) } } assert_eq!((given_name(&"abc"), given_name(&Two(17))), (60, 70)); }
    #[test] fn into_two_ways() { let half = Amount { whole: 1, half: true }; assert_eq!(powers([("m".to_string(), half.clone())].into()), [Power { of: "m".into(), by: half }]); assert_eq!(first_power("s").by.whole, 1); }
    #[test] fn compared_inside() { assert!(is_two(&Share(Count::Few(2), Count::Few(1)))); assert!(!is_two(&Share(Count::Few(3), Count::Few(1)))); assert!(!is_two(&Share(Count::Few(1), Count::Few(1)))); assert!(!is_two(&Share(Count::Few(2), Count::Few(9)))); }
    #[test] fn out_of_a_map() { let l: std::collections::HashMap<String, Share> = [("b".to_string(), Share(Count::Many(vec![7; 3]), Count::Few(1))), ("a".to_string(), Share(Count::Few(1), Count::Many(vec![8; 2])))].into(); let l = portions(l); assert_eq!(format!("{l:?}"), r#"[Portion { of: "a", by: Share(Few(1), Many([8, 8])) }, Portion { of: "b", by: Share(Many([7, 7, 7]), Few(1)) }]"#); assert_eq!(portion(2).by.0.len(), 2); }
    #[test] fn on_a_shelf() { let l = |n: u8| (0..n).map(|i| (format!("k{i}"), Share(Count::Many(vec![7; i as usize + 1]), Count::Few(1)))).collect::<std::collections::HashMap<_, _>>(); for (n, r) in [(3, Ok("k02;k13;k24;")), (1, Ok("k02;")), (2, Ok("k02;k13;")), (0, Err("none"))] { assert_eq!(Shelf::all(l(n), &';').as_deref().map_err(|e| &**e), r); } assert_eq!(Boxed::new(Label::new("a".into()), 1).by.0.len(), 1); }
    #[test] fn listed_keys() { let m = by_key(&["b", "A", "7", "a", "11", "c"]).unwrap(); assert_eq!(listed(&m), [("11", 1), ("7", 1), ("a", 0), ("a", 2), ("b", 1), ("c", 1)].map(|x| (x.0.to_string(), x.1))); }
    #[test] fn keys_of_their_own() { let l = ["ab", "Ab", "7", "07"]; let m = keyed(by_key, &l).unwrap(); assert_eq!((m.len(), m[&Key2::Text("aB".into())], m[&Key2::Text("7".into())]), (2, 2, 2)); assert!(keyed(by_key, &[""]).is_err()); assert_eq!(found(&l), Ok((2, Some(2)))); }
    #[test] fn into_a_bag() { let b = |l: &[(&str, u64)]| Bag(l.iter().map(|x| (x.0.to_string(), x.1)).collect()); assert_eq!(Holds::from_iter([("b", 2u8), ("a", 1)]), Holds::Bag(b(&[("a", 1), ("b", 2)]))); assert_eq!(std::iter::empty::<(String, u32)>().collect::<Holds>(), Holds::Nothing); assert_eq!(std::collections::HashMap::from([('c', 3u16)]).into_iter().collect::<Holds>(), Holds::Bag(b(&[("c", 3)]))); assert_eq!(bagged(&[(" d", 4u8), ("", 1)]), b(&[("d", 4)])); }
    #[test] fn step_by_step() {
        let t = |s: &str| Cbor::Text(s.to_string()); let half = || Cbor::Tag(30, Box::new(Cbor::Arr(vec![Cbor::Num(1), t("two")]))); let two = || Cbor::Tag(43, Box::new(Cbor::Arr(vec![half(), t("i")])));
        let l = |s: &str| Leaf(s.to_string());
        assert_eq!(Twin::read(two()), Ok(Twin { real: l("1/two"), imag: l("i") })); assert_eq!(Twin::read(half()), Ok(Twin { real: l("1/two"), imag: l("0") }));
        assert_eq!(Twins::read(two()), Ok(Twins { parts: vec![(Twin { real: l("1/two"), imag: l("i") }, l("1"))] }));
        assert_eq!(Twins::read(Cbor::Tag(80, Box::new(Cbor::Pairs(vec![(two(), half()), (t("a"), Cbor::Num(5))])))), Ok(Twins { parts: vec![(Twin { real: l("1/two"), imag: l("i") }, l("1/two")), (Twin { real: l("a"), imag: l("0") }, l("5"))] }));
        assert_eq!(Whole3::read(&mut vec![Cbor::Num(1), two()]), Ok(Whole3 { value: Twins { parts: vec![(Twin { real: l("1/two"), imag: l("i") }, l("1"))] }, exact: true }));
        assert_eq!(Twin::read(Cbor::Tag(43, Box::new(Cbor::Arr(vec![half()])))), Err("43".to_string())); assert_eq!(Twin::read(Cbor::Tag(43, Box::new(Cbor::Arr(vec![half(), Cbor::Arr(vec![half()])])))), Err("leaf".to_string())); assert_eq!(Twins::read(Cbor::Tag(80, Box::new(t("x")))), Err("80".to_string()));
    }
    #[test] fn eggs_go_once() {
        let went = |n, from| { let e = egg_of(n, from).unwrap(); let got = e.as_ref().map(|e| e.0); let mut w = WENT.with(|w| std::mem::take(&mut *w.borrow_mut())); w.sort(); drop(e); WENT.with(|w| w.borrow_mut().clear()); (got, w) };
        assert_eq!(went(3, 1), (Some(1), vec![2, 3])); assert_eq!(went(3, 2), (Some(2), vec![1, 3])); assert_eq!(went(3, 9), (None, vec![1, 2, 3])); assert_eq!(went(0, 1), (Some(1), vec![2])); assert_eq!(went(0, 2), (Some(2), vec![1]));
        let all = || { let mut w = WENT.with(|w| std::mem::take(&mut *w.borrow_mut())); w.sort(); w };
        assert_eq!((name_of(chest(2)), all()), (("chest".to_string(), 2), vec![0, 1, 2])); let e = egg_in(3); assert_eq!((e.0, all()), (0, vec![1, 2, 3])); drop(e); all();
    }
    #[test] fn a_range_changes() { assert_eq!(anchored(b"abcXdef", b"abYYef"), (4, 2..5, 2..4)); assert_eq!(anchored(b"aa", b"aa"), (2, 2..2, 2..2)); assert_eq!(both_ways::<[u8]>(b"-abc", 0..4, b"abd", 0..3), (2, 7, 3)); let mut s = Span2 { at: 1..3, n: 0 }; assert_eq!(s.cut(b"aaab"), 2 + 2); assert_eq!(s, Span2 { at: 3..3, n: 1 }); }
    #[test] fn few_or_many() { let l = [5usize, 6, 5, 7, 5]; let m = places::<[usize]>(&l, 0..5).unwrap(); assert_eq!((m.len(), m[&5].len()), (3, 3)); assert_eq!(pairs_of::<[usize]>(&[7, 5, 9], 0..3, &m), (3 + 1 + 3, vec![3, 4])); assert!(places::<[usize]>(&[1, 0], 0..2).is_none()); }
    #[test] fn a_chain_of_errors() { let e = Thrown(Failed::Deep("x".parse::<u8>().unwrap_err().into())); assert_eq!(format!("{e:?}"), "thrown\n\nCaused by:\n\tdeep\nCaused by:\n\tinvalid digit found in string\n"); assert_eq!(format!("{:?}", Failed::Wrong("no".into())), "no\n\n"); }
    #[test] fn of_two_kinds() { #[derive(Clone)] struct Old(u8, String); struct New(String); impl PartialEq<Old> for New { fn eq(&self, o: &Old) -> bool { self.0 == o.1 } }
        let old = ["a", "b", "x", "d"].map(|t| Old(0, t.to_string())); let new = ["a", "b", "c", "c", "d"].map(|t| New(t.to_string())); let (mut x, mut y) = (0..4, 0..5); assert_eq!((anchor::<[Old], [New]>(&old, &mut x, &new, &mut y), x, y), (3, 2..3, 2..4)); }
    #[test] fn in_quotes() { assert_eq!(quotes(r#"a "b\"c\n" d"#), Ok(vec!["b\"c\n".to_string(), "d".to_string()])); assert_eq!((quotes("\"ab"), quotes(r#""ab\"#)), (Err(2), Err(0))); }
    #[test] fn a_number_in_a_struct() { assert_eq!((count_it(&2.0, 3), count_it(&2.5, 1), count_it("7", 2), count_it("x", 2)), (Some((2, true, 4)), Some((2, false, 2)), Some((7, false, 5)), None)); }
    #[test] fn put_there() { let mut a = Around { by: 1, v: vec![1, 2, 3] }; assert_eq!((put_around(&mut a, -1), put_around(&mut a, 0)), (11, 12)); assert_eq!(a.v, [7, 7, 5]); }
    #[test] fn from_the_back() { let mut l = vec![Line2::Name("a".into()), Line2::Name("b".into()), Line2::Rule]; let (i, n) = last_name(&mut l).unwrap(); n.push('!'); assert_eq!(i, 1); assert_eq!(format!("{l:?}"), r#"[Name("a"), Name("b!"), Rule]"#); assert!(last_name(&mut l[2..]).is_err()); }
    #[test] fn bounds_of_one() { use std::ops::Bound::*; let l = [1, 2, 3, 4]; assert_eq!((within2(&l, Lines2::Both(1..3)), within2(&l, Lines2::From(2..)), within2(&l, Lines2::To(..1)), within2(&l, Lines2::All(..))), (vec![2, 3], vec![3, 4], vec![1], l.to_vec())); assert_eq!(std::ops::RangeBounds::start_bound(&Lines2::From(2..)), Included(&2)); assert_eq!(first_of(&(3..5)), 3); assert_eq!(first_of(&(..5)), 0); }
    #[test] fn a_look_ahead() { assert_eq!((plus_between(["a", "b"]), plus_between(vec!["x".to_string()]), plus_between::<_, &str>([])), (Some("a+b".into()), Some("x".into()), None)); }
    #[test] fn a_name_in_bytes() { let p = Path2 { all: b"a/bc"[..].into(), name: b"bc".to_vec().into() }; assert_eq!((p.part(true), p.part(false), p.longer(3)), (&b"bc"[..], &b"a/bc"[..], true)); }
    #[test] fn nested_in() { assert_eq!(nested(&[Hour(1), Hour(1)]), (7200, Hour(0))); assert_eq!(2.55.part(), 25); }
}
/// The panic comes from `std`, goes through what calls it, and is caught behind that.
pub fn caught<R>(f: impl FnOnce() -> R) -> Option<R> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok() }
pub fn quotients(l: &[i32], by: &[i32]) -> Vec<String> {
    let mut out = vec![]; let (mut n, mut sum) = (0, 0);
    for (i, a) in l.iter().enumerate() { let b = by[i % by.len()]; let more = a + 1; let r = caught(|| { let twice = more * 2; n += 1; twice.wrapping_div(b) }); sum += r.unwrap_or(100); out.push(format!("{i} {a} {b} {more} {r:?} {n} {sum}")); }
    out
}
#[test] fn panics_from_std() { assert_eq!(quotients(&[1, 2, 3, 4], &[2, 0, 5]), ["0 1 2 2 Some(2) 1 2", "1 2 0 3 None 2 102", "2 3 5 4 Some(1) 3 103", "3 4 2 5 Some(5) 4 108"]); }
