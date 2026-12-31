//! Functions that use the macros of the project.
use std::collections::BTreeMap;
use std::fmt::Write;

macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Err(e.into()) } }; }
macro_rules! some { ($e:expr $(, $or:expr)?) => { match $e { Some(v) => v, None => return some!(@ $($or)?) } }; (@) => { None }; (@ $or:expr) => { $or }; }
macro_rules! tree { () => { BTreeMap::new() }; ($($k:expr => $v:expr),+ $(,)?) => {{ let mut m = tree!(); $(m.insert($k.into(), $v);)+ m }}; }
macro_rules! count { () => { 0usize }; ($h:tt $($t:tt)*) => { 1 + count!($($t)*) }; }
macro_rules! largest { ($x:expr) => { $x }; ($x:expr, $($y:expr),+) => {{ let a = $x; let b = largest!($($y),+); if a > b { a } else { b } }}; }
macro_rules! vowel { () => { 'a' | 'e' | 'i' | 'o' | 'u' }; }
macro_rules! expect {
    ($p:expr, $want:pat $(if $g:expr)? => $got:expr, $what:literal) => {
        match $p.next() {
            Some($want) $(if $g)? => $got,
            Some(other) => return Err(format!("{} instead of {}", other, $what)),
            None => return Err(concat!("no ", $what).to_string()),
        }
    };
}
/// Adds to a text, with a name of its own.
macro_rules! say { ($to:expr, $($x:tt)*) => { let n = $to.len(); write!($to, $($x)*).unwrap(); $to.push_str(&format!("[{n}..{}]", $to.len())); }; }
macro_rules! make { ($t:ident { $($f:ident $(: $v:expr)?),* }) => { $t { $($f $(: $v)?),* } }; }
macro_rules! limited { ($n:ident, $max:expr, $b:block) => { loop { if $n >= $max { break; } $b $n += 1; } }; }

#[derive(Debug, PartialEq, Clone)]
pub struct Item { pub name: String, pub n: u32 }

pub fn sum(l: &[&str]) -> Result<u32, String> { let mut v = 0; for e in l { v += ok!(e.parse::<u32>().map_err(|x| format!("{e}: {x}"))); } let e = ok!(Ok::<u32, String>(v + 1)); Ok(e) }
pub fn second(l: &[u32], i: usize) -> Option<u32> { let v = some!(l.get(i)); let at = some!(l.get(*v as usize), Some(99)); Some(*at) }
pub fn words(t: &str) -> BTreeMap<String, usize> { let m = 2; let mut l: BTreeMap<String, usize> = tree! { "m" => m, "all" => t.len(), }; for w in t.split(' ') { *l.entry(w.to_string()).or_insert(0) += count!(a (b c) [d]) * m; } l }
pub fn top(a: i32, b: i32) -> (i32, String) { (largest!(b, a, a * b, 3), format!("{}-{}", largest!(a, b), vec![largest!(1, a), largest!(b)].len())) }
pub fn vowels(t: &str) -> usize { t.chars().filter(|c| matches!(c, vowel!())).count() + t.chars().map(|c| match c { vowel!() => 10, _ => 0 }).sum::<usize>() }
pub fn pair(t: &str) -> Result<(u32, char), String> {
    let mut p = t.chars();
    let a = expect!(p, c if c.is_ascii_digit() => c.to_digit(10).unwrap(),
        "a number");
    let other = expect!(p, c @ ('x' | 'y') => c, "x or y");
    Ok((a, other))
}
pub fn told(n: usize) -> String { let mut out = String::new(); say!(out, "{:>3}|", n); let m = n + 1; say!(out, "{m} {n}"); if n > 5 { say!(out, "!"); } out }
pub fn made(name: &str, n: u32) -> Vec<Item> { let name = name.to_string(); vec![make!(Item { n, name: name.to_uppercase() }), make!(Item { name, n: n + 1 })] }
pub fn squares(max: u32) -> Vec<u32> { let (mut i, mut l) = (0, vec![]); limited!(i, max * 2, { if i % 2 == 1 { i += 1; continue; } l.push(i * i); }); l }
/// One that knows variables of the function around it, though there is another one of that name closer by.
pub fn balance(l: &[i32]) -> Result<i32, (i32, usize)> {
    let mut left = 100; let mut steps = 0;
    macro_rules! take { ($n:expr) => {{ steps += 1; left -= $n; if left < 0 { return Err((left, steps)); } }}; }
    for n in l { if *n > 50 { take!(*n); } take!(1); if *n < 0 { let left = 5; take!(left); } }
    Ok(left)
}
pub fn first_of<T: Clone + std::fmt::Debug, E: From<String>>(l: &[T], n: usize) -> Result<Vec<T>, E> { let mut out = vec![]; for i in 0..n { out.push(ok!(l.get(i).cloned().ok_or(format!("only {:?}", l)))); } Ok(out) }
/// A `from` for each of them, and rustc knows which one it is.
#[derive(Debug, PartialEq, Clone)] pub enum Cell { Nil, Yes(bool), Num(i64), Text(String), Row(Vec<Cell>) }
macro_rules! numbers { ($($t:ty)*) => { $(impl From<$t> for Cell { fn from(n: $t) -> Cell { Cell::Num(n as i64) } })* }; }
numbers!(u8 u32 i64 u64 usize);
macro_rules! rows { ($($n:ident)*) => { impl<$($n: Into<Cell>),*> From<($($n,)*)> for Cell { #[allow(non_snake_case)] fn from(($($n,)*): ($($n,)*)) -> Cell { Cell::Row(vec![$($n.into()),*]) } } }; }
rows!(A); rows!(A B); rows!(A B C);
impl From<()> for Cell { fn from(_: ()) -> Cell { Cell::Nil } }
impl From<bool> for Cell { fn from(b: bool) -> Cell { Cell::Yes(b) } }
impl From<&str> for Cell { fn from(t: &str) -> Cell { Cell::Text(t.into()) } }
impl From<String> for Cell { fn from(t: String) -> Cell { Cell::Text(t + "!") } }
impl<T: Into<Cell>> From<Vec<T>> for Cell { fn from(l: Vec<T>) -> Cell { Cell::Row(l.into_iter().map(Into::into).collect()) } }
impl<T: Into<Cell>, const N: usize> From<[T; N]> for Cell { fn from(l: [T; N]) -> Cell { let mut l: Vec<Cell> = l.into_iter().map(Into::into).collect(); l.reverse(); Cell::Row(l) } }
impl From<&Cell> for bool { fn from(c: &Cell) -> bool { !matches!(c, Cell::Nil) } }
impl From<&mut Cell> for bool { fn from(c: &mut Cell) -> bool { let there = From::<&Cell>::from(c); *c = Cell::Nil; there } }
impl From<&&mut Cell> for bool { fn from(c: &&mut Cell) -> bool { !<bool as From<&Cell>>::from(*c) } }
pub fn emptied(mut c: Cell) -> (bool, bool, bool, Cell) { let a = bool::from(&c); let b = (&mut c).into(); let r = &mut c; (a, b, From::from(&r), c) }
pub fn constant(t: &str) -> Cell {
    macro_rules! cell { ($e:expr) => { Some(Cell::from($e)) }; }
    let c = match t { "none" => cell!(()), "yes" => cell!(true), "two" => cell!([1u8, 2]), "pair" => cell!((7u32, "x")), "list" => cell!(vec!["a", "b"]), t => match t.parse::<u64>() { Ok(n) => cell!(n), Err(_) => cell!(t.to_string()) } };
    c.unwrap()
}
pub fn plain(n: usize) -> Vec<Cell> { let t = (n > 1, ()); vec![().into(), n.into(), t.into(), [n, 1].into(), "t".into(), String::from("t").into()] }
/// A function in here is as generic as one outside.
pub fn joined(l: &[u32], by: Option<&str>) -> String {
    fn plain(iter: impl Iterator<Item = String>, by: &str) -> String { let mut out = String::new(); for (i, t) in iter.enumerate() { if i > 0 { out.push_str(by); } out.push_str(&t); } out }
    fn most<T: PartialOrd + Clone, I: IntoIterator<Item = T>>(l: I) -> Option<T> { let mut m: Option<T> = None; for x in l { if m.as_ref().map_or(true, |m| x > *m) { m = Some(x.clone()); } } m }
    let n = most(l.iter().copied()).unwrap_or(0) + most(vec![1u32, 2]).unwrap();
    let it = l.iter().map(|x| (x + n).to_string());
    match by { Some(by) => plain(it, by), None => plain(it.collect::<Vec<_>>().into_iter(), "") }
}
/// What a pattern takes out of something that stays there is a copy.
#[derive(Clone, Copy, Debug, PartialEq, Default)] pub struct Place { from: u32, to: u32 }
pub struct Walk { now: Result<Option<(char, Place)>, String>, last: Place, near: [Place; 2], seen: Option<Place> }
impl Walk {
    fn place(&self) -> Place { match self.now { Ok(Some((_, at))) => at, _ => self.last } }
    fn seen(&self) -> Option<Place> { match self { Walk { seen, .. } => *seen } }
    fn ends(&self) -> (Place, Option<Place>) { let Walk { near: [a, _], seen, .. } = *self; (a, seen) }
    fn step(&mut self, by: u32) { if let Ok(Some((c, at))) = &mut self.now { *c = 'b'; at.from += by; at.to = at.from + 1; self.last = *at; } self.last.to += 5; self.near[0].from += by; if let Some(s) = &mut self.seen { s.to = 77; } }
}
pub fn walked(t: char) -> Vec<Place> {
    let mut w = Walk { now: Ok(Some((t, Place { from: 1, to: 2 }))), last: Place::default(), near: [Place { from: 3, to: 4 }; 2], seen: Some(Place { from: 5, to: 6 }) };
    let (a, s, e, l, both) = (w.place(), w.seen(), w.ends(), w.last, (w.last, w.seen)); let near = w.near; let kept = if let Ok(Some(x)) = w.now { x } else { (t, a) };
    w.step(10); let b = w.place(); w.now = Ok(None); let c = w.place(); w.step(1);
    vec![a, s.unwrap(), e.0, e.1.unwrap(), l, both.0, both.1.unwrap(), near[0], kept.1, b, c, w.last]
}
/// A number that somebody holds on to: what is changed there has to arrive.
pub enum Digits { One(Option<u64>), Many(Vec<u64>) }
impl std::ops::Deref for Digits { type Target = [u64]; fn deref(&self) -> &[u64] { match self { Digits::One(None) => &[], Digits::One(Some(x)) => std::slice::from_ref(x), Digits::Many(l) => l } } }
impl std::ops::DerefMut for Digits { fn deref_mut(&mut self) -> &mut [u64] { match self { Digits::One(None) => &mut [], Digits::One(Some(x)) => std::slice::from_mut(x), Digits::Many(l) => l } } }
pub fn doubled(d: &mut Digits) { for x in d.iter_mut() { *x *= 2; } if let Some(x) = d.first_mut() { *x += 1; } }
pub struct Holds<'a> { n: &'a mut u32, by: u32 }
impl<'a> Holds<'a> { pub fn new(n: &'a mut u32) -> Holds<'a> { Holds { n, by: 2 } } pub fn step(&mut self) { *self.n += self.by; } }
fn larger<'a>(a: &'a mut u32, b: &'a mut u32) -> &'a mut u32 { if *a > *b { a } else { b } }
pub fn held(mut n: u32) -> (u32, u32, u32, u32) { { let mut h = Holds::new(&mut n); h.step(); h.step(); } let mut m = n; let c = std::cell::Cell::from_mut(&mut m); c.set(c.get() * 2); let (mut a, mut b) = (1, 2); *larger(&mut a, &mut b) += 10; (n, m, a, b) }
/// `self` with a type of its own, as a macro may write it.
macro_rules! kept { ($t:ty: $n:ident) => { impl Nest { pub fn $n(self: $t, by: u32) -> u32 { self.n * by + self.inside.as_ref().map_or(0, |i| i.n) } } }; }
#[derive(Clone, Debug, PartialEq)] pub struct Nest { n: u32, inside: Option<std::rc::Rc<Nest>> }
kept!(&Self: by_ref); kept!(std::rc::Rc<Self>: by_rc); kept!(Box<Self>: by_box); kept!(&std::sync::Arc<Self>: by_arc);
impl Nest { pub fn grown(self: Box<Self>) -> Box<Self> { let n = self.n + 1; Box::new(Nest { n, inside: Some(std::rc::Rc::new(*self)) }) } pub fn next(mut self: Box<Self>) -> Nest { self.n += 5; *self } pub fn more(self: &mut Self) { self.n += 1; } }
pub fn nested(n: u32) -> (u32, u32, u32, u32, Nest) { let mut a = Nest { n, inside: None }; a.more(); let b = Box::new(a.clone()).grown(); (a.by_ref(2), std::rc::Rc::new(a.clone()).by_rc(3), b.clone().by_box(4), std::sync::Arc::new(a).by_arc(5), b.next()) }
/// A constant of a `T`, which is another one for each of them.
#[allow(non_upper_case_globals)] pub trait Source { const stops: bool; const STEP: usize = 1; fn left(&self) -> usize; fn stop(&mut self, failed: &mut bool) { *failed = Self::stops; } }
#[allow(non_upper_case_globals)] impl Source for &[u8] { const stops: bool = true; const STEP: usize = 2; fn left(&self) -> usize { self.len() } }
#[allow(non_upper_case_globals)] impl Source for String { const stops: bool = false; fn left(&self) -> usize { self.len() * 10 } }
#[allow(non_upper_case_globals)] impl<R: Source> Source for &mut R { const stops: bool = R::stops; const STEP: usize = R::STEP + 1; fn left(&self) -> usize { R::left(self) } }
pub struct Reads<R> { from: R, failed: bool }
impl<R: Source> Reads<R> { pub fn told(&mut self) -> (usize, bool) { if R::stops && self.failed { return (0, true); } let n = self.from.left() * R::STEP; self.from.stop(&mut self.failed); (n, self.failed) } }
pub fn reads(mut t: String) -> Vec<(usize, bool)> { let mut a = Reads { from: &b"abc"[..], failed: false }; let through = (steps(&mut t), false); let mut b = Reads { from: t, failed: false }; vec![a.told(), a.told(), b.told(), b.told(), through] }
pub fn steps<R: Source>(r: R) -> usize { let n = r.left() * R::STEP; if R::stops { n + 1000 } else { n } }
/// Is it still only borrowed when compiled code gets it?
pub fn kind_of(c: std::borrow::Cow<'_, str>) -> (bool, usize) { (matches!(c, std::borrow::Cow::Borrowed(_)), c.len()) }
pub struct Key<'a> { text: std::borrow::Cow<'a, str> }
impl Key<'_> { pub fn kind(self) -> (bool, usize) { kind_of(self.text) } }
pub fn key_kinds(l: &BTreeMap<String, u8>) -> Vec<(bool, usize)> { use std::borrow::Cow; let own = String::from("own"); let mut out: Vec<_> = l.keys().map(|k| Key { text: Cow::Borrowed(&**k) }.kind()).collect(); out.push(Key { text: Cow::Borrowed(&own) }.kind()); out.push(kind_of(Cow::Owned(own))); out }
/// A type of ours around what goes over a map.
type Inside<'a> = std::collections::btree_map::Iter<'a, String, u32>;
pub struct Pairs<'a> { it: Inside<'a> }
impl<'a> Iterator for Pairs<'a> { type Item = (&'a str, u32); fn next(&mut self) -> Option<(&'a str, u32)> { self.it.next().map(|(k, n)| (k.as_str(), *n)) } }
pub struct Stock(BTreeMap<String, u32>);
impl Stock { pub fn pairs(&self) -> Pairs<'_> { Pairs { it: self.0.iter() } } pub fn all(&self) -> u32 { self.pairs().map(|x| x.1).sum() } }
pub fn order(a: f32, b: f32) -> (Option<std::cmp::Ordering>, Result<bool, std::convert::Infallible>, std::cmp::Ordering) { (a.partial_cmp(&b), TryFrom::try_from(a < b), a.total_cmp(&b)) }
/// Hands on the writer that it was given, which may be a `&mut String`.
pub trait Hex { const EMPTY: Self; fn hex<W: std::fmt::Write>(&self, to: W) -> std::fmt::Result; }
impl Hex for u8 { const EMPTY: u8 = 0; fn hex<W: std::fmt::Write>(&self, mut to: W) -> std::fmt::Result { write!(to, "{self:x}") } }
pub trait Sums { type Bits: Hex + PartialEq + Copy; fn bits(&self) -> Self::Bits; }
impl Sums for Vec<u8> { type Bits = u8; fn bits(&self) -> u8 { self.iter().sum() } }
pub fn handed<B: Sums>(b: &B, mut to: impl std::fmt::Write) -> std::fmt::Result { let n = b.bits(); if n != B::Bits::EMPTY { to.write_str("0x")?; n.hex(to)?; } Ok(()) }
pub fn hexed(l: &[&[u8]]) -> String { let mut out = String::new(); for l in l { handed(&l.to_vec(), &mut out).unwrap(); out.push('.'); } out }
/// Iterators of the standard library that compiled code made, and this uses up.
#[derive(Debug)] pub struct Slot<T> { key: String, value: T }
pub struct Names<'a, T> { inner: std::slice::Iter<'a, Slot<T>> }
impl<'a, T> Iterator for Names<'a, T> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> { self.inner.next().map(|s| &*s.key) }
    fn count(self) -> usize { self.inner.count() }
    fn last(self) -> Option<&'a str> { self.inner.last().map(|s| &*s.key) }
    fn fold<B, F: FnMut(B, &'a str) -> B>(self, b: B, mut f: F) -> B { let mut b = b; for s in self.inner { b = f(b, &s.key); } b }
}
pub struct Taken<T> { all: std::vec::IntoIter<Slot<T>>, left: std::vec::IntoIter<u8> }
impl<T: Copy> Taken<T> { pub fn values(self) -> Vec<T> { self.all.map(|s| s.value).collect() } pub fn rest(self) -> usize { self.left.rev().skip(1).map(|b| b as usize).sum::<usize>() + self.all.count() } }
pub struct Letters<'a> { chars: std::str::Chars<'a>, ats: std::slice::Iter<'a, u32> }
impl Letters<'_> { pub fn number(self) -> (usize, u32) { (self.chars.count(), self.ats.sum()) } pub fn both(self) -> String { self.chars.zip(self.ats).map(|(c, n)| format!("{c}{n}")).collect() } }
pub fn how_many(l: std::slice::Iter<'_, Slot<char>>, more: std::slice::Iter<'_, u8>) -> (usize, Option<u8>) { (l.count(), more.max().copied()) }
pub fn slots<T: Copy>(l: &[(&str, T)]) -> Vec<Slot<T>> { l.iter().map(|(k, v)| Slot { key: k.to_string(), value: *v }).collect() }
pub fn names<T>(l: &[Slot<T>]) -> Names<'_, T> { Names { inner: l.iter() } }
/// A `&mut [T]` and pointers that are kept in a type of ours.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Head<'b> { name: &'b str, value: &'b [u8] }
#[derive(Debug, PartialEq)] pub struct Ask<'h, 'b> { way: Option<&'b str>, heads: &'h mut [Head<'b>] }
impl<'h, 'b> Ask<'h, 'b> {
    pub fn new(heads: &'h mut [Head<'b>]) -> Ask<'h, 'b> { Ask { way: None, heads } }
    pub fn fill(&mut self, t: &'b str) -> usize { let mut n = 0; for (h, l) in self.heads.iter_mut().zip(t.lines()) { if let Some((k, v)) = l.split_once('=') { *h = Head { name: k, value: v.as_bytes() }; n += 1; } } self.way = Some(&t[..1]); n }
}
pub struct Ends<'a> { first: *const u8, past: *const u8, of: std::marker::PhantomData<&'a ()> }
impl<'a> Ends<'a> { pub fn len(&self) -> usize { self.past as usize - self.first as usize } }
pub fn ends(t: &[u8]) -> Ends<'_> { let r = t.as_ptr_range(); Ends { first: r.start, past: r.end, of: std::marker::PhantomData } }
/// In here a `Pause` is one of ours, and in `far` it is that of `std`, which is not the only one of the crate.
pub type Pause = Step;
pub mod far {
    use core::time::Duration as Pause; use super::Step;
    #[derive(Clone, Copy, Debug, PartialEq)] pub struct At(pub u64);
    impl std::ops::Add<Step> for At { type Output = At; fn add(self, by: Step) -> At { At(self.0 + by.0 as u64 * 60) } }
    impl std::ops::Add<Pause> for At { type Output = At; fn add(self, by: Pause) -> At { At(self.0 + by.as_secs()) } }
    impl std::ops::AddAssign<Pause> for At { fn add_assign(&mut self, by: Pause) { *self = *self + by; } }
    pub fn later(a: At) -> [At; 2] { let mut b = a + Step(1); b += Pause::from_secs(5); [a + Pause::from_secs(7), b] }
}
/// `!0` is all the bits of whatever type it turns out to have.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Spot { index: u16, hash: u32 }
impl Spot { pub fn nowhere(&self) -> bool { self.index == !0 } pub fn none() -> Spot { Spot { index: !0, hash: !0 } } pub fn after(&self) -> bool { self.hash < !1 && !0 != self.index } }
pub fn halves(m: u32) -> (u32, u32) { (m & (!0 >> 1), m.min(!0 / 2)) }
pub fn halved(s: &Spot, l: &[u16]) -> (u32, usize, u16, u32, usize) { (s.hash & (!0 >> 1), l.len().min(!0 / 2), l[0] ^ (!0 >> 9), s.hash.max(!0 >> 3), l.len().max(!0 % 7)) }
/// Refused: nothing here says how many bits that has.
pub fn low(s: &Spot) -> bool { s.index < !0 % 10 }
pub fn kept_bits(m: u32, by: u32) -> u32 { let mut mask = !0; mask >>= by; mask & m }
pub fn all_bits(m: u32, by: u32) -> [u32; 2] { let all = !0; [m & all >> by, all - m] }
pub fn left_bits(m: u8) -> Option<u8> { let mut l = !0; for i in 0..3 { l ^= 1 << i; } if l > m { Some(l - m) } else { None } }
pub fn seen(l: &[u16]) -> usize { l.iter().filter(|x| **x != !0).count() + l.iter().filter(|x| matches!(**x, u16::MAX)).map(|x| (*x).max(!7) as usize).sum::<usize>() }
/// Several operators of one generic type, taken by a function that only knows a `T`.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Time<Z> { at: i64, zone: Z }
#[derive(Clone, Copy)] pub struct Step(i64); #[derive(Clone, Copy)] pub struct Days(i64);
macro_rules! moved { ($($t:ident $f:ident $by:ident $k:expr;)*) => { $(impl<Z> std::ops::$t<$by> for Time<Z> { type Output = Time<Z>; fn $f(self, by: $by) -> Time<Z> { Time { at: std::ops::$t::$f(self.at, by.0 * $k), zone: self.zone } } })* }; }
moved!(Add add Step 1; Sub sub Step 1; Add add Days 24; Sub sub Days 24;);
pub fn rounded<T: Copy + std::ops::Add<Step, Output = T> + std::ops::Sub<Step, Output = T>>(t: T, at: i64, by: i64) -> T { let low = at % by; if low * 2 >= by { t + Step(by - low) } else { t - Step(low) } }
pub fn times(at: i64) -> Vec<Time<char>> { let t = Time { at, zone: 'z' }; vec![rounded(t, at, 10), t - Days(1) + Step(1)] }
pub fn two(w: &mut (impl std::fmt::Write + ?Sized), n: u8) -> std::fmt::Result { w.write_char((b'0' + n / 10) as char)?; w.write_char((b'0' + n % 10) as char) }
pub fn clock(h: u8, m: u8) -> Result<String, std::fmt::Error> { let mut s = String::new(); two(&mut s, h)?; s.push(':'); two(&mut s, m)?; Ok(s) }
/// A set of flags, with all that a macro gives it.
macro_rules! flags { ($n:ident: $($f:ident = $v:expr),*) => {
    #[derive(Clone, Copy, Debug, PartialEq)] pub struct $n(u8);
    impl $n { $(pub const $f: $n = $n($v);)* pub fn has(self, o: $n) -> bool { self & o == o } pub fn names(self) -> Vec<&'static str> { let mut l = vec![]; $(if self.has($n::$f) { l.push(stringify!($f)); })* l } }
    flags!(@ $n: BitAnd bitand &, BitOr bitor |, BitXor bitxor ^);
    impl std::ops::Not for $n { type Output = $n; fn not(self) -> $n { $n(!self.0 & (0 $(| $v)*)) } }
    impl std::ops::BitOr<u8> for $n { type Output = $n; fn bitor(self, n: u8) -> $n { $n(self.0 | 1 << n) } }
    impl std::ops::Shl<u32> for $n { type Output = $n; fn shl(self, n: u32) -> $n { $n(self.0 << n) } }
    impl std::ops::BitOrAssign for $n { fn bitor_assign(&mut self, o: $n) { *self = *self | o; } }
}; (@ $n:ident: $($t:ident $f:ident $o:tt),*) => { $(impl std::ops::$t for $n { type Output = $n; fn $f(self, o: $n) -> $n { $n(self.0 $o o.0) } })* }; }
flags!(Rights: READ = 1, WRITE = 2, RUN = 4);
pub fn rights(w: bool) -> (Vec<&'static str>, Vec<&'static str>, bool) { let mut r = Rights::READ | Rights::RUN; if w { r |= Rights::WRITE; } let not = !(r ^ Rights::RUN); ((r & !Rights::READ).names(), (not | 0).names(), (Rights::READ << 2) == Rights::RUN) }
/// Something of ours around an iterator with a closure in it.
pub struct Careful<I> { iter: I, done: bool }
fn careful<I: Iterator<Item = Result<u8, String>>>(iter: I) -> Careful<I> { Careful { iter, done: false } }
impl<I: Iterator<Item = Result<u8, String>>> Careful<I> { fn all(self) -> Result<Vec<u8>, String> { let mut out = vec![]; if !self.done { for x in self.iter { out.push(ok!(x)); } } Ok(out) } }
pub fn small(l: &[u32], max: u32) -> Result<Vec<u8>, String> { careful(l.iter().map(|n| if *n > max { Err(format!("{n} > {max}")) } else { Ok(*n as u8) })).all() }
/// The way back, for types that are not ours.
macro_rules! back { ($($t:ident, $($p:pat => $e:expr),+;)*) => { $(
    impl TryFrom<Cell> for $t { type Error = String; fn try_from(c: Cell) -> Result<$t, String> { match c { $($p => $t::try_from($e).ok(),)+ _ => None }.ok_or_else(|| format!("no {}", stringify!($t))) } }
    impl Given for $t { fn given(c: Option<&Cell>) -> Result<Self, String> { match c { Some(c) => TryFrom::try_from(c.clone()), None => Err(String::from("nothing")) } } fn owned(c: Cell) -> Result<Self, String> { TryFrom::try_from(c) } }
)* }; }
pub trait Given: Sized { fn given(c: Option<&Cell>) -> Result<Self, String>; fn owned(c: Cell) -> Result<Self, String>; }
back!(i64, Cell::Num(n) => n, Cell::Yes(b) => b as u8; u8, Cell::Num(n) => n, Cell::Yes(b) => b as i64; bool, Cell::Yes(b) => b; String, Cell::Text(t) => t;);
impl PartialEq<Cell> for i64 { fn eq(&self, c: &Cell) -> bool { matches!(c, Cell::Num(n) if n + 1 == *self) } }
pub fn next_to(n: i64, c: &Cell) -> bool { n == *c && !(n != *c) }
pub struct Table(BTreeMap<String, Vec<Item>>);
impl Table {
    pub fn add(&mut self, key: &str, name: &str) -> Result<&mut Self, std::fmt::Error> { let l = self.0.entry(key.into()).or_default(); let mut s = String::new(); ok!(write!(s, "{key}/{name}")); l.push(make!(Item { name: s, n: l.len() as u32 })); Ok(self) }
    pub fn find(&self, key: &str) -> Option<&Item> { let l = some!(self.0.get(key)); some!(l.iter().max_by_key(|i| i.n), l.first()).into() }
}

macro_rules! texts { ($($x:expr),*) => { vec![$(stringify!($x)),*] }; }
pub fn texts() -> Vec<&'static str> { texts!(a, a  +b.c, vec![1,  2], f(x)?, "t") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_sum() { assert_eq!((sum(&["1", "20"]), sum(&["1", "x"])), (Ok(22), Err("x: invalid digit found in string".into()))); }
    #[test] fn t_second() { assert_eq!((second(&[1, 7], 0), second(&[1, 7], 1), second(&[1, 7], 2)), (Some(7), Some(99), None)); }
    #[test] fn t_words() { assert_eq!(words("m be be").into_iter().collect::<Vec<_>>(), [("all".to_string(), 7), ("be".into(), 12), ("m".into(), 8)]); }
    #[test] fn t_top() { assert_eq!((top(2, 5), top(-2, 5)), ((10, "5-2".into()), (5, "5-2".into()))); }
    #[test] fn t_vowels() { assert_eq!(vowels("a queue"), 5 + 50); }
    #[test] fn t_pair() { assert_eq!((pair("7y"), pair("x"), pair("7z"), pair("7")), (Ok((7, 'y')), Err("x instead of a number".into()), Err("z instead of x or y".into()), Err("no x or y".into()))); }
    #[test] fn t_told() { assert_eq!((told(7), told(1)), ("  7|[0..4]8 7[10..13]![21..22]".into(), "  1|[0..4]2 1[10..13]".into())); }
    #[test] fn t_made() { assert_eq!(made("ab", 1), [Item { name: "AB".into(), n: 1 }, Item { name: "ab".into(), n: 2 }]); }
    #[test] fn t_squares() { assert_eq!(squares(3), [0, 4, 16]); }
    #[test] fn t_balance() { assert_eq!((balance(&[1, 60, 2]), balance(&[-1, 60]), balance(&[60, 60])), (Ok(37), Ok(33), Err((-21, 3)))); }
    #[test] fn t_first_of() { assert_eq!((first_of::<_, String>(&['a', 'b'], 1), first_of::<_, String>(&[1u8], 2)), (Ok(vec!['a']), Err("only [1]".into()))); }
    #[test] fn t_constant() {
        assert_eq!(["none", "yes", "12", "ab"].map(constant), [Cell::Nil, Cell::Yes(true), Cell::Num(12), Cell::Text("ab!".into())]);
        assert_eq!(["two", "pair"].map(constant), [Cell::Row(vec![Cell::Num(2), Cell::Num(1)]), Cell::Row(vec![Cell::Num(7), Cell::Text("x".into())])]); assert_eq!(constant("list"), Cell::Row(vec![Cell::Text("a".into()), Cell::Text("b".into())]));
        assert_eq!(plain(3), [Cell::Nil, Cell::Num(3), Cell::Row(vec![Cell::Yes(true), Cell::Nil]), Cell::Row(vec![Cell::Num(1), Cell::Num(3)]), Cell::Text("t".into()), Cell::Text("t!".into())]);
    }
    #[test] fn t_joined() { assert_eq!((joined(&[1, 5], Some("-")), joined(&[2], None), joined(&[], Some(","))), ("8-12".into(), "6".into(), "".into())); }
    #[test] fn t_small() { assert_eq!((small(&[1, 5], 5), small(&[1, 6], 5)), (Ok(vec![1, 5]), Err("6 > 5".into()))); }
    #[test] fn t_back() {
        let l = [Cell::Num(300), Cell::Yes(true), Cell::Text("t".into())];
        assert_eq!(l.each_ref().map(|c| i64::given(Some(c)).ok()), [Some(300), Some(1), None]); assert_eq!(l.each_ref().map(|c| u8::given(Some(c)).ok()), [None, Some(1), None]);
        assert_eq!(l.clone().map(|c| bool::owned(c).ok()), [None, Some(true), None]); assert_eq!(l.map(String::owned), [Err("no String".into()), Err("no String".into()), Ok("t".into())]); assert_eq!(u8::given(None), Err("nothing".into()));
        assert_eq!((next_to(3, &Cell::Num(2)), next_to(3, &Cell::Num(3))), (true, false));
    }
    #[test] fn t_texts() { assert_eq!(texts(), ["a", "a +b.c", "vec![1, 2]", "f(x)?", "\"t\""]); }
    #[test] fn t_walked() { assert_eq!(walked('a').iter().map(|p| (p.from, p.to)).collect::<Vec<_>>(), [(1, 2), (5, 6), (3, 4), (5, 6), (0, 0), (0, 0), (5, 6), (3, 4), (1, 2), (11, 12), (11, 17), (11, 22)]); }
    #[test] fn t_rights() { assert_eq!((rights(true), rights(false)), ((vec!["WRITE", "RUN"], vec!["READ", "RUN"], true), (vec!["RUN"], vec!["READ", "WRITE", "RUN"], true))); }
    #[test] fn t_emptied() { assert_eq!((emptied(Cell::Num(1)), emptied(Cell::Nil)), ((true, true, true, Cell::Nil), (false, false, true, Cell::Nil))); }
    #[test] fn t_doubled() { let mut l = [Digits::One(None), Digits::One(Some(5)), Digits::Many(vec![1, 2])]; l.iter_mut().for_each(doubled); assert_eq!(l.each_ref().map(|d| d.to_vec()), [vec![], vec![11], vec![3, 4]]); }
    #[test] fn t_held() { assert_eq!(held(1), (5, 10, 1, 12)); }
    #[test] fn t_nested() { let a = Nest { n: 3, inside: None }; assert_eq!(nested(2), (6, 9, 19, 15, Nest { n: 9, inside: Some(std::rc::Rc::new(a)) })); }
    #[test] fn t_reads() { assert_eq!(reads("ab".into()), [(6, true), (0, true), (20, false), (20, false), (40, false)]); }
    #[test] fn t_key_kinds() { assert_eq!(key_kinds(&tree! { "ab" => 1u8, "c" => 2 }), [(true, 2), (true, 1), (true, 3), (false, 3)]); }
    #[test] fn t_stock() { let s = Stock(tree! { "a" => 1u32, "b" => 5 }); assert_eq!((s.all(), s.pairs().last()), (6, Some(("b", 5)))); }
    #[test] fn t_order() { assert_eq!((order(1.0, 2.0), order(f32::NAN, 1.0)), ((Some(std::cmp::Ordering::Less), Ok(true), std::cmp::Ordering::Less), (None, Ok(false), std::cmp::Ordering::Greater))); }
    #[test] fn t_handed() { let mut out = String::from("<"); handed(&vec![200u8, 1], &mut out).unwrap(); assert_eq!((out.as_str(), hexed(&[&[1, 9], &[], &[16]])), ("<0xc9", "0xa..0x10.".into())); }
    #[test] fn t_times() { assert_eq!((times(107), times(104)), ([110, 84].map(|at| Time { at, zone: 'z' }).to_vec(), [100, 81].map(|at| Time { at, zone: 'z' }).to_vec())); assert_eq!(clock(7, 45), Ok("07:45".into())); }
    #[test] fn t_used_up() {
        let l = slots(&[("a", 'x'), ("bc", 'y'), ("d", 'z')]); assert_eq!((names(&l).count(), names(&l).last(), names(&l).fold(0, |n, s| n * 10 + s.len())), (3, Some("d"), 121)); assert_eq!(how_many(l.iter(), [3, 9, 4].iter()), (3, Some(9)));
        let t = || Taken { all: slots(&[("a", 1), ("b", 2)]).into_iter(), left: vec![4, 5, 6].into_iter() }; assert_eq!((t().values(), t().rest()), (vec![1, 2], 11));
        let l = || Letters { chars: "aéz".chars(), ats: [1, 2, 3].iter() }; assert_eq!((l().number(), l().both()), ((3, 6), "a1é2z3".into()));
    }
    #[test] fn t_kept_in() {
        let mut room = [Head { name: "", value: &[] }; 3]; let mut a = Ask::new(&mut room); assert_eq!(a.fill("x=1\nyy=22"), 2); assert_eq!((a.way, a.heads[1]), (Some("x"), Head { name: "yy", value: b"22" })); assert_eq!((room[0].name, room[2].name), ("x", ""));
        assert_eq!(ends(b"hello").len(), 5);
    }
    #[test] fn t_far() { assert_eq!(far::later(far::At(3)), [far::At(10), far::At(68)]); }
    #[test] fn t_all_bits() {
        let s = Spot { index: 3, hash: 4 }; assert_eq!((s.nowhere(), Spot::none().nowhere(), s.after(), Spot::none().after(), Spot::none()), (false, true, true, false, Spot { index: 65535, hash: u32::MAX }));
        assert_eq!((halves(u32::MAX), halves(5)), ((u32::MAX / 2, u32::MAX / 2), (5, 5))); assert_eq!(halved(&Spot { index: 5, hash: u32::MAX }, &[1]), (u32::MAX / 2, 1, 126, u32::MAX, 1)); assert_eq!(halved(&Spot { index: 4, hash: 9 }, &[1]), (9, 1, 126, u32::MAX >> 3, 1)); assert!(low(&Spot { index: 4, hash: 9 }) && !low(&Spot { index: 5, hash: 9 })); assert_eq!(kept_bits(u32::MAX, 4), 0x0fff_ffff); assert_eq!(all_bits(0xffff_0000, 4), [0x0fff_0000, 0xffff]);
        assert_eq!((left_bits(8), left_bits(250)), (Some(240), None)); assert_eq!(seen(&[1, 65535, 2]), 2 + 65535);
    }
    #[test] fn t_table() { let mut t = Table(BTreeMap::new()); t.add("k", "a").unwrap().add("k", "b").unwrap(); assert_eq!((t.find("k"), t.find("j")), (Some(&Item { name: "k/b".into(), n: 1 }), None)); }
}
