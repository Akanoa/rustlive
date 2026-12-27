//! What code that it had never seen brought up.
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Repr { pub detail: Option<Cow<'static, str>>, pub source: Option<Arc<dyn std::error::Error + Send + Sync>>, pub line: usize }
pub struct Error { repr: Box<Repr> }
impl Error {
    pub fn new() -> Error { Error { repr: Box::new(Repr { detail: None, source: None, line: 0 }) } }
    pub fn set_detail<D: Into<Cow<'static, str>>>(&mut self, d: D) { self.repr.detail = Some(d.into()); }
    pub fn set_line(&mut self, n: usize) { self.repr.line = n; }
    pub fn set_text(&mut self, d: &'static str) { self.repr.detail = Some(Cow::Borrowed(d)); }
    pub fn set_owned(&mut self, d: String) { self.repr.detail = Some(d.into()); }
    pub fn set_any<D: Into<Cow<'static, str>>>(&mut self, d: D, n: usize) { let c: Cow<'static, str> = d.into(); self.repr.line = c.len() + n; }
    pub fn detail(&self) -> Option<&str> { self.repr.detail.as_deref() }
    pub fn with_source<E: std::error::Error + Send + Sync + 'static>(mut self, e: E) -> Self { self.repr.source = Some(Arc::new(e)); self }
    pub fn with_line(mut self, n: usize) -> Self { self.repr.line = n; self }
}
impl fmt::Debug for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct("Error").field("line", &self.repr.line).finish() } }
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "error in {}", self.repr.line) } }
impl std::error::Error for Error { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { self.repr.source.as_ref().map(|err| err.as_ref() as _) } }

pub type Escape = dyn Fn(&str) -> usize + Send + Sync;
fn plain_len(s: &str) -> usize { s.len() }
pub fn default_escape() -> Arc<Escape> {
    static E: OnceLock<Arc<Escape>> = OnceLock::new();
    E.get_or_init(|| Arc::new(plain_len)).clone()
}
pub fn boxed_len() -> Box<dyn Fn(&str) -> usize> { Box::new(plain_len) }

pub fn exp(v: f64, n: usize) -> (String, i32) {
    let s = format!("{:.1$e}", v.abs(), n);
    let (m, e) = s.split_once('e').expect("e");
    let digits = m.bytes().filter(u8::is_ascii_digit).collect::<Vec<_>>();
    (String::from_utf8(digits).unwrap(), e.parse::<i32>().expect("int"))
}
pub fn exps(v: f64) -> String { format!("{v:e} {v:E} {:.3e} {:12e}|{:<12.1e}|{:e}", v, v, v, 1500u32) }

pub fn back(start: Option<i64>, stop: Option<i64>, step: u64, end: usize) -> impl Iterator<Item = usize> {
    let end = end as i64;
    let clamp = |i: i64| if i < 0 { (end + i).max(-1) } else { i.min(end - 1) };
    let start = start.map_or(end - 1, clamp);
    let stop = stop.map_or(-1, clamp);
    let length = if start > stop { ((start - stop - 1) as u64 / step + 1) as usize } else { 0 };
    (0..length).map(move |i| (start as u64 - i as u64 * step) as usize)
}

#[derive(Copy)]
#[repr(packed)]
pub struct Packed<T: Copy>(pub T);
impl<T: Copy> Clone for Packed<T> { fn clone(&self) -> Self { *self } }
pub enum Num { Small(i64), Big(Packed<u128>) }
impl Num { pub fn show(&self) -> String { match *self { Num::Small(n) => n.to_string(), Num::Big(n) => { let x = n.0; format!("big {x}") } } } pub fn big(&self) -> bool { matches!(self, Num::Big(_)) } }
impl Clone for Num { fn clone(&self) -> Self { match self { Num::Small(n) => Num::Small(*n), Num::Big(n) => Num::Big(n.clone()) } } }

pub fn whole(n: u128, neg: bool) -> String { format!("{}{n}", if neg { "-" } else { "" }) }
pub fn of_bool(b: bool) -> String { whole(b as u128, false) }
pub fn of_small(n: i64) -> String { whole(n.unsigned_abs() as u128, n < 0) }

pub fn address(e: &Error) -> usize { e as *const Error as usize }
pub fn cut(full: &str) -> usize { let r = full.trim_start(); r.as_ptr() as usize - full.as_ptr() as usize }

pub struct Out<'a> { w: *mut (dyn fmt::Write + 'a), target: *mut (dyn fmt::Write + 'a), stack: Vec<Option<String>> }
pub struct Null;
impl Null { pub fn get_mut() -> &'static mut Null { Box::leak(Box::new(Null)) } }
impl fmt::Write for Null { fn write_str(&mut self, _: &str) -> fmt::Result { Ok(()) } }
impl<'a> Out<'a> {
    pub fn new(w: &'a mut (dyn fmt::Write + 'a)) -> Self { Out { w, target: w, stack: Vec::new() } }
    pub fn null() -> Self { Out { w: Null::get_mut(), target: Null::get_mut(), stack: vec![None] } }
    pub fn capture(&mut self, keep: bool) { self.stack.push(if keep { Some(String::new()) } else { None }); self.retarget(); }
    pub fn end(&mut self) -> Option<String> { let r = self.stack.pop().unwrap(); self.retarget(); r }
    fn retarget(&mut self) { self.target = match self.stack.last_mut() { Some(Some(s)) => s, Some(None) => Null::get_mut(), None => self.w }; }
    fn target(&mut self) -> &mut dyn fmt::Write { unsafe { &mut *self.target } }
    pub fn depth(&self) -> usize { self.stack.len() }
}
impl fmt::Write for Out<'_> { fn write_str(&mut self, s: &str) -> fmt::Result { self.target().write_str(s) } }
pub fn put(out: &mut Out, n: usize) -> fmt::Result { use fmt::Write; write!(out, "<{n}>")?; out.write_str("!") }

pub fn finder<'x, P: AsRef<str> + 'x>(dir: P) -> impl for<'a> Fn(&'a str) -> Option<String> + Send + Sync + 'static {
    let dir = dir.as_ref().to_string();
    move |name| if name.is_empty() { None } else { Some(format!("{dir}/{name}")) }
}

pub struct Store { map: Mutex<HashMap<String, Arc<usize>>>, old: Mutex<Vec<usize>> }
impl Clone for Store { fn clone(&self) -> Store { Store { map: Mutex::new(self.map.lock().unwrap().clone()), old: Mutex::new(Vec::new()) } } }
impl Store {
    pub fn new() -> Store { Store { map: Mutex::default(), old: Mutex::new(vec![1]) } }
    pub fn put(&self, k: &str, n: usize) { self.map.lock().unwrap().insert(k.to_string(), Arc::new(n)); self.old.lock().unwrap().push(n); }
    pub fn sizes(&self) -> (usize, usize) { (self.map.lock().unwrap().len(), self.old.lock().unwrap().len()) }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Value(pub i64);
impl From<i64> for Value { fn from(n: i64) -> Value { Value(n) } }
impl From<bool> for Value { fn from(n: bool) -> Value { Value(n as i64) } }
pub trait Answer { fn answer(self) -> Result<Value, String>; }
impl<I: Into<Value>> Answer for Result<I, String> { fn answer(self) -> Result<Value, String> { self.map(Into::into) } }
pub fn all_values(l: Vec<i64>) -> Vec<Value> { l.into_iter().map(Into::into).collect() }

// What a macro makes in a corner of its own.
macro_rules! erased { ($name:ident { $($f:ident -> $r:ty),* }) => {
    pub struct $name { v: Arc<Vec<i64>> }
    const _: () = { impl $name { pub fn new(v: Vec<i64>) -> Self { $name { v: Arc::new(v) } } $(pub fn $f(&self) -> $r { self.v.$f() as $r })* pub fn item<T: From<i64>>(&self, i: usize) -> Option<T> { self.v.get(i).map(|x| T::from(*x)) } } };
} }
erased!(Object { len -> usize, is_empty -> bool });
pub fn size(o: &Object) -> usize { if o.is_empty() { 0 } else { o.len() * 2 } }
pub fn first(o: &Object) -> Option<Value> { o.item::<Value>(0) }

// It cannot be looked into, but it has methods.
pub struct Env<'s> { name: &'s str, store: Object, filters: HashMap<Cow<'s, str>, Value>, inner: Packed<u128> }
impl<'s> Env<'s> {
    pub fn new(name: &'s str) -> Env<'s> { Env { name, store: Object::new(vec![4, 5]), filters: HashMap::from([(Cow::from("a"), Value(1))]), inner: Packed(3) } }
    pub fn filter(&self, n: &str) -> Option<&Value> { self.filters.get(n) }
    pub fn name(&self) -> &str { self.name }
    pub fn inner(&self) -> u128 { self.inner.0 }
    pub fn store(&self) -> &Object { &self.store }
}
pub struct State<'e, 's> { env: &'e Env<'s>, pub n: usize }
impl<'e, 's> State<'e, 's> {
    pub fn new(env: &'e Env<'s>) -> Self { State { env, n: env.name().len() } }
    pub fn apply(&mut self, f: &str) -> Result<Value, String> { let v = self.env.filter(f).ok_or_else(|| format!("no {f} in {}", self.env.name()))?; self.n += 1; Ok(v.clone()) }
    pub fn all(&self) -> usize { size(self.env.store()) + self.env.inner() as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;
    #[test] fn details() { let mut e = Error::new(); assert_eq!(e.detail(), None); e.set_detail("x"); assert_eq!(e.detail(), Some("x")); e.set_detail(String::from("yy")); assert_eq!(e.detail(), Some("yy")); }
    #[test] fn d1() { let mut e = Error::new(); e.set_line(3); assert_eq!(e.repr.line, 3); }
    #[test] fn d2() { let mut e = Error::new(); e.set_text("b"); assert_eq!(e.detail(), Some("b")); }
    #[test] fn d3() { let mut e = Error::new(); e.set_owned("b".into()); assert_eq!(e.detail(), Some("b")); }
    #[test] fn d4() { let mut e = Error::new(); e.set_any("b", 1); assert_eq!(e.repr.line, 2); }
    #[test] fn sources() { let e = Error::new().with_line(2).with_source(Error::new().with_line(7)); assert_eq!(e.source().unwrap().to_string(), "error in 7"); assert!(e.source().unwrap().source().is_none()); assert!(e.source().unwrap().downcast_ref::<Error>().is_some()); }
    #[test] fn escapes() { assert_eq!(default_escape()("abc"), 3); assert_eq!(default_escape()("ab"), 2); assert_eq!(boxed_len()("ab"), 2); }
    #[test] fn exponents() { assert_eq!(exp(-1250.0, 5), ("125000".into(), 3)); assert_eq!(exps(1500.0), "1.5e3 1.5E3 1.500e3        1.5e3|1.5e3       |1.5e3"); }
    #[test] fn backwards() { assert_eq!(back(None, None, 2, 5).collect::<Vec<_>>(), [4, 2, 0]); assert_eq!(back(Some(-2), Some(0), 1, 5).collect::<Vec<_>>(), [3, 2, 1]); assert_eq!(back(Some(i64::MAX), Some(i64::MIN + 9), u64::MAX, 5).collect::<Vec<_>>(), [4]); }
    #[test] fn numbers() { assert_eq!(Num::Big(Packed(7)).clone().show(), "big 7"); assert_eq!(Num::Small(7).clone().show(), "7"); assert!(Num::Big(Packed(1)).big()); }
    #[test] fn wholes() { assert_eq!(of_bool(true), "1"); assert_eq!(of_small(-5), "-5"); assert_eq!(of_small(i64::MIN), "-9223372036854775808"); }
    #[test] fn addresses() { let e = Error::new(); assert_eq!(address(&e), &e as *const _ as usize); assert_eq!(cut("  a"), 2); }
    #[test] fn outs() { let mut s = String::new(); { let mut o = Out::new(&mut s); put(&mut o, 1).unwrap(); o.capture(true); put(&mut o, 2).unwrap(); assert_eq!(o.end().as_deref(), Some("<2>!")); o.capture(false); put(&mut o, 3).unwrap(); assert_eq!(o.end(), None); put(&mut o, 4).unwrap(); assert_eq!(o.depth(), 0); } assert_eq!(s, "<1>!<4>!"); let mut n = Out::null(); put(&mut n, 5).unwrap(); assert_eq!(n.depth(), 1); }
    #[test] fn finders() { let f = finder("a"); assert_eq!(f("b").as_deref(), Some("a/b")); assert_eq!(f(""), None); }
    #[test] fn stores() { let s = Store::new(); s.put("a", 1); s.put("b", 2); assert_eq!(s.sizes(), (2, 3)); let t = s.clone(); assert_eq!(t.sizes(), (2, 0)); }
    #[test] fn answers() { assert_eq!(Ok::<i64, String>(3).answer(), Ok(Value(3))); assert_eq!(Ok::<bool, String>(true).answer(), Ok(Value(1))); assert_eq!(all_values(vec![1, 2]), [Value(1), Value(2)]); }
    #[test] fn objects() { let o = Object::new(vec![1, 2, 3]); assert_eq!(size(&o), 6); assert_eq!(first(&o), Some(Value(1))); assert_eq!(size(&Object::new(vec![])), 0); }
    #[test] fn states() { let e = Env::new("env"); let mut s = State::new(&e); assert_eq!(s.n, 3); assert_eq!(s.apply("a"), Ok(Value(1))); assert_eq!(s.apply("b"), Err("no b in env".into())); assert_eq!((s.n, s.all()), (4, 7)); }
}
pub fn adder(n: usize) -> Box<dyn Fn(usize) -> usize> { Box::new(move |x| x + n) }
pub fn hexes(a: u8, b: i16, s: &str) -> String { format!("{a:02x}{b:x} {:#010b} {:#06o} {b:+} {:>5} {:<4}| {:^7}|{:.2} {:?} {:5?}|{:<8?}|{:0$}", 5, 8u32, true, 'c', s, s, s, vec![1, 2], Some("a"), 3) }
pub struct Tee { pub text: String, pub calls: usize }
impl std::io::Write for Tee { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.calls += 1; let n = b.len().min(3); self.text.push_str(std::str::from_utf8(&b[..n]).unwrap()); Ok(n) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }
pub fn tee(t: &mut Tee, n: usize) -> std::io::Result<()> { use std::io::Write; writeln!(t, "{n:04}") }
#[cfg(test)]
mod more {
    use super::*;
    #[test] fn adders() { assert_eq!(adder(2)(3), 5); }
    #[test] fn hex() { assert_eq!(hexes(10, -2, "abc"), "0afffe 0b00000101 0o0010 -2  true c   |   abc  |ab \"abc\" [    1,     2]|Some(\"a\")|    3"); }
    #[test] fn tees() { let mut t = Tee { text: String::new(), calls: 0 }; tee(&mut t, 7).unwrap(); assert_eq!(t.text, "0007\n"); }
}
pub struct Hooks { all: Vec<Box<dyn Fn(&str) -> String>>, seen: std::rc::Rc<std::cell::Cell<usize>>, last: Option<std::rc::Rc<dyn Fn(usize) -> usize>> }
impl Hooks {
    pub fn new() -> Hooks { Hooks { all: vec![], seen: Default::default(), last: None } }
    pub fn on(&mut self, tag: &str) { let tag = tag.to_string(); let seen = self.seen.clone(); self.all.push(Box::new(move |s| { seen.set(seen.get() + 1); format!("{tag}:{s}") })); }
    pub fn upper(&mut self) { self.all.push(Box::new(str::to_uppercase)); self.last = Some(std::rc::Rc::new(|n| n * 3)); }
    pub fn run(&self, s: &str) -> Vec<String> { self.all.iter().map(|f| f(s)).collect() }
    pub fn last(&self, n: usize) -> usize { self.last.as_ref().map_or(0, |f| f(n)) }
}
pub fn counter(step: usize) -> impl Fn() -> Box<dyn FnMut() -> usize> { move || { let mut n = 0; Box::new(move || { n += step; n }) } }
pub fn making(step: usize) -> Box<dyn FnMut(usize) -> usize> { let mut n = 0; Box::new(move |k| { n += step * k; n }) }
#[cfg(test)]
mod hooked {
    use super::*;
    #[test] fn hooks() { let mut h = Hooks::new(); h.on("a"); h.on("b"); assert_eq!(h.last(2), 0); h.upper(); assert_eq!(h.run("x"), ["a:x", "b:x", "X"]); assert_eq!(h.run("y").len(), 3); assert_eq!(h.seen.get(), 4); assert_eq!(h.last(5), 15); drop(h); }
    #[test] fn counters() { let c = counter(2); let (mut a, mut b) = (c(), c()); assert_eq!((a(), a(), b()), (2, 4, 2)); let mut m = making(3); assert_eq!((m(1), m(2)), (3, 9)); }
}
impl From<&str> for Value { fn from(s: &str) -> Value { Value(s.len() as i64) } }
impl From<()> for Value { fn from(_: ()) -> Value { Value(-1) } }
impl From<std::ops::Range<i64>> for Value { fn from(r: std::ops::Range<i64>) -> Value { Value(r.end - r.start) } }
impl From<Box<bool>> for Value { fn from(b: Box<bool>) -> Value { Value(*b as i64) } }
impl From<u128> for Value { fn from(b: u128) -> Value { Value(b as i64) } }
impl From<Option<i64>> for Value { fn from(b: Option<i64>) -> Value { Value(b.unwrap_or(-7)) } }
pub fn sci<T: std::fmt::LowerExp>(x: T, n: usize) -> String { format!("{x:.n$e}") }
pub fn lit() -> String { whole(1, true) }
pub trait Check { fn check(&self) -> bool; }
impl Check for i32 { fn check(&self) -> bool { *self > 0 } }
pub struct Checked<I> { iter: I, done: bool }
pub fn checked<I: Iterator>(iter: I) -> Checked<I> where I::Item: Check { Checked { iter, done: false } }
impl<I: Iterator> Iterator for Checked<I> where I::Item: Check { type Item = Result<I::Item, String>; fn next(&mut self) -> Option<Self::Item> { if self.done { return None; } let x = self.iter.next()?; Some(if x.check() { Ok(x) } else { self.done = true; Err("bad".into()) }) } }
pub fn top(l: &[i32]) -> Result<Option<i32>, String> { checked(l.iter().copied()).next().transpose() }
#[cfg(test)]
mod still {
    use super::*;
    #[test] fn answers() { assert_eq!(Ok::<&str, String>("abc").answer(), Ok(Value(3))); assert_eq!(Ok::<(), String>(()).answer(), Ok(Value(-1))); assert_eq!(Ok::<_, String>(2..5i64).answer(), Ok(Value(3))); assert_eq!(Ok::<_, String>(Box::new(true)).answer(), Ok(Value(1))); assert_eq!(Ok::<_, String>(9u128).answer(), Ok(Value(9))); assert_eq!(Ok::<_, String>(Some(4i64)).answer(), Ok(Value(4))); assert_eq!(Ok::<_, String>(None).answer(), Ok(Value(-7))); }
    #[test] fn scis() { assert_eq!(sci(1500.0, 2), "1.50e3"); assert_eq!(lit(), "-1"); }
    #[test] fn tops() { assert_eq!(top(&[3, 0]), Ok(Some(3))); assert_eq!(top(&[0]), Err("bad".into())); assert_eq!(top(&[]), Ok(None)); }
}
pub fn hex_byte(c: &mut std::str::Chars) -> Option<u8> { let s = c.take(2).collect::<String>(); if s.len() != 2 { return None; } u8::from_str_radix(&s, 16).ok() }
pub fn hex_all(s: &str) -> Vec<u8> { let mut c = s.chars(); let mut l = vec![]; while let Some(b) = hex_byte(&mut c) { l.push(b); } l }
pub fn picked(l: &mut std::vec::IntoIter<i32>) -> (Vec<i32>, i32, Option<i32>) { let a: Vec<i32> = l.by_ref().take(2).collect(); let b = l.by_ref().skip(1).map(|x| x * 2).take_while(|x| *x < 100).sum(); (a, b, l.next()) }
#[derive(Debug, Clone, PartialEq)]
pub enum Raw { U(u64), I(i32), F(f32) }
pub fn raw(n: usize) -> [Raw; 3] { [Raw::U(n as _), Raw::I(-(n as i64) as _), Raw::F(n as _)] }
pub fn mixed(n: usize) -> u64 { let a: u64 = n as _; let l: Vec<u8> = vec![n as _, 300usize as _]; take_u8(n as _) + a + l[1] as u64 }
pub fn take_u8(n: u8) -> u64 { n as u64 }
pub struct Map(std::collections::BTreeMap<String, i64>);
impl std::ops::Deref for Map { type Target = std::collections::BTreeMap<String, i64>; fn deref(&self) -> &Self::Target { &self.0 } }
pub struct Args { values: Arc<Map>, used: std::cell::RefCell<std::collections::HashSet<String>> }
impl Args {
    pub fn new(l: &[(&str, i64)]) -> Args { Args { values: Arc::new(Map(l.iter().map(|(k, v)| (k.to_string(), *v)).collect())), used: Default::default() } }
    pub fn has(&self, k: &str) -> bool { self.values.contains_key(k) }
    pub fn names(&self) -> Vec<&str> { self.values.iter().map(|x| x.0.as_str()).collect() }
    pub fn get(&self, k: &str) -> Option<i64> { let v = self.values.get(k)?; self.used.borrow_mut().insert(k.to_string()); Some(*v) }
    pub fn unused(&self) -> Option<&String> { let used = self.used.borrow(); self.values.keys().find(|k| !used.contains(k.as_str())) }
}
pub fn total(l: &[Option<usize>]) -> Option<usize> { l.iter().map(|x| x.map(|x| x + 1)).sum() }
pub fn totals(l: &[&str]) -> Result<i32, std::num::ParseIntError> { l.iter().map(|x| x.parse::<i32>()).sum::<Result<i32, _>>() }
pub fn times(l: &[Option<usize>]) -> Option<usize> { l.iter().copied().product() }
pub struct Counted { text: String, n: usize }
impl Counted { pub fn write_fmt(&mut self, a: fmt::Arguments<'_>) -> fmt::Result { self.n += 1; fmt::Write::write_fmt(self, a) } pub fn len(&self) -> usize { Sized2::len(self) + 100 } }
pub trait Sized2 { fn len(&self) -> usize; }
impl Sized2 for Counted { fn len(&self) -> usize { self.text.len() } }
impl fmt::Write for Counted { fn write_str(&mut self, s: &str) -> fmt::Result { self.text.push_str(s); Ok(()) } }
pub fn count(c: &mut Counted, n: i32) -> fmt::Result { write!(c, "{n}-")?; c.write_fmt(format_args!("{}", 1)) }
#[cfg(test)]
mod last {
    use super::*;
    #[test] fn bytes() { assert_eq!(hex_all("0aff1"), [10, 255]); assert_eq!(picked(&mut vec![1, 2, 3, 4, 50, 6].into_iter()), (vec![1, 2], 8, Some(6))); }
    #[test] fn raws() { assert_eq!(raw(7), [Raw::U(7), Raw::I(-7), Raw::F(7.0)]); assert_eq!(mixed(258), 2 + 258 + 44); }
    #[test] fn args() { let a = Args::new(&[("a", 1), ("b", 2)]); assert!(a.has("a") && !a.has("c")); assert_eq!(a.names(), ["a", "b"]); assert_eq!(a.get("a"), Some(1)); assert_eq!(a.get("z"), None); assert_eq!(a.unused().unwrap(), "b"); }
    #[test] fn sums() { assert_eq!(total(&[Some(1), Some(2)]), Some(5)); assert_eq!(total(&[Some(1), None]), None); assert_eq!(total(&[]), Some(0)); assert_eq!(totals(&["1", "2"]), Ok(3)); assert!(totals(&["1", "x"]).is_err()); assert_eq!(times(&[Some(2), Some(5)]), Some(10)); assert_eq!(times(&[]), Some(1)); }
    #[test] fn counts() { let mut c = Counted { text: String::new(), n: 0 }; write!(c, "a{}", 5).unwrap(); assert_eq!((c.n, c.text.as_str()), (1, "a5")); count(&mut c, 3).unwrap(); assert_eq!((c.n, c.text.as_str(), c.len()), (3, "a53-1", 105)); }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rev(pub i32);
impl PartialOrd for Rev { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Rev { fn cmp(&self, o: &Self) -> std::cmp::Ordering { o.0.cmp(&self.0) } }
pub struct Turned { m: std::collections::BTreeMap<Rev, i32> }
impl std::ops::Deref for Turned { type Target = std::collections::BTreeMap<Rev, i32>; fn deref(&self) -> &Self::Target { &self.m } }
pub fn turned() -> Arc<Turned> { Arc::new(Turned { m: (0..4).map(|i| (Rev(i), i)).collect() }) }
pub fn first_of(t: &Arc<Turned>) -> Option<i32> { if t.contains_key(&Rev(2)) { t.values().next().copied() } else { None } }
pub fn cast<T: From<i64> + 'static>(o: &Object) -> Option<T> { Some(o).filter(|o| !o.is_empty()).and_then(|o| o.item(1)) }
pub struct Bag(pub Vec<i64>, pub Object);
impl FromIterator<i64> for Bag { fn from_iter<I: IntoIterator<Item = i64>>(i: I) -> Bag { Bag::of(i.into_iter().map(|x| x + 1).collect::<Vec<i64>>()) } }
impl Bag { pub fn of<T: Clone + Into<Vec<i64>>>(v: T) -> Bag { Bag(v.clone().into(), Object::new(v.into())) } }
pub fn bag(l: &[i64]) -> Bag { l.iter().cloned().collect() }
pub fn evens(n: usize) -> impl Iterator<Item = usize> + Clone { (0..n).map(|x| x * 2) }
pub fn some_of<'a>(l: &'a [i32], s: &'a str) -> impl Iterator<Item = i32> + 'a { l.iter().copied().filter(|x| *x > 1).chain(s.chars().map(|c| c as i32)) }
pub fn good(l: &'static [i32]) -> impl Iterator<Item = Result<i32, String>> { checked(l.iter().copied()) }
pub fn hidden(s: &State) -> usize { if s.env.name.is_empty() { 0 } else { s.env.filters.len() } }
pub static LIVING: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[derive(Debug)] pub struct Tracked(pub i32);
impl Tracked { pub fn new(n: i32) -> Tracked { LIVING.fetch_add(1, std::sync::atomic::Ordering::SeqCst); Tracked(n) } }
impl Drop for Tracked { fn drop(&mut self) { LIVING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst); } }
#[derive(Debug, Clone)] pub struct Root(pub Arc<Tracked>);
pub struct Scope<'e, 's> { env: &'e Env<'s>, stack: Vec<Root>, names: &'e [String] }
impl<'e, 's> Scope<'e, 's> { pub fn depth(&self) -> usize { self.stack.len() + self.names.len() + self.env.name().len() } }
pub fn scoped<'e, 's>(env: &'e Env<'s>, root: Root, names: &'e [String], out: &mut Out, fail: bool) -> Result<(Option<Root>, Scope<'e, 's>), String> { if fail { return Err("no".into()); } let _ = put(out, names.len()); Ok((Some(root.clone()), Scope { env, stack: vec![root], names })) }
pub struct Page<'s> { env: &'s Env<'s>, names: Vec<String> }
impl<'s> Page<'s> { fn go(&self, root: Root, out: &mut Out, fail: bool) -> Result<(Option<Root>, Scope<'_, 's>), String> { scoped(self.env, root, &self.names, out, fail) } }
#[cfg(test)]
mod end {
    use super::*;
    #[test] fn orders() { assert_eq!(first_of(&turned()), Some(3)); }
    #[test] fn casts() { assert_eq!(cast::<Value>(&Object::new(vec![1, 2])), Some(Value(2))); assert_eq!(cast::<i64>(&Object::new(vec![])), None); let b = bag(&[1, 2]); assert_eq!((b.0, size(&b.1)), (vec![2, 3], 4)); }
    #[test] fn hints() { let mut e = evens(5); assert_eq!(e.size_hint(), (5, Some(5))); e.next(); assert_eq!((e.size_hint(), e.clone().count()), ((4, Some(4)), 4)); assert_eq!(some_of(&[1, 2, 3], "abcde").size_hint(), (2, Some(8))); assert_eq!(some_of(&[1, 2], "a").collect::<Vec<_>>(), [2, 97]); assert_eq!(good(&[1, 0]).collect::<Vec<_>>(), [Ok(1), Err("bad".into())]); }
    #[test] fn hiding() { let e = Env::new("env"); assert_eq!(hidden(&State::new(&e)), 1); }
    #[test] fn drops() { let mut s = String::new(); let mut o = Out::new(&mut s); let e = Env::new("e"); let p = Page { env: &e, names: vec!["a".into()] };
        for fail in [false, true] { { let r = p.go(Root(Arc::new(Tracked::new(1))), &mut o, fail); assert_eq!(r.is_err(), fail); if let Ok((x, s)) = &r { assert_eq!((x.as_ref().unwrap().0.0, s.depth()), (1, 3)); assert_eq!(LIVING.load(std::sync::atomic::Ordering::SeqCst), 1); } } assert_eq!(LIVING.load(std::sync::atomic::Ordering::SeqCst), 0); } }
}
pub fn unwrapped(a: Arc<String>) -> Result<String, usize> { Arc::try_unwrap(a).map_err(|a| Arc::strong_count(&a)) }
pub fn passed(l: Vec<Arc<String>>) -> Vec<Result<String, usize>> { let mut o = vec![]; for a in l { let b = a; o.push(unwrapped(b)); } o }
pub fn stored(m: &mut HashMap<u8, Arc<String>>, k: u8, a: Arc<String>) -> usize { let old = m.insert(k, a); old.map_or(0, |o| Arc::strong_count(&o)) + Arc::strong_count(&m[&k]) * 10 }
pub fn copies(a: Arc<String>, n: usize) -> Vec<Arc<String>> { let l = vec![a; n]; let mut k = l.clone(); k.extend(l.iter().cloned()); k.extend_from_slice(&l[..1]); k }
#[cfg(test)]
mod counts {
    use super::*;
    #[test] fn passing() { assert_eq!(passed(vec![Arc::new("a".into()), Arc::new("b".into())]), [Ok("a".into()), Ok("b".into())]); let a = Arc::new("c".to_string()); assert_eq!(passed(vec![a.clone()]), [Err(2)]); assert_eq!(Arc::strong_count(&a), 1); }
    #[test] fn storing() { let mut m = HashMap::new(); let a = Arc::new("a".to_string()); assert_eq!(stored(&mut m, 1, a.clone()), 20); assert_eq!(stored(&mut m, 1, Arc::new("b".into())), 12); assert_eq!(Arc::strong_count(&a), 1); }
    #[test] fn copying() { let a = Arc::new("a".to_string()); let l = copies(a.clone(), 2); assert_eq!((l.len(), Arc::strong_count(&a)), (5, 6)); drop(l); assert_eq!(Arc::strong_count(&a), 1); }
}
pub struct Seq<T>(pub Vec<T>);
pub trait Sizes { fn sizes(&self) -> usize; }
impl<T: Clone + 'static> Sizes for Seq<T> { fn sizes(&self) -> usize { self.0.len() } }
pub struct Holds(Box<dyn Sizes>);
impl Holds { pub fn from_all<T: Sizes + 'static>(t: T) -> Holds { Holds::boxed(Box::new(t)) } fn boxed(b: Box<dyn Sizes>) -> Holds { Holds(b) } pub fn n(&self) -> usize { self.0.sizes() } }
impl FromIterator<i64> for Holds { fn from_iter<I: IntoIterator<Item = i64>>(i: I) -> Holds { Holds::from_all(Seq(i.into_iter().collect::<Vec<i64>>())) } }
pub fn held(l: &[i64]) -> Holds { l.iter().copied().collect() }
pub fn held2() -> Holds { Holds::from_all(Seq(vec!["a"])) }
pub fn again(l: std::vec::IntoIter<i32>) -> impl Iterator<Item = Result<i32, String>> { checked(l) }
#[cfg(test)]
mod after {
    use super::*;
    #[test] fn holding() { assert_eq!((held(&[1, 2]).n(), held2().n()), (2, 1)); }
    #[test] fn agains() { assert_eq!(again(vec![1, 0].into_iter()).collect::<Vec<_>>(), [Ok(1), Err("bad".into())]); }
}
pub mod inputs {
    #[cfg(not(any()))]
    use std::collections::HashMap as Map;
    #[cfg(any())]
    use std::collections::BTreeMap as Map;
    use std::borrow::Cow;
    use std::collections::HashSet;
    pub trait Input { fn bytes(&self) -> &[u8]; fn make(&self, a: usize, b: usize) -> Found<'_, Self>; fn width(&self) -> usize { self.bytes().len() } }
    impl Input for str { fn bytes(&self) -> &[u8] { self.as_bytes() } fn make(&self, a: usize, b: usize) -> Found<'_, str> { Found { on: self, a, b } } }
    impl Input for [u8] { fn bytes(&self) -> &[u8] { self } fn make(&self, a: usize, b: usize) -> Found<'_, [u8]> { Found { on: self, a, b } } }
    #[derive(Debug, PartialEq)]
    pub struct Found<'t, S: ?Sized> { pub on: &'t S, pub a: usize, pub b: usize }
    pub struct Caps<'t, S: Input + ?Sized> { pub input: &'t S, pub l: Vec<usize> }
    impl<'t, S: Input + ?Sized> Caps<'t, S> {
        pub fn all(&self) -> &'t [u8] { self.input.bytes() }
        pub fn get(&self, i: usize) -> Option<Found<'t, S>> { let i = i * 2; if i >= self.l.len() { return None; } Some(self.input.make(self.l[i], self.l[i + 1])) }
        pub fn width(&self) -> usize { self.input.width() + 1 }
    }
    pub fn ends(g: usize, seen: &mut HashSet<usize>, memo: &mut Map<usize, bool>) -> bool { if let Some(&x) = memo.get(&g) { return x; } if !seen.insert(g) { return false; } let r = g < 3 || ends(g / 2, seen, memo); memo.insert(g, r); r }
    pub struct Info { pub m: Map<usize, String> }
    impl Info { pub fn new() -> Info { Info { m: Map::new() } } pub fn put(&mut self, k: usize, v: &str) { self.m.insert(k, v.to_string()); } pub fn say(&self, k: usize) -> &str { self.m.get(&k).map_or("?", |s| s) } }
    pub struct Escaper { pub sub: char }
    impl Escaper { pub fn escape<'a>(&self, text: &'a str) -> Cow<'a, str> { if text.contains(self.sub) { let mut q = String::with_capacity(self.sub.len_utf8() * 2); q.push(self.sub); q.push(self.sub); Cow::Owned(text.replace(self.sub, &q)) } else { Cow::Borrowed(text) } } }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test] fn caps() { let c = Caps { input: "abc", l: vec![0, 1, 1, 3] }; assert_eq!(c.all(), b"abc"); assert_eq!(c.get(1), Some(Found { on: "abc", a: 1, b: 3 })); assert_eq!(c.get(2), None); assert_eq!(c.width(), 4); let c = Caps { input: &b"ab"[..], l: vec![0, 1] }; assert_eq!(c.all(), b"ab"); assert_eq!(c.get(0).unwrap().on, b"ab"); assert_eq!(c.width(), 3); }
        #[test] fn memos() { let mut m = Map::new(); assert!(ends(20, &mut HashSet::new(), &mut m)); assert_eq!(m.len(), 4); assert!(ends(20, &mut HashSet::new(), &mut m)); let mut i = Info::new(); i.put(1, "a"); assert_eq!((i.say(1), i.say(2)), ("a", "?")); }
        #[test] fn escapes() { let e = Escaper { sub: '$' }; assert_eq!(e.escape("a$b$"), "a$$b$$"); assert!(matches!(e.escape("ab"), Cow::Borrowed("ab"))); }
    }
}
