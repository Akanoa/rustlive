//! Changing something behind a `DerefMut` of others, which has to know.
use std::collections::HashMap;
use watched::{Mut, Watched};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health { pub now: u32, pub had: Vec<u32> }
impl Health { fn heal(&mut self, by: u32) -> &mut Self { self.had.push(self.now); self.now += by; self } fn left(&self) -> u32 { self.now + self.had.len() as u32 } }

pub fn older(w: &mut Watched<u32>, by: u32) -> u32 { if **w > 90 { return **w; } **w += by; **w }
pub fn renamed(w: &mut Watched<String>, to: &str) -> usize { if !w.contains(to) { w.push_str(to); } **w = w.to_uppercase(); w.len() }
pub fn listed(w: &mut Watched<Vec<u32>>, n: u32) -> u32 { w.push(n); w[0] += 1; if w.len() > 2 { w.sort(); } for x in w.iter_mut() { *x += 1; } let l = w.iter().sum(); if let Some(x) = w.last_mut() { *x = 0; } if w.first() == Some(&7) { w.clear(); } l }
pub fn counted(w: &mut Watched<HashMap<String, u32>>, l: &[&str]) -> usize { for s in l { *w.entry(s.to_string()).or_insert(0) += 1; } if w.contains_key("gone") { w.remove("gone"); } if let Some(n) = w.get_mut("a") { *n += 10; } w.len() }
pub fn hurt(w: &mut Watched<Health>, by: u32) -> bool { if w.now < by { return false; } w.now -= by; w.had.push(by); w.had[0] = 1; w.left() > 3 }
pub fn healed(mut w: Mut<'_, Health>, by: u32) -> u32 { if by == 0 { return w.left(); } w.heal(by).heal(1); w.left() }
fn bump(n: &mut u32) { *n += 1; }
fn grown(h: &mut Health) { h.now *= 2; }
pub fn given(w: &mut Watched<Health>, n: &mut Watched<u32>) -> u32 { bump(&mut w.now); bump(n); bump(&mut *n); grown(w); let old = std::mem::replace(&mut **n, 5); std::mem::swap(&mut w.now, n); old }
pub fn seen(w: &Watched<Health>, l: &mut Watched<Vec<u32>>) -> (u32, bool, usize) { let h: &Health = w; (h.left() + w.now, l.iter().any(|x| *x > 1) && !l.is_empty(), l.get(1).copied().unwrap_or(0) as usize + l.len()) }
/// Whatever it is, it goes through its `DerefMut`, or through that of what is in there.
pub fn poked<D: std::ops::DerefMut<Target = u32>>(d: &mut D, by: u32) -> u32 { **d += by; if **d > 9 { **d = 0; } **d }
pub fn filled<T: Clone + Default>(w: &mut Watched<Vec<T>>, x: &T) -> usize { w.push(x.clone()); w[0] = T::default(); w.len() }
pub struct Two { pub a: Watched<u32>, pub b: Watched<Health>, pub l: Vec<Watched<Health>> }
impl Two { pub fn go(&mut self, by: u32) -> u32 { *self.a += by; self.b.now += *self.a; for w in self.l.iter_mut() { w.had.push(by); } self.l[0].now += 1; let b = &mut self.b; b.heal(by); self.l.iter().map(|w| w.left()).sum::<u32>() + self.b.left() } }
pub fn in_a_row(r: &mut watched::Row, by: u32) -> u32 { if r.len() < 2 { return 0; } r[1] += by; r.sort(); for x in r.iter_mut() { *x *= 2; } r.swap(0, 1); r[0] + r.iter().sum::<u32>() + r.first().copied().unwrap_or(0) }
pub fn many_times(r: &mut watched::Row, w: &mut Watched<Vec<u32>>, h: &mut Watched<Health>, n: u32) -> u32 { for i in 0..n { let k = (i % 3) as usize; r[k] += i; w[k] += r[k]; h.now += 1; if i % 7 == 0 { r.reverse(); w.reverse(); h.had.push(i); } } r.iter().chain(w.iter()).fold(h.now, |a, b| a.wrapping_mul(31).wrapping_add(*b)) }

#[cfg(test)]
mod tests {
    use super::*;
    fn t<T>(w: &Watched<T>) -> u32 { Watched::times(w) }
    #[test] fn a_number() { let mut w = Watched::new(3); assert_eq!((older(&mut w, 4), older(&mut w, 90), older(&mut w, 1), t(&w)), (7, 97, 97, 2)); }
    #[test] fn a_name() { let mut w = Watched::new("ab".to_string()); assert_eq!((renamed(&mut w, "c"), renamed(&mut w, "AB"), t(&w), &**w), (3, 3, 3, "ABC")); }
    #[test] fn a_list() { let mut w = Watched::new(vec![]); assert_eq!((listed(&mut w, 1), t(&w)), (3, 4)); assert_eq!((listed(&mut w, 5), t(&w)), (1 + 7 + 1 - 1, 8)); assert_eq!((listed(&mut w, 2), t(&w), w.len()), (2 + 3 + 3, 13, 3)); }
    #[test] fn a_map() { let mut w = Watched::new(HashMap::new()); assert_eq!((counted(&mut w, &["a", "b", "a"]), t(&w), w["a"]), (2, 4, 12)); assert_eq!((counted(&mut w, &["gone"]), t(&w), w["a"]), (2, 7, 22)); }
    #[test] fn of_any_kind() { let (mut w, mut b) = (Watched::new(3), Box::new(4)); assert_eq!((poked(&mut w, 2), t(&w), poked(&mut w, 5), t(&w), poked(&mut b, 1)), (5, 1, 0, 3, 5)); let mut l = Watched::new(vec![]); assert_eq!((filled(&mut l, &'a'), filled(&mut l, &'b'), t(&l), &*l), (1, 2, 4, &vec!['\0', 'b'])); }
    #[test] fn of_no_size() { use watched::Row; let mut r = Row::new(&[7, 1, 3]); assert_eq!((in_a_row(&mut r, 1), Row::times(&r), &*r), (6 + 24 + 6, 4, &[6, 4, 14][..])); assert_eq!(in_a_row(&mut Row::new(&[1]), 1), 0); }
    #[test] fn again_and_again() { let go = |n| { let (mut r, mut w, mut h) = (watched::Row::new(&[0; 3]), Watched::new(vec![0; 3]), Watched::new(Health::default())); let x = many_times(&mut r, &mut w, &mut h, n); (x, watched::Row::times(&r), t(&w), t(&h), h.had.len()) }; let mut l = [0u32; 6]; let (mut now, mut had) = (0u32, 0); for i in 0..500u32 { let k = (i % 3) as usize; l[k] += i; l[3 + k] += l[k]; now += 1; if i % 7 == 0 { l[..3].reverse(); l[3..].reverse(); had += 1; } } assert_eq!(go(500), (l.iter().fold(now, |a, b| a.wrapping_mul(31).wrapping_add(*b)), 500 + 72, 500 + 72, 500 + 72, had)); }
    #[test] fn in_ours() { let h = |now| Watched::new(Health { now, had: vec![] }); let mut two = Two { a: Watched::new(1), b: h(2), l: vec![h(3), h(4)] }; assert_eq!((two.go(5), t(&two.a), t(&two.b), t(&two.l[0]), t(&two.l[1])), ((3 + 1 + 1) + (4 + 1) + (2 + 6 + 5 + 1), 1, 2, 2, 1)); }
    #[test] fn of_ours() {
        let mut w = Watched::new(Health { now: 9, had: vec![] }); assert_eq!((hurt(&mut w, 10), t(&w)), (false, 0)); assert_eq!((hurt(&mut w, 4), t(&w)), (true, 3)); assert_eq!(*w, Health { now: 5, had: vec![1] });
        let (mut h, mut n) = (Health { now: 2, had: vec![] }, 0); assert_eq!((healed(Mut::of(&mut h, &mut n), 0), healed(Mut::of(&mut h, &mut n), 3)), (2, 8)); assert_eq!((n, h), (1, Health { now: 6, had: vec![2, 5] }));
        let mut n = Watched::new(7); assert_eq!((given(&mut w, &mut n), t(&w), t(&n), *n, w.now), (9, 6, 4, 12, 5)); assert_eq!((seen(&w, &mut Watched::new(vec![0, 2])), t(&w)), ((5 + 1 + 5, true, 4), 6));
    }
}
