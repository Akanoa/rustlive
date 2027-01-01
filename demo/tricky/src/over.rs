//! Lists that were lent to be changed, and somebody goes through them by value: each part is a `&mut` again.
use std::collections::*;
pub fn bump<'a>(l: impl IntoIterator<Item = &'a mut u64>) { for x in l { *x += 1; } }
pub fn bumps(v: &mut Vec<u64>, a: &mut [u64]) { bump(&mut *v); bump(a.iter_mut()); bump(&mut a[1..]); bump(v); bump(a); }
pub fn bump2<'a, I>(l: I) where I: IntoIterator<Item = &'a mut u64> { l.into_iter().enumerate().for_each(|(i, x)| *x += i as u64); }
pub fn flat(v: &mut Vec<Vec<u64>>) { v.iter_mut().flat_map(|v| v).for_each(|x| *x += 1); v.iter_mut().flat_map(|v| v.iter_mut()).for_each(|x| *x += 1); for x in v.iter_mut().flatten() { *x += 1; } }
pub fn chained(a: &mut [u64], b: &mut Vec<u64>) { a.iter_mut().chain(b).for_each(|x| *x *= 2); }
pub fn chained2(a: &mut [u64], b: &mut [u64]) { for x in a.into_iter().chain(b.into_iter()) { *x *= 2; } }
pub fn zipped(a: &[u64], b: &mut Vec<u64>, c: &mut [u64; 2]) { a.iter().zip(&mut *b).for_each(|(a, b)| *b += a); for (b, c) in b.iter().zip(c) { *c += b; } }
pub fn option(o: &mut Option<u64>, l: &mut Vec<u64>) { for x in l.iter_mut().chain(o.as_mut()) { *x += 1; } for x in l.iter_mut().chain(o) { *x += 1; } }
pub fn queue(q: &mut VecDeque<u64>, l: &[u64]) { for (a, b) in l.iter().zip(q) { *b = *a; } }
pub fn peeked(l: &mut [u64]) { let mut it = l.into_iter().peekable(); while let Some(x) = it.next() { if let Some(n) = it.peek_mut() { **n += *x; } } }
pub fn cells(l: &mut [[u64; 2]]) { for [a, b] in l.iter_mut() { (*a, *b) = (*b, *a); } for r in l { let [a, b] = r; std::mem::swap(a, b); *a += 1; } }
pub fn maxed(l: &mut Vec<u64>) { if let Some(m) = l.iter_mut().max() { *m = 0; } if let Some(m) = l.into_iter().min_by_key(|x| **x + 1) { *m = 50; } }
pub fn parted(l: &mut [u64]) { let (a, b): (Vec<&mut u64>, Vec<&mut u64>) = l.into_iter().partition(|x| **x > 2); for (x, y) in a.into_iter().zip(b) { (*x, *y) = (*y, *x); } }
pub fn swapped(l: &mut [u64]) { let (a, b) = l.split_at_mut(1); for (a, b) in a.iter_mut().zip(b) { (*a, *b) = (*b, *a); [*a, *b] = [*b, *a + 1]; } }
pub struct Row { all: Vec<u64>, more: [u64; 2] }
impl Row { pub fn up(&mut self) { for x in &mut self.all { *x += 1; } for mut x in self.more { x += 1; self.all.push(x); } for x in self.more.iter_mut().rev().zip(self.all.iter_mut()) { std::mem::swap(x.0, x.1); } } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_rows() { let mut l = [1, 2]; swapped(&mut l); assert_eq!(l, [1, 3]); let mut r = Row { all: vec![1], more: [5, 7] }; r.up(); assert_eq!((r.all, r.more), (vec![7, 5, 8], [6, 2])); }
    #[test] fn t_a() { let (mut v, mut l) = (vec![1, 2], [1, 2]); bumps(&mut v, &mut l); assert_eq!((v, l), (vec![3, 4], [3, 5])); }
    #[test] fn t_b() { let (mut v, mut l) = (vec![1, 2], [1, 2]); bump2(&mut v); bump2(&mut l); bump2(l.iter_mut().rev()); assert_eq!((v, l), (vec![1, 3], [2, 3])); }
    #[test] fn t_c() { let mut v = vec![vec![1], vec![2, 3]]; flat(&mut v); assert_eq!(v, [vec![4], vec![5, 6]]); }
    #[test] fn t_d() { let (mut v, mut l) = (vec![1, 2], [1, 2]); chained(&mut l, &mut v); chained2(&mut v, &mut l); assert_eq!((v, l), (vec![4, 8], [4, 8])); }
    #[test] fn t_e() { let (mut v, mut l) = (vec![1, 2], [1, 2]); zipped(&[10, 20], &mut v, &mut l); assert_eq!((v, l), (vec![11, 22], [12, 24])); }
    #[test] fn t_f() { let (mut v, mut o) = (vec![1, 2], Some(5)); option(&mut o, &mut v); assert_eq!((v, o), (vec![3, 4], Some(7))); }
    #[test] fn t_g() { let mut q = VecDeque::from([1, 2, 3]); queue(&mut q, &[7, 8]); assert_eq!(q, [7, 8, 3]); let mut l = [1, 2, 3]; peeked(&mut l); assert_eq!(l, [1, 3, 6]); }
    #[test] fn t_h() { let mut l = [[1, 2], [3, 4]]; cells(&mut l); assert_eq!(l, [[2, 2], [4, 4]]); let mut l = vec![3, 9, 4]; maxed(&mut l); assert_eq!(l, [3, 50, 4]); let mut l = [1, 5, 2, 6]; parted(&mut l); assert_eq!(l, [5, 1, 6, 2]); }
}
