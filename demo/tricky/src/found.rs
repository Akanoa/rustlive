//! What real projects showed, each as small as it gets. A new one goes here first: a function with
//! the pattern, and a test with the result that rustc gives. `check.sh` does the rest.
use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::{self, Write};
use std::path::Path;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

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

// A list in the app's memory gets one more element, and then `sort` asks an order of ours.
#[derive(Debug, Clone)] struct Group(RefCell<BTreeSet<u32>>);
impl Group { fn of(l: &[u32]) -> Group { Group(RefCell::new(l.iter().copied().collect())) } }
impl Ord for Group { fn cmp(&self, o: &Group) -> Ordering { o.0.borrow().len().cmp(&self.0.borrow().len()) } }
impl PartialOrd for Group { fn partial_cmp(&self, o: &Group) -> Option<Ordering> { Some(self.cmp(o)) } }
impl PartialEq for Group { fn eq(&self, o: &Group) -> bool { *self.0.borrow() == *o.0.borrow() } }
impl Eq for Group {}
struct Split { next: Option<Vec<Group>> }
impl Split { fn more(&mut self, n: u32) -> usize { let Some(mut l) = self.next.take() else { return 0 }; l[0].0.borrow_mut().remove(&n); l.push(Group::of(&[n])); l.sort(); let k = l.len(); self.next = Some(l); k } }
fn sorted(l: &mut Vec<Group>, one: Group) -> usize { l.push(one); l.push(Group::of(&[7, 8])); l.sort(); l.len() }

// A function goes right into a field, as something that can be called.
type Shown = Arc<dyn Fn(&str) -> String + Send + Sync>;
struct Style { shown: Shown, plain: Box<dyn Fn(&str) -> String> }
impl Style { fn loud(&mut self) { self.shown = Arc::new(loud); self.plain = Box::new(loud); } fn show(&self, s: &str) -> String { (self.shown)(s) + &(self.plain)(s) } }

// Pointers from one node to the next.
struct Node<T> { val: T, next: Option<NonNull<Node<T>>> }
struct Links<T> { head: Option<NonNull<Node<T>>>, tail: Option<NonNull<Node<T>>> }
impl<T> Links<T> {
    fn push(&mut self, val: T) { let p = NonNull::new(Box::into_raw(Box::new(Node { val, next: None }))); match self.tail { None => self.head = p, Some(t) => unsafe { (*t.as_ptr()).next = p } } self.tail = p; }
    fn round(&self) -> bool {
        let (mut slow, mut fast) = (self.head, self.head);
        while let (Some(s), Some(f)) = (slow, fast) { unsafe { slow = s.as_ref().next; fast = f.as_ref().next; if let Some(x) = fast { fast = x.as_ref().next; } else { return false; } if slow == fast { return true; } } }
        false
    }
}
fn total(l: &Links<i32>) -> i32 { let (mut n, mut at) = (0, l.head); while let Some(a) = at { n += unsafe { a.as_ref().val }; at = unsafe { a.as_ref().next }; } n }

// What two guards guard, compared.
fn cells(a: &RefCell<Vec<u32>>, b: &RefCell<Vec<u32>>) -> (bool, bool, Ordering) { (*a.borrow() == *b.borrow(), *a.borrow() < *b.borrow(), a.borrow().cmp(&b.borrow())) }
fn sets(a: &RefCell<BTreeSet<u32>>, b: &RefCell<BTreeSet<u32>>) -> (bool, bool, bool) { let more = (*a.borrow() != *b.borrow(), *a.borrow() >= *b.borrow()); let same = *a.borrow_mut() == *b.borrow_mut(); (more.0, more.1, same) }
fn locks(a: &Mutex<String>, b: &Mutex<String>, c: &RwLock<Vec<Turn>>, d: &RwLock<Vec<Turn>>) -> (bool, bool, bool) { let same = *a.lock().unwrap() == *b.lock().unwrap(); let less = *a.lock().unwrap() < *b.lock().unwrap(); (same, less, *c.read().unwrap() == *d.read().unwrap()) }
fn shared(a: &Rc<BTreeMap<u8, u8>>, b: &Rc<BTreeMap<u8, u8>>, c: &Arc<Group>, d: &Arc<Group>) -> (bool, bool, bool, bool) { (a == b, **a == **b, a > b, c == d) }

// As big as each other is not the same: this type has an order and an `==` that disagree.
fn has(l: &[Group], g: &Group) -> (bool, Option<usize>, usize) { (l.contains(g), l.iter().position(|x| x == g), l.iter().filter(|x| **x != *g).count()) }
fn alike(a: &Vec<Group>, b: &BTreeMap<u8, Group>) -> (bool, bool, bool) { let c: Vec<Group> = b.values().cloned().collect(); let mut d = a.clone(); d.extend(c.clone()); d.dedup(); (*a == c, Some(&c) == Some(a), d.len() == a.len()) }

// Something new goes into a list, and while somebody looks at it there, the list is written back.
#[derive(Debug, Clone, PartialEq)] struct Tag { name: String, of: Rc<u8>, n: usize }
fn tag(name: &str, n: usize) -> Tag { Tag { name: name.into(), of: Rc::new(7), n } }
impl Tag { fn size(&self) -> usize { self.name.len() + self.n } fn both(&self, o: &Tag) -> String { format!("{}{}{}", self.name, o.name, *o.of) } fn grow(&mut self) -> usize { self.n += 1; self.name.push('+'); self.n } }
struct Tags { l: Vec<Tag>, by: BTreeMap<u8, Tag>, one: Option<Tag>, main: Tag }
impl Tags {
    fn look(&mut self, x: Tag) -> (String, String, usize) { self.l.push(x); let a = self.l.last().unwrap(); let b = &self.l[0]; let s = b.both(a); (s, a.both(b), a.size() + b.size() + self.main.size()) }
    fn text(&mut self, x: Tag) -> (usize, String, usize) { self.l.push(x); let name = &self.l.last().unwrap().name; let of = &self.l[self.l.len() - 1].of; let n = self.main.size(); (n, name.clone() + "!", Rc::strong_count(of) + **of as usize) }
    fn change(&mut self, x: Tag) -> usize { self.l.push(x); let a = self.l.last_mut().unwrap(); let n = self.main.grow(); a.n += n; a.name.push_str("?"); a.grow() + self.main.grow() }
    fn made(&mut self, name: &str) -> usize { self.l.push(tag(name, 1)); self.l.push(Tag { name: name.to_uppercase(), of: self.main.of.clone(), n: 5 }); let a = self.l.last_mut().unwrap(); let n = self.main.grow(); a.n += n; a.name.push('.'); let k = self.main.size(); a.n += k; a.size() }
    fn map(&mut self, x: Tag) -> (usize, usize) { self.by.insert(1, x); let a = self.by.get_mut(&1).unwrap(); let n = self.main.grow(); a.n += n; let m = self.main.size(); a.n += m; (a.grow(), self.by[&1].size()) }
    fn maybe(&mut self, x: Tag) -> usize { self.one = Some(x); let a = self.one.as_mut().unwrap(); let n = self.main.grow(); a.n += n; let m = self.main.size(); a.n += m; let k = a.size(); if let Some(o) = &self.one { return o.size() * 100 + k; } 0 }
    fn best(&mut self, x: Tag, y: Tag) -> Vec<String> { self.l.push(x); self.l.push(y); let mut v: Vec<&Tag> = self.l.iter().filter(|t| t.size() > 1).collect(); v.sort_by(|a, b| b.size().cmp(&a.size())); v.iter().map(|t| t.both(v[0])).collect() }
}

// What was put in just now is given back, to be changed by whoever asked.
#[derive(Debug, Default)] struct Rooms { by: HashMap<String, Tag2>, l: Vec<Tag2>, names: Vec<String>, last: Option<Tag2> }
#[derive(Debug, Clone, PartialEq, Default)] struct Tag2 { doc: String, more: Option<Vec<String>> }
impl Tag2 { fn empty() -> Tag2 { Tag2 { doc: String::new(), more: None } } fn with(&mut self, s: impl Into<String>) -> &mut Self { self.doc = s.into(); self } }
impl Rooms {
    fn room(&mut self, name: impl Into<String>) -> &mut Tag2 { self.by.entry(name.into()).or_insert_with(Tag2::empty) }
    fn add(&mut self, t: Tag2) -> &mut Tag2 { self.l.push(t); self.l.last_mut().unwrap() }
    fn made(&mut self, s: &str) -> Option<&mut Tag2> { self.l.push(Tag2 { doc: s.to_string(), more: Some(vec![]) }); self.l.last_mut() }
    fn name(&mut self, s: &str) -> &mut String { self.names.push(s.to_uppercase()); let n = self.names.len(); &mut self.names[n - 1] }
    fn two(&mut self, t: Tag2) -> (&Tag2, &mut Vec<String>) { self.last = Some(t); self.names.push("z".into()); (self.last.as_ref().unwrap(), &mut self.names) }
    fn all(&mut self, t: Tag2) -> Vec<&mut Tag2> { self.l.insert(0, t); self.l.iter_mut().collect() }
}

// Things that may be borrowed, inside of something with a lifetime.
#[derive(Debug, PartialEq, Clone)] struct May<'a> { l: Cow<'a, [u8]>, p: Cow<'a, Path>, t: Cow<'a, Turn>, s: Cow<'a, str>, o: Option<Cow<'a, [Turn]>> }
fn ends(l: &[u8]) -> Option<Cow<'_, [u8]>> { l.iter().rposition(|b| *b == b'/').map(|i| Cow::Borrowed(&l[i + 1..])) }
impl<'a> May<'a> {
    fn new(l: Cow<'a, [u8]>, t: &'a Turn) -> May<'a> { let s = ends(&l).map_or(Cow::Borrowed("none"), |l| Cow::Owned(String::from_utf8_lossy(&l).into_owned())); May { p: Cow::Borrowed(Path::new("x")), t: Cow::Borrowed(t), o: if s == "none" { None } else { Some(Cow::Owned(vec![*t])) }, l, s } }
    fn empty() -> May<'a> { May { l: Cow::Borrowed(&b""[..]), p: Cow::Owned("y".into()), t: Cow::Owned(Turn(2)), s: "".into(), o: None } }
    fn cut(&self, n: usize) -> May<'_> { let l = if self.l.len() > n { Cow::Borrowed(&self.l[..n]) } else { Cow::Owned(vec![0; n]) }; May { l, ..self.clone() } }
}

// An index of our own for lists and texts.
#[derive(Debug, Clone, Copy, PartialEq)] struct Spot { from: usize, to: usize }
impl std::ops::Index<Spot> for [u8] { type Output = [u8]; fn index(&self, s: Spot) -> &[u8] { &self[s.from..s.to] } }
impl std::ops::Index<Spot> for str { type Output = str; fn index(&self, s: Spot) -> &str { &self[s.from..s.to] } }
fn spots(b: &[u8], t: &str, s: &mut Spot) -> (usize, Vec<u8>, String, bool) { let n = b[*s].len(); if b[*s].ends_with(b"\n") { s.to -= 1; } let l = &b[*s]; let o = t[Spot { from: 0, to: s.from + 1 }].to_uppercase(); (n, l.to_vec(), o, &b[Spot { from: 1, ..*s }] == l) }

// The same generic function with the same arguments, for another result: only one of the two was compiled.
#[derive(Debug, Clone, PartialEq)] enum Hit<T> { No, Yes(T), Out(T) }
impl<T> Hit<T> { fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Hit<U> { match self { Hit::No => Hit::No, Hit::Yes(t) => Hit::Yes(f(t)), Hit::Out(t) => Hit::Out(f(t)) } } fn swap(self) -> Hit<T> { match self { Hit::Yes(t) => Hit::Out(t), Hit::Out(t) => Hit::Yes(t), h => h } } }
#[derive(Debug, Clone, PartialEq)] enum GlobIn<'a> { Nothing, Of(&'a Turn) } #[derive(Debug, Clone, PartialEq)] struct Glob<'a>(GlobIn<'a>); #[derive(Debug, Clone, PartialEq)] enum Seen<'a> { Glob(Glob<'a>), Turn(&'a Turn) }
fn globbed<'a>(t: &'a Turn, n: usize) -> Hit<Glob<'a>> { let h = if n == 0 { Hit::No } else { Hit::Yes(t) }.swap(); if n > 1 { return Hit::Out(Glob(GlobIn::Nothing)); } h.map(move |t| Glob(GlobIn::Of(t))) }
fn seen<'a>(t: &'a Turn, n: usize) -> Hit<Seen<'a>> { if n > 2 { return Hit::Yes(t).map(Seen::Turn); } globbed(t, n).map(|g| Seen::Glob(g)) }
// By reference here, and by value there.
struct Root(std::path::PathBuf, usize); impl Root { fn new<P: AsRef<Path>>(p: P) -> Root { let p = p.as_ref(); Root(p.join("x"), p.as_os_str().len()) } }
fn rooted(p: Option<std::path::PathBuf>) -> (usize, Arc<Option<std::path::PathBuf>>) { let n = if let Some(ref p) = p { Root::new(p).1 } else { Root::new("none").1 }; (n, Arc::new(p)) }
fn roots(p: std::path::PathBuf) -> std::path::PathBuf { let q = Root::new(p.as_path()); Root::new(p).0.join(q.0) }

// With `proc_macro` around, rustc could not tell what is parsed here. So we must not bring it.
fn letter(c: char) -> bool { c == "a".parse().unwrap() }

// ---- A value is handed over as a whole while something that came out of it is still around. `finish` stays compiled: see check.sh. ----
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Tok<'a> { at: usize, s: &'a str }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Word<'a> { tok: Tok<'a> }
impl<'a> std::ops::Deref for Word<'a> { type Target = Tok<'a>; fn deref(&self) -> &Tok<'a> { &self.tok } }
impl<'a> Tok<'a> { pub fn text(&self) -> &'a str { &self.s[self.at..] } }
#[derive(Debug, Clone, PartialEq)] pub struct Road<'a>(Vec<Word<'a>>);
impl<'a> Road<'a> { pub fn last(&self) -> &Word<'a> { self.0.last().unwrap() } pub fn long(&self) -> usize { self.0.len() } }
#[derive(Debug, Clone, PartialEq)] pub struct Need<'a> { road: Road<'a>, args: Vec<String> }
#[derive(Debug, Clone, PartialEq)] pub struct Met<'a> { args: Vec<String>, plan: Arc<Plan<'a>> }
#[derive(Debug, Clone, PartialEq)] pub struct Plan<'a, D = Met<'a>> { word: Word<'a>, needs: Vec<D>, body: Vec<String> }
impl<'a> Plan<'a, Need<'a>> {
    pub fn name(&self) -> &'a str { self.word.text() }
    pub fn finish(self, met: Vec<Arc<Plan<'a>>>) -> Result<Plan<'a>, String> { if met.len() != self.needs.len() { return Err(self.name().into()); } Ok(Plan { word: self.word, needs: self.needs.into_iter().zip(met).map(|(n, plan)| Met { args: n.args, plan }).collect(), body: self.body }) }
}
pub struct Desk<'a, T> { by: BTreeMap<&'a str, T> }
impl<'a, T> Desk<'a, T> { pub fn pop(&mut self) -> Option<T> { let k = *self.by.keys().next()?; self.by.remove(k) } pub fn take(&mut self, k: &str) -> Option<T> { self.by.remove(k) } }
pub struct Plans<'a> { left: Desk<'a, Plan<'a, Need<'a>>>, done: BTreeMap<&'a str, Arc<Plan<'a>>> }
impl<'a> Plans<'a> {
    pub fn all(mut self) -> Result<Vec<String>, String> { while let Some(p) = self.left.pop() { self.plan(&mut Vec::new(), p)?; } Ok(self.done.values().map(|p| format!("{}: {}", p.word.text(), p.needs.iter().map(|m| format!("{}{:?}", m.plan.word.s, m.args)).collect::<Vec<_>>().join(" "))).collect()) }
    fn plan(&mut self, stack: &mut Vec<&'a str>, p: Plan<'a, Need<'a>>) -> Result<Arc<Plan<'a>>, String> {
        if let Some(d) = self.done.get(p.name()) { return Ok(Arc::clone(d)); }
        stack.push(p.name());
        let met = p.needs.iter().map(|n| self.need(n, &p, stack)?.ok_or_else(|| format!("{} needs {}", p.name(), n.road.last().text()))).collect::<Result<Vec<Arc<Plan>>, String>>()?;
        stack.pop();
        let (name, r) = (p.name(), Arc::new(p.finish(met)?));
        self.done.insert(name, Arc::clone(&r));
        Ok(r)
    }
    fn need(&mut self, n: &Need<'a>, p: &Plan<'a, Need<'a>>, stack: &mut Vec<&'a str>) -> Result<Option<Arc<Plan<'a>>>, String> {
        let name = n.road.last().text();
        if n.road.long() > 1 { Ok(None) }
        else if let Some(d) = self.done.get(name) { Ok(Some(Arc::clone(d))) }
        else if stack.contains(&name) { let first = stack[0]; stack.push(first); Err(format!("{}: {}", p.name(), stack.iter().skip_while(|s| **s != n.road.last().text()).copied().collect::<Vec<_>>().join(" -> "))) }
        else if let Some(l) = self.left.take(name) { Ok(Some(self.plan(stack, l)?)) }
        else { Ok(None) }
    }
}

// ---- `*x` that only follows a reference, in and next to a `Deref` of its own ----
#[derive(Clone, Debug, PartialEq)] pub enum Esc2 { No, Html, Other(&'static str) }
pub struct Code<'s> { pub list: Vec<&'s str>, pub name: &'s str }
pub struct Leaf2<'s> { pub code: Code<'s>, pub blocks: BTreeMap<&'s str, Code<'s>>, pub hint: usize, pub escape: Esc2 }
#[derive(Clone)] pub enum LeafRef<'e: 's, 's> { Owned(Arc<Leaf2<'s>>), Borrowed(&'e Leaf2<'s>) }
impl<'s> std::ops::Deref for LeafRef<'_, 's> { type Target = Leaf2<'s>; fn deref(&self) -> &Self::Target { match *self { LeafRef::Owned(ref x) => x, LeafRef::Borrowed(x) => x } } }
pub struct Book2<'e: 's, 's> { pub all: &'e [u32], pub comp: LeafRef<'e, 's> }
fn run_leaf(all: &[u32], c: &Code, b: &BTreeMap<&str, Code>, e: Esc2) -> String { format!("{all:?} {} {:?} {:?} {e:?}", c.name, c.list, b.iter().map(|x| (*x.0, x.1.name)).collect::<Vec<_>>()) }
impl<'e, 's> Book2<'e, 's> { pub fn eval(&self) -> String { run_leaf(self.all, &self.comp.code, &self.comp.blocks, self.comp.escape.clone()) } pub fn hint(&self) -> usize { self.comp.hint } }
#[derive(Clone, Debug, PartialEq)] pub struct Tally { n: Vec<u32>, by: u32 }
impl std::ops::Deref for Tally { type Target = Vec<u32>; fn deref(&self) -> &Vec<u32> { let Tally { n, .. } = &*self; n } }
impl std::ops::DerefMut for Tally { fn deref_mut(&mut self) -> &mut Vec<u32> { let me = &mut *self; &mut (*me).n } }
impl std::ops::AddAssign<u32> for Tally { fn add_assign(&mut self, o: u32) { (*self).by += o; self.push(o); } }
impl Tally {
    pub fn grow(&mut self) -> usize { *self += 2; (**self).push(7); let had = (*self).clone(); *self = Tally { n: vec![(*self).by], by: 1 }; *self += 5; had.len() + (*had).len() }
    pub fn both(self: Box<Self>, o: &mut Tally) -> (u32, usize) { let me = *self; *o += me.by; let l = (*o).len(); **o = vec![9]; (me.by + (*o).by, l) }
}

// ---- References into a value that the interpreter has made, from a function that stays compiled ----
#[derive(Clone, Debug, PartialEq)] pub enum Tree { Leaf(u32), Name(String), All(Vec<Tree>), One(Box<Tree>), Pair { a: Box<Tree>, b: Box<Tree>, n: u32 }, Shared(Rc<u32>) }
pub enum Kids<'a> { None, One(Option<&'a mut Tree>), All(std::slice::IterMut<'a, Tree>), Two(Option<&'a mut Tree>, Option<&'a mut Tree>) }
impl<'a> Iterator for Kids<'a> { type Item = &'a mut Tree; fn next(&mut self) -> Option<&'a mut Tree> { match self { Kids::None => None, Kids::One(x) => x.take(), Kids::All(l) => l.next(), Kids::Two(a, b) => a.take().or_else(|| b.take()) } } }
macro_rules! kids { ($s:expr) => { match $s { Tree::All(l) => Kids::All(l.iter_mut()), Tree::One(x) => Kids::One(Some(&mut **x)), Tree::Pair { a, b, .. } => Kids::Two(Some(&mut **a), Some(&mut **b)), _ => Kids::None } } }
impl Tree {
    /// Only compiled code can do these: they use a macro of ours.
    pub fn kids(&mut self) -> Kids<'_> { kids!(self) }
    pub fn first(&mut self) -> Option<&mut Tree> { kids!(self).next() }
    pub fn last<'a>(l: &'a mut Vec<Tree>, or: &'a mut Tree) -> &'a mut Tree { kids!(&mut *or).count(); l.last_mut().unwrap_or(or) }
    pub fn at<'a>(m: &'a mut BTreeMap<u32, Tree>, k: u32) -> Option<&'a mut Tree> { kids!(&mut Tree::Leaf(1)).count(); m.get_mut(&k) }
}
pub fn make_kids(n: u32) -> Tree { if n == 0 { return Tree::Name(format!("n{n}")); } Tree::Pair { a: Box::new(Tree::All(vec![Tree::Leaf(n), make_kids(n - 1), Tree::Shared(Rc::new(n))])), b: Box::new(Tree::One(Box::new(Tree::Leaf(n)))), n } }
pub fn grow_kids(t: &mut Tree, by: u32) -> usize {
    let mut n = 1; for k in t.kids() { n += grow_kids(k, by); }
    match t { Tree::Leaf(x) => *x += by, Tree::Name(s) => s.push('!'), Tree::All(l) => l.push(Tree::Leaf(by)), Tree::One(x) => if let Tree::Leaf(5) = **x { *t = Tree::Leaf(0) }, Tree::Pair { n, .. } => *n *= 2, Tree::Shared(r) => *r = Rc::new(**r + 1) }
    n
}
pub fn build_kids(n: u32) -> (Tree, usize) { let mut t = make_kids(n); let c = grow_kids(&mut t, 3); if let Some(f) = t.first() { if let Tree::All(l) = f { l.remove(0); } } let more = grow_kids(&mut t, 1); (t, c * 100 + more) }
pub fn ends_kids() -> (Vec<Tree>, Tree, usize) {
    let r = Rc::new(7); let (mut l, mut or) = (vec![Tree::Leaf(1), Tree::Shared(r.clone())], Tree::Name("or".into()));
    *Tree::last(&mut l, &mut or) = Tree::One(Box::new(Tree::Leaf(2))); let n = Rc::strong_count(&r); l.push(Tree::Leaf(9)); if let Tree::Leaf(x) = Tree::last(&mut l, &mut or) { *x += 1; }
    let mut none = vec![]; if let Tree::Name(s) = Tree::last(&mut none, &mut or) { s.push('?'); } (l, or, n)
}
pub fn maps_kids() -> BTreeMap<u32, Tree> { let mut m = BTreeMap::from([(1, Tree::Leaf(1)), (2, Tree::All(vec![]))]); if let Some(Tree::All(l)) = Tree::at(&mut m, 2) { l.push(Tree::Leaf(5)); } if let Some(t) = Tree::at(&mut m, 1) { *t = Tree::Name("x".into()); } m.insert(3, Tree::Leaf(3)); m }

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
    #[test] fn t_sorted() {
        let mut s = Split { next: Some(vec![Group::of(&[1, 2, 3])]) }; assert_eq!(s.more(1), 2); assert_eq!(s.more(2), 3); assert_eq!(format!("{:?}", s.next.unwrap()), "[Group(RefCell { value: {3} }), Group(RefCell { value: {1} }), Group(RefCell { value: {2} })]");
        let mut l = vec![Group::of(&[1])]; assert_eq!(sorted(&mut l, Group::of(&[4, 5, 6])), 3); assert_eq!(l, [Group::of(&[4, 5, 6]), Group::of(&[7, 8]), Group::of(&[1])]);
    }
    #[test] fn t_style() { let mut s = Style { shown: Arc::new(|s| s.into()), plain: Box::new(|s| s.into()) }; assert_eq!(s.show("a"), "aa"); s.loud(); assert_eq!(s.show("a"), "AA"); }
    #[test] fn t_links() { let mut l = Links { head: None, tail: None }; for i in 0..4 { l.push(i); } assert_eq!((total(&l), l.round()), (6, false)); unsafe { l.tail.unwrap().as_mut().next = l.head; } assert!(l.round()); }
    #[test] fn t_letter() { assert_eq!((letter('a'), letter('b')), (true, false)); }
    #[test] fn t_guards() {
        let v = |l: &[u32]| RefCell::new(l.to_vec()); assert_eq!((cells(&v(&[1]), &v(&[1])), cells(&v(&[1]), &v(&[0, 1]))), ((true, false, Ordering::Equal), (false, false, Ordering::Greater)));
        let v = |l: &[u32]| RefCell::new(l.iter().copied().collect()); assert_eq!((sets(&v(&[1]), &v(&[1])), sets(&v(&[1]), &v(&[2]))), ((false, true, true), (true, false, false)));
        let (s, t) = (|s: &str| Mutex::new(s.to_string()), |n| RwLock::new(vec![Turn(n)])); assert_eq!((locks(&s("a"), &s("b"), &t(1), &t(1)), locks(&s("a"), &s("a"), &t(1), &t(2))), ((false, true, true), (true, false, false)));
        let (m, g) = (|n| Rc::new(BTreeMap::from([(n, n)])), |n| Arc::new(Group::of(&[n]))); assert_eq!((shared(&m(1), &m(1), &g(1), &g(2)), shared(&m(2), &m(1), &g(1), &g(1))), ((true, true, false, false), (false, false, true, true)));
    }
    #[test] fn t_alike() {
        let l = vec![Group::of(&[1]), Group::of(&[2]), Group::of(&[2, 3])]; assert_eq!((has(&l, &Group::of(&[2])), has(&l, &Group::of(&[4]))), ((true, Some(1), 2), (false, None, 3)));
        let m = |n| BTreeMap::from([(1, Group::of(&[n]))]); assert_eq!((alike(&vec![Group::of(&[5])], &m(5)), alike(&vec![Group::of(&[5])], &m(6))), ((true, true, true), (false, false, false)));
    }
    #[test] fn t_tags() {
        let new = || Tags { l: vec![tag("a", 1)], by: BTreeMap::new(), one: None, main: tag("main", 0) };
        let x = tag("xy", 3); let left = |t: Tags| { drop(t); Rc::strong_count(&x.of) };
        let mut t = new(); assert_eq!(t.look(x.clone()), ("axy7".into(), "xya7".into(), 11)); assert_eq!((left(t), new().text(tag("k", 1))), (1, (4, "k!".into(), 8)));
        let mut t = new(); assert_eq!(t.change(x.clone()), 7); assert_eq!(format!("{} {} {} {}", t.l[1].name, t.l[1].n, t.main.name, t.main.n), "xy?+ 5 main++ 2"); assert_eq!(left(t), 1);
        let mut t = new(); assert_eq!(t.made("q"), 14); assert_eq!(format!("{} {} {}", t.l[2].name, t.l[2].n, Rc::strong_count(&t.main.of)), "Q. 12 2");
        let mut t = new(); assert_eq!(t.map(x.clone()), (11, 14)); assert_eq!((t.by[&1].n, left(t)), (11, 1));
        let mut t = new(); assert_eq!(t.maybe(x.clone()), 1212); assert_eq!((t.one.as_ref().unwrap().n, left(t)), (10, 1));
        let mut t = new(); assert_eq!(t.best(x.clone(), tag("longer", 9)), ["longerlonger7", "xylonger7", "alonger7"]); assert_eq!(left(t), 1);
    }
    #[test] fn t_rooms() {
        let mut r = Rooms::default(); let t = |s: &str| Tag2 { doc: s.into(), more: None };
        r.room("a").with("one"); r.room("a").doc.push('!'); r.room(String::from("b")).more.get_or_insert_with(Vec::new).push("x".into()); assert_eq!((r.by["a"].doc.as_str(), r.by["b"].more.as_ref().unwrap().len()), ("one!", 1));
        r.add(t("p")).with("q").doc.push('r'); r.made("s").unwrap().with("t").more.as_mut().unwrap().push("u".into()); assert_eq!(format!("{:?}", r.l), "[Tag2 { doc: \"qr\", more: None }, Tag2 { doc: \"t\", more: Some([\"u\"]) }]");
        r.name("k").push('+'); let (l, n) = r.two(t("w")); n.push(l.doc.clone()); assert_eq!(r.names, ["K+", "z", "w"]);
        for (i, x) in r.all(t("v")).into_iter().enumerate() { x.doc.push_str(&i.to_string()); } assert_eq!(r.l.iter().map(|t| t.doc.as_str()).collect::<Vec<_>>(), ["v0", "qr1", "t2"]);
    }
    #[test] fn t_may() {
        let t = Turn(5); let m = May::new(Cow::Borrowed(b"a/bc"), &t); assert_eq!(format!("{m:?}"), "May { l: [97, 47, 98, 99], p: \"x\", t: Turn(5), s: \"bc\", o: Some([Turn(5)]) }");
        assert_eq!((&*May::new(Cow::Owned(vec![1]), &t).s, May::empty().l.len(), &*m.cut(2).l, &*m.cut(5).l, May::empty().p.into_owned()), ("none", 0, &b"a/"[..], &[0; 5][..], "y".into()));
    }
    #[test] fn t_spots() { let mut s = Spot { from: 1, to: 4 }; assert_eq!(spots(b"abc\ndef", "xyz", &mut s), (3, b"bc".to_vec(), "XY".into(), true)); assert_eq!(s.to, 3); }
    #[test] fn t_versions() {
        let t = Turn(1); assert_eq!((globbed(&t, 0), globbed(&t, 1), globbed(&t, 2)), (Hit::No, Hit::Out(Glob(GlobIn::Of(&t))), Hit::Out(Glob(GlobIn::Nothing))));
        assert_eq!((seen(&t, 1), seen(&t, 3)), (Hit::Out(Seen::Glob(Glob(GlobIn::Of(&t)))), Hit::Yes(Seen::Turn(&t))));
        assert_eq!((rooted(Some("ab".into())), rooted(None).0, roots("a".into())), ((2, Arc::new(Some("ab".into()))), 4, "a/x/a/x".into()));
    }
    #[test] fn t_plans() {
        let w = |s: &'static str| Word { tok: Tok { at: 0, s } };
        let p = |s, l: &[&'static str]| (s, Plan { word: w(s), needs: l.iter().map(|n| Need { road: Road(n.split('.').map(w).collect()), args: vec![n.to_uppercase()] }).collect(), body: vec![s.to_string()] });
        let all = |l: &[(&'static str, Plan<'static, Need<'static>>)]| Plans { left: Desk { by: l.iter().cloned().collect() }, done: BTreeMap::new() }.all();
        assert_eq!(all(&[p("a", &["b", "d"]), p("b", &["c", "d"]), p("c", &[]), p("d", &["c"])]).unwrap(), ["a: b[\"B\"] d[\"D\"]", "b: c[\"C\"] d[\"D\"]", "c: ", "d: c[\"C\"]"]);
        assert_eq!((all(&[p("a", &["b"]), p("b", &["a"])]), all(&[p("a", &["x"])]), all(&[p("a", &["m.b"]), p("b", &[])])), (Err("b: a -> b -> a".into()), Err("a needs x".into()), Err("a needs b".into())));
    }
    fn leaf() -> Leaf2<'static> { Leaf2 { code: Code { list: vec!["a", "b"], name: "main" }, blocks: BTreeMap::from([("x", Code { list: vec![], name: "bx" })]), hint: 7, escape: Esc2::Html } }
    #[test] fn t_leaf() { let c = leaf(); for p in [Book2 { all: &[1, 2], comp: LeafRef::Borrowed(&c) }, Book2 { all: &[1, 2], comp: LeafRef::Owned(Arc::new(leaf())) }] { assert_eq!(p.eval(), "[1, 2] main [\"a\", \"b\"] [(\"x\", \"bx\")] Html"); assert_eq!(p.hint(), 7); } }
    #[test] fn t_tally() { let mut c = Tally { n: vec![1], by: 0 }; assert_eq!(c.grow(), 6); assert_eq!(c, Tally { n: vec![2, 5], by: 6 }); let mut o = c.clone(); assert_eq!(Box::new(c).both(&mut o), (18, 3)); assert_eq!(o, Tally { n: vec![9], by: 12 }); }
    #[test] fn t_kids() { let (t, n) = build_kids(2); assert_eq!(format!("{t:?} {n}"), r#"Pair { a: All([Pair { a: All([Leaf(5), Name("n0!!"), Shared(3), Leaf(4), Leaf(1)]), b: Leaf(0), n: 4 }, Shared(4), Leaf(4), Leaf(1)]), b: Leaf(1), n: 8 } 1313"#); }
    #[test] fn t_ends() { assert_eq!(format!("{:?}", ends_kids()), "([Leaf(1), One(Leaf(2)), Leaf(10)], Name(\"or?\"), 1)"); }
    #[test] fn t_maps() { assert_eq!(format!("{:?}", maps_kids()), "{1: Name(\"x\"), 2: All([Leaf(5)]), 3: Leaf(3)}"); }
}
