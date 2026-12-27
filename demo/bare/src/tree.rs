use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::ops::Range;

/// A part of the source, or a text of its own.
#[derive(Clone, Eq, Debug)]
pub enum Store<'a> { /** A part. */ Borrowed(&'a str), /** Its own. */ Owned(Arc<str>) }
impl Store<'_> {
    /// A copy.
    pub fn new_owned(s: &str) -> Self { Store::Owned(s.into()) }
    /// The text.
    pub fn as_str(&self) -> &str { match self { Store::Borrowed(s) => s, Store::Owned(s) => s } }
}
impl PartialEq for Store<'_> { fn eq(&self, o: &Self) -> bool { self.as_str() == o.as_str() } }
impl fmt::Display for Store<'_> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.as_str()) } }
impl core::ops::Deref for Store<'_> { type Target = str; fn deref(&self) -> &str { self.as_str() } }

/// What it is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Kind<'a> { /** `<a a>` */ Part(&'a str), /** Text. */ Text(Store<'a>) }
/// One of them.
#[derive(Clone, PartialEq, Debug)]
pub struct Node<'a> { /** What. */ pub kind: Kind<'a>, /** Where. */ pub range: Range<usize>, /** How deep. */ pub depth: u32 }
impl<'a> Node<'a> {
    /// Its text, if it is one.
    pub fn text(&self) -> Option<&str> { match &self.kind { Kind::Text(t) => Some(t), _ => None } }
    /// The same, or its name.
    pub fn say(&self) -> &str { match &self.kind { Kind::Text(t) => t, Kind::Part(p) => p } }
    /// Is it this text?
    pub fn is(&self, s: &str) -> bool { matches!(&self.kind, Kind::Text(t) if **t == *s) }
    /// The kind of it as a number.
    pub fn len(&self) -> usize { if let Kind::Text(t) = &self.kind { measure(t) } else { 0 } }
}
fn measure(s: &str) -> usize { s.chars().count() }
/// All of them.
#[derive(Clone, PartialEq, Debug)]
pub struct Tree<'a> { /** In order. */ pub nodes: Vec<Node<'a>> }
impl<'a> Tree<'a> {
    /// Those with this text or name.
    pub fn find(&self, s: &str) -> Option<&Node<'a>> { self.nodes.iter().find(|n| n.say() == s) }
    /// The first text that is the same as another one.
    pub fn twice(&self) -> Option<usize> { let l: Vec<&Store> = self.nodes.iter().filter_map(|n| if let Kind::Text(t) = &n.kind { Some(t) } else { None }).collect(); (1..l.len()).find(|i| l[..*i].contains(&l[*i])) }
    /// Those from here on, with their number.
    pub fn from(&self, i: usize) -> After<'_, 'a> { After { all: self.nodes[i..].iter().enumerate(), from: i } }
    /// All text.
    pub fn all(&self) -> String { let mut s = String::new(); for n in &self.nodes { if let Some(t) = n.text() { s += t; s.push('.'); } } s }
}
/// Goes over them.
#[derive(Clone)]
pub struct After<'t, 'a> { all: core::iter::Enumerate<core::slice::Iter<'t, Node<'a>>>, from: usize }
impl<'t, 'a> Iterator for After<'t, 'a> { type Item = (usize, &'t Node<'a>); fn next(&mut self) -> Option<Self::Item> { let (i, n) = self.all.next()?; Some((i + self.from, n)) } }

#[cfg(test)]
mod tests {
    use crate::*;
    use alloc::vec::Vec;
    #[test] fn parses() {
        let t = parse("<a x y <b z b> a>").unwrap();
        assert_eq!(t.nodes.len(), 4); assert_eq!(t.all(), "x+y.z."); assert_eq!(t.nodes[0].range, 0..17); assert_eq!(t.nodes[1].depth, 1);
        assert_eq!(t.find("x+y").unwrap().text(), Some("x+y")); assert!(t.find("b").unwrap().text().is_none()); assert!(t.nodes[1].is("x+y")); assert!(!t.nodes[0].is("a")); assert_eq!(t.nodes[1].len(), 3);
        assert_eq!(t.from(2).map(|x| (x.0, x.1.say())).collect::<Vec<_>>(), [(2, "b"), (3, "z")]); assert_eq!(t.twice(), None);
        assert_eq!(parse("p <a p a>").unwrap().twice(), Some(1)); assert_eq!(parse(""), Err(Error::Empty)); assert_eq!(parse("<a b>"), Err(Error::End("b".into(), 3)));
    }
}
