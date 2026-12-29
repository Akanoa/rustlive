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
}
