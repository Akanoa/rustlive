//! Functions that use the macros of the project.
use std::collections::BTreeMap;
use std::fmt::Write;

macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Err(e.into()) } }; }
macro_rules! some { ($e:expr $(, $or:expr)?) => { match $e { Some(v) => v, None => return some!(@ $($or)?) } }; (@) => { None }; (@ $or:expr) => { $or }; }
macro_rules! tree { () => { BTreeMap::new() }; ($($k:expr => $v:expr),+ $(,)?) => {{ let mut m = tree!(); $(m.insert($k.into(), $v);)+ m }}; }
macro_rules! count { () => { 0usize }; ($h:tt $($t:tt)*) => { 1 + count!($($t)*) }; }
macro_rules! largest { ($x:expr) => { $x }; ($x:expr, $($y:expr),+) => {{ let a = $x; let b = largest!($($y),+); if a > b { a } else { b } }}; }
macro_rules! vowel { () => { 'a' | 'e' | 'i' | 'o' | 'u' }; }
macro_rules! expect {
    ($p:expr, $want:pat $(if $g:expr)? => $got:expr, $what:literal) => {
        match $p.next() {
            Some($want) $(if $g)? => $got,
            Some(other) => return Err(format!("{} instead of {}", other, $what)),
            None => return Err(concat!("no ", $what).to_string()),
        }
    };
}
/// Adds to a text, with a name of its own.
macro_rules! say { ($to:expr, $($x:tt)*) => { let n = $to.len(); write!($to, $($x)*).unwrap(); $to.push_str(&format!("[{n}..{}]", $to.len())); }; }
macro_rules! make { ($t:ident { $($f:ident $(: $v:expr)?),* }) => { $t { $($f $(: $v)?),* } }; }
macro_rules! limited { ($n:ident, $max:expr, $b:block) => { loop { if $n >= $max { break; } $b $n += 1; } }; }

#[derive(Debug, PartialEq, Clone)]
pub struct Item { pub name: String, pub n: u32 }

pub fn sum(l: &[&str]) -> Result<u32, String> { let mut v = 0; for e in l { v += ok!(e.parse::<u32>().map_err(|x| format!("{e}: {x}"))); } let e = ok!(Ok::<u32, String>(v + 1)); Ok(e) }
pub fn second(l: &[u32], i: usize) -> Option<u32> { let v = some!(l.get(i)); let at = some!(l.get(*v as usize), Some(99)); Some(*at) }
pub fn words(t: &str) -> BTreeMap<String, usize> { let m = 2; let mut l: BTreeMap<String, usize> = tree! { "m" => m, "all" => t.len(), }; for w in t.split(' ') { *l.entry(w.to_string()).or_insert(0) += count!(a (b c) [d]) * m; } l }
pub fn top(a: i32, b: i32) -> (i32, String) { (largest!(b, a, a * b, 3), format!("{}-{}", largest!(a, b), vec![largest!(1, a), largest!(b)].len())) }
pub fn vowels(t: &str) -> usize { t.chars().filter(|c| matches!(c, vowel!())).count() + t.chars().map(|c| match c { vowel!() => 10, _ => 0 }).sum::<usize>() }
pub fn pair(t: &str) -> Result<(u32, char), String> {
    let mut p = t.chars();
    let a = expect!(p, c if c.is_ascii_digit() => c.to_digit(10).unwrap(),
        "a number");
    let other = expect!(p, c @ ('x' | 'y') => c, "x or y");
    Ok((a, other))
}
pub fn told(n: usize) -> String { let mut out = String::new(); say!(out, "{:>3}|", n); let m = n + 1; say!(out, "{m} {n}"); if n > 5 { say!(out, "!"); } out }
pub fn made(name: &str, n: u32) -> Vec<Item> { let name = name.to_string(); vec![make!(Item { n, name: name.to_uppercase() }), make!(Item { name, n: n + 1 })] }
pub fn squares(max: u32) -> Vec<u32> { let (mut i, mut l) = (0, vec![]); limited!(i, max * 2, { if i % 2 == 1 { i += 1; continue; } l.push(i * i); }); l }
/// One that knows variables of the function around it, though there is another one of that name closer by.
pub fn balance(l: &[i32]) -> Result<i32, (i32, usize)> {
    let mut left = 100; let mut steps = 0;
    macro_rules! take { ($n:expr) => {{ steps += 1; left -= $n; if left < 0 { return Err((left, steps)); } }}; }
    for n in l { if *n > 50 { take!(*n); } take!(1); if *n < 0 { let left = 5; take!(left); } }
    Ok(left)
}
pub fn first_of<T: Clone + std::fmt::Debug, E: From<String>>(l: &[T], n: usize) -> Result<Vec<T>, E> { let mut out = vec![]; for i in 0..n { out.push(ok!(l.get(i).cloned().ok_or(format!("only {:?}", l)))); } Ok(out) }
pub struct Table(BTreeMap<String, Vec<Item>>);
impl Table {
    pub fn add(&mut self, key: &str, name: &str) -> Result<&mut Self, std::fmt::Error> { let l = self.0.entry(key.into()).or_default(); let mut s = String::new(); ok!(write!(s, "{key}/{name}")); l.push(make!(Item { name: s, n: l.len() as u32 })); Ok(self) }
    pub fn find(&self, key: &str) -> Option<&Item> { let l = some!(self.0.get(key)); some!(l.iter().max_by_key(|i| i.n), l.first()).into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_sum() { assert_eq!((sum(&["1", "20"]), sum(&["1", "x"])), (Ok(22), Err("x: invalid digit found in string".into()))); }
    #[test] fn t_second() { assert_eq!((second(&[1, 7], 0), second(&[1, 7], 1), second(&[1, 7], 2)), (Some(7), Some(99), None)); }
    #[test] fn t_words() { assert_eq!(words("m be be").into_iter().collect::<Vec<_>>(), [("all".to_string(), 7), ("be".into(), 12), ("m".into(), 8)]); }
    #[test] fn t_top() { assert_eq!((top(2, 5), top(-2, 5)), ((10, "5-2".into()), (5, "5-2".into()))); }
    #[test] fn t_vowels() { assert_eq!(vowels("a queue"), 5 + 50); }
    #[test] fn t_pair() { assert_eq!((pair("7y"), pair("x"), pair("7z"), pair("7")), (Ok((7, 'y')), Err("x instead of a number".into()), Err("z instead of x or y".into()), Err("no x or y".into()))); }
    #[test] fn t_told() { assert_eq!((told(7), told(1)), ("  7|[0..4]8 7[10..13]![21..22]".into(), "  1|[0..4]2 1[10..13]".into())); }
    #[test] fn t_made() { assert_eq!(made("ab", 1), [Item { name: "AB".into(), n: 1 }, Item { name: "ab".into(), n: 2 }]); }
    #[test] fn t_squares() { assert_eq!(squares(3), [0, 4, 16]); }
    #[test] fn t_balance() { assert_eq!((balance(&[1, 60, 2]), balance(&[-1, 60]), balance(&[60, 60])), (Ok(37), Ok(33), Err((-21, 3)))); }
    #[test] fn t_first_of() { assert_eq!((first_of::<_, String>(&['a', 'b'], 1), first_of::<_, String>(&[1u8], 2)), (Ok(vec!['a']), Err("only [1]".into()))); }
    #[test] fn t_table() { let mut t = Table(BTreeMap::new()); t.add("k", "a").unwrap().add("k", "b").unwrap(); assert_eq!((t.find("k"), t.find("j")), (Some(&Item { name: "k/b".into(), n: 1 }), None)); }
}
