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
    #[test] fn tokens() { assert_eq!(token(3, 5), "vrpbh7"); }
    #[test] fn inner_attributes() { assert_eq!(old_style("abc"), 4); }
}
