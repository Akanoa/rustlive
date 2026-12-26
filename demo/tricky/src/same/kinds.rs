//! Two of everything, in `one` and in `two`, and modules that see one of them in different ways.
pub mod one {
    #[derive(Debug, Clone, Default, PartialEq)] pub struct Item { pub a: u8 }
    impl Item { pub fn make() -> Item { Item { a: 1 } } pub fn who(&self) -> &'static str { "one" } }
    #[derive(Debug, Clone, Copy, PartialEq)] pub enum Kind { Big, Small(u8) }
    pub type Id = u8;
    pub type Pairs = Vec<(u8, Item)>;
    pub fn build() -> Item { Item::make() }
    pub fn id() -> Id { 250 }
    macro_rules! say { ($x:expr) => { format!("one {}", $x) } }
    pub fn said() -> String { say!(1) }
    pub struct Err1(pub String);
    impl From<super::two::Item> for Item { fn from(i: super::two::Item) -> Item { Item { a: (i.b as u8).wrapping_add(100) } } }
    impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<one {}>", self.a) } }
}
pub mod two {
    #[derive(Debug, Clone, Default, PartialEq)] pub struct Item { pub b: u16, pub c: char }
    impl Item { pub fn make() -> Item { Item { b: 2, c: 'c' } } pub fn who(&self) -> &'static str { "two" } }
    #[derive(Debug, Clone, Copy, PartialEq)] pub enum Kind { Small(u8), Big }
    pub type Id = u16;
    pub type Pairs = Vec<(u16, Item)>;
    pub fn build() -> Item { Item::make() }
    pub fn id() -> Id { 250 }
    macro_rules! say { ($x:expr) => { format!("two {}", $x) } }
    pub fn said() -> String { say!(2) }
    impl From<super::one::Item> for Item { fn from(i: super::one::Item) -> Item { Item { b: i.a as u16 + 200, c: 'f' } } }
    impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<two {}{}>", self.b, self.c) } }
}
mod glob_one { use super::one::*; pub fn f() -> String { let i = build(); let l: Pairs = vec![(1, Item::default())]; format!("{i:?} {i} {} {:?} {l:?} {}", i.who(), [Kind::Big, Kind::Small(3)], (id() as u32 * 2) as Id) } }
mod glob_two { use super::two::*; pub fn f() -> String { let i = build(); let l: Pairs = vec![(1, Item::default())]; format!("{i:?} {i} {} {:?} {l:?} {}", i.who(), [Kind::Big, Kind::Small(3)], (id() as u32 * 2) as Id) } }
mod by_name { use super::{one::{Item, Kind}, two}; pub fn f() -> String { let (a, b) = (Item::make(), two::Item::make()); let k = Kind::Small(4); format!("{a} {b} {} {} {}", Item::from(b.clone()), two::Item::from(a.clone()), match k { Kind::Big => 0, Kind::Small(n) => n }) } }
mod renamed { use super::one::Item as First; use super::two::{Item as Second, Kind as K}; pub fn f() -> String { let s: Second = First { a: 9 }.into(); let f: First = s.clone().into(); format!("{s:?} {f:?} {:?} {}", K::Big, matches!(K::Small(1), K::Small(_))) } }
mod variants { use super::two::Kind::*; use super::one; pub fn f() -> String { format!("{:?} {:?} {}", Small(1), one::Kind::Small(2), if let Big = Big { "big" } else { "small" }) } }
mod inside {
    pub fn a() -> String { #[derive(Debug)] struct Item(u8); fn build() -> Item { Item(7) } const N: u8 = 1; format!("{:?} {N}", build()) }
    pub fn b() -> String { #[derive(Debug)] struct Item { z: &'static str } fn build() -> Item { Item { z: "z" } } const N: u8 = 2; format!("{:?} {N}", build()) }
}
mod nested { pub mod deep { pub mod one { pub fn build() -> u8 { 99 } } pub fn f() -> String { format!("{} {}", one::build(), super::super::one::build()) } } }
pub fn all() -> String { [glob_one::f(), glob_two::f(), by_name::f(), renamed::f(), variants::f(), inside::a(), inside::b(), nested::deep::f(), one::said(), two::said()].join("\n") }
#[cfg(test)] mod tests { use super::*; #[test] fn t_kinds() { let want = "Item { a: 1 } <one 1> one [Big, Small(3)] [(1, Item { a: 0 })] 244
Item { b: 2, c: 'c' } <two 2c> two [Big, Small(3)] [(1, Item { b: 0, c: '\\0' })] 500
<one 1> <two 2c> <one 102> <two 201f> 4
Item { b: 209, c: 'f' } Item { a: 53 } Big true
Small(1) Small(2) big
Item(7) 1
Item { z: \"z\" } 2
99 <one 1>
one 1
two 2"; for (a, b) in all().lines().zip(want.lines()) { assert_eq!(a, b); } assert_eq!(all(), want); } }
