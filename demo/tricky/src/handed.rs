//! A `&mut [T]` as the result: of a list that is in the memory of the one who called, or that we put there.
#[derive(Debug, PartialEq)] pub struct Own<K, V> { pub k: K, pub v: V }
pub struct Core<K, V> { pub l: Vec<Own<K, V>>, pub b: Box<[Own<K, V>]>, pub a: [Own<K, V>; 2], pub n: Vec<u8>, pub o: Option<Vec<Own<K, V>>>, pub s: Vec<String> }
impl<K: Clone, V> Core<K, V> {
    pub fn all(&mut self) -> &mut [Own<K, V>] { &mut self.l }
    pub fn slice(&mut self) -> &mut [Own<K, V>] { self.l.as_mut_slice() }
    pub fn some(&mut self, n: usize) -> &mut [Own<K, V>] { &mut self.l[n..] }
    pub fn boxed(&mut self) -> &mut [Own<K, V>] { &mut self.b }
    pub fn arr(&mut self) -> &mut [Own<K, V>] { &mut self.a }
    pub fn nums(&mut self) -> &mut [u8] { &mut self.n }
    pub fn texts(&mut self) -> &mut [String] { &mut self.s }
    pub fn opt(&mut self) -> Option<&mut [Own<K, V>]> { self.o.as_deref_mut() }
    pub fn opt2(&mut self) -> Option<&mut [Own<K, V>]> { if let Some(l) = &mut self.o { Some(l) } else { None } }
    pub fn more(&mut self, k: K, v: V) -> &mut [Own<K, V>] { self.l.push(Own { k, v }); &mut self.l }
    pub fn fresh(&mut self, l: Vec<Own<K, V>>) -> &mut [Own<K, V>] { self.l = l; &mut self.l }
    pub fn made(&mut self, k: K, v: V) -> &mut [Own<K, V>] { self.l = vec![Own { k, v }]; &mut self.l }
    pub fn halves(&mut self, n: usize) -> (&mut [Own<K, V>], &mut [Own<K, V>]) { self.l.split_at_mut(n) }
    pub fn turn(&mut self, a: usize, b: usize) { self.l[a..=b].rotate_left(1); self.l[a..].rotate_right(2); }
    pub fn turns(&mut self) { self.all().rotate_left(1); self.slice().reverse(); self.l.rotate_left(1); self.b.rotate_right(1); self.a.rotate_left(1); self.n.rotate_left(1); self.s.rotate_left(1); }
    pub fn part(&mut self, a: usize, b: usize) -> Option<&mut [Own<K, V>]> { self.l.get_mut(a..b) }
    pub fn part2(&mut self, a: usize) -> Option<&mut [Own<K, V>]> { let l = self.all(); let r = a..l.len(); let n = Some(r)?; l.get_mut(n).map(Self::same) }
    fn same(l: &mut [Own<K, V>]) -> &mut [Own<K, V>] { l }
    pub fn parts(&mut self) -> Option<()> { let l = self.l.get_mut(1..)?; l[0].k = std::mem::replace(&mut l[1].k, self.b[0].k.clone()); let n = self.n.get_mut(..2)?; n[0] = 9; n.swap(0, 1); self.n.get_mut(5..9).map(|_| ()) } 
    pub fn swaps(&mut self, l: &mut Vec<Own<K, V>>) { let n = l.len(); self.l[..n].swap_with_slice(l); self.l[n..].swap_with_slice(&mut l[..1]); }
}
pub fn empty(l: &mut Vec<Own<u8, String>>) -> &mut [Own<u8, String>] { l.clear(); l }
pub fn first(l: &mut [Own<u8, String>]) -> &mut [Own<u8, String>] { let n = l.len(); &mut l[..n - 1] }
pub fn nums() -> Vec<u8> { let mut l = vec![1, 2, 3, 4]; if let Some(p) = l.get_mut(1..3) { p[0] = 9; p.swap(0, 1); p[1] += 1; } assert!(l.get_mut(3..9).is_none()); let p = l.get_mut(..1).unwrap(); p[0] = 7; l }
pub fn own(mut l: Vec<Own<u8, String>>, n: usize) -> Vec<Own<u8, String>> { l.push(Own { k: 9, v: "nine".into() }); l.rotate_left(n); l[1..].rotate_right(n); l }
pub fn built(n: u8) -> Vec<Own<u8, String>> { let mut l: Vec<_> = (0..n).map(|k| Own { k, v: k.to_string() }).collect(); l.rotate_right(1); let m = l.len(); l[1..m - 1].rotate_left(1); l }
#[cfg(test)] mod tests { use super::*;
    fn o(k: u8) -> Own<u8, String> { Own { k, v: k.to_string() } }
    fn core() -> Core<u8, String> { Core { l: vec![o(1), o(2), o(3)], b: vec![o(4), o(5)].into(), a: [o(6), o(7)], n: vec![1, 2, 3], o: Some(vec![o(8), o(9)]), s: vec!["a".into(), "b".into(), "c".into()] } }
    fn ks(l: &[Own<u8, String>]) -> Vec<u8> { l.iter().for_each(|x| assert!(x.v.starts_with(&x.k.to_string()) || x.v.starts_with('!') || x.k == 9)); l.iter().map(|x| x.k).collect() }
    macro_rules! t { ($($n:ident |$c:ident| $e:expr, $w:expr;)*) => { $(#[test] fn $n() { let mut c = core(); { let $c = &mut c; let l = $e; for x in l.iter_mut() { x.v = format!("!{}", x.v); x.k += 10; } l.swap(0, 1); } let got = ks(&c.l).into_iter().chain(ks(&c.b)).chain(ks(&c.a)).chain(ks(c.o.as_ref().unwrap())).collect::<Vec<_>>(); assert_eq!(got, $w); })* } }
    t! { all |c| c.all(), [12, 11, 13, 4, 5, 6, 7, 8, 9]; slice |c| c.slice(), [12, 11, 13, 4, 5, 6, 7, 8, 9]; some |c| c.some(1), [1, 13, 12, 4, 5, 6, 7, 8, 9]; boxed |c| c.boxed(), [1, 2, 3, 15, 14, 6, 7, 8, 9]; arr |c| c.arr(), [1, 2, 3, 4, 5, 17, 16, 8, 9]; opt |c| c.opt().unwrap(), [1, 2, 3, 4, 5, 6, 7, 19, 18]; opt2 |c| c.opt2().unwrap(), [1, 2, 3, 4, 5, 6, 7, 19, 18];
        part |c| c.part(1, 3).unwrap(), [1, 13, 12, 4, 5, 6, 7, 8, 9]; part2 |c| c.part2(1).unwrap(), [1, 13, 12, 4, 5, 6, 7, 8, 9];
        more |c| c.more(0, "0".into()), [12, 11, 13, 10, 4, 5, 6, 7, 8, 9]; fresh |c| c.fresh(vec![o(0), o(1)]), [11, 10, 4, 5, 6, 7, 8, 9]; }
    #[test] fn others() { let mut c = core(); c.nums()[1] = 20; c.texts()[2].push('!'); assert_eq!((c.n, c.s), (vec![1, 20, 3], vec!["a".to_string(), "b".into(), "c!".into()])); }
    #[test] fn parts() { let mut c = core(); assert!(c.parts().is_none()); assert_eq!((c.l.iter().map(|x| x.k).collect::<Vec<_>>(), c.n), (vec![1, 3, 4], vec![2, 9, 3])); assert!(core().part(2, 9).is_none()); assert_eq!(nums(), [7, 3, 10, 4]); }
    #[test] fn made() { let mut c = core(); let l = c.made(5, "5".into()); l[0].k = 9; l[0].v.push('x'); assert_eq!(c.l, [Own { k: 9, v: "5x".into() }]); }
    #[test] fn halves() { let mut c = core(); let (a, b) = c.halves(1); std::mem::swap(&mut a[0], &mut b[1]); assert_eq!(ks(&c.l), [3, 2, 1]); }
    #[test] fn turn() { let mut c = core(); c.turn(0, 1); assert_eq!(ks(&c.l), [1, 3, 2]); c.turns(); assert_eq!((ks(&c.l), ks(&c.b), ks(&c.a), c.n, c.s.concat()), (vec![2, 3, 1], vec![5, 4], vec![7, 6], vec![2, 3, 1], "bca".to_string())); }
    #[test] fn swaps() { let mut c = core(); let mut l = vec![o(20), o(21)]; c.swaps(&mut l); assert_eq!((ks(&c.l), ks(&l)), (vec![20, 21, 1], vec![3, 2])); }
    #[test] fn empties() { let mut l = vec![o(1)]; assert!(empty(&mut l).is_empty()); let mut l = vec![o(1), o(2), o(3)]; first(&mut l)[1].k = 5; assert_eq!(l[1].k, 5); assert_eq!(first(&mut l[..1]).len(), 0); }
    #[test] fn owned() { assert_eq!(ks(&own(vec![o(1), o(2), o(3)], 2)), [3, 1, 2, 9].iter().map(|x| *x).collect::<Vec<u8>>()); assert_eq!(ks(&built(5)), [4, 1, 2, 0, 3]); }
}
