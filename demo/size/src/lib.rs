//! Each of these does next to nothing, however long the text or list is that it gets.
//! `main.rs` measures whether that is still true when it is interpreted.
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq)]
pub struct Own { pub n: i64, pub s: String }
pub struct Src<'a> { pub src: &'a str, pub at: usize }
pub struct Text { pub buf: String, pub n: usize }
pub struct Nums { pub v: Vec<u32>, pub n: usize }
pub struct Owns { pub v: Vec<Own>, pub n: usize }
pub struct Maps { pub h: HashMap<String, u32>, pub b: BTreeMap<u32, Own>, pub n: usize }
/// Never edited: what an interpreted function calls.
pub mod outside { pub fn len(s: &str) -> usize { s.len() } pub fn sum(l: &[u32]) -> u32 { l[0] + l[l.len() - 1] } pub fn owns(l: &[super::Own]) -> i64 { l[l.len() - 1].n } }

// ---- texts ----
pub fn text_len(s: &str) -> usize { s.len() }
pub fn text_byte(s: &str, i: usize) -> u8 { s.as_bytes()[i] }
pub fn text_part(s: &str, i: usize) -> bool { &s[i..i + 2] == "ab" }
pub fn text_rest(s: &str, i: usize) -> Option<char> { s[i..].chars().next() }
pub fn text_starts(s: &str, i: usize) -> bool { s[i..].starts_with("abc") }
pub fn text_pass(s: &str) -> usize { outside::len(s) }
pub fn text_find(s: &str, i: usize) -> Option<usize> { s[i..].find('d') }
pub fn text_split(s: &str, i: usize) -> Option<&str> { s[i..].split(|c| c == 'c').next() }
pub fn string_len(s: &String) -> usize { s.len() }
impl Src<'_> {
    pub fn peek(&self) -> Option<char> { self.src[self.at..].chars().next() }
    pub fn next(&mut self) -> Option<char> { let c = self.src[self.at..].chars().next()?; self.at = (self.at + c.len_utf8()) % (self.src.len() - 8); Some(c) }
    pub fn bump(&mut self) -> usize { self.at = (self.at + 1) % 5; self.at }
}
impl Text {
    pub fn count(&mut self) -> usize { self.n += 1; self.n }
    pub fn push(&mut self, c: char) -> usize { self.buf.push(c); self.buf.len() }
    pub fn last(&self) -> bool { self.buf.ends_with('x') }
    pub fn both(&mut self, s: &str) -> usize { self.buf.push_str(s); let n = self.buf.len(); self.buf.truncate(n - s.len()); n }
}
// ---- lists ----
pub fn list_get(l: &[u32], i: usize) -> u32 { l[i] }
pub fn list_set(l: &mut [u32], i: usize) -> u32 { l[i] += 1; l[i] }
pub fn list_pass(l: &[u32]) -> u32 { outside::sum(l) }
pub fn owns_get(l: &[Own], i: usize) -> i64 { l[i].n }
pub fn owns_pass(l: &[Own]) -> i64 { outside::owns(l) }
impl Nums {
    pub fn count(&mut self) -> usize { self.n += 1; self.n }
    pub fn get(&self, i: usize) -> u32 { self.v[i] }
    pub fn set(&mut self, i: usize) { self.v[i] += 1; }
    pub fn push(&mut self) -> usize { self.v.push(1); self.v.pop(); self.v.len() }
}
impl Owns {
    pub fn count(&mut self) -> usize { self.n += 1; self.n }
    pub fn get(&self, i: usize) -> i64 { self.v[i].n }
    pub fn set(&mut self, i: usize) { self.v[i].n += 1; }
    pub fn push(&mut self) -> usize { self.v.push(Own { n: 1, s: String::new() }); self.v.pop(); self.v.len() }
}
// ---- maps ----
impl Maps {
    pub fn count(&mut self) -> usize { self.n += 1; self.n }
    pub fn get(&self, k: &str) -> Option<u32> { self.h.get(k).copied() }
    pub fn put(&mut self, k: &str) { *self.h.entry(k.to_string()).or_insert(0) += 1; }
    pub fn ord(&self, k: u32) -> Option<i64> { self.b.get(&k).map(|x| x.n) }
}
