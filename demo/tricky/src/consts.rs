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
    #[test] fn t_others() { assert_eq!((stepped::<Conf>(2).width, stepped::<Conf>(3).width, stepped::<u8>(3)), (82, 83, 8)); assert_eq!((counted(), counted()), (21, 21)); let mut n = Num::of(2); assert_eq!((swapped(&mut n).worth(), swapped(&mut n).worth(), n), (2, 0, Num::ZERO)); assert_eq!((words(), words()), ("zbab".into(), "zbab".into())); }
}
