//! Types that compare, print, clone or go away in their own way, also inside of others.
#[derive(Clone)] struct Code(pub String);
impl PartialEq for Code { fn eq(&self, o: &Code) -> bool { self.0.eq_ignore_ascii_case(&o.0) } }
impl std::fmt::Debug for Code { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "#{}", self.0.to_uppercase()) } }
#[derive(Clone, PartialEq, Debug)] struct Held { pub code: Code, pub n: u32 }
#[derive(Clone, PartialEq, Eq, Debug)] struct Rank(pub u32);
impl PartialOrd for Rank { fn partial_cmp(&self, o: &Rank) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Rank { fn cmp(&self, o: &Rank) -> std::cmp::Ordering { o.0.cmp(&self.0) } }
fn deep(a: &str, b: &str) -> bool { Held { code: Code(a.into()), n: 1 } == Held { code: Code(b.into()), n: 1 } }
fn some(a: &str, b: &str) -> bool { Some(Code(a.into())) == Some(Code(b.into())) }
fn list(a: &str, b: &str) -> bool { vec![Code(a.into())] == vec![Code(b.into())] }
fn has(a: &str, b: &str) -> bool { vec![Code(a.into())].contains(&Code(b.into())) }
fn show(a: &str) -> String { format!("{:?} {:?}", Held { code: Code(a.into()), n: 1 }, Some(Code(a.into()))) }
fn sort(l: &[u32]) -> Vec<u32> { let mut v: Vec<(Rank, u32)> = l.iter().map(|n| (Rank(*n), *n)).collect(); v.sort(); v.into_iter().map(|x| x.1).collect() }
fn sort2(l: &[u32]) -> Vec<u32> { let mut v: Vec<Rank> = l.iter().map(|n| Rank(*n)).collect(); v.sort(); v.into_iter().map(|x| x.0).collect() }
fn top(l: &[u32]) -> Option<u32> { l.iter().map(|n| Rank(*n)).max().map(|r| r.0) }
fn key(l: &[u32]) -> Vec<u32> { let m: std::collections::BTreeMap<Rank, u32> = l.iter().map(|n| (Rank(*n), *n)).collect(); m.into_values().collect() }
thread_local!(static LOG: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) });
fn log(s: &str) { LOG.with(|l| l.borrow_mut().push_str(s)); }
fn logged() -> String { LOG.with(|l| std::mem::take(&mut *l.borrow_mut())) }
struct Guard(pub u32);
impl Drop for Guard { fn drop(&mut self) { log(&format!("d{}", self.0)); } }
fn guard() -> String { { let _g = Guard(1); log("in "); } logged() }
fn held() -> String { { let _g = Some(Guard(1)); let _h = (Guard(2), 3); log("in "); } logged() }
struct Copyish(pub u32);
impl Clone for Copyish { fn clone(&self) -> Self { Copyish(self.0 + 1) } }
#[derive(Clone)] struct Has { pub c: Copyish, pub l: Vec<Copyish> }
fn twice() -> (u32, u32, u32) { let h = Has { c: Copyish(1), l: vec![Copyish(5)] }; let k = h.clone(); let v = vec![Copyish(7)]; let w = v.clone(); (k.c.0, k.l[0].0, w[0].0) }
fn times() -> u32 { let v = vec![Copyish(1); 3]; v.iter().map(|c| c.0).sum() }
fn cloned() -> u32 { let v = [Copyish(1), Copyish(1)]; v.iter().cloned().map(|c| c.0).sum() }
#[derive(PartialEq, PartialOrd, Clone, Copy, Debug)] struct P(pub f64, pub f64);
fn nan() -> (bool, bool, bool, bool) { let n = P(f64::NAN, 1.0); (n == n, n < P(1.0, 1.0), P(1.0, 1.0) == P(1.0, 1.0), n != n) }
#[derive(Clone, Debug)] struct Low(pub String);
impl PartialEq for Low { fn eq(&self, o: &Low) -> bool { self.0.eq_ignore_ascii_case(&o.0) } }
impl Eq for Low {}
impl std::hash::Hash for Low { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.0.to_lowercase().hash(h); } }
fn set() -> usize { let mut s = std::collections::HashSet::new(); s.insert(Low("a".into())); s.insert(Low("A".into())); s.len() }
fn dedup() -> usize { let mut v = vec![Low("a".into()), Low("A".into())]; v.dedup(); v.len() }
fn starts() -> bool { let v = vec![Low("a".into()), Low("b".into())]; v.starts_with(&[Low("A".into())]) }
fn find() -> Option<usize> { let v = vec![(1, Low("a".into())), (2, Low("b".into()))]; v.iter().position(|x| *x == (2, Low("B".into()))) }
fn less() -> bool { (Rank(1), 1) < (Rank(2), 1) }
fn maxi() -> u32 { [(Rank(1), 1), (Rank(2), 1)].iter().max().unwrap().0.0 }
fn pretty() -> String { format!("{:#?}", Held { code: Code("a".into()), n: 1 }) }
fn matched(a: &str) -> bool { matches!((Code(a.into()), 1), (c, 1) if c == Code("X".into())) }
/// Compiled code makes it, whoever gets it has to let go of it in time.
fn given(n: u32) -> Guard { std::hint::black_box(Guard(n)) }
fn guards() -> String {
    { let _g = given(1); log("a "); }
    { let _g = Some(given(2)); log(" b "); }
    { let _h = (given(3), 4); let _i = given(5); log(" c "); }
    let g = given(6); drop(g); log(" d ");
    let mut l = vec![given(7), given(8)]; l.remove(0); log(" e "); l.clear(); log(" f ");
    logged()
}
/// This one stays a macro, as it asks for its place. So nobody but rustc sees what it makes.
macro_rules! backwards { ($t:ident) => {
    const _: () = assert!(column!() > 0);
    impl PartialOrd for $t { fn partial_cmp(&self, o: &$t) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
    impl Ord for $t { fn cmp(&self, o: &$t) -> std::cmp::Ordering { o.0.cmp(&self.0) } }
} }
#[derive(Clone, PartialEq, Eq, Debug)] struct Unseen(u32);
backwards!(Unseen);
fn unseen(l: &[u32]) -> Vec<u32> { let mut v: Vec<(Unseen, u32)> = l.iter().map(|n| (Unseen(*n), *n)).collect(); v.sort(); v.into_iter().map(|x| x.1).collect() }
/// It changes what it was given, and only then something comes up that cannot be interpreted.
fn changed(l: &mut Vec<u32>, m: &mut [u8]) -> Vec<u32> { l[0] += 1; l.push(9); l.pop(); l.pop(); l.push(7); m[1] += 5; for x in m[1..].iter_mut() { *x *= 2; } let mut v: Vec<(Unseen, u32)> = l.iter().map(|n| (Unseen(*n), *n)).collect(); v.sort(); l.push(1); v.into_iter().map(|x| x.1).collect() }
/// The same with a list of lists, a text and a map.
struct Several { l: Vec<Vec<u32>>, t: String, m: std::collections::BTreeMap<String, u32> }
fn turned(s: &mut Several) -> Vec<u32> { s.l[0].push(4); s.l[0][1] *= 10; s.l.swap(0, 1); s.t.push_str("b"); s.t.push('c'); *s.m.entry("a".into()).or_insert(0) += 1; *s.m.entry("n".into()).or_insert(0) += 1; let mut v: Vec<(Unseen, u32)> = s.l.iter().flatten().filter(|n| **n != 2).map(|n| (Unseen(*n), *n)).collect(); v.sort(); v.into_iter().map(|x| x.1).collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_guards() { assert_eq!(guards(), "a d1 b d2 c d5d3d6 d d7 e d8 f "); }
    #[test] fn t_guard() { assert_eq!(guard(), "in d1"); }
    #[test] fn t_held() { assert_eq!(held(), "in d2d1"); }
    #[test] fn t_twice() { assert_eq!(twice(), (2, 6, 8)); }
    #[test] fn t_times() { assert_eq!(times(), 5); }
    #[test] fn t_cloned() { assert_eq!(cloned(), 4); }
    #[test] #[ignore = "starts over: nothing says that there is an own order"] fn t_unseen() { assert_eq!(unseen(&[1, 3, 2]), [3, 2, 1]); }
    #[test] #[ignore = "starts over: what it was given has to be as it was before"] fn t_changed() { let (mut l, mut m) = (vec![1, 3, 2], [1, 2, 3]); assert_eq!(changed(&mut l, &mut m), [7, 3, 2]); assert_eq!((l, m), (vec![2, 3, 7, 1], [1, 14, 6])); }
    #[test] #[ignore = "starts over: what it was given has to be as it was before"] fn t_turned() { let mut s = Several { l: vec![vec![1], vec![2, 3]], t: "a".repeat(400), m: [("a".to_string(), 1)].into() }; assert_eq!(turned(&mut s), [40, 3, 1]); assert_eq!((s.l, s.t, s.m), (vec![vec![2, 3], vec![1, 40]], "a".repeat(400) + "bc", [("a".to_string(), 2), ("n".to_string(), 1)].into())); }
    #[test] #[ignore = "starts over: the map or the number would be asked, not the type"] fn t_nan() { assert_eq!(nan(), (false, false, true, true)); }
    #[test] #[ignore = "starts over: the map or the number would be asked, not the type"] fn t_set() { assert_eq!(set(), 1); }
    #[test] fn t_dedup() { assert_eq!(dedup(), 1); }
    #[test] fn t_starts() { assert!(starts()); }
    #[test] fn t_find() { assert_eq!(find(), Some(1)); }
    #[test] fn t_less() { assert!(!less()); }
    #[test] fn t_maxi() { assert_eq!(maxi(), 1); }
    #[test] fn t_pretty() { assert_eq!(pretty(), "Held {\n    code: #A,\n    n: 1,\n}"); }
    #[test] fn t_matched() { assert!(matched("x")); }
    #[test] fn t_deep() { assert!(deep("a", "A")); }
    #[test] fn t_some() { assert!(some("a", "A")); }
    #[test] fn t_list() { assert!(list("a", "A")); }
    #[test] fn t_has() { assert!(has("a", "A")); }
    #[test] fn t_show() { assert_eq!(show("a"), "Held { code: #A, n: 1 } Some(#A)"); }
    #[test] fn t_sort() { assert_eq!(sort(&[1, 3, 2]), [3, 2, 1]); }
    #[test] fn t_sort2() { assert_eq!(sort2(&[1, 3, 2]), [3, 2, 1]); }
    #[test] fn t_top() { assert_eq!(top(&[1, 3, 2]), Some(1)); }
    #[test] fn t_key() { assert_eq!(key(&[1, 3, 2]), [3, 2, 1]); }
}
