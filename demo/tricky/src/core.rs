//! A module that is called like the library: what rustc prints as `core::..` may be either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word<'a> { pub text: &'a str, pub gap: &'a str }
pub trait Wide { fn width(&self) -> f64; }
impl Wide for Word<'_> { fn width(&self) -> f64 { self.text.len() as f64 } }
impl std::ops::Deref for Word<'_> { type Target = str; fn deref(&self) -> &Self::Target { self.text } }
pub fn words<'a>(line: &'a str) -> Box<dyn Iterator<Item = Word<'a>> + 'a> { Box::new(line.split(' ').map(|w| { let (text, gap) = w.split_at(w.len().min(3)); Word { text, gap } })) }
pub fn wide<W: Wide>(l: &[W]) -> f64 { let mut n = 0.0; for w in l { let x = w.width(); if x.is_finite() && !x.is_infinite() { n += x; } } n }
pub fn count(text: &str) -> (usize, f64, String) {
    let mut out = String::new();
    for (i, line) in text.split_terminator('\n').enumerate() { let l = words(line).collect::<Vec<_>>(); if i > 0 { out.push('/'); } out.push_str(&l.iter().map(|w| w.trim_start()).collect::<Vec<_>>().concat()); }
    (out.match_indices('/').count(), wide(&words(text).collect::<Vec<_>>()), out)
}
#[cfg(test)]
mod tests { use super::*; #[test] fn both_are_core() { assert_eq!(count("one three\nx y\n"), (1, 8.0, "onethr/xy".into())); assert_eq!(words("abcd").next(), Some(Word { text: "abc", gap: "d" })); } }
