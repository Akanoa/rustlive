//! The same name for different things.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level { Low = 10, Mid, High = 30 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind { Comment, Low, Word }
#[derive(Debug, Clone, PartialEq)]
pub enum Item<'a> { Comment(&'a str), Word { text: &'a str } }

impl Level {
    // Its own `default`, and the one of the trait: `Level::default()` is this one.
    pub const fn default() -> Self { Self::Mid }
}
impl Default for Level { fn default() -> Self { Self::default() } }

pub fn number(l: Level) -> i32 { l as i32 }
pub fn usual() -> Level { Level::default() }
pub fn kind_of(s: &str) -> Kind { use Kind::*; if s.starts_with('#') { Comment } else if s == "low" { Low } else { Word } }
pub fn text<'a>(i: &Item<'a>) -> &'a str { use Item::*; match i { Comment(t) => t, Word { text } => text } }
pub fn parse(s: &str) -> Item<'_> { match kind_of(s) { Kind::Comment => Item::Comment(&s[1..]), _ => Item::Word { text: s } } }

pub fn pick(n: i32) -> String { format!("outer {n}") }
pub mod inner {
    // Not itself: the one at the top of the crate.
    pub fn pick(n: i32) -> String { format!("inner, {}", crate::pick(n + 1)) }
}

/// `into` gives what the receiver wants, and nothing here says what `l` holds.
pub fn turned(s: &str) -> (Vec<String>, std::path::PathBuf, std::ffi::OsString) {
    let mut l = Vec::new();
    let s = s.to_string();
    l.push(s.clone().into());
    let p: std::path::PathBuf = s.clone().into();
    let o: std::ffi::OsString = s.into();
    (l, p, o)
}
pub fn has(l: &[String], s: &str) -> bool { l.iter().any(|x| x == s) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_values() { assert_eq!([number(Level::Low), number(Level::Mid), number(Level::High)], [10, 11, 30]); }
    #[test] fn own_default_wins() { assert_eq!(usual(), Level::Mid); }
    #[test] fn variants_of_the_right_enum() { assert_eq!((kind_of("# x"), kind_of("low"), kind_of("x")), (Kind::Comment, Kind::Low, Kind::Word)); }
    #[test] fn borrowed_results() { assert_eq!((text(&parse("#hi")), text(&parse("word"))), ("hi", "word")); }
    #[test] fn paths_from_the_top() { assert_eq!(inner::pick(1), "inner, outer 2"); }
    #[test] fn into_what_is_wanted() { let (l, p, o) = turned("a"); assert!(has(&l, "a")); assert_eq!((l[0].as_str(), p.to_str(), o.to_str()), ("a", Some("a"), Some("a"))); }
}
