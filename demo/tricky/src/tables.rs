//! What a type is, a table says. These went wrong while that was new.
use std::{borrow::Cow, collections::{BTreeMap, HashMap}, convert, fmt, ops::Add, sync::Arc};

// ---- a reference into the middle of something, and then all of a field is replaced ----
#[derive(Debug, Clone, Default, PartialEq)] pub struct Tmpl { name: Option<String>, elements: Vec<El>, map: Vec<u32> }
#[derive(Debug, Clone, PartialEq)] pub enum El { Raw(String), Block(Box<Help>) }
#[derive(Debug, Clone, Default, PartialEq)] pub struct Help { id: u32, template: Option<Tmpl>, inverse: Option<Tmpl>, chain: bool }
impl Help {
    fn insert(&mut self, mut node: Box<Help>) { let mut t = Tmpl::default(); node.inverse = self.inverse.take(); t.elements.push(El::Block(node)); self.inverse = Some(t); }
    fn head(&mut self) -> Option<&mut Box<Help>> {
        if let (true, Some(t)) = (self.chain, &mut self.inverse) { assert_eq!(t.elements.len(), 1); if let El::Block(h) = &mut t.elements[0] { return Some(h); } }
        None
    }
    fn set(&mut self, t: Option<Tmpl>) { if let Some(h) = self.head() { h.template = t; } else { self.template = t; } }
    fn revert(&mut self, inverse: Option<Tmpl>) {
        if self.chain {
            let mut prev = None;
            if let Some(head) = self.head() { if head.template.is_some() { prev = inverse; } else { head.template = inverse; } }
            while let Some(mut node) = self.inverse.take() {
                assert_eq!(node.elements.len(), 1);
                if let El::Block(c) = &mut node.elements[0] { self.inverse = c.inverse.take(); c.inverse = prev; prev = Some(node); }
            }
            self.inverse = prev;
        } else if self.template.is_some() { self.inverse = inverse; } else { self.template = inverse; }
    }
}
fn t(s: &str) -> Option<Tmpl> { Some(Tmpl { name: None, elements: vec![El::Raw(s.into())], map: vec![1] }) }

fn chained() -> Help { let mut h = Help { id: 1, chain: true, ..Default::default() }; h.set(t("a")); h.insert(Box::new(Help { id: 2, ..Default::default() })); h.set(t("c")); h.insert(Box::new(Help { id: 3, ..Default::default() })); h.revert(t("b")); h }

// ---- maps of a `T` ----
type Gr<V, E> = BTreeMap<V, BTreeMap<V, E>>;
fn e1<V: Ord + Copy, E: Ord + Add + Copy>(g: &mut Gr<V, E>, a: V, b: V, c: E) { let m = g.entry(a).or_default(); m.insert(b, c); }
fn e2<V: Ord + Copy, E: Ord + Add + Copy>(g: &mut Gr<V, E>, a: V, b: V, c: E) { g.entry(a).or_insert_with(BTreeMap::new).insert(b, c); }
fn e3<V: Ord + Copy, E: Ord + Add + Copy>(g: &mut Gr<V, E>, a: V) -> usize { g.entry(a).or_default().len() }
fn e4<V: Ord + Copy, E: Ord + Add + Copy>(g: &mut BTreeMap<V, Vec<E>>, a: V, c: E) { g.entry(a).or_default().push(c); }
fn e5<V: Eq + std::hash::Hash, E>(g: &mut HashMap<V, HashMap<u32, E>>, a: V, c: E) { g.entry(a).or_default().insert(1, c); }
fn e6(g: &mut Gr<u32, u32>, a: u32, b: u32) { g.entry(a).or_default().insert(b, 1); }
fn e7<V: Ord + Copy, E: Ord + Add + Copy>(g: &mut Gr<V, E>, a: V, b: V, c: E) { g.get_mut(&a).unwrap().insert(b, c); }

// ---- closures and functions that somebody keeps ----
#[derive(Debug, Clone, PartialEq)] enum Tok<'a> { Id(&'a str), End, Num(i32) }
struct Par<'a> { l: Vec<Tok<'a>>, at: usize }
impl<'a> Par<'a> {
    fn sub(&mut self, stop: &dyn Fn(&Tok) -> bool) -> Vec<Tok<'a>> { let mut o = vec![]; while let Some(t) = self.l.get(self.at).cloned() { if stop(&t) { break; } o.push(t); self.at += 1; } o }
    fn all(&mut self) -> Vec<Tok<'a>> { self.sub(&|_| false) }
    fn until(&mut self, n: i32) -> Vec<Tok<'a>> { self.sub(&|t| matches!(t, Tok::End) || *t == Tok::Num(n)) }
}
type Join = dyn for<'s> Fn(&'s str, &'s str) -> Cow<'s, str> + Sync + Send;
struct Env { join: Option<Arc<Join>> }
impl Env {
    fn set<F>(&mut self, f: F) where F: for<'s> Fn(&'s str, &'s str) -> Cow<'s, str> + Send + Sync + 'static { self.join = Some(Arc::new(f)); }
    fn path<'s>(&self, a: &'s str, b: &'s str) -> Cow<'s, str> { match self.join { Some(ref f) => f(a, b), None => Cow::Borrowed(a) } }
}
#[derive(Clone, Copy, Debug, PartialEq)] struct Node<'a> { doc: &'a [Option<usize>], id: usize }
struct Axis<'a> { node: Option<Node<'a>>, next: fn(&Node<'a>) -> Option<Node<'a>> }
impl<'a> Node<'a> { fn up(&self) -> Option<Self> { self.doc[self.id].map(|i| Node { doc: self.doc, id: i }) } fn ups(&self) -> Axis<'a> { Axis { node: Some(*self), next: Node::up } } }
impl<'a> Iterator for Axis<'a> { type Item = Node<'a>; fn next(&mut self) -> Option<Node<'a>> { let n = self.node.take(); self.node = n.as_ref().and_then(self.next); n } }
fn ids(n: &Node) -> Vec<usize> { n.ups().map(|n| n.id).collect() }

// ---- a function of somebody else, by its name, and a `Display` with a lifetime that has one ----
use std::{char::from_digit, cmp::max};
struct Id<'a>(&'a str); struct One(&'static [&'static str]);
impl<'a> fmt::Display for Id<'a> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let n = self.0.bytes().map(u32::from).fold(0, max); let d: Option<char> = Some(n % 10).zip(Some(10)).and_then(|(a, b)| from_digit(a, b)); if self.0.contains(' ') { write!(f, "{:?}", self.0) } else { write!(f, "`{}`{}", self.0, d.map_or(0, |c| c as u32)) } } }
impl fmt::Display for One { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self.0 { [] => write!(f, "none"), [a] => write!(f, "one {}", Id(a)), [a, l @ .., z] => { write!(f, "one of {}", Id(a))?; for x in l { write!(f, ", {}", Id(x))?; } write!(f, " or {}", Id(z)) } } } }

// ---- a type in front of a trait, and a text that may be changed ----
fn ch(n: u32) -> Option<char> { if let Ok(c) = <char as convert::TryFrom<u32>>::try_from(n) { Some(c) } else { None } }
fn num(n: i64) -> u8 { <u8 as TryFrom<i64>>::try_from(n).unwrap_or(7) }
fn enc(c: char, o: &mut String) -> u8 { use fmt::Write; let mut b = [0u8; 4]; o.write_str(c.encode_utf8(&mut b)).unwrap(); let n = c.encode_utf8(&mut b).len(); o.push_str(std::str::from_utf8(&b[..n]).unwrap()); c.encode_utf8(&mut b).as_bytes()[0] }
fn upper(c: char) -> String { let mut b = [0u8; 4]; let s: &mut str = c.encode_utf8(&mut b); s.make_ascii_uppercase(); format!("{s} {}", s.len()) }
fn leak(s: String) -> &'static mut str { s.leak() }

// ---- a reference that is compared by where it points to ----
mod places { pub mod one {
#[derive(Debug, Clone, PartialEq)] struct Doc { n: Vec<u32>, name: String }
#[derive(Clone, Copy)] struct Node<'a> { id: usize, doc: &'a Doc }
impl PartialEq for Node<'_> { fn eq(&self, o: &Self) -> bool { (self.id, self.doc as *const _) == (o.id, o.doc as *const _) } }
struct Two<'a>(&'a Doc, &'a Doc); impl Two<'_> { fn same(&self) -> bool { std::ptr::eq(self.0, self.1) } }
pub fn a() -> (bool, bool, bool) { let d = Doc { n: vec![1, 2], name: "d".into() }; let e = d.clone(); let (x, y, z) = (Node { id: 1, doc: &d }, Node { id: 1, doc: &d }, Node { id: 1, doc: &e }); (x == y, x == z, d == e) }
pub fn b() -> (bool, bool, usize) { let d = Doc { n: vec![1, 2], name: "d".into() }; let e = d.clone(); (Two(&d, &d).same(), Two(&d, &e).same(), d.n.len()) }
pub fn c() -> (usize, u32) { let l: Vec<Doc> = (0..4).map(|i| Doc { n: vec![i], name: "d".into() }).collect(); let x = Node { id: 0, doc: &l[2] }; ((0..4).filter(|i| x == Node { id: 0, doc: &l[*i] }).count(), l.iter().map(|d| d.n[0]).sum()) }
pub fn d() -> (bool, String) { let mut d = Doc { n: vec![1], name: "d".into() }; let s = Two(&d, &d).same(); d.n.push(5); d.name.push('!'); let t = Node { id: 0, doc: &d } == Node { id: 0, doc: &d }; d.n.push(6); (s && t, format!("{d:?}")) }
}
/** It is in memory for one call, and then for good. */ pub mod moved {
#[derive(Debug, Default)] pub struct Ns { v: Vec<String> }
#[derive(Debug)] pub struct Data { up: Option<u32>, last: Option<usize>, name: String }
#[derive(Debug)] pub struct Doc { nodes: Vec<Data>, ns: Ns }
#[derive(Clone, Copy)] pub struct Node<'a> { id: usize, doc: &'a Doc, d: &'a Data }
impl PartialEq for Node<'_> { fn eq(&self, o: &Self) -> bool { (self.id, self.doc as *const _) == (o.id, o.doc as *const _) } }
impl<'a> Node<'a> { fn last(&self) -> Option<Self> { self.d.last.map(|i| self.doc.node(i).unwrap()) } fn first(&self) -> Option<Self> { self.d.last.map(|_| self.doc.node(self.id + 1).unwrap()) } fn both(&self) -> (Option<Self>, Option<Self>) { (self.first(), self.last()) } }
impl Doc { fn node(&self, id: usize) -> Option<Node<'_>> { self.nodes.get(id).map(|d| Node { id, doc: self, d }) } fn root(&self) -> Node<'_> { Node { id: 0, d: &self.nodes[0], doc: self } } }
fn last_of(d: &Doc) -> Node<'_> { let p = d as *const Doc; unsafe { (*p).root().last().unwrap_or((*p).root()) } } pub fn far(n: usize) -> (bool, usize) { let mut d = make(n); let k = raw(&d, 0); let r = d.root(); let l = last_of(&d); let s = r.last().map_or(l == r, |x| x == l) && l.d.name.len() == last_of(&d).d.name.len() && r.d.name == "0"; let m = d.root().d.name.len() + r.d.name.len(); d.nodes.truncate(1); (s, k + m) }
fn raw(d: &Doc, n: usize) -> usize { let p = d as *const Doc; unsafe { (*p).nodes.len() + n } }
fn same(d: &Doc) -> bool { let (a, b) = d.root().both(); a == b }
fn make(n: usize) -> Doc { let mut d = Doc { nodes: vec![], ns: Ns::default() }; for i in 0..n { let k = raw(&d, i); d.nodes.push(Data { up: None, last: if i == 0 && n > 1 { Some(n - 1) } else { None }, name: format!("{k}") }); } d }
pub fn go(n: usize) -> (bool, String) { let mut d = make(n); let s = same(&d); let t = d.root().last().map_or(String::new(), |l| l.d.name.clone()); d.ns.v.push(t); d.nodes.shrink_to_fit(); (s, format!("{d:?}")) }
pub fn at(n: usize) -> (bool, usize) { let mut d = make(n); let k = raw(&d, 0); let r = d.root(); let s = r.first() == r.last(); d.nodes.truncate(1); (s, d.nodes.len() + k + d.root().d.name.len()) }
}
/** Parts of it cannot be copied. */ pub mod doc { use std::{num::NonZeroU32, ops::Range, sync::Arc};
#[derive(Debug, Clone)] enum Sto<'i> { B(&'i str), O(Arc<str>) }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Id(NonZeroU32); impl Id { fn new(n: u32) -> Id { Id(NonZeroU32::new(n + 1).unwrap()) } fn get(self) -> usize { self.0.get() as usize - 1 } }
#[derive(Clone, Copy, Debug)] struct Idx(u16); #[derive(Clone, Copy, Debug)] struct Ex<'i> { ns: Option<Idx>, local: &'i str } #[derive(Clone, Copy, Debug)] struct Sh { a: u32, b: u32 }
#[derive(Debug)] enum Kind<'i> { Root, El { tag: Ex<'i>, at: Sh }, Text(Sto<'i>) }
#[derive(Debug)] struct Data<'i> { up: Option<Id>, next: Option<Id>, kind: Kind<'i>, range: Range<usize> }
#[derive(Debug)] struct Att<'i> { name: Ex<'i>, value: Sto<'i>, len: u32 } #[derive(Debug, Clone)] struct Ns<'i> { name: Option<&'i str>, uri: Sto<'i> } #[derive(Debug, Default)] struct Nss<'i> { v: Vec<Ns<'i>>, o: Vec<Idx> }
#[derive(Debug)] struct Doc<'i> { text: &'i str, nodes: Vec<Data<'i>>, atts: Vec<Att<'i>>, ns: Nss<'i> }
#[derive(Clone, Copy)] struct Node<'a, 'i: 'a> { id: Id, doc: &'a Doc<'i>, d: &'a Data<'i> }
impl PartialEq for Node<'_, '_> { fn eq(&self, o: &Self) -> bool { (self.id, self.doc as *const _) == (o.id, o.doc as *const _) } }
struct Kids<'a, 'i: 'a> { front: Option<Node<'a, 'i>>, back: Option<Node<'a, 'i>> }
impl<'a, 'i: 'a> Iterator for Kids<'a, 'i> { type Item = Node<'a, 'i>; fn next(&mut self) -> Option<Node<'a, 'i>> { if self.front == self.back { let n = self.front.take(); self.back = None; n } else { let n = self.front.take(); self.front = n.as_ref().and_then(Node::after); n } } }
impl<'a, 'i: 'a> Node<'a, 'i> { fn after(&self) -> Option<Self> { self.doc.node(self.d.next?) } fn kids(&self) -> Kids<'a, 'i> { Kids { front: self.doc.node(Id::new(1)), back: self.doc.node(Id::new(self.doc.nodes.len() as u32 - 1)) } } }
impl<'i> Doc<'i> { fn node(&self, id: Id) -> Option<Node<'_, 'i>> { self.nodes.get(id.get()).map(|d| Node { id, doc: self, d }) }
    fn parse(text: &'i str) -> Result<Doc<'i>, String> { let mut d = Doc { text, nodes: vec![], atts: vec![], ns: Nss::default() }; d.nodes.push(Data { up: None, next: None, kind: Kind::Root, range: 0..text.len() }); d.ns.v.push(Ns { name: Some("xml"), uri: Sto::O(Arc::from("http")) }); d.ns.o.push(Idx(0)); let n = text.split(' ').count(); for (i, w) in text.split(' ').enumerate() { d.atts.push(Att { name: Ex { ns: None, local: w }, value: Sto::B(w), len: 1 }); let kind = if w.len() == 1 { Kind::El { tag: Ex { ns: Some(Idx(0)), local: w }, at: Sh { a: 0, b: 1 } } } else { Kind::Text(Sto::B(w)) }; d.nodes.push(Data { up: Some(Id::new(0)), next: if i + 1 < n { Some(Id::new(i as u32 + 2)) } else { None }, kind, range: i..i + 1 }); } if d.node(Id::new(0)).ok_or("none")?.kids().any(|k| matches!(k.d.kind, Kind::Text(Sto::B("")))) { return Err("empty".into()); } Ok(d) } }
pub fn kids(s: &str) -> Result<String, String> { let d = Doc::parse(s)?; Ok(format!("{} {:?} {:?} {:?}", d.text, d.node(Id::new(0)).unwrap().kids().map(|k| (k.id.get(), k.d.up.map(|i| i.get()), k.d.range.clone())).collect::<Vec<_>>(), d.atts.iter().map(|a| (a.name.local, a.len)).collect::<Vec<_>>(), d.ns.v[0].name)) }
} }

// ---- printing one that has type parameters and a `fmt` of its own ----
struct Keys<'a, K: fmt::Debug, V>(&'a BTreeMap<K, V>);
impl<K: fmt::Debug, V> fmt::Debug for Keys<'_, K, V> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_list().entries(self.0.iter().map(|x| x.0)).finish() } }
struct Known { a: BTreeMap<String, fn() -> u32>, b: BTreeMap<u32, u32> }
impl fmt::Debug for Known { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct("Known").field("a", &Keys(&self.a)).field("b", &Keys(&self.b)).finish() } }
struct Pair<T>(T, T); impl<T: fmt::Display> fmt::Display for Pair<T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}/{}", self.0, self.1) } }
fn show(p: u32) -> String { let l: Vec<Box<dyn fmt::Display>> = vec![Box::new(Pair(p, 2)), Box::new(Pair("a", "b"))]; let d: &dyn fmt::Display = &Pair(1.5, 2.5); format!("{} {} {d}", l[0], l[1]) }
fn known() -> String { let mut e = Known { a: BTreeMap::new(), b: BTreeMap::new() }; e.a.insert("x".into(), || 1); e.b.insert(e.a["x"](), 2); format!("{e:?}") }

// ---- several ways to print one type, by what is in it ----
mod ways { use std::{collections::BTreeMap, fmt::{self, Display, Formatter}, sync::Arc};
#[derive(Debug, Clone, PartialEq)] pub struct Path(pub Vec<String>); #[derive(Debug, Clone, PartialEq)] pub struct Rec { pub name: String }
impl Display for Path { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { f.write_str(&self.0.join("::")) } }
#[derive(Debug, Clone, PartialEq)] pub struct Alias<'s, T = Arc<Rec>> { pub name: &'s str, pub to: T }
impl<'s> Display for Alias<'s, Path> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { write!(f, "alias {} := {}", self.name, self.to) } }
impl Display for Alias<'_> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { write!(f, "alias {} -> {}", self.name, self.to.name) } }
impl<'s> Alias<'s, Path> { pub fn found(self, r: &Arc<Rec>) -> Alias<'s> { Alias { name: self.name, to: r.clone() } } }
pub enum Item<'s> { A(Alias<'s, Path>), B(Vec<Alias<'s>>) }
impl Display for Item<'_> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { match self { Item::A(a) => write!(f, "{a}"), Item::B(l) => { for a in l { write!(f, "[{a:>3}]")?; } Ok(()) } } } }
pub struct In<T>(pub T); #[derive(Default)] pub struct More<T> { pub l: Vec<In<T>>, pub m: BTreeMap<u8, T> }
impl Display for More<u32> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { write!(f, "{} numbers", self.l.len() + self.m.len()) } }
impl Display for More<&str> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { write!(f, "{} texts", self.l.len() + self.m.len()) } }
impl Display for More<Option<Path>> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { write!(f, "{} paths", self.l.len() + self.m.len()) } }
pub fn all(n: &str) -> String { let a = Alias { name: n, to: Path(vec!["x".into(), "y".into()]) }; let r = Arc::new(Rec { name: "y".into() }); let b = a.clone().found(&r); format!("{a}; {b}; {}; {}; {}", b.to_string(), Item::A(a.clone()), Item::B(vec![b.clone(), b.clone()])) }
pub fn more() -> [String; 3] { let mut m = More::default(); m.m.insert(1, 5u32); let mut p = More::<Option<Path>>::default(); p.l.push(In(None)); p.l.push(In(Some(Path(vec![])))); [m.to_string(), More { l: vec![In("a")], m: BTreeMap::new() }.to_string(), p.to_string()]  }
}

// ---- check.sh edits this one: `at` is a `usize` then, too, and one less than 0 is nothing ----
pub struct Slip { name: String, n: u32 }
/// What was in there is taken out before there is something new.
fn rename(s: &mut Slip) { let had = std::mem::take(&mut s.name); s.name = had + "!"; s.n += 1; }
fn before(l: &[u32]) -> Option<usize> {
    let mut at = 0;
    for x in l { if *x > 2 || at == l.len() { break; } at += 1; }
    let one = 1;
    at.checked_sub(one).filter(|i| *i < l.len())
}

// ---- a method of std that only one type here has a wrapper for ----
// Nobody calls this one: valgrind loses the error of a program that is not there.
pub fn starts(program: &str) -> std::io::Result<u32> { Ok(std::process::Command::new(program).spawn()?.id()) }
fn helper<T: Fn(u32) -> u32 + Send + 'static>(f: T) -> u32 { std::thread::Builder::new().name("helper".into()).spawn(move || f(3)).unwrap().join().unwrap() }
fn helped(n: u32) -> u32 { helper(move |x| x * n) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_chain() { let h = chained(); let a = h.inverse.unwrap(); let El::Block(two) = &a.elements[0] else { panic!() }; assert_eq!((two.id, &two.template), (2, &t("c"))); let b = two.inverse.as_ref().unwrap(); let El::Block(three) = &b.elements[0] else { panic!() }; assert_eq!((three.id, &three.template, &three.inverse), (3, &t("b"), &None)); }
    #[test] fn t_chain_one() { let mut h = Help { id: 1, chain: true, ..Default::default() }; h.insert(Box::new(Help { id: 2, ..Default::default() })); h.revert(t("b")); let El::Block(two) = &h.inverse.as_ref().unwrap().elements[0] else { panic!() }; assert_eq!((h.id, two.id, &two.template), (1, 2, &t("b"))); }
    #[test] fn t_maps_of_t() {
        let mut g = Gr::new(); e1(&mut g, 1, 2, 5); e1(&mut g, 1, 3, 6); e2(&mut g, 1, 7, 8); e2(&mut g, 7, 7, 8); assert_eq!((e3(&mut g, 1), e3(&mut g, 9)), (3, 0)); e6(&mut g, 1, 4); e7(&mut g, 1, 99, 4);
        assert_eq!(format!("{g:?}"), "{1: {2: 5, 3: 6, 4: 1, 7: 8, 99: 4}, 7: {7: 8}, 9: {}}");
        let mut g = BTreeMap::new(); e4(&mut g, 1, 2); e4(&mut g, 1, 3); assert_eq!(g[&1], [2, 3]); let mut g = HashMap::new(); e5(&mut g, "a", 2); assert_eq!(g["a"][&1], 2);
    }
    #[test] fn t_lent_closure() { let mut p = Par { l: vec![Tok::Id("a"), Tok::Num(1), Tok::Num(2), Tok::End, Tok::Id("b")], at: 0 }; assert_eq!(p.until(2), [Tok::Id("a"), Tok::Num(1)]); assert_eq!(p.until(3), [Tok::Num(2)]); assert_eq!(p.all(), [Tok::End, Tok::Id("b")]); }
    #[test] fn t_shared_closure() { let mut e = Env { join: None }; assert_eq!(e.path("x", "y"), "x"); e.set(|a, b| if b.is_empty() { a.into() } else { format!("{a}/{b}").into() }); assert_eq!((&*e.path("x", "y"), &*e.path("x", "")), ("x/y", "x")); }
    #[test] fn t_method_by_name() { let d = [None, Some(0), Some(1)]; assert_eq!(ids(&Node { doc: &d, id: 2 }), [2, 1, 0]); }
    #[test] fn t_display() { assert_eq!((One(&[]).to_string(), One(&["a"]).to_string(), One(&["a", "b", "c d"]).to_string()), ("none".into(), "one `a`55".into(), "one of `a`55, `b`56 or \"c d\"".into())); }
    #[test] fn t_qualified() { assert_eq!((ch(65), ch(0xD800), num(5), num(500)), (Some('A'), None, 5, 7)); }
    #[test] fn t_text_to_change() { let mut o = String::new(); assert_eq!(enc('é', &mut o), 195); assert_eq!((o.as_str(), upper('q')), ("éé", "Q 1".into())); assert_eq!(leak("abc".into()), "abc"); }
    #[test] fn t_same_place() { use places::one::*; assert_eq!((a(), b(), c(), d()), ((true, false, true), (true, false, 2), (1, 6), (true, "Doc { n: [1, 5, 6], name: \"d!\" }".into()))); }
    #[test] fn t_document() { assert_eq!(places::doc::kids("a b cc").unwrap(), r#"a b cc [(1, Some(0), 0..1), (2, Some(0), 1..2), (3, Some(0), 2..3)] [("a", 1), ("b", 1), ("cc", 1)] Some("xml")"#); assert_eq!(places::doc::kids("a  c").unwrap_err(), "empty"); }
    #[test] fn t_print() { assert_eq!((known(), show(4)), (r#"Known { a: ["x"], b: [1] }"#.into(), "4/2 a/b 1.5/2.5".into())); }
    #[test] fn t_ways() { assert_eq!(ways::all("n"), "alias n := x::y; alias n -> y; alias n -> y; alias n := x::y; [alias n -> y][alias n -> y]"); }
    #[test] fn t_rename() { let mut s = Slip { name: "a".into(), n: 1 }; rename(&mut s); assert_eq!((&*s.name, s.n), ("a!", 2)); }
    #[test] fn t_before() { assert_eq!((before(&[]), before(&[1, 2, 3]), before(&[7])), (None, Some(1), None)); }
    #[test] fn t_helped() { assert_eq!(helped(2), 6); }
    #[test] fn t_ways_deep() { assert_eq!(ways::more(), ["1 numbers", "1 texts", "2 paths"]); }
    #[test] fn t_far() { use places::moved::far; assert_eq!((far(1), far(2), far(3)), ((true, 3), (true, 4), (true, 5))); }
    #[test] fn t_moved() { use places::moved::*; assert_eq!((go(1).0, go(2).0, go(3).0, at(2), at(3)), (true, true, false, (true, 4), (false, 5))); assert_eq!(go(2).1, r#"Doc { nodes: [Data { up: None, last: Some(1), name: "0" }, Data { up: None, last: None, name: "2" }], ns: Ns { v: ["2"] } }"#); }
}
