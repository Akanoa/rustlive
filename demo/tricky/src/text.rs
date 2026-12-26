//! What a function prints is part of what it does.
use std::str::Chars;

pub fn old_style(a: &str) -> usize { // the check has to come after these
    //! Counts.
    #![allow(deprecated)]
    a.len() + 1
}
pub fn greet(names: &[&str]) { print!("hello"); for n in names { print!(" {n}"); } println!(); println!("done"); }

/// An iterator of `std` in one of our structs.
pub struct Scanner<'src> { chars: Chars<'src>, next: Option<char>, line: usize }
impl<'src> Scanner<'src> {
    pub fn new(src: &'src str) -> Self { let mut chars = src.chars(); let next = chars.next(); Self { chars, next, line: 1 } }
    pub fn advance(&mut self) -> Option<char> { let c = self.next?; if c == '\n' { self.line += 1; } self.next = self.chars.next(); Some(c) }
    pub fn rest(&self) -> &'src str { self.chars.as_str() }
}

/// An iterator from the standard library around a closure that changes something.
pub fn token(seed: u32, n: usize) -> String {
    let mut at = seed;
    let t: String = std::iter::repeat_with(|| { at = at * 7 % 26; b'a' + at as u8 }).map(char::from).take(n).collect();
    format!("{t}{at}")
}
/// Lazy iterators that outlive the function they come from.
pub struct Shelf { pub names: Vec<String>, pub mark: String }
impl Shelf {
    pub fn marked(&self) -> impl Iterator<Item = &String> + '_ { self.names.iter().filter(|n| n.starts_with(&self.mark)) }
    pub fn boxed<'a>(&'a self, more: &'a str) -> Box<dyn Iterator<Item = String> + 'a> { Box::new(self.marked().map(move |n| format!("{n}{more}{}", self.mark))) }
}
fn above(min: u32) -> impl Iterator<Item = u32> { let step = min / 2; (1..).map(move |n| n * step).skip_while(move |n| *n < min) }
pub fn lazy() -> String {
    let s = Shelf { names: ["ab", "b", "ac", "ad"].map(String::from).to_vec(), mark: "a".into() };
    let mut out: Vec<String> = s.marked().skip(1).cloned().collect();
    for n in s.boxed("!") { if n.contains('d') { break; } out.push(n); }
    let (a, mut b) = (s.marked().count(), above(10));
    format!("{} {a} {:?} {:?} {:?}", out.join(","), b.next(), b.next(), above(4).take(3).collect::<Vec<_>>())
}
/// Text that may be borrowed, and may not.
fn tidy(s: &str) -> std::borrow::Cow<'_, str> { if s.contains('\t') { s.replace('\t', " ").into() } else { s.into() } }
pub fn cows() -> String {
    let mut out = String::new();
    for s in ["a b\nc", "a\tb\n\nc"] { let t = tidy(s); let first = t.lines().next().unwrap_or(""); out += &format!("{} {} {:?} {} {};", t.lines().count(), t.len(), first.split(' ').collect::<Vec<_>>(), t.starts_with("a b"), Some(&t).filter(|t| t.trim().ends_with('c')).is_some()); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanning() {
        let mut s = Scanner::new("a\nbc");
        assert_eq!([s.advance(), s.advance(), s.advance()], [Some('a'), Some('\n'), Some('b')]);
        assert_eq!((s.line, s.rest()), (2, ""));
        assert_eq!((s.advance(), s.advance()), (Some('c'), None));
    }
    /// `check.sh` looks for this in the output.
    #[test] fn printing() { greet(&["a", "b"]); }
    #[test] fn lazily() { assert_eq!(lazy(), "ac,ad,ab!a,ac!a 3 Some(10) Some(15) [4, 6, 8]"); }
    #[test] fn t_cows() { assert_eq!(cows(), "2 5 [\"a\", \"b\"] true true;3 6 [\"a\", \"b\"] true true;"); }
    #[test] fn tokens() { assert_eq!(token(3, 5), "vrpbh7"); }
    #[test] fn inner_attributes() { assert_eq!(old_style("abc"), 4); }
}
