//! Changes have to end up in the real value, and locks have to be let go in time.
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Token<'src> { pub text: &'src str, pub at: usize }
/// Borrows, does not implement `Clone`, and changes all the time.
pub struct Parser<'src> { src: &'src str, tokens: Vec<Token<'src>>, next: usize, seen: BTreeMap<String, usize>, last: Option<Box<Token<'src>>> }

impl<'src> Parser<'src> {
    pub fn new(src: &'src str) -> Self { Self { src, tokens: Vec::new(), next: 0, seen: BTreeMap::new(), last: None } }
    pub fn read(&mut self) -> usize { let src = self.src; for w in src.split(' ') { self.push(w); } self.tokens.len() }
    fn push(&mut self, text: &'src str) { let at = self.tokens.len(); self.tokens.push(Token { text, at }); *self.seen.entry(text.to_string()).or_insert(0) += 1; }
    pub fn advance(&mut self) -> Option<Token<'src>> { let t = *self.tokens.get(self.next)?; self.next += 1; self.last = Some(Box::new(t)); Some(t) }
    pub fn count(&self, w: &str) -> usize { self.seen.get(w).copied().unwrap_or_default() }
    pub fn take_last(&mut self) -> Option<Token<'src>> { self.last.take().map(|b| *b) }
    pub fn rename(&mut self, from: &str, to: &'src str) { for t in self.tokens.iter_mut() { if t.text == from { t.text = to; } } }
    pub fn drop_first(&mut self) -> Token<'src> { let t = self.tokens.remove(0); self.tokens.truncate(2); t }
    pub fn words(&self) -> Vec<&'src str> { self.tokens.iter().map(|t| t.text).collect() }
}

/// Not `Clone`: it can only be moved.
#[derive(Debug, PartialEq)]
pub struct Job { pub name: String, pub steps: Vec<String> }
#[derive(Default)]
pub struct Queue { waiting: Vec<Job>, done: Vec<Job>, current: Option<Job> }
impl Queue {
    pub fn add(&mut self, name: &str) -> usize { self.waiting.push(Job { name: name.into(), steps: vec!["start".into()] }); self.waiting.len() }
    pub fn step(&mut self) -> bool {
        if let Some(mut j) = self.current.take() { j.steps.push("end".to_string()); self.done.push(j); }
        if self.waiting.is_empty() { return false; }
        self.current = Some(self.waiting.remove(0));
        true
    }
    pub fn flush(&mut self) -> Vec<Job> { std::mem::take(&mut self.done) }
}
pub fn bump(n: &mut u32, list: &mut Vec<u32>) { *n += 1; list.push(*n); list[0] = 7; }

/// Counts how often it was asked.
#[derive(Default)]
pub struct Source { asked: usize }
impl Source {
    pub fn next(&mut self) -> Token<'static> { self.asked += 1; Token { text: "t", at: self.asked } }
    pub fn both(&mut self) -> (usize, usize) { let a = self.next().at; (a, self.next().at) }
}

/// Each name gets one lock, and it is the same one the next time.
#[derive(Default)]
pub struct Once(Mutex<BTreeMap<String, HashMap<Vec<String>, Arc<Mutex<bool>>>>>);
impl Once {
    fn lock(&self, name: &str, args: &[String]) -> Arc<Mutex<bool>> { self.0.lock().unwrap().entry(name.into()).or_default().entry(args.into()).or_default().clone() }
    pub fn first(&self, name: &str, args: &[String]) -> bool { let m = self.lock(name, args); let mut done = m.lock().unwrap(); if *done { return false; } *done = true; true }
}
pub struct Counter { state: Mutex<State> }
#[derive(Default, Debug)]
pub struct State { hits: u32, names: Vec<String> }
impl Counter {
    pub fn new() -> Self { Self { state: Mutex::new(State::default()) } }
    // Would wait for itself forever if a lock lived longer than in Rust.
    pub fn hit(&self, name: &str) -> u32 {
        self.state.lock().unwrap().hits += 1;
        if self.state.lock().unwrap().names.is_empty() { self.state.lock().unwrap().names.push("first".to_string()); }
        { let mut s = self.state.lock().unwrap(); s.names.push(name.to_string()); s.hits += 10; }
        for i in 0..2 { let mut s = self.state.lock().unwrap(); s.hits += i; }
        let s = self.state.lock().unwrap();
        s.hits + s.names.len() as u32
    }
}

// Made by the interpreter, filled by compiled code: check.sh leaves `put` alone.
struct Book { title: String, pages: Vec<u32>, mark: std::cell::Cell<u32> }
struct Shelf { books: Vec<Book>, by: std::collections::HashMap<String, Book>, last: Option<Book> }
impl Shelf {
    fn put(&mut self, t: &str) {
        let t = t.to_string();
        let book = |n| Book { title: t.clone(), pages: vec![n], mark: std::cell::Cell::new(n) };
        self.books.push(book(1)); self.by.insert(t.clone(), book(2)); self.last = Some(book(3));
    }
}
fn shelf() -> String {
    let mut s = Shelf { books: vec![], by: Default::default(), last: None };
    s.put("a"); s.put("b");
    s.books[0].pages.push(7);
    s.put("c");
    let last = s.last.as_ref().unwrap();
    format!("{} {} {:?} {} {}{} {}", s.books.len(), s.books[1].title, s.books[0].pages, s.by["b"].pages[0], last.title, last.pages[0], s.books[2].mark.get())
}
/// A list that gets another place in memory when it grows, and elements that are in use meanwhile.
#[derive(Clone, Debug, PartialEq)] pub struct Entry { pub name: String, pub path: std::path::PathBuf }
pub struct Log { pub entries: Vec<Entry>, pub inner: Vec<Vec<Entry>> }
fn entry(i: usize) -> Entry { Entry { name: format!("entry number {i}"), path: format!("/a/long/path/{i}").into() } }
impl Log {
    pub fn grow(&mut self, n: usize) -> Vec<String> {
        let mut out = vec![];
        for i in 0..n {
            self.entries.push(entry(i + 1)); self.inner[0].push(entry(i));
            let first = self.entries[0].clone();
            let deep = self.inner.first().and_then(|l| l.first()).cloned().unwrap();
            let seen = self.entries.iter().cloned().filter(|e| e.path.ends_with("0")).count();
            if i % 8 == 0 { let old = self.entries.remove(0); let same = self.entries[0].clone(); self.entries.insert(0, old); out.push(same.name); }
            out.push(format!("{} {} {} {seen}", first.name, first.path.display(), deep.path.display()));
        }
        out
    }
}
/// `collect` gets the type from whoever asked for the closure. And a `static` of its own.
pub fn table() -> &'static HashMap<&'static str, u32> {
    static TABLE: std::sync::OnceLock<HashMap<&str, u32>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| { [("one", 1), ("two", 2), ("one", 3)].iter().map(|(k, v)| (*k, *v)).collect() })
}
pub fn asked() -> u32 { table()["one"] * 10 + table()["two"] }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_grow() {
        let mut l = Log { entries: vec![entry(0)], inner: vec![vec![entry(0)]] };
        let got = l.grow(40);
        let mut want = vec![];
        for i in 0..40 { if i % 8 == 0 { want.push("entry number 1".to_string()); } want.push("entry number 0 /a/long/path/0 /a/long/path/0 1".to_string()); }
        assert_eq!(got, want);
        assert_eq!(l.entries, (0..41).map(entry).collect::<Vec<_>>());
    }
    #[test] fn t_asked() { assert_eq!(asked(), 32); }
    #[test]
    fn a_parser_that_changes_itself() {
        let text = String::from("a b a c");
        let mut p = Parser::new(&text);
        assert_eq!(p.read(), 4);
        assert_eq!(p.count("a"), 2);
        assert_eq!(p.advance().unwrap().text, "a");
        assert_eq!(p.advance(), Some(Token { text: "b", at: 1 }));
        assert_eq!(p.take_last().unwrap().at, 1);
        assert!(p.take_last().is_none());
        p.rename("a", "z");
        assert_eq!(p.words(), ["z", "b", "z", "c"]);
        assert_eq!(p.drop_first().text, "z");
        assert_eq!(p.words(), ["b", "z"]);
        assert_eq!(p.next, 2);
    }
    #[test]
    fn values_that_can_only_move() {
        let mut q = Queue::default();
        assert_eq!((q.add("x"), q.add("y")), (1, 2));
        assert!(q.step()); assert!(q.step()); assert!(!q.step());
        let done = q.flush();
        assert_eq!(done.iter().map(|j| j.name.as_str()).collect::<Vec<_>>(), ["x", "y"]);
        assert_eq!(done[1].steps, ["start", "end"]);
        assert!(q.done.is_empty() && q.current.is_none());
    }
    #[test] fn through_mut_parameters() { let (mut n, mut l) = (4, vec![1, 2]); bump(&mut n, &mut l); assert_eq!((n, l), (5, vec![7, 2, 5])); }
    #[test] fn calls_happen_once() { let mut s = Source::default(); assert_eq!(s.both(), (1, 2)); assert_eq!(s.asked, 2); }
    #[test] fn a_map_behind_a_lock() { let o = Once::default(); let a = ["1".to_string()]; assert_eq!([o.first("r", &a), o.first("r", &a), o.first("r", &[]), o.first("s", &a), o.first("r", &a)], [true, false, true, true, false]); }
    #[test] fn locks_end_in_time() { let c = Counter::new(); assert_eq!(c.hit("a"), 14); assert_eq!(c.hit("b"), 27); }
    #[test] fn t_shelf() { assert_eq!(shelf(), "3 b [1, 7] 2 c3 1"); }
}
