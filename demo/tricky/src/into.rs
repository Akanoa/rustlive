//! What an iterator is collected into, and iterators that are used from both ends.
use std::collections::*; use std::rc::Rc; use std::borrow::Cow; use std::path::PathBuf;
pub fn a1(l: &[u8]) -> Vec<u8> { let h: BinaryHeap<u8> = l.iter().copied().collect(); h.into_sorted_vec() }
pub fn a2(l: &[u8]) -> usize { let h = l.iter().map(|x| x + 1).collect::<LinkedList<u8>>(); h.len() }
pub fn a3(l: &[u8]) -> Rc<[u8]> { l.iter().map(|x| x + 1).collect() }
pub fn a4(s: &str) -> Box<str> { s.chars().rev().collect() }
pub fn a5(s: &str) -> Cow<'static, str> { s.chars().rev().collect() }
pub fn a6(l: &[&str]) -> PathBuf { l.iter().collect() }
#[derive(Debug, PartialEq)] pub struct Own(Vec<u8>); impl FromIterator<u8> for Own { fn from_iter<I: IntoIterator<Item = u8>>(i: I) -> Self { let mut v = vec![0]; for x in i { v.push(x); } Own(v) } }
pub fn b1(l: &[u8]) -> Own { l.iter().copied().collect() }
pub fn b2(l: &[u8]) -> Own { l.iter().copied().collect::<Own>() }
pub fn b3(l: &[&str]) -> Result<Vec<u8>, String> { l.iter().map(|s| s.parse::<u8>().map_err(|e| e.to_string())).collect() }
pub fn b4(l: &[&str]) -> Option<BTreeMap<String, usize>> { l.iter().map(|s| Some((s.to_string(), s.find('a')?))).collect() }
pub fn b5(l: &[&str]) -> (Vec<usize>, HashSet<String>) { l.iter().map(|s| (s.len(), s.to_string())).unzip() }
pub fn b6(l: &[(&str, u8)]) -> usize { let m = HashMap::<&str, u8>::from_iter(l.iter().copied()); m.len() }
pub fn b8(l: &[&str]) -> String { l.iter().map(|s| s.to_string()).collect::<Vec<_>>().concat() + &l.iter().copied().collect::<String>() }
#[cfg(test)] mod tests { use super::*; #[test] fn all() { let l = [3u8, 1, 2]; assert_eq!((a1(&l), a2(&l), &*a3(&l)), (vec![1, 2, 3], 3, &[4u8, 2, 3][..])); assert_eq!((&*a4("abc"), &*a5("abc"), a6(&["a", "b"])), ("cba", "cba", PathBuf::from("a/b")));
  assert_eq!((b1(&l), b2(&l)), (Own(vec![0, 3, 1, 2]), Own(vec![0, 3, 1, 2]))); assert_eq!(b3(&["1", "2"]), Ok(vec![1, 2])); assert!(b3(&["1", "x"]).is_err()); assert_eq!(b4(&["ba", "a"]).unwrap().len(), 2); assert_eq!(b4(&["ba", "b"]), None); assert_eq!(b5(&["ba", "b"]).0, [2, 1]); assert_eq!(b6(&[("a", 1), ("a", 2)]), 1);  assert_eq!(b8(&["a", "b"]), "abab"); } }
pub fn d1(s: &str, n: usize) -> Option<char> { s.chars().filter(|c| c.is_alphabetic()).map(|c| c.to_ascii_uppercase()).nth(n) }
pub fn d2(l: &[u8]) -> (Option<&u8>, Option<usize>) { let mut it = l.iter().enumerate().filter(|x| x.0 % 2 == 0).map(|x| x.1); let a = it.nth(1); let mut n = 0; let mut k = l.iter().map(|x| { n += 1; *x as usize }); let b = k.next_back(); assert_eq!(k.nth_back(0), Some(l[l.len() - 2] as usize)); drop(k); assert_eq!(n, 2); (a, b) }
#[test] fn ends() { assert_eq!((d1("a1bc", 1), d1("a", 3)), (Some('B'), None)); assert_eq!(d2(&[5, 6, 7, 8]), (Some(&7), Some(8))); }
pub fn d3(l: &[u8]) -> (i32, Option<u8>, i32) { let mut n = 0; let mut k = l.iter().map(|x| { n += 1; *x }); let b = k.next_back(); let x = k.next(); drop(k); (n, b, x.unwrap() as i32) }
pub fn d4(l: &[u8]) -> (usize, usize) { let mut k = l.iter().map(|x| x + 1); let a = k.len(); k.next(); (a, k.len()) }
#[test] fn ends3() { assert_eq!(d3(&[5, 6, 7, 8]), (2, Some(8), 5)); assert_eq!(d4(&[1, 2, 3]), (3, 2)); }
// It keeps the list that it got, to write into it.
pub fn k1(n: u32) -> String { use std::io::Write; let mut b = [0u8; 8]; let mut c = std::io::Cursor::new(&mut b[..]); write!(c, "{n}").unwrap(); let at = c.position() as usize; String::from_utf8_lossy(&c.get_ref()[..at]).to_string() }
#[test] fn cursor() { assert_eq!(k1(42), "42"); }
