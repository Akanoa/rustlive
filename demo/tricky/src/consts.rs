//! Every use of a constant is a new value. Who changes it changes his own.
#[derive(Debug, PartialEq)] pub enum Held { One(Option<u64>), Many(Vec<u64>) }
#[derive(Debug, PartialEq)] pub struct Num { held: Held, tag: [u8; 2] }
impl Num {
    pub const ZERO: Num = Num { held: Held::One(None), tag: [0, 0] };
    const TEN: Self = Num { held: Held::One(Some(10)), ..Self::ZERO };
    pub fn set(&mut self, n: u64) { self.held = Held::One(Some(n)); self.tag[0] += 1; }
    pub fn of(n: u64) -> Num { let mut b = Self::ZERO; b.set(n); b }
    pub fn zero() -> Num { Self::ZERO }
    pub fn tagged(mut self, t: u8) -> Num { self.tag[1] += t; self }
    pub fn ten(t: u8) -> Num { Self::TEN.tagged(t) }
    pub fn worth(&self) -> u64 { match &self.held { Held::One(n) => n.unwrap_or(0), Held::Many(l) => l.iter().sum() } }
}
const EMPTY: Num = Num { held: Held::Many(Vec::new()), tag: [1, 1] };
pub fn listed(n: u64) -> Num { let mut u = EMPTY; if let Held::Many(l) = &mut u.held { l.push(n) }; u }
pub struct Two { pub a: Num, pub b: Num }
pub fn two() -> Two { let mut t = Two { a: EMPTY, b: EMPTY }; t.a.set(4); t }
pub fn many(n: usize) -> Vec<u64> { let mut l = [EMPTY; 3]; if let Held::Many(l) = &mut l[n].held { l.push(7); } l.iter().map(Num::worth).collect() }
pub fn vecs(n: usize) -> [Vec<u8>; 3] { const NONE: Vec<u8> = Vec::new(); let mut l = [NONE; 3]; l[n].push(1); l }
#[derive(Debug, Clone, PartialEq)] pub struct Conf { pub name: &'static str, pub width: usize, pub marks: [bool; 3], pub kind: Kind }
#[derive(Debug, Clone, PartialEq)] pub enum Kind { Plain, Wide { by: usize } }
impl Conf { pub const USUAL: Conf = Conf { name: "usual", width: 80, marks: [false; 3], kind: Kind::Wide { by: 2 } };
    pub fn named(name: &'static str) -> Conf { Conf { name, ..Self::USUAL } }
    pub fn marked(name: &'static str, i: usize) -> Conf { let mut c = Conf { name, ..Self::USUAL }; c.marks[i] = true; if let Kind::Wide { by } = &mut c.kind { *by += i; } c }
    pub fn mark(&mut self) -> &mut Conf { self.marks[0] = true; self }
}
const MAYBE: Option<Conf> = Some(Conf::USUAL);
pub fn wider(by: usize) -> usize { let mut c = MAYBE.unwrap(); c.width += by; c.width }
pub fn taken() -> (Option<Conf>, bool) { let mut m = MAYBE; let t = m.take(); (t, m.is_none() && MAYBE.is_some()) }
pub fn kind() -> Kind { let mut k = Conf::USUAL.kind; if let Kind::Wide { by } = &mut k { *by *= 2; } k }
pub fn in_place() -> [bool; 3] { let m = Conf::USUAL.mark().marks; let c = &mut Conf::USUAL; c.width = 1; m }
pub fn matched() -> usize { match Conf::USUAL { Conf { mut width, kind: Kind::Wide { by }, .. } => { width += by; width } _ => 0 } }
pub const CONFS: [Conf; 2] = [Conf::USUAL, Conf { name: "b", width: 3, marks: [true; 3], kind: Kind::Plain }];
pub fn widths(by: usize) -> Vec<usize> { let mut l = vec![]; for mut c in CONFS { c.width += by; l.push(c.width); } l }
pub fn names() -> String { CONFS.iter().map(|c| c.name).collect::<Vec<_>>().join(" ") + CONFS[1].name + if CONFS[0] == Conf::USUAL { "!" } else { "?" } }
pub fn chosen(wide: bool) -> Conf { let mut c = if wide { Conf::USUAL } else { CONFS[1].clone() }; c.mark(); c.width += 1; c }
pub trait Start { const FIRST: Self; fn step(&mut self); }
impl Start for Conf { const FIRST: Conf = Conf::USUAL; fn step(&mut self) { self.width += 1; } }
impl Start for u8 { const FIRST: u8 = 1; fn step(&mut self) { *self *= 2; } }
pub fn stepped<T: Start>(n: usize) -> T { let mut t = T::FIRST; for _ in 0..n { t.step(); } t }
pub fn counted() -> usize { use std::cell::Cell; const C: Cell<usize> = Cell::new(1); C.set(5); let c = C; c.set(c.get() + 1); c.get() * 10 + C.get() }
pub fn swapped(n: &mut Num) -> Num { std::mem::replace(n, Num::ZERO) }
/// Operators as functions, on a type that has several, and on a number.
#[derive(Debug, Clone, PartialEq)] pub struct Sum { all: Vec<u64> }
impl Sum { const NONE: Sum = Sum { all: Vec::new() }; fn total(&self) -> u64 { self.all.iter().sum() } }
impl std::ops::Add<u64> for Sum { type Output = Sum; fn add(mut self, n: u64) -> Sum { self.all.push(n); self } }
impl std::ops::Add<&Sum> for Sum { type Output = Sum; fn add(mut self, o: &Sum) -> Sum { self.all.extend(&o.all); self } }
impl std::ops::RemAssign<&Sum> for u32 { fn rem_assign(&mut self, by: &Sum) { *self = match by.total() { 0 => *self, t => *self % t as u32 }; } }
impl std::ops::Rem<&Sum> for u32 { type Output = u32; fn rem(mut self, by: &Sum) -> u32 { self %= by; self } }
pub fn summed<T, I: Iterator<Item = T>>(l: I) -> Sum where Sum: std::ops::Add<T, Output = Sum> { use std::ops::Add; l.fold(Sum::NONE, <Sum>::add) }
pub fn sums(l: &[u64]) -> (Sum, Sum) { use std::ops::Add; let a = l.iter().copied().fold(Sum::NONE, <Sum as std::ops::Add<u64>>::add); let b = [a.clone(), a.clone()]; (a, b.iter().fold(Sum::NONE, <Sum>::add)) }
pub fn first<T: Start>() -> T { <T as Start>::FIRST }
pub fn firsts() -> (usize, u8) { let mut c = <Conf as Start>::FIRST; c.step(); (c.width, <u8 as Start>::FIRST) }
/// Both start and `Iterator` are written out.
pub fn order(a: &[u64], b: &[u64]) -> (std::cmp::Ordering, bool, Vec<(u64, u64)>) { let l = std::iter::zip(a, b.iter().rev()).map(|(a, b)| (*a, *b)).collect(); (Iterator::cmp(a.iter().rev(), b.iter().rev()), Iterator::eq(a.iter(), b), l) }
pub fn over(a: &mut [u64], b: &[u64]) { use std::iter::zip; zip(a, b).for_each(|(a, b)| *a += b); }
/// An own `DerefMut` as an argument: `&mut self.data` is a `&mut [u64]` there. And two of them in a `Cow` or a `Box`.
#[derive(Debug, PartialEq, Eq, Clone)] pub struct Big { data: Digits }
#[derive(Debug, PartialEq, Eq, Clone)] pub enum Digits { In(Option<u64>), Heap(Vec<u64>) }
impl std::ops::Deref for Digits { type Target = [u64]; fn deref(&self) -> &[u64] { match self { Digits::In(None) => &[], Digits::In(Some(x)) => std::slice::from_ref(x), Digits::Heap(l) => l } } }
impl std::ops::DerefMut for Digits { fn deref_mut(&mut self) -> &mut [u64] { match self { Digits::In(None) => &mut [], Digits::In(Some(x)) => std::slice::from_mut(x), Digits::Heap(l) => l } } }
impl PartialOrd for Big { fn partial_cmp(&self, o: &Big) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Big { fn cmp(&self, o: &Big) -> std::cmp::Ordering { self.data.len().cmp(&o.data.len()).then_with(|| Iterator::cmp(self.data.iter().rev(), o.data.iter().rev())) } }
type Double = u128;
fn carried(a: u64, b: u64, acc: &mut Double) -> u64 { *acc += a as Double; *acc += b as Double; let lo = *acc as u64; *acc >>= 64; lo }
pub fn add_to(a: &mut [u64], b: &[u64]) -> u64 { let mut carry = 0; for (a, b) in a.iter_mut().zip(b) { *a = carried(*a, *b, &mut carry); } carry as u64 }
impl Big {
    const ZERO: Big = Big { data: Digits::In(None) };
    pub fn of(l: &[u64]) -> Big { let mut b = Self::ZERO; match l { [] => {} [x] => b.data = Digits::In(Some(*x)), l => b.data = Digits::Heap(l.to_vec()) } b }
    pub fn plus(&mut self, b: &[u64]) -> u64 { add_to(&mut self.data, b) + add_to(&mut self.data[..1], &[1]) }
    fn digits(&mut self) -> &mut Digits { &mut self.data }
    pub fn more(&mut self, b: &Big) -> u64 { add_to(self.digits(), &b.data) + add_to(lent(&mut self.data), b.shown()) }
    fn shown(&self) -> &Digits { &self.data }
    pub fn sum(a: &[u64], b: &[u64]) -> Big { let mut n = Big { data: Digits::Heap(vec![0; a.len().max(b.len()) + 1]) }; add_to(&mut n.data, a); add_to(&mut *n.data, b); n.data[0] += 1; n }
}
fn lent(d: &mut Digits) -> &mut Digits { d }
pub fn compared(a: std::borrow::Cow<Big>, b: &Big) -> (std::cmp::Ordering, bool, bool) { use std::borrow::Cow; let b = Cow::Borrowed(b); (a.cmp(&b), a < b, Box::new(a.into_owned()) == Box::new(b.into_owned())) }
static WORDS: [&str; 2] = ["a", "b"];
pub fn words() -> String { let mut w = WORDS; w[0] = "z"; w.concat() + &WORDS.concat() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_numbers() { for _ in 0..2 { assert_eq!((Num::of(3).held, Num::of(5).tag), (Held::One(Some(3)), [1, 0])); assert_eq!(Num::zero(), Num { held: Held::One(None), tag: [0, 0] }); assert_eq!((Num::ten(2), Num::ten(3).tag), (Num { held: Held::One(Some(10)), tag: [0, 2] }, [0, 3])); } }
    #[test] fn t_lists() { for n in [1, 2] { assert_eq!(listed(n).held, Held::Many(vec![n])); let t = two(); assert_eq!((t.a.held, t.b.held, t.b.tag), (Held::One(Some(4)), Held::Many(vec![]), [1, 1])); } assert_eq!((many(1), many(2)), (vec![0, 7, 0], vec![0, 0, 7])); assert_eq!((vecs(0), vecs(2)), ([vec![1], vec![], vec![]], [vec![], vec![], vec![1]])); }
    #[test] fn t_confs() {
        for _ in 0..2 {
            assert_eq!((Conf::marked("x", 1).marks, Conf::marked("x", 2).kind, Conf::named("y")), ([false, true, false], Kind::Wide { by: 4 }, Conf { name: "y", width: 80, marks: [false; 3], kind: Kind::Wide { by: 2 } }));
            assert_eq!((wider(1), wider(2)), (81, 82)); assert_eq!(taken(), (Some(Conf::USUAL), true)); assert_eq!(kind(), Kind::Wide { by: 4 }); assert_eq!((in_place(), matched()), ([true, false, false], 82));
            assert_eq!((widths(1), names()), (vec![81, 4], "usual bb!".into())); assert_eq!((chosen(true).width, chosen(false).width, chosen(true).marks), (81, 4, [true, false, false]));
        }
    }
    #[test] fn t_operators() {
        assert_eq!((summed([1, 2].into_iter()).all, summed([Sum { all: vec![3] }, Sum { all: vec![4, 5] }].iter()).all), (vec![1, 2], vec![3, 4, 5])); let (a, b) = sums(&[6, 7]); assert_eq!((a.all, b.all), (vec![6, 7], vec![6, 7, 6, 7]));
        assert_eq!((17 % &Sum { all: vec![2, 3] }, 17 % &Sum::NONE), (2, 17)); assert_eq!((first::<Conf>().width, first::<u8>(), firsts()), (80, 1, (81, 1)));
        use std::cmp::Ordering::*; assert_eq!(order(&[1, 2], &[1, 3]), (Less, false, vec![(1, 3), (2, 1)])); assert_eq!((order(&[1], &[1]).0, order(&[1], &[1]).1), (Equal, true)); let mut l = [1, 2]; over(&mut l, &[10, 20]); assert_eq!(l, [11, 22]);
    }
    #[test] fn t_digits() {
        let (mut a, mut b) = (Big::of(&[u64::MAX, 1]), Big::of(&[4])); assert_eq!((a.plus(&[1, 1]), b.plus(&[3]), &a.data[..], &b.data), (0, 0, &[1, 3][..], &Digits::In(Some(8)))); assert_eq!(Big::sum(&[5], &[6, 7]), Big::of(&[12, 7, 0])); assert_eq!(Big::of(&[]), Big::ZERO); let (mut c, d) = (Big::of(&[1, 2]), Big::of(&[10, 20])); assert_eq!((c.more(&d), c), (0, Big::of(&[21, 42])));
        use std::{borrow::Cow, cmp::Ordering::*}; assert_eq!((compared(Cow::Borrowed(&a), &b), compared(Cow::Owned(b.clone()), &b)), ((Greater, false, false), (Equal, false, true)));
    }
    #[test] fn t_others() { assert_eq!((stepped::<Conf>(2).width, stepped::<Conf>(3).width, stepped::<u8>(3)), (82, 83, 8)); assert_eq!((counted(), counted()), (21, 21)); let mut n = Num::of(2); assert_eq!((swapped(&mut n).worth(), swapped(&mut n).worth(), n), (2, 0, Num::ZERO)); assert_eq!((words(), words()), ("zbab".into(), "zbab".into())); }
}
