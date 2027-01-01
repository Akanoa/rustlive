//! `u128` and `i128`. They are rare, and with them inside of `V::Int` every value would be larger.
//! So they are behind a pointer, and never change: a calculation gives a new one.
use crate::eval::{pn, un, M, R};
use crate::lower::Op;
use crate::value::{none, some, T, V};
use std::{cmp::Ordering, fmt, rc::Rc};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wide { I(i128), U(u128) }
use Wide::{I, U};
macro_rules! each { ($w:expr, $x:ident => $e:expr) => { match $w { I($x) => $e, U($x) => $e } } }

/// The Rust that the app was built with: 97 for 1.97.
pub static RUST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn minor(v: &str) -> u32 { v.split('.').nth(1).and_then(|n| n.parse().ok()).unwrap_or(0) }
/// `i32::pow` says this since Rust 1.98.
pub fn no_power() -> &'static str {
    #[cfg(feature = "cli")] if RUST.load(std::sync::atomic::Ordering::Relaxed) == 0 { RUST.store(minor(&crate::ws::rustc_version()), std::sync::atomic::Ordering::Relaxed); }
    if RUST.load(std::sync::atomic::Ordering::Relaxed) >= 98 { "attempt to exponentiate with overflow" } else { "attempt to multiply with overflow" }
}
pub fn is(name: &str) -> bool { matches!(name, "u128" | "i128") }
pub fn w(x: Wide) -> V { V::W(Rc::new(x)) }
/// `170141183460469231731687303715884105728`, as one of these. With a `-` in front it is an `i128`, too.
pub fn read(digits: &str, name: &str) -> Option<V> { let n = digits.parse::<u128>().ok()?; Some(w(if name == "i128" { I(n as i128) } else { U(n) })) }
/// `MAX`, `MIN` or `BITS` of one.
pub fn limit(t: &str, name: &str) -> Option<V> { if !is(t) { return None; } Some(match (name, t) { ("MAX", "i128") => w(I(i128::MAX)), ("MAX", _) => w(U(u128::MAX)), ("MIN", "i128") => w(I(i128::MIN)), ("MIN", _) => w(U(0)), ("BITS", _) => V::Int(128, T::U32), _ => return None }) }
/// Makes a plain `5` what it has to be, and does `as u128`.
pub fn cast(v: &V, name: &str) -> Option<V> {
    let of = |n: i128| if name == "i128" { I(n) } else { U(n as u128) };
    Some(w(match v { V::Int(x, t) => of(t.wide(*x)), V::W(x) => each!(**x, n => of(n as i128)), V::F(f) => if name == "i128" { I(*f as i128) } else { U(*f as u128) }, V::F32(f) => if name == "i128" { I(*f as i128) } else { U(*f as u128) }, V::Char(c) => of(*c as i128), V::Bool(b) => of(*b as i128), _ => return None }))
}
/// A number without a type that meets a field or a variable of this type.
pub fn typed(v: &mut V, name: &str) { if let (V::Int(_, T::Lit), true) = (&*v, is(name)) { if let Some(n) = cast(v, name) { *v = n; } } }

impl Wide {
    pub fn name(self) -> &'static str { match self { I(_) => "i128", U(_) => "u128" } }
    /// All its bits.
    pub fn bits(self) -> i128 { each!(self, x => x as i128) }
    pub fn float(self) -> f64 { each!(self, x => x as f64) }
    pub fn float32(self) -> f32 { each!(self, x => x as f32) }
    /// How far to shift, or how often to multiply.
    pub fn count(self) -> u32 { each!(self, x => u32::try_from(x).unwrap_or(u32::MAX)) }
    /// The other side of a calculation with this one.
    pub fn with(self, v: &V) -> Option<Wide> { match (self, v) { (_, V::W(x)) => Some(**x), (I(_), V::Int(n, t)) => Some(I(t.wide(*n))), (U(_), V::Int(n, t)) => Some(U(t.wide(*n) as u128)), _ => None } }
    pub fn not(self) -> Wide { match self { I(x) => I(!x), U(x) => U(!x) } }
    pub fn neg(self) -> Option<Wide> { match self { I(x) => x.checked_neg().map(I), U(_) => None } }
    pub fn order(self, o: Wide) -> Ordering { match (self, o) { (I(x), I(y)) => x.cmp(&y), (U(x), U(y)) => x.cmp(&y), (I(x), U(y)) => if x < 0 { Ordering::Less } else { (x as u128).cmp(&y) }, (U(_), I(_)) => o.order(self).reverse() } }
    /// `None`: that is too much for it, or a division by zero.
    pub fn calculate(self, op: Op, o: Wide) -> Option<V> {
        macro_rules! with { ($x:expr, $y:expr, $k:ident) => { { let (x, y) = ($x, $y); w($k(match op { Op::Add => x.checked_add(y)?, Op::Sub => x.checked_sub(y)?, Op::Mul => x.checked_mul(y)?, Op::Div => x.checked_div(y)?, Op::Rem => x.checked_rem(y)?, Op::And => x & y, Op::Or => x | y, Op::Xor => x ^ y, _ => return None })) } } }
        let c = self.order(o);
        Some(match op {
            Op::Eq => V::Bool(c.is_eq()), Op::Ne => V::Bool(c.is_ne()), Op::Lt => V::Bool(c.is_lt()), Op::Le => V::Bool(c.is_le()), Op::Gt => V::Bool(c.is_gt()), Op::Ge => V::Bool(c.is_ge()),
            _ => match (self, o) { (I(x), I(y)) => with!(x, y, I), (U(x), U(y)) => with!(x, y, U), (I(x), U(y)) => with!(x, y as i128, I), (U(x), I(y)) => with!(x, y as u128, U) },
        })
    }
    pub fn shift(self, left: bool, n: u32) -> Option<V> { Some(w(match (self, left) { (I(x), true) => I(x.checked_shl(n)?), (I(x), _) => I(x.checked_shr(n)?), (U(x), true) => U(x.checked_shl(n)?), (U(x), _) => U(x.checked_shr(n)?) })) }
    /// One step of `self..end`, from the front or from the back.
    pub fn step(&mut self, end: &mut Wide, back: bool) -> Option<V> {
        macro_rules! go { ($a:expr, $b:expr, $k:ident) => { { if *$a >= *$b { return None; } if back { *$b -= 1; Some(w($k(*$b))) } else { *$a += 1; Some(w($k(*$a - 1))) } } } }
        match (self, end) { (I(a), I(b)) => go!(a, b, I), (U(a), U(b)) => go!(a, b, U), _ => None }
    }
    /// One more, for the end of an `a..=b`.
    pub fn next(self) -> Option<Wide> { match self { I(x) => x.checked_add(1).map(I), U(x) => x.checked_add(1).map(U) } }
    pub fn left(self, end: Wide) -> usize { match (self, end) { (I(a), I(b)) => usize::try_from(b.saturating_sub(a).max(0)).unwrap_or(usize::MAX), (U(a), U(b)) => usize::try_from(b.saturating_sub(a)).unwrap_or(usize::MAX), _ => 0 } }
    /// `Err`: it does not fit, and that operation says how.
    pub fn method(self, m: M, a: &[V]) -> R<Result<Option<V>, Op>> {
        let n = a.first().map_or(0, |v| match v { V::Int(n, _) => *n as u32, V::W(x) => x.count(), _ => 0 });
        let count = |n: u32| V::Int(n as i64, T::U32);
        // Those with a number of another type, or with none.
        macro_rules! own { ($x:expr, $k:ident) => { { let x = $x; match m {
            M::pow => match x.checked_pow(n) { Some(x) => w($k(x)), None => return pn(no_power()) },
            M::count_ones => count(x.count_ones()), M::leading_zeros => count(x.leading_zeros()), M::trailing_zeros => count(x.trailing_zeros()),
            M::rotate_left => w($k(x.rotate_left(n))), M::rotate_right => w($k(x.rotate_right(n))), M::wrapping_neg => w($k(x.wrapping_neg())),
            _ => return Ok(Ok(None)),
        } } } }
        macro_rules! two { ($x:expr, $y:expr, $k:ident) => { { let (x, y) = ($x, $y); let opt = |x: Option<_>| x.map_or_else(none, |x| some(w($k(x)))); match m {
            M::min => w($k(x.min(y))), M::max => w($k(x.max(y))), M::abs_diff => w(U(x.abs_diff(y))),
            M::wrapping_add => w($k(x.wrapping_add(y))), M::wrapping_sub => w($k(x.wrapping_sub(y))), M::wrapping_mul => w($k(x.wrapping_mul(y))),
            M::checked_add => opt(x.checked_add(y)), M::checked_sub => opt(x.checked_sub(y)), M::checked_mul => opt(x.checked_mul(y)), M::checked_div => opt(x.checked_div(y)),
            M::saturating_add => w($k(x.saturating_add(y))), M::saturating_sub => w($k(x.saturating_sub(y))), M::saturating_mul => w($k(x.saturating_mul(y))),
            M::rem_euclid => return Ok(x.checked_rem_euclid(y).map(|x| Some(w($k(x)))).ok_or(Op::Rem)), M::div_euclid => return Ok(x.checked_div_euclid(y).map(|x| Some(w($k(x)))).ok_or(Op::Div)),
            _ => return Ok(Ok(None)),
        } } } }
        Ok(Ok(Some(match (self, m) {
            (I(x), M::abs) => match x.checked_abs() { Some(x) => w(I(x)), None => return pn("attempt to negate with overflow") }, (I(x), M::signum) => w(I(x.signum())),
            (U(x), M::is_power_of_two) => V::Bool(x.is_power_of_two()),
            (_, M::clamp) => { let (Some(a), Some(b)) = (a.first().and_then(|v| self.with(v)), a.get(1).and_then(|v| self.with(v))) else { return un("clamp") }; w(if self.order(a).is_lt() { a } else if self.order(b).is_gt() { b } else { self }) }
            (I(x), M::pow | M::count_ones | M::leading_zeros | M::trailing_zeros | M::rotate_left | M::rotate_right | M::wrapping_neg) => own!(x, I),
            (U(x), M::pow | M::count_ones | M::leading_zeros | M::trailing_zeros | M::rotate_left | M::rotate_right | M::wrapping_neg) => own!(x, U),
            _ => match (self, a.first().and_then(|v| self.with(v))) { (I(x), Some(I(y))) => two!(x, y, I), (U(x), Some(U(y))) => two!(x, y, U), _ => return Ok(Ok(None)) },
        })))
    }
}
impl fmt::Display for Wide { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { each!(self, x => fmt::Display::fmt(x, f)) } }
