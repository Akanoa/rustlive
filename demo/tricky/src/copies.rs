//! Everywhere that Rust makes a copy of a `Copy` value: who changes his own does not change that of somebody else.
use std::{cell::{Cell, RefCell}, collections::*, rc::Rc};
#[derive(Clone, Copy, Debug, PartialEq, Default)] pub struct Pos { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Way { Stay, Go { to: Pos, n: [u8; 2] } }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct All { at: Pos, way: Way, row: [u8; 2], pair: (Pos, i32), maybe: Option<Pos>, rows: [[u8; 2]; 2], maybe_row: Option<[u8; 2]>, maybe_pair: Option<(i32, i32)> }
pub fn all() -> All { let p = Pos { x: 1, y: 2 }; All { at: p, way: Way::Go { to: p, n: [1, 2] }, row: [1, 2], pair: (p, 5), maybe: Some(p), rows: [[1, 2], [3, 4]], maybe_row: Some([1, 2]), maybe_pair: Some((1, 2)) } }
impl All {
    pub fn rest(&self) -> All { let mut a = All { row: [0, 0], ..*self }; a.at.x = 9; a.rows[0][0] = 9; a.pair.0.x = 9; a }
    pub fn whole(&self) -> All { let mut a = *self; a.at.x = 9; a.rows[1][0] = 9; if let Some(p) = &mut a.maybe { p.x = 9; } if let Way::Go { to, n } = &mut a.way { to.y = 9; n[0] = 9; } a }
    pub fn parts(&self) -> (Pos, [u8; 2], (Pos, i32)) { let mut p = self.at; p.x = 9; let mut r = self.rows[0]; r[0] = 9; let mut t = self.pair; t.0.x = 9; t.1 = 9; (p, r, t) }
    pub fn apart(&self) -> i32 { let All { mut at, mut row, mut pair, mut rows, .. } = *self; at.x += 9; row[0] += 9; pair.0.x += 9; rows[0][0] += 9; at.x + row[0] as i32 + pair.0.x + rows[0][0] as i32 }
    pub fn matched(&self) -> i32 {
        let mut s = 0; if let Some(mut p) = self.maybe { p.x = 9; s += p.x; } if let Some(mut r) = self.maybe_row { r[0] = 9; s += r[0] as i32; } if let Some(mut t) = self.maybe_pair { t.0 = 9; s += t.0; }
        match self.way { Way::Go { mut to, mut n } => { to.x = 9; n[1] = 9; s += to.x + n[1] as i32; } Way::Stay => {} } match self.at { mut p => { p.y = 9; s += p.y; } } if let (mut p, _) = self.pair { p.x = 9; s += p.x; } s
    }
    pub fn lists(&self) -> (Vec<Pos>, Vec<[u8; 2]>, [Pos; 2]) { let mut v = vec![self.at; 2]; v[0].x = 9; v.push(self.at); v[2].y = 9; let mut r = vec![self.row, self.rows[0]]; r[0][0] = 9; r[1][1] = 9; let mut a = [self.at; 2]; a[1].x = 9; (v, r, a) }
    pub fn swap(&mut self) { self.pair.0 = self.at; self.pair.0.x = 7; self.maybe = Some(self.at); if let Some(p) = &mut self.maybe { p.x = 8; } self.row = self.rows[0]; self.row[1] = 7; }
    pub fn replaced(&mut self) -> Pos { let p = std::mem::replace(&mut self.at, self.pair.0); self.at.x = 7; p }
    pub fn called(&self) -> (Pos, [u8; 2]) { fn up(mut p: Pos) -> Pos { p.x += 1; p } fn first(mut r: [u8; 2]) -> [u8; 2] { r[0] += 1; r } (up(self.at), first(self.row)) }
}
impl Pos { pub fn up(mut self) -> Pos { self.x += 1; self } pub fn grow(&mut self) -> Pos { self.x += 1; *self } }
pub fn methods(p: Pos) -> (Pos, Pos, Pos) { let mut q = p; let a = p.up(); let b = q.grow(); let c = q.grow(); let _ = b.up(); (a, b, c) }
pub fn closures(p: Pos) -> (i32, i32, i32) { let mut q = p; let mut f = move || { q.x += 1; q.x }; f(); let n = f(); q.x += 10; let r = [1, 2]; let mut g = move || { let mut r = r; r[0] += 1; r[0] }; g(); (n, q.x, g()) }
/// What is not `Copy`, or only a reference, is the same one in there.
pub fn taken(p: &mut Pos, v: &mut Vec<i32>) -> i32 { let c = Rc::new(Cell::new(1)); let d = c.clone(); let mut f = move |n| { p.x += n; v.push(n); d.set(d.get() + n); p.x }; f(1); f(2) + c.get() }
pub fn loops(l: &[Pos], r: [[u8; 2]; 2]) -> (i32, Vec<u8>) { let mut s = 0; for mut p in l.iter().copied() { p.x += 1; s += p.x; } for &p in l { let mut p = p; p.x += 1; s += p.x; } for p in l { let mut q = *p; q.x += 1; s += q.x; } let mut o = vec![]; for mut x in r { x[0] += 1; o.extend(x); } o.push(r[0][0]); (s + l[0].x, o) }
pub struct Grid { rows: [[u8; 2]; 2], at: [Pos; 2] }
impl Grid { pub fn summed(&self) -> i32 { let mut s = 0; for mut r in self.rows { r[0] += 1; s += r[0] as i32; } for mut p in self.at { p.x += 1; s += p.x; } for p in self.at.into_iter().map(Pos::up) { s += p.x; } for p in self.at.map(|mut p| { p.x += 2; p }) { s += p.x; } for p in self.at.iter().copied().map(Pos::up).rev() { s += p.x; } s + self.at[0].x }
    pub fn up(&mut self) { for r in &mut self.rows { r[0] += 1; for x in r { *x *= 2; } } for p in self.at.iter_mut() { *p = p.up(); } } }
pub fn cells() -> (Pos, Pos, Pos) { let c = Cell::new(Pos { x: 1, y: 1 }); let mut p = c.get(); p.x = 9; let r = Rc::new(RefCell::new(Pos { x: 1, y: 1 })); let mut q = *r.borrow(); q.x = 9; let k = Rc::new(Pos { x: 1, y: 1 }); let mut m = *k; m.x = 9; let b = Box::new(p); let mut u = *b; u.y = 9; let w = *r.borrow(); (c.get(), w, Pos { x: k.x, y: u.y + b.y }) }
pub fn guarded(l: &std::sync::Mutex<[u8; 3]>, o: &RefCell<Option<Pos>>, t: &RefCell<(Pos, i32)>) -> (u8, i32, i32) { let mut a = *l.lock().unwrap(); a[0] += 1; let mut p = *o.borrow(); if let Some(p) = &mut p { p.x += 1; } let mut q = *t.borrow(); q.0.x += 1; q.1 += 1; o.borrow_mut().as_mut().unwrap().y += 1; (a[0], p.unwrap().x, q.0.x + q.1) }
pub fn maps() -> (Pos, Pos, Vec<Pos>) { let mut m = HashMap::from([(1, Pos { x: 1, y: 1 })]); let mut p = m[&1]; p.x = 9; let mut q = *m.get(&1).unwrap(); q.x = 9; let mut k = m.get(&1).copied().unwrap_or_default(); k.x = 9; m.insert(2, m[&1]); m.get_mut(&2).unwrap().x = 7; let mut l: Vec<Pos> = m.values().copied().collect(); l.sort_by_key(|p| p.x); l[0].y = 5; (m[&1], m[&2], l) }
pub fn assigned(mut a: [Pos; 3]) -> [Pos; 3] { a[0] = a[1]; a[0].x = 9; let t = a[2]; a[2] = a[1]; a[1] = t; a[1].y = 9; a.swap(0, 2); a[0].y = 4; a }
pub fn ifs(a: Pos, b: Pos, c: bool) -> (Pos, Pos) { let mut m = if c { a } else { b }; m.x = 9; let mut n = match c { true => a, false => b }; n.y = 9; let mut k = { a }; k.x = 3; let mut o = loop { break a; }; o.x = 5; (Pos { x: m.x + a.x + o.x, y: n.y + b.y }, a) }
pub fn tuples(t: (Pos, Pos)) -> ((Pos, Pos), i32) { let (mut a, b) = t; a.x = 9; let mut u = t; u.1.x = 9; let (ref c, mut d) = t; d.x = 9; (t, a.x + b.x + u.1.x + c.x + d.x) }
pub fn folds(l: &[Pos]) -> (Pos, Pos, Option<Pos>) { let f = l[0]; let mut s = l.iter().fold(f, |mut a, p| { a.x += p.x; a }); s.y = 9; let mut m = *l.iter().max_by_key(|p| p.x).unwrap(); m.x = 9; let mut z = l.first().copied(); if let Some(p) = &mut z { p.x = 9; } let w = z.map(|mut p| { p.y = 9; p }); (l[0], s, w) }
pub fn lent(r: &mut [u8; 2], p: &mut Pos) -> u8 { for x in r.iter_mut() { *x += 1; } let q = p; q.x += 1; let t = r; t[0] += 1; for x in t { *x += 1; } q.y += 1; 1 }
pub fn given<T: Copy, F: FnMut(T) -> T>(t: T, mut f: F) -> [T; 2] { let a = f(t); [t, a] }
pub fn gives(p: Pos) -> [Pos; 2] { given(p, |mut p| { p.x += 1; p }) }
pub trait Moves { fn go(&mut self) -> i32; }
impl Moves for Pos { fn go(&mut self) -> i32 { self.x += 1; self.x } }
impl<M: Moves + ?Sized> Moves for &mut M { fn go(&mut self) -> i32 { (**self).go() } }
pub fn twice<M: Moves + Copy>(m: M) -> (M, M, i32) { let mut a = m; let mut b = a; a.go(); let n = b.go() + b.go(); (m, a, n) }
pub fn through<M: Moves>(m: M) -> i32 { let mut a = m; let n = a.go(); let b = a; further(b) + n }
fn further<M: Moves>(mut m: M) -> i32 { m.go() }
pub fn both(p: &mut Pos) -> (i32, i32) { let n = through(&mut *p); let c = *p; let k = through(c); let q = p; q.go(); let r = q; (n + r.go(), k) }
#[cfg(test)] mod tests { use super::*;
    const P: Pos = Pos { x: 1, y: 2 }; fn p(x: i32, y: i32) -> Pos { Pos { x, y } }
    #[test] fn t_all() { let a = all(); let b = a.rest(); assert_eq!(a, all()); assert_eq!((b.at, b.rows, b.pair, b.row), (p(9, 2), [[9, 2], [3, 4]], (p(9, 2), 5), [0, 0])); let c = a.whole(); assert_eq!(a, all()); assert_eq!((c.at, c.rows, c.maybe, c.way), (p(9, 2), [[1, 2], [9, 4]], Some(p(9, 2)), Way::Go { to: p(1, 9), n: [9, 2] })); }
    #[test] fn t_parts() { let a = all(); assert_eq!(a.parts(), (p(9, 2), [9, 2], (p(9, 2), 9))); assert_eq!(a.apart(), 40); assert_eq!(a.matched(), 63); assert_eq!(a, all()); assert_eq!(a.lists(), (vec![p(9, 2), P, p(1, 9)], vec![[9, 2], [1, 9]], [P, p(9, 2)])); assert_eq!(a.called(), (p(2, 2), [2, 2])); assert_eq!(a, all()); }
    #[test] fn t_places() { let mut a = all(); a.swap(); assert_eq!((a.at, a.pair.0, a.maybe, a.row, a.rows), (P, p(7, 2), Some(p(8, 2)), [1, 7], [[1, 2], [3, 4]])); let o = a.replaced(); assert_eq!((o, a.at, a.pair.0), (P, p(7, 2), p(7, 2))); let (mut r, mut q) = ([1, 2], P); lent(&mut r, &mut q); assert_eq!((r, q), ([4, 4], p(2, 3))); }
    #[test] fn t_calls() { assert_eq!(methods(P), (p(2, 2), p(2, 2), p(3, 2))); assert_eq!(closures(P), (3, 11, 2)); assert_eq!(loops(&[P, p(3, 3)], [[1, 2], [3, 4]]), (19, vec![2, 2, 4, 4, 1])); let (mut q, mut v) = (P, vec![]); assert_eq!(taken(&mut q, &mut v), 8); assert_eq!((q, v), (p(4, 2), vec![1, 2])); assert_eq!(gives(P), [P, p(2, 2)]); }
    #[test] fn t_moves() { assert_eq!(twice(P), (P, p(2, 2), 5)); let mut q = P; assert_eq!(both(&mut q), (2 + 3 + 5, 4 + 5)); assert_eq!(q, p(5, 2)); }
    #[test] fn t_grid() { let mut g = Grid { rows: [[1, 2], [3, 4]], at: [P, p(3, 3)] }; assert_eq!(g.summed(), 6 + 6 + 6 + 8 + 6 + 1); g.up(); assert_eq!((g.rows, g.at), ([[4, 4], [8, 8]], [p(2, 2), p(4, 3)])); }
    #[test] fn t_cells() { assert_eq!(cells(), (p(1, 1), p(1, 1), p(1, 10))); let (l, o, t) = (std::sync::Mutex::new([1, 2, 3]), RefCell::new(Some(P)), RefCell::new((P, 1))); assert_eq!(guarded(&l, &o, &t), (2, 2, 4)); assert_eq!((*l.lock().unwrap(), *o.borrow(), *t.borrow()), ([1, 2, 3], Some(p(1, 3)), (P, 1))); }
    #[test] fn t_maps() { assert_eq!(maps(), (p(1, 1), p(7, 1), vec![p(1, 5), p(7, 1)])); assert_eq!(assigned([P, p(3, 4), p(5, 6)]), [p(3, 4), p(5, 9), p(9, 4)]); }
    #[test] fn t_ifs() { assert_eq!(ifs(P, p(3, 4), true), (p(15, 13), P)); assert_eq!(tuples((P, p(3, 4))), ((P, p(3, 4)), 31)); assert_eq!(folds(&[P, p(3, 4)]), (P, p(5, 9), Some(p(9, 9)))); }
}
