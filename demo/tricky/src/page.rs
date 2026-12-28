//! A page made of parts, like mdBook does it: values without a clone in a list that is lent to compiled code
//! while somebody could still have a reference into them.
use std::{collections::{HashMap, HashSet}, path::PathBuf};
#[derive(Debug)] pub enum Node { El(El), Text(String) }
#[derive(Debug)] pub struct El { name: String, at: Vec<(String, String)> }
impl El { pub fn new(n: &str) -> El { El { name: n.into(), at: vec![] } } pub fn set(&mut self, k: &str, v: String) { self.at.push((k.into(), v)); } pub fn get(&self, k: &str) -> Option<&str> { self.at.iter().find(|a| a.0 == k).map(|a| a.1.as_str()) } }
#[derive(Debug, Default)] pub struct Tree { l: Vec<Node>, m: std::sync::Mutex<u32> }
pub struct Root<'a>(&'a mut Tree); impl Tree { pub fn root(&mut self) -> Root<'_> { via!(Root(self)) } pub fn all(&mut self) -> Nodes<'_> { via!(Nodes(self.l.iter_mut())) } }
pub struct Nodes<'a>(std::slice::IterMut<'a, Node>); impl<'a> Iterator for Nodes<'a> { type Item = &'a mut Node; fn next(&mut self) -> Option<&'a mut Node> { via!(self.0.next()) } }
pub struct Marks<'a>(Vec<&'a mut Tree>); impl<'a> Marks<'a> { pub fn new() -> Marks<'a> { via!(Marks(vec![])) } pub fn add(&mut self, r: Root<'a>) { via!(self.0.push(r.0)) } pub fn done(self) -> usize { via!(self.0.into_iter().map(|t| { *t.m.lock().unwrap() += 1; t.l.len() }).sum()) } }
impl Root<'_> { pub fn put(&mut self, n: Node) -> Root<'_> { via!({ self.0.l.insert(0, n); *self.0.m.lock().unwrap() += 1; Root(self.0) }) } }
pub struct Chapter { pub name: String } pub struct Chap<'b> { pub chapter: &'b Chapter, pub path: PathBuf, pub tree: Tree }
macro_rules! via { ($e:expr) => { $e } } use via;
fn unique(l: &mut [Chap<'_>]) -> (HashMap<PathBuf, HashMap<String, String>>, HashSet<String>) { via!((l.iter().map(|c| (c.path.clone(), HashMap::from([(c.chapter.name.clone(), "x".into())]))).collect(), HashSet::new())) }
fn next(id: &str, used: &mut HashSet<String>) -> String { via!({ let mut s = id.to_lowercase(); while !used.insert(s.clone()) { s.push('+'); } s }) }
fn roots(l: &mut [Chap<'_>], used: &mut HashSet<String>) -> HashMap<PathBuf, String> {
    let mut m = HashMap::new();
    for Chap { chapter, path, tree, .. } in l {
        let mut found = false;
        for v in tree.all() { if let Node::El(e) = v { if e.name == "h1" { if let Some(id) = e.get("id") { found = true; m.insert(path.clone(), id.to_string()); } break; } } }
        if !found { let mut h = El::new("h1"); let id = next(&chapter.name, used); h.set("id", id.clone()); let mut r = tree.root(); let mut h = r.put(Node::El(h)); let mut a = El::new("a"); a.set("href", format!("#{id}")); let mut a = h.put(Node::El(a)); a.put(Node::Text(chapter.name.clone())); m.insert(path.clone(), id); }
    }
    m
}
fn links(l: &mut [Chap<'_>], ids: &HashMap<PathBuf, HashMap<String, String>>, to: &HashMap<PathBuf, String>) { via!(for c in l.iter_mut() { let t = format!("{}/{}", ids[&c.path].len(), to[&c.path]); c.tree.l.push(Node::Text(t)); }) }
pub fn page(mut l: Vec<Chap<'_>>) -> String { let (ids, mut used) = unique(&mut l); let to = roots(&mut l, &mut used); let mut k = Marks::new(); for c in l.iter_mut() { k.add(c.tree.root()); } let n = k.done(); links(&mut l, &ids, &to); let mut s = String::new(); s.push_str(&n.to_string()); for Chap { tree, .. } in l { if !s.is_empty() { s.push('|'); } s.push_str(&format!("{:?}", tree.l)); } s }
#[cfg(test)] mod tests { use super::*; #[test] fn t_page() { let (a, b) = (Chapter { name: "One".into() }, Chapter { name: "Two".into() }); let mut h = El::new("h1"); h.set("id", "it".into());
    let s = page(vec![Chap { chapter: &a, path: "a".into(), tree: Tree::default() }, Chap { chapter: &b, path: "b".into(), tree: Tree { l: vec![Node::El(h)], m: Default::default() } }]);
    assert_eq!(s, "4|[Text(\"One\"), El(El { name: \"a\", at: [(\"href\", \"#one\")] }), El(El { name: \"h1\", at: [(\"id\", \"one\")] }), Text(\"1/one\")]|[El(El { name: \"h1\", at: [(\"id\", \"it\")] }), Text(\"1/it\")]"); } }
