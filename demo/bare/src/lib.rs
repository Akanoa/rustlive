//! A library that does without `std`, like many small ones.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod parse;
mod tree;

pub use crate::parse::*;
pub use crate::tree::{Kind, Store, Tree};
use alloc::collections::BTreeMap as Map;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Another `Result` than the one in `parse`, which is private.
pub struct Shown<'a>(pub &'a [u32]);
impl fmt::Debug for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> core::result::Result<(), fmt::Error> {
        fn one(n: &u32, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> { write!(f, "<{n}>") }
        for n in self.0 { one(n, f)?; }
        Ok(())
    }
}
/// `String::from`, by the name that `alloc` gives it.
pub fn owned(s: &str, not: &str) -> core::result::Result<bool, String> { let got = match s.find('=') { Some(i) => &s[..i], None => return Ok(false) }; if got != not { return Err(String::from(got)); } Ok(true) }
/// How often each word is there.
pub fn count(s: &str) -> Map<&str, usize> { let mut m = Map::new(); for w in s.split_whitespace() { *m.entry(w).or_insert(0) += 1; } m }
/// The words that are there more than once.
pub fn often(m: &Map<&str, usize>) -> Vec<String> { m.iter().filter(|x| *x.1 > 1).map(|x| x.0.to_string()).collect() }
/// All letters of a few ranges.
pub fn letters(l: &[(char, char)]) -> String { let mut s = String::new(); for r in l { for c in r.0..=r.1 { s.push(c); } } for c in 'x'..'z' { s.push(c); } s }

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    #[test] fn shown() { assert_eq!(format!("{:?}", Shown(&[1, 2])), "<1><2>"); }
    #[test] fn owned_by_name() { assert_eq!(owned("a=1", "a"), Ok(true)); assert_eq!(owned("b=1", "a"), Err("b".into())); assert_eq!(owned("b", "a"), Ok(false)); }
    #[test] fn counted() { let m = count("a b a c c"); assert_eq!(m.len(), 3); assert_eq!(often(&m), ["a", "c"]); }
    #[test] fn ranges() { assert_eq!(letters(&[('a', 'c'), ('d', 'd')]), "abcdxy"); }
}
