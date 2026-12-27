//! What real projects showed, each as small as it gets. A new one goes here first: a function with
//! the pattern, and a test with the result that rustc gives. `check.sh` does the rest.
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write};

// An iterator that we made goes to a function that takes any, and a macro of ours is in there.
macro_rules! say { ($l:expr, $($t:tt)*) => { if $l { eprintln!($($t)*) } } }
struct Words<I: Iterator<Item = char>> { from: I, said: usize }
impl<I: Iterator<Item = char>> Words<I> {
    fn new(from: I) -> Self { Words { from, said: 0 } }
    fn next(&mut self) -> Option<String> {
        let mut w = String::new();
        for c in self.from.by_ref() { say!(self.said > 99, "{c}"); if c == ' ' { break; } w.push(c); }
        if w.is_empty() { None } else { self.said += 1; Some(w) }
    }
}
fn longest(from: impl Iterator<Item = char>) -> usize { let mut w = Words::new(from); let mut n = 0; while let Some(x) = w.next() { n = n.max(x.len()); } n }
fn words(s: &str) -> usize { longest(s.chars()) }

// A name for a type that only a macro gives, in what a function returns.
macro_rules! names { () => { pub type Name = Option<String>; } }
names!();
struct Rows { left: Vec<(Name, u8)> }
impl Iterator for Rows { type Item = (Name, u8); fn next(&mut self) -> Option<Self::Item> { self.left.pop() } }

// An iterator of `std` that nobody but `std` can make, in one of ours.
fn plain(b: &[u8]) -> String { b.iter().flat_map(|c| std::ascii::escape_default(*c)).map(char::from).collect() }
fn both(b: &[u8]) -> usize { b.iter().copied().chain(std::ascii::escape_default(b'\n')).count() }

// Two ways to be made of an iterator, and a `From` that only a macro wrote.
#[derive(Debug, Clone, PartialEq)]
pub enum Item { No, Num(i64), Row(Vec<Item>), Map(Vec<(Item, Item)>), May(Option<Box<Item>>) }
macro_rules! nums { ($($t:ty)*) => { $(impl From<$t> for Item { fn from(n: $t) -> Item { Item::Num(n as i64) } })* } }
nums!(u8 i32 i64);
impl From<()> for Item { fn from(_: ()) -> Item { Item::No } }
impl<T: Into<Item>> FromIterator<T> for Item { fn from_iter<I: IntoIterator<Item = T>>(i: I) -> Item { Item::Row(i.into_iter().map(Into::into).collect()) } }
impl<K: Into<Item>, V: Into<Item>> FromIterator<(K, V)> for Item { fn from_iter<I: IntoIterator<Item = (K, V)>>(i: I) -> Item { Item::Map(i.into_iter().map(|(k, v)| (k.into(), v.into())).collect()) } }
impl<T: Into<Item>> From<Vec<T>> for Item { fn from(l: Vec<T>) -> Item { l.into_iter().collect() } }
impl<'a, T: Clone + Into<Item>> From<&'a [T]> for Item { fn from(l: &'a [T]) -> Item { l.iter().map(Clone::clone).map(Into::into).collect() } }
impl<T: Into<Item>> From<Option<T>> for Item { fn from(o: Option<T>) -> Item { Item::May(o.map(Into::into).map(Box::new)) } }
#[derive(Default)] struct Table(Vec<(Item, Item)>);
impl Table { fn put(&mut self, k: impl Into<Item>, v: impl Into<Item>) -> usize { self.0.push((k.into(), v.into())); self.0.len() } }

// The type has `write` itself, and so has the one that it is given to.
pub trait Out: Sized { fn small(self, n: f32) -> fmt::Result; fn large(self, n: f64) -> fmt::Result; }
pub struct Text<W: Write> { to: W, tag: bool }
impl<W: Write> Out for &mut Text<W> {
    fn small(self, n: f32) -> fmt::Result { write!(self.to, "{n:?}")?; if self.tag { self.to.write_str("f32")?; } Ok(()) }
    fn large(self, n: f64) -> fmt::Result { write!(self.to, "{n:?}") }
}
mod narrow {
    use super::{Out, Text}; use std::fmt::{Result, Write};
    pub struct Text1<'a, W: Write> { pub of: &'a mut Text<W> }
    impl<W: Write> Out for Text1<'_, W> { fn small(self, n: f32) -> Result { if self.of.tag { Out::small(self.of, n) } else { Out::large(self.of, f64::from(n)) } } fn large(self, _: f64) -> Result { Err(std::fmt::Error) } }
}
fn written(n: f32, tag: bool) -> String { let mut s = String::from("="); let mut t = Text { to: &mut s, tag }; let r = narrow::Text1 { of: &mut t }.small(n); if r.is_err() { s.push('!'); } s }
struct Bound { at: f32, open: bool }
impl Bound { fn show<O: Out>(&self, o: O) -> fmt::Result { if self.open { return o.large(0.0); } self.at.show(o) } }
trait Show { fn show<O: Out>(&self, o: O) -> fmt::Result; }
impl Show for f32 { fn show<O: Out>(&self, o: O) -> fmt::Result { o.small(*self) } }

// `-x` for a `T` whose type has it for itself and for a reference.
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Turn(i32);
impl std::ops::Neg for Turn { type Output = Turn; fn neg(self) -> Turn { Turn(100 - self.0) } }
impl std::ops::Neg for &Turn { type Output = Turn; fn neg(self) -> Turn { Turn(100 - self.0) } }
#[derive(Debug, PartialEq)] pub struct Exact<T> { at: T, sure: bool }
impl<T: std::ops::Neg<Output = T>> std::ops::Neg for Exact<T> { type Output = Self; fn neg(self) -> Self { Self { at: -self.at, sure: self.sure } } }
// The same name for each of them, and in another module than the type.
pub trait Stop { fn stop(&self) -> bool; }
pub struct Never; impl Stop for Never { fn stop(&self) -> bool { false } }
mod add { use super::*; impl Exact<i32> { pub fn plus<S: Stop>(self, o: Self, s: &S) -> Result<Self, u8> { if s.stop() { return Err(1); } Ok(Exact { at: self.at + o.at, sure: self.sure && o.sure }) } } }
mod join { use super::*; impl Exact<(i32, i32)> { pub fn plus<S: Stop>(self, o: Self, s: &S) -> Result<Self, u8> { let one = |a: i32, b: i32| Exact { at: a, sure: self.sure }.plus(Exact { at: b, sure: o.sure }, s); let (a, b) = (one(self.at.0, o.at.0)?, one(self.at.1, o.at.1)?); Ok(Exact { at: (a.at, b.at), sure: a.sure && b.sure }) } } }

// A function in a field.
type Escape = fn(&str) -> String;
fn same(s: &str) -> String { s.to_string() }
fn loud(s: &str) -> String { s.to_uppercase() }
struct Page { escape: Escape, seen: u32 }
impl Page { fn reset(&mut self) { self.escape = same; self.seen += 1; } fn show(&self, s: &str) -> String { (self.escape)(s) } }

// Keys with an order of their own, and nothing here says that there are any.
#[derive(Debug, Clone, Eq)] pub struct Any(i32);
impl PartialEq for Any { fn eq(&self, o: &Any) -> bool { self.0.abs() == o.0.abs() } }
impl PartialOrd for Any { fn partial_cmp(&self, o: &Any) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Any { fn cmp(&self, o: &Any) -> std::cmp::Ordering { o.0.abs().cmp(&self.0.abs()) } }
fn count<K: Ord + Clone>(l: &[K]) -> BTreeMap<K, usize> { let mut m = BTreeMap::new(); for k in l { *m.entry(k.clone()).or_insert(0) += 1; } m }
fn size<K: Ord, V>(m: BTreeMap<K, V>) -> Result<usize, String> { Ok::<_, String>(m).map(|m| m.len()) }

// A `T` that is a reference or a box, with something of its own.
trait Named { fn name(&self) -> String; }
impl Named for Turn { fn name(&self) -> String { format!("turn {}", self.0) } }
impl<N: Named + ?Sized> Named for &N { fn name(&self) -> String { format!("&{}", (**self).name()) } }
impl<N: Named + ?Sized> Named for Box<N> { fn name(&self) -> String { format!("box {}", (**self).name()) } }
fn tell<N: Named>(n: &N) -> String { n.name() + "." }
fn tell_own(n: impl Named) -> String { n.name() + "!" }

// `Box` and `String` as names of functions, where a trait of ours is there for a box.
fn boxed(l: Vec<i32>) -> Vec<Box<i32>> { l.into_iter().map(Box::new).collect() }
fn owned(l: &[&str], c: std::borrow::Cow<'_, str>) -> Vec<String> { let mut o: Vec<String> = l.iter().copied().map(String::from).collect(); o.push(String::from(c)); o.push(String::from("z")); o }
fn lengths(m: &HashMap<String, Vec<u8>>, k: &str) -> usize { m.get(k).map(Vec::len).unwrap_or_default() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_words() { assert_eq!((words("a bcd ef"), words("")), (3, 0)); assert_eq!(longest("xy z".chars().rev()), 2); }
    #[test] fn t_rows() { let mut r = Rows { left: vec![(None, 1), (Some("a".into()), 2)] }; assert_eq!((r.next(), r.next(), r.next()), (Some((Some("a".into()), 2)), Some((None, 1)), None)); }
    #[test] fn t_plain() { assert_eq!((plain(b"a\n\xff"), both(b"ab")), ("a\\n\\xff".into(), 4)); }
    #[test] fn t_items() {
        assert_eq!((Item::from(vec![1u8, 2]), Item::from(&[3i32][..])), (Item::Row(vec![Item::Num(1), Item::Num(2)]), Item::Row(vec![Item::Num(3)])));
        assert_eq!([(1u8, 2i64)].into_iter().collect::<Item>(), Item::Map(vec![(Item::Num(1), Item::Num(2))]));
        assert_eq!((Item::from(Some(1u8)), Item::from(None::<i32>)), (Item::May(Some(Box::new(Item::Num(1)))), Item::May(None)));
        let mut t = Table::default(); assert_eq!((t.put(1u8, 2i32), t.put((), 3i64)), (1, 2)); assert_eq!(t.0[1], (Item::No, Item::Num(3)));
    }
    #[test] fn t_written() { assert_eq!((written(0.1, true), written(0.1, false)), ("=0.1f32".into(), "=0.10000000149011612".into())); }
    #[test] fn t_bound() { let mut s = String::new(); let mut t = Text { to: &mut s, tag: true }; Bound { at: 1.5, open: false }.show(&mut t).unwrap(); Bound { at: 1.5, open: true }.show(&mut t).unwrap(); assert_eq!(s, "1.5f320.0"); }
    #[test] fn t_exact() {
        assert_eq!((-Exact { at: Turn(1), sure: true }, -Exact { at: 2.5, sure: false }, -&Turn(3)), (Exact { at: Turn(99), sure: true }, Exact { at: -2.5, sure: false }, Turn(97)));
        assert_eq!(Exact { at: 1, sure: true }.plus(Exact { at: 2, sure: false }, &Never), Ok(Exact { at: 3, sure: false }));
        assert_eq!(Exact { at: (1, 2), sure: true }.plus(Exact { at: (3, 4), sure: true }, &Never), Ok(Exact { at: (4, 6), sure: true }));
    }
    #[test] fn t_page() { let mut p = Page { escape: loud, seen: 0 }; assert_eq!(p.show("a"), "A"); p.reset(); assert_eq!((p.show("a"), p.seen), ("a".into(), 1)); }
    #[test] fn t_count() { assert_eq!(count(&["b", "a", "b"]), BTreeMap::from([("a", 1), ("b", 2)])); let m = count(&[Any(1), Any(-2), Any(-1)]); assert_eq!(m.iter().map(|(k, n)| (k.0, *n)).collect::<Vec<_>>(), [(-2, 1), (1, 2)]); assert_eq!(size(m), Ok(2)); }
    #[test] fn t_names() { assert_eq!((tell(&Turn(1)), tell(&&Turn(1)), tell(&Box::new(Turn(1)))), ("turn 1.".into(), "&turn 1.".into(), "box turn 1.".into())); let b: Box<dyn Named> = Box::new(Turn(2)); assert_eq!((tell(&b), tell_own(b), tell_own(&Turn(3))), ("box turn 2.".into(), "box turn 2!".into(), "&turn 3!".into())); }
    #[test] fn t_functions() { assert_eq!((boxed(vec![1, 2]), owned(&["a"], "b".into())), (vec![Box::new(1), Box::new(2)], vec!["a".to_string(), "b".into(), "z".into()])); assert_eq!((lengths(&HashMap::from([("a".into(), vec![1, 2])]), "a"), lengths(&HashMap::new(), "a")), (2, 0)); }
}
