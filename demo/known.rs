// Functions that come in as an edit, like in `fresh.rs`. Here it is about what the interpreter can know without rustc: what
// is written in there says of which type everything is. What it is sure of has to be right, and that has to be almost all.
use std::collections::*; use std::fmt::Write; use std::rc::Rc; use std::cell::RefCell; use std::sync::Arc;
#[derive(Debug, Clone, PartialEq, Default)] pub struct Pair(i32, i32);
#[derive(Debug, Clone, PartialEq)] pub struct Own { n: i32, s: String }
impl Own { pub fn new(n: i32, s: &str) -> Own { Own { n, s: s.to_string() } } }
#[derive(Debug, Clone)] pub enum Money { Int(i64), Text(String) }
impl From<i64> for Money { fn from(n: i64) -> Self { Money::Int(n) } }
impl From<&str> for Money { fn from(n: &str) -> Self { Money::Text(n.to_string()) } }
#[derive(Debug)] pub enum Bad { Num(std::num::ParseIntError), No }
impl From<std::num::ParseIntError> for Bad { fn from(e: std::num::ParseIntError) -> Self { Bad::Num(e) } }
#[derive(Debug, Clone, Default)] pub struct Conf { name: String, size: usize, tags: Vec<String>, at: Option<(i32, i32)> }
fn used() -> String { let e: Arc<i32> = Arc::new(3); let g: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec![4i32])); g.borrow_mut().push(1); println!("{}", g.borrow().len()); let _ = e; let q: Arc<Vec<i32>> = Arc::new(vec![1i32]); println!("{}", q.len()); let a = Rc::new(Own::new(1, "a")); let b = Arc::new(Own::new(1, "a")); let c = RefCell::new(3); let d = Rc::new(RefCell::new(vec![1, 2])); let m: Money = 3i64.into(); let k: Money = "x".into(); format!("{a:?}{b:?}{c:?}{d:?}{m:?}{k:?}{:?}", "1".parse::<i32>()) }
pub fn shadow(_n: i32) -> usize { let a = [Pair(3, 1), Pair(1, 2)]; a.iter().filter(|x| { let x = *x; x.0 > 1 }).count() }
pub fn told(_n: i32) -> String { let l = vec!["b", "a"]; let mut v = l.iter().map(|s| s.to_uppercase()).collect::<Vec<_>>(); v.sort(); v.join("+") + "." }
pub fn told_map(_n: i32) -> usize { let m = vec![("a", 1), ("b", 2)].into_iter().collect::<HashMap<_, _>>(); let mut n = 0; for (k, v) in &m { n += k.len() * *v; } n }
pub fn told_res(_n: i32) -> Result<i32, Bad> { let v = "1 2 3".split(' ').map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>()?; let mut t = 0; for x in &v { t += *x; } Ok(t) }
pub fn mutmap(_n: i32) -> String { let mut a: BTreeMap<u8, i32> = BTreeMap::new(); a.insert(3, 4); if let Some(n) = a.get_mut(&3) { *n *= 2; } format!("{a:?}") }
pub fn rc(_n: i32) -> i32 { let a = Rc::new(Own::new(7, "b")); let b = a.clone(); b.n + a.n }
pub fn cells(_n: i32) -> usize { let a = Rc::new(RefCell::new(vec![1, 2])); a.borrow_mut().push(4); let n = a.borrow().len(); n + 1 }
pub fn own_into(_n: i32) -> String { let a: Money = 5i64.into(); let b = Money::from("y"); match (a, b) { (Money::Int(n), Money::Text(s)) => format!("{}{}", n + 1, s), _ => String::new() } }
pub fn rest(_n: i32) -> String { let c = Conf { name: "a".into(), size: 3, ..Default::default() }; format!("{} {} {:?}", c.name, c.size + 1, c.tags) }
pub fn rest_own(_n: i32) -> String { let c = Conf { size: 3, ..Conf::default() }; let d: Conf = Default::default(); format!("{} {} {:?}", c.name.len(), c.size + d.size, d.at) }
pub fn try_it(_n: i32) -> Result<i32, Bad> { let a: i32 = "12".parse()?; let b = "3".parse::<i32>()?; if a + b > 100 { return Err(Bad::No); } Ok(a * b) }
pub fn text(_n: i32) -> String { let s = "k=v;a=b"; let mut o = String::new(); for p in s.split(';') { if let Some((k, v)) = p.split_once('=') { o.push_str(v); o += k; if k.len() + v.len() == 2 { o.push('!'); } } } o }
pub fn words(_n: i32) -> Vec<(String, usize)> { let mut m: BTreeMap<String, usize> = BTreeMap::new(); for w in "a b a".split_whitespace() { *m.entry(w.to_string()).or_insert(0) += 1; } let mut l: Vec<_> = m.into_iter().collect(); l.sort_by(|a, b| b.1.cmp(&a.1)); l }
pub fn chained(_n: i32) -> i32 { let l = vec![Own::new(3, "c"), Own::new(4, "d")]; l.iter().filter(|o| o.n > 3).map(|o| o.n * 2).max().unwrap_or(0) + l.iter().map(|o| o.n).sum::<i32>() + l.iter().fold(0, |a, o| a + o.n) }
pub fn grouped(_n: i32) -> String { let l = [1, 2, 3, 4]; let (a, b): (Vec<i32>, Vec<i32>) = l.iter().partition(|x| **x > 2); let w: Vec<i32> = l.windows(2).map(|w| w[0] * w[1]).collect(); format!("{} {} {}", a.len() + 1, b[0] + 1, w.iter().max().unwrap() + 1) }
pub fn matched(_n: i32) -> i32 { let o: Option<Own> = Some(Own::new(2, "q")); let n = match &o { Some(Own { n, s }) if s.len() == 1 => *n + 1, Some(x) => x.n, None => 0 }; let Some(Own { n: k, .. }) = o else { return 0 }; n * k }
pub fn later(_n: i32) -> String { let mut out = Vec::new(); for w in "b a".split(' ') { out.push(w.to_uppercase()); } out.sort(); let k = out.iter().map(|s| s.len()).sum::<usize>() + 1; format!("{} {}", out.join("-"), k) }
pub fn later_map(_n: i32) -> usize { let mut m = HashMap::new(); for (i, w) in ["x", "y", "x"].iter().enumerate() { m.entry(*w).or_insert_with(Vec::new).push(i); } let mut t = 0; for (k, v) in &m { t += k.len() * v.len() + v[0]; } t }
pub fn later_ret(n: i32) -> Vec<Own> { let mut out = Vec::new(); let mut n = n; while n < 4 { out.push(Own::new(n, "k")); n += 1; } if let Some(x) = out.last_mut() { x.n += 10; } out.retain(|o| o.n != 2); out }
pub fn later_opt(_n: i32) -> i32 { let mut best = None; for o in [Own::new(1, "a"), Own::new(5, "b")] { let better = match &best { Some(b) => { let b: &Own = b; o.n > b.n } None => true }; if better { best = Some(o); } } best.map(|b| b.n + 1).unwrap_or(0) }
pub fn part(_n: i32) -> usize { let v = vec![1, 2, 3, 4]; let r = 1..3; let p = &v[r.clone()]; p.len() + r.end - r.start + v[r.start] }
pub fn grid(_n: i32) -> i32 { let mut g = [[0i32; 3]; 2]; g[1][2] = 5; let mut b = [0u16; 4]; b[1] += 7; g.iter().map(|r| r.iter().sum::<i32>()).sum::<i32>() + b[1] as i32 }
pub struct Show(i32); impl std::fmt::Display for Show { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { show_it(self.0, f) } }
pub fn show_it(n: i32, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<{n}")?; f.write_str("-")?; for i in 0..n { if i > 0 { f.write_char('.')?; } write!(f, "{}", i * 2)?; } writeln!(f, ">") }
fn shown(_n: i32) -> String { Show(3).to_string() }
pub trait Sized2 { fn len(&self) -> usize; fn twice(&self) -> usize { self.len() * 2 } }
impl Sized2 for str { fn len(&self) -> usize { str_len(self) } }
impl Sized2 for Own { fn len(&self) -> usize { self.n as usize } }
pub fn str_len(s: &str) -> usize { str::len(s) + 0 }
fn lens(_n: i32) -> usize { Sized2::twice("abc") + Own::new(4, "").twice() }
pub struct Out<W> { w: W, n: usize }
impl<W: std::fmt::Write> Out<W> { fn put(&mut self, x: impl Into<i64>) -> std::fmt::Result { write!(self.w, "{};", x.into())?; self.n += 1; Ok(()) } }
pub fn puts<W: std::fmt::Write>(o: &mut Out<W>, n: i32) -> std::fmt::Result { o.put(n)?; o.put(n as i64 + 1) }
fn putting(n: i32) -> String { let mut o = Out { w: String::new(), n: 0 }; puts(&mut o, n).unwrap(); let k = o.n; format!("{} {}", o.w, k) }
pub fn arcs(_n: i32) -> i32 { let a: Arc<i32> = Arc::new(3); let b = Arc::clone(&a); *a + *b }
pub fn cells2(_n: i32) -> usize { let a: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec![1, 2])); a.borrow_mut().push(4); let n = a.borrow().len(); n + 1 }
pub fn copies(_n: i32) -> (usize, usize, usize) { let a: Arc<Vec<i32>> = Arc::new(vec![1, 2]); let mut b = (*a).clone(); b.push(3); let r: &Vec<i32> = &a; let mut c = r.clone(); c.push(4); c.push(5); (a.len(), b.len(), c.len()) }
#[derive(Debug, Clone)] pub struct Val(i64);
macro_rules! from_val { ($($t:ident)*) => { $(impl TryFrom<Val> for $t { type Error = String; fn try_from(v: Val) -> Result<Self, String> { $t::try_from(v.0).map_err(|_| "no".to_string()) } })* } }
from_val!(usize i128);
fn vals() -> String { format!("{:?} {:?} {:?}", usize::try_from(Val(3)), i128::try_from(Val(-2)), usize::try_from(5i128)) }
pub fn count(_n: i32) -> Option<usize> { let v = Val(-3); let n = i128::try_from(v.clone()).ok()?; Some(usize::try_from(n.max(0)).unwrap_or(usize::MAX)) }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)] pub enum Level { Low, Mid(u8), High }
pub fn levels(_n: i32) -> String { let mut l = vec![Level::High, Level::Mid(3), Level::Low, Level::Mid(1)]; l.sort_by(|a, b| b.cmp(a)); let top = l.iter().max(); format!("{l:?} {top:?} {:?} {}", Level::Low.partial_cmp(&Level::High), Level::Mid(2).eq(&Level::Mid(2))) }
pub struct Text { s: Vec<char>, at: usize }
impl Text { fn skip(&mut self, f: impl Fn(char) -> bool) -> usize { let n = self.at; while self.at < self.s.len() && f(self.s[self.at]) { self.at += 1; } self.at - n } }
pub fn skip_all<F: Fn(char) -> bool>(t: &mut Text, f: F) -> usize { let n = t.skip(f); n * 10 + t.at }
fn skipping(_n: i32) -> usize { let mut t = Text { s: "aab b".chars().collect(), at: 0 }; skip_all(&mut t, |c| c == 'a') + skip_all(&mut t, |c| c != ' ') }
// It may wait, but what it gives is not the length.
pub fn room(_n: i32) -> bool { let mut v: Vec<u8> = Vec::with_capacity(20); v.push(1); v.capacity() >= 20 }
fn show(n: i32, f: &dyn Fn(i32) -> String) { println!("{}", f(n)); }
macro_rules! all { ($($n:ident)*) => { fn main() { let u = used() + &vals(); println!("{}", u.len()); $( let r = std::panic::catch_unwind(|| $n(1)).map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_else(|| e.downcast_ref::<&str>().unwrap_or(&"?").to_string())); println!("{} {:?}", stringify!($n), r); )* } } }
all!(shadow told told_map told_res mutmap rc cells own_into rest rest_own try_it text words chained grouped matched later later_map later_ret later_opt part grid shown lens putting arcs cells2 copies count room levels skipping);
