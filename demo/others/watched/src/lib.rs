//! Like the `Mut` of an engine for games: it notices when somebody comes to change what is in there.
//! This is a crate of others to the one that uses it, not a member of the same workspace.
use std::ops::{Deref, DerefMut};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched<T> { inside: T, times: u32 }
impl<T> Watched<T> { pub fn new(inside: T) -> Self { Watched { inside, times: 0 } } pub fn times(w: &Self) -> u32 { w.times } }
impl<T> Deref for Watched<T> { type Target = T; fn deref(&self) -> &T { &self.inside } }
impl<T> DerefMut for Watched<T> { fn deref_mut(&mut self) -> &mut T { self.times += 1; &mut self.inside } }

/// And for what has no size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row { inside: Vec<u32>, times: u32 }
impl Row { pub fn new(l: &[u32]) -> Self { Row { inside: l.to_vec(), times: 0 } } pub fn times(w: &Self) -> u32 { w.times } }
impl Deref for Row { type Target = [u32]; fn deref(&self) -> &[u32] { &self.inside } }
impl DerefMut for Row { fn deref_mut(&mut self) -> &mut [u32] { self.times += 1; &mut self.inside } }

/// The same for a reference.
#[derive(Debug)]
pub struct Mut<'a, T> { inside: &'a mut T, times: &'a mut u32 }
impl<'a, T> Mut<'a, T> { pub fn of(inside: &'a mut T, times: &'a mut u32) -> Self { Mut { inside, times } } }
impl<T> Deref for Mut<'_, T> { type Target = T; fn deref(&self) -> &T { self.inside } }
impl<T> DerefMut for Mut<'_, T> { fn deref_mut(&mut self) -> &mut T { *self.times += 1; self.inside } }

/// Types with methods that somebody else has in a trait as well, with the same names.
#[derive(Debug, Clone, PartialEq)] pub struct Big(pub Vec<u32>);
#[derive(Debug, Clone, PartialEq)] pub struct Of<T>(pub T);
impl Big { pub fn bits(&self) -> u64 { self.0.len() as u64 * 32 } pub fn grow(&mut self, n: u32) -> usize { self.0.push(n); self.0.len() } pub fn into_all(self) -> Vec<u32> { self.0 } }
impl<T: Clone> Of<T> { pub fn get(&self) -> T { self.0.clone() } }
pub trait Up<N> { type Out; fn up(self, n: N) -> Self::Out; }
impl Big { pub fn up(&self, n: u32) -> u64 { self.0[0] as u64 + n as u64 } }
impl Up<u32> for Big { type Out = u64; fn up(self, n: u32) -> u64 { self.0[0] as u64 * n as u64 } }
impl Up<u64> for &Big { type Out = u64; fn up(self, n: u64) -> u64 { self.0[0] as u64 * n * 1000 } }
