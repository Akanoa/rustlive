//! Parts of a list to be changed, a function that is only named, and what is in a `Box`.
use std::time::Duration;
#[derive(Debug, Clone, Default, PartialEq)] pub struct Own { pub n: i64, pub s: String }
#[derive(Debug, PartialEq)] pub struct Bare(pub String);
pub fn turned(a: &mut [i32; 5]) { a.chunks_mut(2).for_each(|c| c.reverse()); }
pub fn turned_here() -> Vec<f64> { let mut a = vec![3.5, 1.0, 2.25]; a.chunks_mut(2).for_each(|c| c.reverse()); a }
pub fn turned_bare() -> Vec<Bare> { let mut a: Vec<Bare> = ["x", "y", "z"].iter().map(|s| Bare(s.to_string())).collect(); a.chunks_mut(2).for_each(|c| c.reverse()); a.rotate_right(1); a }
pub fn halves(a: &mut Vec<Own>) -> usize { let (l, r) = a.split_at_mut(1); l[0].n += r[0].n; r[0].s.push('!'); std::mem::swap(&mut l[0], &mut r[0]); let mut n = 0; for c in a.chunks_mut(2) { c[0].n *= 2; n += c.len(); } if let Some(x) = a.last_mut() { x.n = 0; } n }
pub fn sums(l: &[u8]) -> Vec<u32> { let mut a: Vec<u32> = l.iter().map(|x| *x as u32).collect(); for c in a.chunks_mut(3) { let t: u32 = c.iter().sum(); c[0] = t; } for x in a.iter_mut().skip(1).step_by(2) { *x += 100; } a }
pub fn rotated(a: &mut [Bare]) { a.rotate_right(1); a.swap(0, 1); }
pub fn blank(a: &mut Vec<Own>, b: &mut [bool], n: usize) -> Vec<u64> { a.fill_with(Default::default); b.fill_with(Default::default); let mut l = vec![7u64; n]; l.fill_with(Default::default); l.resize_with(n + 1, Default::default); l }
pub fn firsts(l: Vec<Option<String>>, m: Option<Own>) -> (Vec<String>, Own) { (l.into_iter().map(Option::unwrap_or_default).collect(), m.map_or_else(Default::default, |m| m)) }
pub fn waits(n: u64) -> (Duration, Box<Duration>) { let a: Box<Duration> = Box::new(Duration::from_millis(n)); let b = a.clone(); (*a + *b, b) }
pub fn in_box(a: Box<Own>, b: &Box<Own>, c: &mut Box<Own>) -> i64 { c.n += a.n; c.s.push_str(&b.s); let d = Box::new(Own { n: 1, s: a.s }); c.n + d.n + b.n }
pub fn new_text(a: &mut Box<&'static str>, b: &mut Box<f64>, c: &mut Box<String>) { **a = "new"; let old = std::mem::replace(&mut **b, 1.5); **b += old; **c = format!("{c}{old}"); }
pub fn put(a: &mut Box<f64>, b: &mut Box<&'static str>, c: &mut Box<Own>) -> f64 { let old = std::mem::replace(&mut **a, 1.5); **a += 1.0; **b = "new"; c.n += 1; **c = Own { n: c.n * 2, s: "o".into() }; old }
/// A trait for everything that is a text.
pub mod reps {
    use std::borrow::Cow;
    pub trait Rep { fn app(&mut self, n: usize, dst: &mut String); fn plain(&mut self) -> Option<Cow<'_, str>> { None } }
    impl<'a> Rep for &'a str { fn app(&mut self, n: usize, dst: &mut String) { for _ in 0..n { dst.push_str(self); } } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for Cow<'a, str> { fn app(&mut self, n: usize, dst: &mut String) { self.as_ref().app(n, dst) } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for &'a Cow<'a, str> { fn app(&mut self, n: usize, dst: &mut String) { self.as_ref().app(n, dst) } fn plain(&mut self) -> Option<Cow<'_, str>> { none(self) } }
    impl<'a> Rep for &'a String { fn app(&mut self, n: usize, dst: &mut String) { self.as_str().app(n, dst) } }
    fn none<T: AsRef<str>>(t: &T) -> Option<Cow<'_, str>> { let s = t.as_ref(); if s.contains('$') { None } else { Some(Cow::Borrowed(s)) } }
    pub fn all<R: Rep>(mut r: R, n: usize) -> String { let mut s = String::new(); r.app(n, &mut s); if let Some(p) = r.plain() { s.push('='); s.push_str(&p); } s }
    pub fn every() -> Vec<String> { let c: Cow<str> = Cow::Owned("c$".to_string()); vec![all("a", 2), all(Cow::Borrowed("b"), 1), all(&c, 2), all(&"d".to_string(), 1)] }
}
/// Two halves of a list, both to be changed.
pub mod split { use super::{Bare, Own};
    pub fn sort(a: &mut [i32]) { let n = a.len(); if n < 2 { return; } let (l, r) = a.split_at_mut(n / 2); sort(l); sort(r); let (mut x, mut i, mut j) = (Vec::with_capacity(n), 0, 0); while i < l.len() || j < r.len() { if j == r.len() || i < l.len() && l[i] <= r[j] { x.push(l[i]); i += 1; } else { x.push(r[j]); j += 1; } } a.copy_from_slice(&x); }
    pub fn trade(a: &mut Vec<Own>, b: &mut [Bare]) { { let (l, r) = a.split_at_mut(2); std::mem::swap(&mut l[0], &mut r[1]); l[1].n += r[0].n; for x in r.iter_mut() { x.s.push('r'); } } a[0].n = 9; let (x, y) = b.split_at_mut(1); std::mem::swap(&mut x[0], &mut y[0]); y[1].0.push('?'); }
    pub fn ends(a: &mut [u8]) -> Option<u8> { if let Some((f, r)) = a.split_first_mut() { *f += 1; r[0] = *f; if let Some((l, _)) = r.split_last_mut() { *l = 0; } } a.first().copied() }
    pub fn quick(a: &mut [i32]) { if a.len() < 2 { return; } let p = part(a); let (l, r) = a.split_at_mut(p); quick(l); quick(&mut r[1..]); }
    fn part(a: &mut [i32]) -> usize { let e = a.len() - 1; let mut i = 0; for j in 0..e { if a[j] < a[e] { a.swap(i, j); i += 1; } } a.swap(i, e); i }
}
/// Something of `std` that writes into what we have, for as long as it lives.
pub mod into { use std::io::{BufWriter, Cursor, Read, Seek, SeekFrom, Write}; use std::fmt::Write as _;
    pub struct Log<'a> { to: BufWriter<&'a mut Vec<u8>>, n: usize }
    impl<'a> Log<'a> { pub fn new(to: &'a mut Vec<u8>) -> Self { Log { to: BufWriter::new(to), n: 0 } } pub fn line(&mut self, s: &str) -> std::io::Result<()> { self.n += 1; writeln!(self.to, "{} {s}", self.n) } }
    pub fn logs(l: &[&str]) -> (Vec<u8>, usize) { let mut b = vec![b'>']; let mut g = Log::new(&mut b); for s in l { g.line(s).unwrap(); } g.to.flush().unwrap(); let n = g.n; drop(g); b.push(b'.'); (b, n) }
    pub fn fill(b: &mut [u8], n: u8) -> u64 { let mut c = Cursor::new(b); for i in 0..n { c.write_all(&[i, i]).unwrap(); } c.seek(SeekFrom::Start(1)).unwrap(); c.write_all(b"z").unwrap(); c.position() }
    pub fn both(n: usize) -> (Vec<u8>, String, Vec<u8>) { let mut v = Vec::new(); { let mut w = BufWriter::with_capacity(4, &mut v); for i in 0..n { write!(w, "{i},").unwrap(); } } let k = v.len(); let mut c = Cursor::new(&mut v); c.set_position(k as u64); c.write_all(b"end").unwrap(); let mut s = String::new(); c.set_position(1); c.read_to_string(&mut s).unwrap(); let mut two = [0; 2]; (&v[..]).read_exact(&mut two).unwrap(); (v, s, two.to_vec()) }
    pub fn text(l: &[u32]) -> String { let mut s = String::from("["); { let r = &mut s; for x in l { write!(r, "{x};").unwrap(); } } s.push(']'); s }
    pub fn lines(s: &mut String, l: &[&str]) -> usize { let at = s.len(); s.extend(l.iter().map(|x| x.to_uppercase())); let d: String = s.drain(..at).collect(); s.push_str(&d); d.len() }
    pub fn drained(v: &mut Vec<u8>, s: &mut String) -> (Vec<u8>, String) { let a = v.drain(1..3).map(|x| x * 2).collect(); let t = s.drain(..1).rev().collect(); v.push(9); s.push('!'); (a, t) }
}
/// Values without a `clone` that stay where they are, and what is in a `Box` in a struct.
pub mod stay { use super::{Bare, Own};
    pub struct Has<T> { pub x: T, pub n: i32 }
    pub fn turn(a: &mut [Bare; 4]) { a.chunks_mut(2).for_each(|c| c.reverse()); a.rotate_right(1); }
    pub fn vecs(a: &mut Vec<Bare>, h: &mut Has<Vec<Bare>>) -> usize { a[1..].rotate_left(1); a.push(Bare("n".into())); h.x.rotate_right(1); h.x[0].0.push('!'); let (l, r) = h.x.split_at_mut(1); std::mem::swap(&mut l[0], &mut r[0]); r[0].0.push('?'); a.swap(0, 1); a[0].0.push('.'); h.n += 1; h.x.iter().map(|x| x.0.len()).sum() }
    pub fn boxes(a: &mut [Box<Own>; 4], v: &mut Vec<Box<Own>>) -> Vec<Box<Own>> { a.chunks_mut(2).for_each(|c| c.reverse()); for c in v.chunks_mut(3) { c.rotate_left(1); c[0].n += 10; } let mut b = vec![Box::new(Own { n: 1, s: "x".into() }), Box::new(Own { n: 2, s: "y".into() })]; b.chunks_mut(2).for_each(|c| c.reverse()); let (l, r) = b.split_at_mut(1); std::mem::swap(&mut l[0], &mut r[0]); r[0].s.push('!'); l.swap_with_slice(r); b }
    pub fn d1(g: &mut Has<Box<&'static str>>) { **(&mut g.x) = "a"; }
    pub fn d2(h: &mut Has<Box<f64>>) -> f64 { std::mem::replace(&mut **(&mut h.x), 1.0) }
    pub fn d3(h: &mut Has<Box<f64>>) { *h.x += 0.5; *h.x *= 2.0; }
    pub fn d4(g: &mut Has<Box<&'static str>>) { *g.x = if *g.x == "a" { "b" } else { "c" }; }
    pub fn d5(mut k: Has<Box<u8>>) -> u8 { *k.x += 1; let r = &mut k.x; **r += 1; let q = &mut *k.x; *q += 1; *k.x }
    pub fn deep(h: &mut Has<Box<f64>>, g: &mut Has<Box<&'static str>>, k: Has<Box<u8>>) -> f64 { **(&mut g.x) = "a"; let old = std::mem::replace(&mut **(&mut h.x), 1.0); *h.x += 0.5; *g.x = if *g.x == "a" { "b" } else { "c" }; let mut k = k; *k.x += 1; old + *k.x as f64 }
}
/// Names that come from the module above, in the type of a function that is called.
pub mod above { use super::*; pub fn twice(f: fn(u64) -> Option<Duration>) -> Option<Duration> { let a = f(1)?; f(a.as_secs() + 1) } pub fn run() -> (Option<Duration>, Option<Duration>) { (twice(|n| Some(Duration::from_secs(n * 2))), twice(late)) } fn late(n: u64) -> Option<Duration> { if n > 5 { None } else { Some(Duration::from_secs(n + 10)) } } }
/// Methods that change a plain value, which is in a variable here.
pub mod eats { use std::borrow::Cow; use std::io::Read;
    pub trait Eat { fn eat(&mut self) -> Option<char>; fn rest(&mut self) -> Cow<'_, str>; }
    impl<'a> Eat for &'a str { fn eat(&mut self) -> Option<char> { let mut c = self.chars(); let r = c.next(); *self = c.as_str(); r } fn rest(&mut self) -> Cow<'_, str> { *self = self.trim_start(); Cow::Borrowed(self) } }
    impl Eat for u32 { fn eat(&mut self) -> Option<char> { let r = char::from_digit(*self % 10, 10); *self /= 10; r } fn rest(&mut self) -> Cow<'_, str> { *self += 1; Cow::Owned(self.to_string()) } }
    impl Eat for char { fn eat(&mut self) -> Option<char> { Some(std::mem::replace(self, 'z')) } fn rest(&mut self) -> Cow<'_, str> { self.make_ascii_uppercase(); self.to_string().into() } }
    pub fn all<E: Eat>(mut e: E, n: usize) -> String { let mut s = String::new(); for _ in 0..n { if let Some(c) = e.eat() { s.push(c); } } s.push('/'); s.push_str(&e.rest()); s.push('/'); s.extend(e.eat()); s }
    pub fn more<E: Eat>(e: &mut E) -> usize { e.eat(); let n = e.rest().len(); e.eat(); n }
    pub fn plain(s: &str) -> String { let mut t = s; let mut n = 4321u32; let mut c = 'q'; let a = (t.eat(), n.eat(), c.eat()); let l = t.rest().len() + n.rest().len() + c.rest().len(); format!("{a:?} {l} {t} {n} {c} {} {t} {n}", more(&mut t) + more(&mut n)) }
    /// The place of what it gives is in what it was given, and it changes that as well.
    pub trait Next<'a> { fn word(&mut self) -> Option<&'a str>; fn peek(&mut self) -> &str; fn upto<'s>(&'s mut self, n: usize) -> Cow<'s, str>; }
    impl<'a> Next<'a> for &'a str { fn word(&mut self) -> Option<&'a str> { let s = self.trim_start(); if s.is_empty() { return None; } let n = s.find(' ').unwrap_or(s.len()); *self = &s[n..]; Some(&s[..n]) } fn peek(&mut self) -> &str { *self = self.trim(); &self[..1] } fn upto<'s>(&'s mut self, n: usize) -> Cow<'s, str> { Cow::Borrowed(&self[..n]) } }
    pub fn words<'a, W: Next<'a>>(mut w: W) -> (Vec<&'a str>, String) { let a = w.word(); let mut p = w.peek().to_string(); p.push_str(&w.upto(2)); let mut l: Vec<&'a str> = a.into_iter().collect(); while let Some(x) = w.word() { l.push(x); } (l, p) }
    pub fn next_word<'a>(s: &mut &'a str) -> &'a str { let r = s.word().unwrap_or(""); if s.word().is_none() { *s = "end"; } r }
    pub fn all_words(t: &str) -> (Vec<&str>, usize) { let mut s = t; let mut l = vec![]; while s != "end" { l.push(next_word(&mut s)); } (l, s.len()) }
    pub fn bytes(mut b: &[u8]) -> std::io::Result<(Vec<u8>, usize)> { let mut two = [0; 2]; b.read_exact(&mut two)?; let k = b.len(); let mut v = two.to_vec(); b.read_to_end(&mut v)?; Ok((v, k * 10 + b.len())) }
}
/// The parts of a pattern, where the same ones next to each other become one.
pub mod runs { #[derive(Debug, Clone, PartialEq)] pub enum Ex { Empty, Lit(String), Any { nl: bool }, All(Vec<Ex>), Rep { child: Box<Ex>, lo: usize, hi: usize } }
    pub struct Info<'a> { pub ex: &'a Ex, pub kids: Vec<Info<'a>> }
    pub fn info(ex: &Ex) -> Info<'_> { let kids = match ex { Ex::All(l) => l.iter().map(info).collect(), Ex::Rep { child, .. } => vec![info(child)], _ => vec![] }; Info { ex, kids } }
    pub fn seek(i: &Info, deep: usize) -> Ex { match i.ex { Ex::All(_) => { let mut l = Vec::new(); for k in &i.kids { l.push(seek(k, deep + 1)); } Ex::All(l) } Ex::Rep { lo, hi, .. } => rep(seek(&i.kids[0], deep + 1), *lo, *hi), Ex::Any { .. } if deep > 5 => Ex::Empty, _ => i.ex.clone() } }
    pub fn rep(e: Ex, lo: usize, hi: usize) -> Ex { Ex::Rep { child: Box::new(e), lo, hi } }
    fn simple(e: &Ex) -> bool { matches!(e, Ex::Lit(..) | Ex::Any { .. }) }
    fn join(prev: &mut Ex, b: &Ex) -> bool { let (la, ha) = match prev { Ex::Rep { child, lo, hi } if simple(child) => (*lo, *hi), _ => return false }; let (atom, lb, hb) = match b { Ex::Rep { child, lo, hi } if simple(child) => (child.as_ref(), *lo, *hi), _ => return false };
        let same = match prev { Ex::Rep { child, .. } => child.as_ref() == atom, _ => false }; if !same { return false; } if let Ex::Rep { lo, hi, .. } = prev { *lo = la + lb; *hi = ha.max(hb); } true }
    pub fn runs(l: &mut Vec<Ex>) { let mut out: Vec<Ex> = Vec::with_capacity(l.len()); for e in l.drain(..) { if let Some(p) = out.last_mut() { if join(p, &e) { continue; } } out.push(e); } *l = out; }
    fn flat(e: Ex, out: &mut Vec<Ex>) { match e { Ex::Empty => {} Ex::All(l) => for x in l { flat(x, out); }, other => out.push(other) } }
    pub fn norm(e: Ex) -> Ex { match e { Ex::All(l) => { let mut f = Vec::with_capacity(l.len()); for x in l { flat(norm(x), &mut f); } runs(&mut f); f.retain(|x| *x != Ex::Empty); match f.len() { 0 => Ex::Empty, 1 => f.pop().unwrap(), _ => Ex::All(f) } } Ex::Rep { child, lo, hi } => match norm(*child) { Ex::Empty => Ex::Empty, c => rep(c, lo, hi) }, o => o } }
    pub fn all(e: &Ex) -> Ex { norm(seek(&info(e), 0)) }
    pub fn same(a: &Ex, b: &Ex) -> Option<bool> { let (Ex::Rep { child: x, .. }, Ex::Rep { child: y, .. }) = (a, b) else { return None }; Some(x == y && x.as_ref() == y.as_ref() && simple(x)) }
}
/// `impl Write` that is a list, and one that is not.
pub mod bytes { use std::io::{self, Write};
    fn int(n: u64, or: u8, w: &mut impl Write) -> io::Result<()> { match n { 0..=0x17 => w.write_all(&[n as u8 | or])?, 0x18..=0xff => w.write_all(&[0x18 | or, n as u8])?, _ => { w.write_all(&[0x1b | or])?; w.write_all(&n.to_be_bytes())? } } Ok(()) }
    pub struct Name { pub s: String, pub n: Vec<u64> }
    impl Name { pub fn put(&self, w: &mut impl Write) -> io::Result<usize> { int(self.s.len() as u64, 0x60, w)?; let k = w.write(self.s.as_bytes())?; for n in &self.n { int(*n, 0, w)?; } w.flush()?; Ok(k) } }
    pub fn list(l: &[Name]) -> io::Result<Vec<u8>> { let mut b = vec![]; for n in l { n.put(&mut b)?; } Ok(b) }
    pub fn slice(l: &Name, b: &mut [u8]) -> (bool, usize) { let mut w = &mut *b; let r = l.put(&mut w).is_ok(); let left = w.len(); (r, left) }
}
/// What is behind a pointer has fields.
pub mod behind { use super::Own; use std::{cell::{Ref, RefCell}, rc::Rc, sync::{Arc, Mutex, MutexGuard, RwLock}};
    #[derive(Debug, PartialEq)] pub struct Tree { pub v: Own, pub l: Option<Box<Tree>>, pub r: Option<Box<Tree>> }
    pub struct Mine(pub Own); impl std::ops::Deref for Mine { type Target = Own; fn deref(&self) -> &Own { &self.0 } }
    pub fn leaf(n: i64) -> Box<Tree> { Box::new(Tree { v: Own { n, s: String::new() }, l: None, r: None }) }
    pub fn add(t: &mut Box<Tree>, n: i64) { let at = if n < t.v.n { &mut t.l } else { &mut t.r }; match at { Some(x) => add(x, n), None => *at = Some(leaf(n)) } }
    pub fn sum(t: &Box<Tree>) -> i64 { t.v.n + t.l.as_ref().map_or(0, |x| sum(x)) + t.r.as_ref().map_or(0, sum) }
    pub fn deep(t: Box<Tree>) -> usize { let Tree { l, r, .. } = *t; 1 + l.map_or(0, deep).max(r.map_or(0, deep)) }
    pub fn left(mut t: Box<Tree>) -> i64 { while let Some(l) = t.l { t = l; } t.v.n }
    pub fn rc(a: Rc<Own>, b: &Arc<Own>) -> i64 { let c = Rc::clone(&a); c.n * b.n + a.s.len() as i64 }
    pub fn cells(a: &Rc<RefCell<Own>>, b: &Mutex<Own>, c: &RwLock<Own>) -> i64 { a.borrow_mut().n += 1; let mut g = b.lock().unwrap(); g.n *= 2; g.s.push('m'); c.write().unwrap().n = g.n; let r = a.borrow(); r.n + g.n + c.read().unwrap().n }
    pub fn guards(a: Ref<Own>, mut b: MutexGuard<Own>, c: &Mine) -> i64 { b.n += a.n; b.n + c.n }
    pub fn list(l: Vec<Box<Own>>, m: &[Rc<Own>]) -> (i64, String) { (l.iter().map(|x| x.n).sum::<i64>() + m.iter().filter(|x| x.s.is_empty()).map(|x| x.n).max().unwrap_or(0), l.into_iter().map(|x| x.s).collect()) }
}
#[cfg(test)] mod tests { use super::*;
    fn own(n: i64, s: &str) -> Own { Own { n, s: s.into() } }
    #[test] fn t_in_box() { let mut c = Box::new(own(1, "c")); assert_eq!(in_box(Box::new(own(2, "a")), &Box::new(own(3, "b")), &mut c), 7); assert_eq!(*c, own(3, "cb")); let (mut a, mut b, mut c) = (Box::new("a"), Box::new(0.5), Box::new("c".to_string())); new_text(&mut a, &mut b, &mut c); assert_eq!((*a, *b, &**c), ("new", 2.0, "c0.5")); }
    #[test] fn t_behind() { use {behind::*, std::{cell::RefCell, rc::Rc, sync::{Arc, Mutex, RwLock}}};
        let mut t = leaf(5); for n in [2, 8, 1, 3] { add(&mut t, n); } assert_eq!((sum(&t), t.l.as_ref().unwrap().r.as_ref().unwrap().v.n), (19, 3)); assert_eq!(left(Box::new(Tree { v: own(4, ""), l: t.l.take(), r: None })), 1); assert_eq!(deep(t), 2);
        assert_eq!(rc(Rc::new(own(2, "ab")), &Arc::new(own(3, ""))), 8);
        let (a, b, c) = (Rc::new(RefCell::new(own(1, "a"))), Mutex::new(own(2, "b")), RwLock::new(own(3, "c"))); assert_eq!(cells(&a, &b, &c), 10); assert_eq!((&*b.lock().unwrap(), c.read().unwrap().n), (&own(4, "bm"), 4));
        assert_eq!(guards(a.borrow(), b.lock().unwrap(), &Mine(own(1, ""))), 7); assert_eq!(b.lock().unwrap().n, 6);
        assert_eq!(list(vec![Box::new(own(1, "x")), Box::new(own(2, "y"))], &[Rc::new(own(5, "")), Rc::new(own(9, "z"))]), (8, "xy".into())); }
    #[test] fn t_split() { use split::*; let mut a = [3, 1, 2, 5, 4]; sort(&mut a); assert_eq!(a, [1, 2, 3, 4, 5]); let mut a = vec![3, 1, 2, 5, 4, 1]; quick(&mut a); assert_eq!(a, [1, 1, 2, 3, 4, 5]);
        let mut a: Vec<Own> = (1..5).map(|i| own(i, "x")).collect(); let mut b = ["a", "b", "c"].map(|s| Bare(s.into())); trade(&mut a, &mut b); assert_eq!(a, [own(9, "x"), own(5, "x"), own(3, "xr"), own(1, "xr")]); assert_eq!(b, ["b", "a", "c?"].map(|s| Bare(s.into())));
        let mut a = [1u8, 2, 3]; assert_eq!(ends(&mut a), Some(2)); assert_eq!(a, [2, 2, 0]); }
    #[test] fn t_into() { use into::*; assert_eq!(logs(&["a", "b"]), (b">1 a\n2 b\n.".to_vec(), 2)); let mut b = [9u8; 5]; assert_eq!(fill(&mut b, 2), 2); assert_eq!(b, [0, b'z', 1, 1, 9]); assert_eq!(both(3), (b"0,1,2,end".to_vec(), ",1,2,end".into(), b"0,".to_vec())); assert_eq!(text(&[1, 2]), "[1;2;]");
        let mut s = "ab".to_string(); assert_eq!(lines(&mut s, &["x", "y"]), 2); assert_eq!(s, "XYab"); let mut v = vec![1, 2, 3, 4]; assert_eq!(drained(&mut v, &mut s), (vec![4, 6], "X".into())); assert_eq!((v, &*s), (vec![1, 4, 9], "Yab!")); }
    #[test] fn t_runs() { use runs::*; let a = || Ex::Lit("a".into()); let e = Ex::All(vec![rep(a(), 1, 2), Ex::Empty, Ex::All(vec![rep(a(), 0, 5), rep(Ex::Any { nl: true }, 1, 1)]), rep(Ex::Any { nl: true }, 2, 3), a()]);
        assert_eq!(all(&e), Ex::All(vec![rep(a(), 1, 5), rep(Ex::Any { nl: true }, 3, 3), a()])); assert_eq!(all(&Ex::All(vec![Ex::Empty, rep(a(), 0, 1), rep(a(), 0, 1)])), rep(a(), 0, 1)); assert_eq!((same(&rep(a(), 1, 1), &rep(a(), 2, 2)), same(&a(), &e), same(&rep(a(), 1, 1), &rep(Ex::Empty, 1, 1))), (Some(true), None, Some(false))); }
    #[test] fn t_bytes() { use bytes::*; let n = |s: &str, n: &[u64]| Name { s: s.into(), n: n.to_vec() }; assert_eq!(list(&[n("ab", &[1, 200]), n("", &[1000])]).unwrap(), [0x62, 97, 98, 1, 0x18, 200, 0x60, 0x1b, 0, 0, 0, 0, 0, 0, 3, 232]); let mut b = [7u8; 6]; assert_eq!(slice(&n("ab", &[1]), &mut b), (true, 2)); assert_eq!(b, [0x62, 97, 98, 1, 7, 7]); assert!(!slice(&n("abc", &[1000]), &mut b).0); }
    #[test] fn t_stay() { use stay::*; let b = |s: &str| Bare(s.into()); let mut a = ["a", "b", "c", "d"].map(b); turn(&mut a); assert_eq!(a, ["c", "b", "a", "d"].map(b)); let mut v: Vec<Bare> = ["a", "b", "c"].map(b).into(); let mut h = Has { x: ["x", "y"].map(b).into(), n: 1 }; assert_eq!(vecs(&mut v, &mut h), 4); assert_eq!(v, ["c.", "a", "b", "n"].map(b)); assert_eq!((&h.x[..], h.n), (&["x", "y!?"].map(b)[..], 2));
        let (mut h, mut g) = (Has { x: Box::new(3.0), n: 0 }, Has { x: Box::new("z"), n: 0 }); assert_eq!(deep(&mut h, &mut g, Has { x: Box::new(1), n: 0 }), 5.0); assert_eq!((*h.x, *g.x), (1.5, "b")); }
    #[test] fn t_boxed() { use stay::*; let (mut h, mut g) = (Has { x: Box::new(3.0), n: 0 }, Has { x: Box::new("z"), n: 0 }); d1(&mut g); assert_eq!(*g.x, "a"); d4(&mut g); assert_eq!(*g.x, "b"); assert_eq!(d2(&mut h), 3.0); d3(&mut h); assert_eq!(*h.x, 3.0); assert_eq!(d5(Has { x: Box::new(1), n: 0 }), 4); }
    #[test] fn t_boxes_in_parts() { let b = |n: i64| Box::new(own(n, "")); let mut a = [b(3), b(1), b(2), b(4)]; let mut v = vec![b(1), b(2), b(3), b(4)]; let r = stay::boxes(&mut a, &mut v); assert_eq!(a, [b(1), b(3), b(4), b(2)]); assert_eq!(v, [b(12), b(3), b(1), b(14)]); assert_eq!(r, [Box::new(own(2, "y!")), Box::new(own(1, "x"))]); }
    #[test] fn t_above() { assert_eq!(above::run(), (Some(Duration::from_secs(6)), None)); assert_eq!(above::twice(|n| Duration::from_secs(1).checked_mul(n as u32)), Some(Duration::from_secs(2))); }
    #[test] fn t_eats() { use eats::*; assert_eq!((all("ab  cd", 2), all(4321u32, 2), all('q', 1)), ("ab/cd/c".into(), "12/44/4".into(), "q/Z/Z".into())); assert_eq!(plain("a bcd"), "(Some('a'), Some('1'), Some('q')) 7 d 4 Z 4 d 4"); let mut s = " xyz"; assert_eq!((more(&mut s), s), (3, "yz")); assert_eq!(words(" ab cd  ef "), (vec!["ab", "cd", "ef"], "ccd".into())); assert_eq!(all_words("a b c d e"), (vec!["a", "c", "e"], 3)); assert_eq!(bytes(b"abcd").unwrap(), (b"abcd".to_vec(), 20)); }
    #[test] fn t_reps() { assert_eq!(reps::every(), ["aa=a", "b=b", "c$c$", "d"]); }
    #[test] fn t_turned() { let mut a = [1, 2, 3, 4, 5]; turned(&mut a); assert_eq!(a, [2, 1, 4, 3, 5]); assert_eq!(turned_here(), [1.0, 3.5, 2.25]); assert_eq!(turned_bare(), ["z", "y", "x"].map(|s| Bare(s.into()))); }
    #[test] fn t_halves() { let mut a = vec![own(1, "a"), own(2, "b"), own(3, "c")]; assert_eq!(halves(&mut a), 3); assert_eq!(a, [own(4, "b!"), own(3, "a"), own(0, "c")]); assert_eq!(sums(&[1, 2, 3, 4]), [6, 102, 3, 104]); }
    #[test] fn t_rotated() { let mut a = ["a", "b", "c"].map(|s| Bare(s.into())); rotated(&mut a); assert_eq!(a, ["a", "c", "b"].map(|s| Bare(s.into()))); }
    #[test] fn t_blank() { let (mut a, mut b) = (vec![own(1, "a"); 2], [true, false]); assert_eq!(blank(&mut a, &mut b, 2), [0, 0, 0]); assert_eq!((a, b), (vec![Own::default(); 2], [false; 2])); assert_eq!(firsts(vec![Some("x".into()), None], None), (vec!["x".to_string(), String::new()], Own::default())); }
    #[test] fn t_boxes() { let ms = Duration::from_millis; assert_eq!(waits(3), (ms(6), Box::new(ms(3)))); let (mut a, mut b, mut c) = (Box::new(0.5), Box::new("old"), Box::new(own(1, "x"))); assert_eq!(put(&mut a, &mut b, &mut c), 0.5); assert_eq!((*a, *b, *c), (2.5, "new", own(4, "o"))); }
}
