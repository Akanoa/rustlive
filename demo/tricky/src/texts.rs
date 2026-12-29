//! Long texts, lists and maps stay where they are in the app's memory. What is moved, swapped or
//! overwritten there must not show up in what somebody still has.
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::Arc;

pub fn long(c: char) -> String { let mut s = c.to_string().repeat(300); s.push_str("é."); s }
#[derive(Debug, Clone, PartialEq, Default)] pub struct Pair { pub a: String, pub b: String, pub n: usize }
#[derive(Debug, Clone, PartialEq, Default)] pub struct Shelf { pub l: Vec<String>, pub p: Vec<Pair>, pub m: HashMap<String, String>, pub b: BTreeMap<u32, Pair>, pub o: Option<String> }
fn head(s: &str) -> (char, usize) { (s.chars().next().unwrap_or('-'), s.len()) }
/// Never interpreted here: what compiled code gets to see.
pub mod outside {
    pub fn heads(l: &[String]) -> String { l.iter().map(|s| s.chars().next().unwrap_or('-')).collect() }
    pub fn first(p: &super::Pair) -> &str { &p.a }
    pub fn grow(s: &mut String) -> usize { s.insert(0, '!'); s.len() }
    pub fn owned(s: String) -> usize { s.len() }
    pub fn ends<'a>(s: &'a str, l: &'a [u8]) -> usize { s.len() + l.len() }
}

pub fn fields(p: &mut Pair) -> String { (p.a, p.b) = (std::mem::take(&mut p.b), std::mem::take(&mut p.a)); std::mem::swap(&mut p.a, &mut p.b); std::mem::swap(&mut p.a, &mut p.b); p.n += 1; format!("{:?}{:?}", head(&p.a), head(&p.b)) }
pub fn replaced(p: &mut Pair) -> String { let old = std::mem::replace(&mut p.a, long('z')); p.b.push_str(&old); old }
pub fn moved(mut p: Pair) -> (String, String, Pair) { let old = p.a; p.a = long('q'); let b = p.b; p.b = old.clone(); (old, b, p) }
pub fn copied(p: &mut Pair) -> bool { let was = p.a.clone(); p.a.push('x'); let r = was.len() + 1 == p.a.len(); p.a = was; r }
pub fn passed(p: &mut Pair) -> (usize, usize, usize, usize) { let n = outside::grow(&mut p.a); p.a.push('?'); let m = outside::first(p).len(); let k = outside::owned(p.a.clone()); p.a.truncate(5); (n, m, k, p.a.len()) }
pub fn list(s: &mut Shelf) -> String {
    let mut out = String::new();
    s.l.swap(0, 2); out += &outside::heads(&s.l); s.l.reverse(); out += &outside::heads(&s.l); s.l.sort(); out += &outside::heads(&s.l);
    let x = s.l.remove(1); s.l.push(long('0')); s.l.insert(0, x); out += &outside::heads(&s.l); s.l.rotate_left(1); out += &outside::heads(&s.l);
    let y = std::mem::replace(&mut s.l[1], long('1')); s.l[0] = y; out += &outside::heads(&s.l); s.l.retain(|x| !x.starts_with('1')); out += &outside::heads(&s.l);
    let last = s.l.pop().unwrap(); s.l.truncate(1); s.l.extend([last.clone(), last]); s.l[1].push_str("end"); out += &outside::heads(&s.l); out + if s.l[1].ends_with(".end") && s.l[2].ends_with('.') { "!" } else { "?" }
}
pub fn pairs(s: &mut Shelf) -> String {
    s.p.swap(0, 1); let p = s.p.remove(0); let a = p.a.clone(); s.p.push(p); s.p[0].a = a; s.p[1].b = std::mem::take(&mut s.p[0].b);
    let q = Pair { a: s.p[1].b.clone(), ..s.p[0].clone() }; s.p.insert(1, q); s.p.iter().map(|p| format!("{:?}{:?} ", head(&p.a), head(&p.b))).collect()
}
pub fn map(s: &mut Shelf) -> String {
    s.m.entry("a".into()).or_default().push_str(&long('c')); s.m.entry("n".into()).or_default().push_str("new"); let old = s.m.insert("b".into(), long('d')); let gone = s.m.remove("a");
    for i in 0..40 { s.m.insert(format!("k{i}"), long('k')); } if let Some(x) = s.m.get_mut("b") { x.push_str("more"); } for (_, v) in s.m.iter_mut() { if v.ends_with("more") { v.push('!'); } } s.m.retain(|k, _| !k.starts_with('k'));
    let mut l: Vec<_> = s.m.iter().map(|(k, v)| format!("{k}{:?}", head(v))).collect(); l.sort(); format!("{:?}{:?}{}{}", old.map(|x| head(&x)), gone.map(|x| head(&x)), l.join(","), s.m["b"].ends_with("more!"))
}
pub fn tree(s: &mut Shelf) -> String {
    let p = s.b.remove(&1).unwrap(); let first = p.a.clone(); s.b.insert(7, p); s.b.entry(2).and_modify(|p| p.a = first).or_insert_with(Pair::default); s.b.get_mut(&7).unwrap().b.push('7'); let e = s.b.entry(9).or_default(); e.n += 1; e.a = long('9');
    let at = s.b.range(2..).next().map(|x| *x.0); format!("{at:?}{:?}{:?}", s.b.iter().map(|(k, p)| (*k, head(&p.a), head(&p.b), p.n)).collect::<Vec<_>>(), s.b.keys().next_back())
}
pub fn option(s: &mut Shelf) -> (Option<String>, usize) { let o = s.o.take(); s.o = Some(long('o')); if let Some(x) = &mut s.o { x.push('.'); } let n = s.o.as_ref().map_or(0, |x| x.len()); let t = s.o.replace(o.clone().unwrap_or_default()); (o, n + t.map_or(0, |t| t.len())) }
/// What is borrowed from a text is a part of that text, and not of a copy.
pub struct Words<'a> { pub src: &'a str, pub at: usize }
impl<'a> Words<'a> {
    pub fn next(&mut self) -> Option<&'a str> { let rest = self.src[self.at..].trim_start(); if rest.is_empty() { return None; } let from = self.src.len() - rest.len(); let n = rest.find(' ').unwrap_or(rest.len()); self.at = from + n; Some(&self.src[from..from + n]) }
    pub fn rest(&self) -> &'a str { &self.src[self.at..] }
    pub fn rest_bytes(&self) -> &'a [u8] { &self.src.as_bytes()[self.at..] }
    pub fn bytes(&self) -> (u8, usize, u32) { let b = self.src.as_bytes(); (b[self.at], b.len(), b.iter().filter(|x| **x == b' ').count() as u32) }
}
pub fn uncons(s: &str) -> (&str, &str) { s.split_at(s.chars().next().map_or(0, |c| c.len_utf8())) }
pub fn zipped(l: &[String]) -> String { let mut l: Vec<&str> = l.iter().map(|r| r.as_ref()).collect(); let (mut out, mut i) = (String::new(), 0); while l.iter().any(|r: &&str| !r.is_empty()) { let (head, rest) = uncons(l[i]); l[i] = rest; i = (i + 1) % l.len(); out.push_str(head); } out }
pub fn locked(t: &(i32, std::sync::Mutex<String>)) -> usize { let mut g = t.1.lock().unwrap(); g.push_str("é"); g.as_str().len() + g.chars().count() }
pub fn unlocked() -> (i64, std::sync::Mutex<String>) { let a = std::sync::Mutex::new("cc".to_string()); let r = { { let mut g = a.lock().unwrap(); *g = "bé".to_string(); } let g = a.lock().unwrap(); let x = &*g; x.len() as i64 }; (r, a) }
/// A number is a value for the interpreter, but here somebody gets to know where it is.
#[derive(Clone, Copy)] pub enum End { One(u8), Two }
impl End { pub fn bytes(&self) -> &[u8] { match self { End::One(b) => std::slice::from_ref(b), End::Two => &[13, 10] } } pub fn number(&self) -> Option<&u8> { if let End::One(b) = self { Some(b) } else { None } } }
pub fn ends(l: &[End]) -> Vec<u8> { let mut o = vec![]; for e in l { o.extend_from_slice(e.bytes()); o.extend(e.number()); } o }
/// What it was given is in what it gives back, or in what it was called on.
pub struct Wanted { pub l: Vec<&'static [u8]>, pub s: Vec<&'static str> }
impl Wanted { pub fn skip(&mut self, l: &'static [u8], s: &'static str) -> Result<(), (&'static [u8], &'static str)> { self.l.push(l); self.s.push(s); if l.len() > 3 { Err((l, s)) } else { Ok(()) } } }
pub fn wanted(w: &mut Wanted) -> Result<(), (&'static [u8], &'static str)> { w.skip(b"abc", "abc")?; w.skip(&[1, 2], "12")?; w.skip(b"version", "version")?; w.skip(b"no", "no") }
/// `k` could be kept for as long as that. The lock may not be.
pub struct Table<'a> { l: Vec<&'a str> } impl<'a> Table<'a> { pub fn add(&mut self, k: &'a str) -> usize { self.l.push(k); self.l.len() } }
pub fn shown(m: &std::sync::Mutex<String>, n: &std::sync::Mutex<Vec<u8>>) -> usize { let r = { let g = m.lock().unwrap(); let b = n.lock().unwrap(); let mut t = Table { l: vec![] }; let k = t.add(&g[1..]) + t.add(&g); k + outside::ends(&g[1..], &b[1..]) + outside::ends(g.as_str(), g.as_bytes()) }; m.lock().unwrap().push('x'); n.lock().unwrap().push(1); r }
pub fn unlocked2(_n: i32) -> (i64, std::sync::Mutex<String>) { #[allow(unused_mut)] let mut a: std::sync::Mutex<String> = std::sync::Mutex::new("cc".to_string()); let r = { { { let mut g = a.lock().unwrap(); *g = "bé".to_string(); } let g = a.lock().unwrap(); let x = &*g; x.len() as i64 } }; (r, a) }
pub fn cuts(s: &str) -> Vec<String> {
    let mut n = 0; let at = s.find(|c: char| { n += 1; c == ',' }); let mut out = vec![format!("{at:?} {n} {:?} {:?}", s.rfind("aa"), "aaa".rfind("aa"))];
    out.push(format!("{:?} {:?} {:?}", s.lines().next(), s.lines().nth(1), s.lines().count())); out.push(s.split(',').map(|x| x.len().to_string()).collect::<Vec<_>>().join("+")); out.push(s.split_whitespace().rev().take(2).collect::<Vec<_>>().join("|"));
    out.push(format!("{:?} {:?} {:?}", "".lines().next(), "".split(',').next(), " ".split_whitespace().next())); out.push("a\r\nb\n\nc\n".lines().collect::<Vec<_>>().join("/")); out.push("abc".split("").collect::<Vec<_>>().join("-"));
    out.push("a1b22c".split(|c: char| c.is_ascii_digit()).collect::<Vec<_>>().join("-")); out.push(format!("{:?} {:?} {:?}", "a=b=c".split_once('='), "a=b=c".rsplit_once('='), "a=b=c".splitn(2, '=').collect::<Vec<_>>()));
    let mut parts = "x y z".split(' '); let first = parts.next(); let mut rest = parts.clone(); out.push(format!("{first:?} {:?} {:?} {:?}", parts.next_back(), parts.collect::<Vec<_>>(), rest.next())); out
}
pub fn shorter(p: &mut Pair) -> (Option<char>, usize) { let c = p.a.pop(); p.a.pop(); p.b.truncate(3); while p.a.len() > 290 { p.a.pop(); } p.b.push('!'); (c, p.a.len()) }
pub fn digits() -> &'static [u8] { &"0123456789".as_bytes()[2..] }
pub fn name(p: &Pair) -> &str { &p.a[1..] }
pub fn whole(p: &Pair) -> &String { &p.b }
pub fn owners(s: &str) -> (Rc<str>, Arc<str>, Box<str>, String, std::borrow::Cow<'_, str>) { (s.into(), Arc::from(s), Box::from(s), s.into(), s.into()) }
thread_local!(static KEPT: std::cell::RefCell<Vec<Rc<str>>> = const { std::cell::RefCell::new(vec![]) });
pub fn keep(s: &str) { let r: Rc<str> = s.into(); KEPT.with(|k| k.borrow_mut().push(r)); }

#[cfg(test)]
mod tests {
    use super::*;
    fn pair(a: char, b: char) -> Pair { Pair { a: long(a), b: long(b), n: 0 } }
    fn shelf() -> Shelf { Shelf { l: ['c', 'a', 'b'].map(long).to_vec(), p: vec![pair('a', 'b'), pair('c', 'd')], m: [("a".to_string(), long('a')), ("b".to_string(), long('b'))].into(), b: [(1, pair('p', 'q')), (2, pair('r', 's'))].into(), o: Some(long('t')) } }
    #[test] fn t_fields() { let mut p = pair('a', 'b'); assert_eq!(fields(&mut p), "('b', 303)('a', 303)"); assert_eq!(p, Pair { n: 1, ..pair('b', 'a') }); }
    #[test] fn t_replaced() { let mut p = pair('a', 'b'); assert_eq!(replaced(&mut p), long('a')); assert_eq!((p.a, p.b), (long('z'), long('b') + &long('a'))); }
    #[test] fn t_moved() { assert_eq!(moved(pair('a', 'b')), (long('a'), long('b'), pair('q', 'a'))); }
    #[test] fn t_copied() { let mut p = pair('a', 'b'); assert!(copied(&mut p)); assert_eq!(p, pair('a', 'b')); }
    #[test] fn t_passed() { let mut p = pair('a', 'b'); assert_eq!(passed(&mut p), (304, 305, 305, 5)); assert_eq!(p.a, "!aaaa"); }
    #[test] fn t_list() { let mut s = shelf(); assert_eq!(list(&mut s), "baccababcbac0ac0bc10bc0bcbb!"); assert_eq!(s.l.len(), 3); }
    #[test] fn t_pairs() { let mut s = shelf(); assert_eq!(pairs(&mut s), "('c', 303)('-', 0) ('b', 303)('-', 0) ('c', 303)('b', 303) "); }
    #[test] fn t_map() { let mut s = shelf(); assert_eq!(map(&mut s), "Some(('b', 303))Some(('a', 606))b('d', 308),n('n', 3)true"); }
    #[test] fn t_tree() { let mut s = shelf(); assert_eq!(tree(&mut s), "Some(2)[(2, ('p', 303), ('s', 303), 0), (7, ('p', 303), ('q', 304), 0), (9, ('9', 303), ('-', 0), 1)]Some(9)"); }
    #[test] fn t_option() { let mut s = shelf(); assert_eq!(option(&mut s), (Some(long('t')), 608)); assert_eq!(s.o, Some(long('t'))); }
    #[test] fn t_words() {
        let s = format!("{}  {} x", long('a'), long('b')); let mut w = Words { src: &s, at: 0 };
        let (a, b) = (w.next().unwrap(), w.next().unwrap()); assert_eq!((a, b, w.rest()), (&*long('a'), &*long('b'), " x")); assert_eq!((a.as_ptr(), b.as_ptr() as usize - a.as_ptr() as usize), (s.as_ptr(), 305));
        assert_eq!(w.bytes(), (b' ', 610, 3)); w.at = 5; let r = w.rest(); assert_eq!((r.as_ptr() as usize - s.as_ptr() as usize, r.len()), (5, 605)); w.at = 610; assert_eq!(w.next(), None);
    }
    #[test] fn t_borrowed() {
        let s = "ab 12.5".to_string(); let w = Words { src: &s, at: 3 }; let r = w.rest_bytes(); let (d, e) = (digits(), digits()); let p = Pair { a: "name".into(), b: "other".into(), n: 0 }; let (n, o) = (name(&p), whole(&p));
        let _other: Vec<String> = (0..200).map(|i| format!("{i:05}-{i}")).collect(); assert_eq!((r, d, e, n, &**o), (&b"12.5"[..], &b"23456789"[..], &b"23456789"[..], "ame", "other")); assert_eq!((r.as_ptr() as usize - s.as_ptr() as usize, n.as_ptr() as usize - p.a.as_ptr() as usize), (3, 1)); assert!(std::ptr::eq(o, &p.b));
    }
    #[test] fn t_shown() { let (m, n) = (std::sync::Mutex::new("abc".to_string()), std::sync::Mutex::new(vec![1u8, 2, 3])); assert_eq!(shown(&m, &n), 13); assert_eq!((m.into_inner().unwrap(), n.into_inner().unwrap()), ("abcx".to_string(), vec![1, 2, 3, 1])); }
    #[test] fn t_unlocked2() { assert_eq!(format!("{:?}", unlocked2(1)), "(3, Mutex { data: \"bé\", poisoned: false, .. })"); }
    #[test] fn t_cuts() { assert_eq!(cuts("aaa b,c\nd e, f\n"), ["Some(5) 6 Some(1) Some(1)", "Some(\"aaa b,c\") Some(\"d e, f\") 2", "5+5+3", "f|e,", "None Some(\"\") None", "a/b//c", "-a-b-c-", "a-b--c", "Some((\"a\", \"b=c\")) Some((\"a=b\", \"c\")) [\"a\", \"b=c\"]", "Some(\"x\") Some(\"z\") [\"y\"] Some(\"y\")"]); }
    #[test] fn t_shorter() { let mut p = pair('a', 'b'); assert_eq!(shorter(&mut p), (Some('.'), 290)); assert_eq!((p.a, p.b), ("a".repeat(290), "bbb!".to_string())); }
    #[test] fn t_wanted() { let mut w = Wanted { l: vec![], s: vec![] }; let e = wanted(&mut w); let _other: Vec<String> = (0..200).map(|i| format!("{i}{i}")).collect(); assert_eq!(e, Err((&b"version"[..], "version"))); assert_eq!((w.l, w.s), (vec![&b"abc"[..], &[1, 2], b"version"], vec!["abc", "12", "version"])); }
    #[test] fn t_ends() { let (a, b) = (End::One(7), End::Two); let l = (a.bytes(), b.bytes(), a.number()); let _other: Vec<Vec<u8>> = (0..200u8).map(|i| vec![i]).collect(); assert_eq!(l, (&[7u8][..], &[13u8, 10][..], Some(&7))); assert_eq!(ends(&[a, b, a]), [7, 7, 13, 10, 7, 7]); }
    #[test] fn t_zipped() { assert_eq!(uncons("éa"), ("é", "a")); assert_eq!(zipped(&["adg".to_string(), "beh".into(), "cf".into()]), "abcdefgh"); }
    #[test] fn t_locked() { let t = (3, std::sync::Mutex::new("b".to_string())); assert_eq!(locked(&t), 5); assert_eq!(format!("{t:?}"), "(3, Mutex { data: \"bé\", poisoned: false, .. })"); assert_eq!(format!("{:?}", unlocked()), "(3, Mutex { data: \"bé\", poisoned: false, .. })"); }
    #[test] fn t_owners() {
        let (r, a, b, t, c) = { let s = long('w'); let o = owners(&s); (o.0, o.1, o.2, o.3, o.4.into_owned()) }; let _other: Vec<String> = ('a'..'z').map(long).collect(); assert_eq!((&*r, &*a, &*b, &*t, &*c), (&*long('w'), &*long('w'), &*long('w'), &*long('w'), &*long('w')));
        { let s = long('v'); keep(&s); keep(&s[..280]); } let _more: Vec<String> = ('a'..'z').map(long).collect(); KEPT.with(|k| assert_eq!(k.borrow().iter().map(|s| head(s)).collect::<Vec<_>>(), [('v', 303), ('v', 280)]));
    }
}
