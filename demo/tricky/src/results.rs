//! Parameters that are taken apart, default methods of traits, and results whose type
//! only the compiler has a name for.
use std::cmp::Reverse;
use std::error::Error;
use std::fmt::Display;
use std::num::Wrapping;
use std::rc::Rc;

pub struct Json<T>(pub T);
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub name: String, pub price: u32 }
#[derive(Clone)]
pub struct Shop { pub items: Vec<Item>, pub tax: u32 }

// ---- parameters ----
fn own(Json(i): Json<Item>, (a, mut b): (u32, u32)) -> String { b += a; format!("{}{b}", i.name) }
fn foreign(Reverse(i): Reverse<Item>, Wrapping(n): Wrapping<u8>) -> String { format!("{}{n}", i.name) }
fn rest(Item { name, .. }: Item, _: &str, (_, x): (u8, Option<char>), &[a, b]: &[u16; 2]) -> String { format!("{name}{x:?}{}", a + b) }
fn by_ref((a, b): &(String, u32), Item { price, name: n }: &mut Item) -> usize { *price += b; n.push_str(a); n.len() }
fn deep(Reverse(Json(Item { name, price })): Reverse<Json<Item>>, Reverse((l, _)): Reverse<(Vec<u8>, u8)>) -> (String, u32, usize) { (name, price, l.len()) }
pub fn parameters() -> String {
    let i = Item { name: "i".into(), price: 3 };
    let mut j = i.clone();
    let n = by_ref(&("xy".to_string(), 4), &mut j);
    format!("{} {} {} {n} {j:?} {:?}", own(Json(i.clone()), (1, 2)), foreign(Reverse(i.clone()), Wrapping(1)), rest(i.clone(), "", (0, Some('c')), &[1, 2]), deep(Reverse(Json(i)), Reverse((vec![1, 2], 3))))
}

// ---- default methods ----
trait Named {
    fn name(&self) -> String;
    fn hello(&self) -> String { format!("hello {}", self.name()) }
    fn louder(&self, n: usize) -> String { self.hello() + &"!".repeat(n) }
    fn rename(&mut self, _to: &str) -> bool { false }
}
impl Named for Item { fn name(&self) -> String { self.name.clone() } fn rename(&mut self, to: &str) -> bool { self.name = to.into(); true } }
impl Named for Shop { fn name(&self) -> String { format!("shop of {}", self.items.len()) } fn hello(&self) -> String { "welcome".into() } }
impl Named for u8 { fn name(&self) -> String { format!("byte {self}") } }
impl Named for str { fn name(&self) -> String { self.to_uppercase() } }
trait Keep<K: Clone> {
    fn keys(&self) -> Vec<K>;
    fn first(&self) -> Option<K> { self.keys().first().cloned() }
    fn put(&mut self, k: K);
    fn both(&mut self, a: K, b: K) -> usize { self.put(a); self.put(b); self.keys().len() }
}
impl Keep<String> for Shop { fn keys(&self) -> Vec<String> { self.items.iter().map(|i| i.name.clone()).collect() } fn put(&mut self, k: String) { self.items.push(Item { name: k, price: 1 }); } }
impl Keep<u64> for Vec<u64> { fn keys(&self) -> Vec<u64> { self.clone() } fn put(&mut self, k: u64) { self.push(k); } }
/// Another trait with the same name, and one more with a method of the same name.
mod other {
    pub trait Named { fn hello(&self) -> String { "someone else".into() } fn size() -> usize { 1 } }
    impl Named for super::Broken {}
    impl Named for super::Circle { fn hello(&self) -> String { format!("round {}", self.r) } fn size() -> usize { 2 } }
    impl Named for super::Square {}
    pub fn greet(b: &super::Broken) -> String { b.hello() + &super::Circle { r: 2.5 }.hello() }
    pub fn sizes() -> usize { <super::Broken as Named>::size() * 10 + <super::Circle as Named>::size() }
}
impl Named for Circle { fn name(&self) -> String { "c".into() } }
impl Named for Broken { fn name(&self) -> String { "b".into() } }
pub fn same_names() -> String { let (b, s) = (Broken(1), shop()); format!("{} {} {} {} {} {} {}", b.hello(), Circle { r: 1.0 }.hello(), Named::hello(&b), other::greet(&b), other::sizes(), Named::hello(&s), <Item as Named>::hello(&s.items[0])) }
pub fn defaults() -> String {
    let (mut s, mut i) = (shop(), shop().items[0].clone());
    let all: Vec<Box<dyn Named>> = vec![Box::new(i.clone()), Box::new(s.clone()), Box::new(7u8)];
    let mut l: Vec<String> = all.iter().map(|x| x.louder(1)).collect();
    l.push(format!("{} {} {}", i.rename("new"), i.hello(), s.rename("x")));
    l.push(Named::hello("text"));
    // `first` of a list is not our `Keep::first`.
    l.push(format!("{:?} {:?}", l.first().map(|x| x.len()), s.items.first().map(|i| i.price)));
    let mut v = vec![5u64];
    l.push(format!("{:?} {} {:?} {} {v:?}", s.first(), s.both("a".into(), "b".into()), v.first(), v.both(1, 2)));
    l.join("; ")
}

// ---- iterators ----
fn shop() -> Shop { Shop { items: vec![Item { name: "pen".into(), price: 2 }, Item { name: "ink".into(), price: 9 }, Item { name: "pad".into(), price: 4 }], tax: 10 } }
impl Shop {
    fn cheap(&self, max: u32) -> impl Iterator<Item = &Item> { self.items.iter().filter(move |i| i.price <= max) }
    fn names(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator + '_ { self.items.iter().map(|i| i.name.as_str()) }
    fn taxed<'a>(&'a self, list: &'a [u32]) -> Box<dyn Iterator<Item = (String, u32)> + 'a> { if list.is_empty() { return Box::new(std::iter::empty()); } Box::new(self.items.iter().zip(list).map(|(i, n)| (i.name.clone(), i.price * n * (100 + self.tax) / 100))) }
    fn early(&self, stop: bool) -> impl Iterator<Item = u32> + '_ { let l = if stop { &self.items[..0] } else { &self.items[..] }; l.iter().map(|i| i.price) }
}
fn spread<T: Clone>(l: &[T], n: usize) -> impl Iterator<Item = T> + '_ { l.iter().flat_map(move |x| std::iter::repeat(x.clone()).take(n)) }
fn steps(from: u32) -> impl Iterator<Item = u32> + Clone { let mut n = from; std::iter::from_fn(move || { n += 3; Some(n) }).take(3).collect::<Vec<_>>().into_iter() }
pub fn iterators() -> String {
    let s = shop();
    let mut n = s.names();
    let ends = (n.len(), n.next_back(), n.next(), n.len());
    let c: Vec<_> = s.cheap(4).map(|i| i.name.clone()).collect();
    let mut sum = 0; for p in s.early(false) { if p > 5 { break; } sum += p; }
    let st = steps(1); let twice: Vec<u32> = st.clone().chain(st).collect();
    format!("{ends:?} {c:?} {:?} {} {sum} {} {:?} {twice:?} {}", s.taxed(&[1, 2]).collect::<Vec<_>>(), s.taxed(&[]).count(), s.early(true).count(), spread(&["a", "b"], 2).collect::<String>(), s.names().rev().collect::<Vec<_>>().join("-"))
}

// ---- other results ----
trait Shape { fn area(&self) -> f64; fn twice(&self) -> f64 { self.area() * 2.0 } }
struct Square(f64);
struct Circle { r: f64 }
impl Shape for Square { fn area(&self) -> f64 { self.0 * self.0 } }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }
fn shape(kind: &str) -> Option<Box<dyn Shape>> { Some(match kind { "square" => Box::new(Square(2.0)), "circle" => Box::new(Circle { r: 1.0 }), _ => return None }) }
fn counted(n: u8) -> Rc<dyn Shape> { if n == 0 { Rc::new(Square(1.0)) } else { Rc::new(Circle { r: n as f64 }) } }
#[derive(Debug)]
struct Broken(u8);
impl Display for Broken { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "broken {}", self.0) } }
impl Error for Broken {}
fn parse(s: &str) -> Result<i32, Box<dyn Error>> {
    if s.is_empty() { return Err("nothing there".into()); }
    if s == "x" { return Err(Box::new(Broken(4))); }
    if s == "y" { Err(Broken(5))?; }
    if s.len() > 5 { return Err(format!("{s} is too long").into()); }
    Ok(s.parse::<i32>()? * 2)
}
fn shared(s: &str) -> Result<char, Box<dyn Error + Send + Sync>> { s.chars().next().ok_or_else(|| "empty".into()) }
fn label(n: u32) -> impl Display { if n > 9 { return format!("many ({n})"); } format!("only {n}") }
fn maybe(n: u32) -> Option<impl Display + Clone> { (n > 0).then_some(n) }
pub fn others() -> String {
    let areas: Vec<f64> = ["square", "circle", "none"].iter().filter_map(|k| shape(k)).map(|s| s.twice() + s.area()).collect();
    let p: Vec<String> = ["", "x", "y", "123456", "z", "21"].iter().map(|s| match parse(s) { Ok(n) => n.to_string(), Err(e) => e.to_string() }).collect();
    format!("{areas:?} {} {} {} {:?} {} {} {} {}", counted(0).area(), counted(2).area(), p.join(","), shared("q").map_err(|e| e.to_string()), shared("").unwrap_err(), label(3), label(12), maybe(5).map_or("-".into(), |m| m.to_string()) + &maybe(0).map_or("-".into(), |m| m.to_string()))
}
// ---- a trait of ours for a `Result` of theirs, and what is left of it ----
trait Quiet { fn quiet(self, who: &str) -> Result<(), String>; }
impl Quiet for std::io::Result<()> {
    fn quiet(self, who: &str) -> Result<(), String> { match self { Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Err("gone".into()), result => result.map_err(|e| format!("{who}: {:?}", e.kind())) } }
}
fn closed(k: Option<std::io::ErrorKind>) -> Result<(), String> { let r = match k { Some(k) => Err(std::io::Error::from(k)), None => Ok(()) }; r.quiet("me") }

struct Shown(Option<std::path::PathBuf>);
impl std::fmt::Display for Shown { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { let p = self.0.clone(); write!(f, "[{}] {}", p.clone().unwrap_or_default().display(), p.unwrap_or_default().iter().count()) } }
#[derive(Debug, PartialEq)] struct Left(u8); impl Default for Left { fn default() -> Self { Left(9) } }
#[derive(Debug, PartialEq)] struct Kept { at: std::path::PathBuf, n: Left, l: Vec<u8> }
impl Kept { fn empty(&mut self) -> (std::path::PathBuf, Left, Vec<u8>) { (std::mem::take(&mut self.at), std::mem::take(&mut self.n), std::mem::replace(&mut self.l, vec![5])) } }
// ---- the formatter knows how it was asked for ----
struct Tag(String, u8);
impl std::fmt::Display for Tag { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { if f.alternate() { between(f, '<', &self.0)?; f.write_char('>') } else { f.pad(&self.0) } } }
impl std::fmt::Debug for Tag { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { if f.alternate() { f.write_str("Tag ")?; f.debug_set().entry(&format_args!("{}", self.0)).finish() } else { f.debug_tuple("Tag").field(&format_args!("{}", self.0)).finish() } } }
use std::fmt::Write as _;
fn between(f: &mut std::fmt::Formatter<'_>, c: char, s: &str) -> std::fmt::Result { for p in [c.to_string().as_str(), s] { f.write_str(p)?; } Ok(()) }
struct Many(Vec<Tag>);
impl std::fmt::Debug for Many { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { let mut d = f.debug_struct("Many"); d.field("all", &self.0); let n = self.0.len(); if n > 0 { d.field("more", &n); } d.finish_non_exhaustive() } }
struct Inner(Tag);
impl std::fmt::Display for Inner { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(f) } }
fn listed(l: &[&dyn std::fmt::Debug]) -> String { format!("{l:?}") }
fn told(a: &dyn std::fmt::Display, b: &dyn std::fmt::Display) -> String { format!("{a} {b}") }
// ---- what only compiled code can turn into a `dyn Any` ----
trait Anything { fn any(&self) -> &dyn std::any::Any; }
impl<T: 'static> Anything for T { fn any(&self) -> &dyn std::any::Any { self } }
struct Hold(Box<dyn Anything>);
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_parameters() { assert_eq!(parameters(), "i3 i1 iSome('c')3 3 Item { name: \"ixy\", price: 7 } (\"i\", 3, 2)"); }
    #[test] fn t_same_names() { assert_eq!(same_names(), "hello b hello c hello b someone elseround 2.5 12 welcome hello pen"); }
    #[test] fn t_defaults() { assert_eq!(defaults(), "hello pen!; welcome!; hello byte 7!; true hello new false; hello TEXT; Some(10) Some(2); Some(\"pen\") 5 Some(5) 3 [5, 1, 2]"); }
    #[test] fn t_iterators() { assert_eq!(iterators(), "(3, Some(\"pad\"), Some(\"pen\"), 1) [\"pen\", \"pad\"] [(\"pen\", 2), (\"ink\", 19)] 0 2 0 \"aabb\" [4, 7, 10, 4, 7, 10] pad-ink-pen"); }
    #[test] fn t_others() { assert_eq!(others(), "[12.0, 9.0] 1 12 nothing there,broken 4,broken 5,123456 is too long,invalid digit found in string,42 Ok('q') empty only 3 many (12) 5-"); }
    #[test] fn nothing_there() { assert_eq!(Shown(None).to_string(), "[] 0"); assert_eq!(Shown(Some("a".into())).to_string(), "[a] 1"); let mut k = Kept { at: "/x".into(), n: Left(7), l: vec![1] }; assert_eq!(k.empty(), ("/x".into(), Left(7), vec![1])); assert_eq!(k, Kept { at: "".into(), n: Left(9), l: vec![5] }); }
    #[test] fn asked_for() {
        let t = Tag("ab".into(), 7);
        assert_eq!(format!("{t}|{t:#}|{t:>5}|{t:<5}|{t:.1}"), "ab|<ab>|   ab|ab   |a"); assert_eq!(format!("{t:?}|{t:#?}"), "Tag(ab)|Tag {\n    ab,\n}");
        assert_eq!(format!("{:?}", Many(vec![t])), "Many { all: [Tag(ab)], more: 1, .. }"); assert_eq!(format!("{:>4}|{:#}", Inner(Tag("x".into(), 1)), Inner(Tag("y".into(), 2))), "   x|<y>");
        assert_eq!(listed(&[&1u8, &"a", &Some('c')]), "[1, \"a\", Some('c')]"); assert_eq!(told(&5, &"x"), "5 x"); let h = Hold(Box::new(Tag("q".into(), 0))); assert_eq!((*h.0).any().downcast_ref::<Tag>().unwrap().1, 0);
    }
    #[test] fn t_what_is_left() { use std::io::ErrorKind::*; assert_eq!((closed(None), closed(Some(BrokenPipe)), closed(Some(NotFound))), (Ok(()), Err("gone".into()), Err("me: NotFound".into()))); }
}
