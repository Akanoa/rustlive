use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

/// Integer types. `Lit` is an integer literal whose type is not pinned down yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum T { Lit, I8, I16, I32, I64, Isize, U8, U16, U32, U64, Usize }

impl T {
    pub fn parse(s: &str) -> Option<T> {
        Some(match s {
            "i8" => T::I8, "i16" => T::I16, "i32" => T::I32, "i64" => T::I64, "isize" => T::Isize,
            "u8" => T::U8, "u16" => T::U16, "u32" => T::U32, "u64" => T::U64, "usize" => T::Usize,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            T::I8 => "i8", T::I16 => "i16", T::I32 | T::Lit => "i32", T::I64 => "i64", T::Isize => "isize",
            T::U8 => "u8", T::U16 => "u16", T::U32 => "u32", T::U64 => "u64", T::Usize => "usize",
        }
    }
    pub fn big(self) -> bool { matches!(self, T::U64 | T::Usize) }
    pub fn signed(self) -> bool { !matches!(self, T::U8 | T::U16 | T::U32 | T::U64 | T::Usize) }
    pub fn bits(self) -> u32 {
        match self { T::I8 | T::U8 => 8, T::I16 | T::U16 => 16, T::I32 | T::U32 | T::Lit => 32, _ => 64 }
    }
    pub fn wide(self, x: i64) -> i128 { if self.big() { x as u64 as i128 } else { x as i128 } }
    pub fn min(self) -> i128 { if self.signed() { -(1i128 << (self.bits() - 1)) } else { 0 } }
    pub fn max(self) -> i128 { if self.signed() { (1i128 << (self.bits() - 1)) - 1 } else { (1i128 << self.bits()) - 1 } }
    pub fn fits(self, x: i128) -> bool {
        if self == T::Lit { return x >= i64::MIN as i128 && x <= i64::MAX as i128; }
        x >= self.min() && x <= self.max()
    }
    pub fn wrap(self, x: i128) -> i64 {
        match self {
            T::I8 => x as i8 as i64, T::I16 => x as i16 as i64, T::I32 | T::Lit => x as i32 as i64,
            T::U8 => x as u8 as i64, T::U16 => x as u16 as i64, T::U32 => x as u32 as i64,
            _ => x as i64,
        }
    }
}

#[derive(Clone)]
pub enum V {
    Unit,
    Bool(bool),
    Char(char),
    Int(i64, T),
    F(f64),
    Str(Rc<str>),
    S(Rc<RefCell<String>>),
    A(Rc<Arr>),
    D(Rc<Data>),
    M(Rc<MapV>),
    It(Rc<RefCell<It>>),
    Clo(Rc<Clo>),
    FnP(u32),
    Ctor(u32, u32),
    Range(Rc<(V, V, bool)>),
    /// A value owned by compiled code: a pool, a response, a pending future...
    Ext(Rc<Ext>),
    // `&mut` to something that has no identity of its own (ints, bools, ...).
    // The borrow checker guarantees the target outlives the reference.
    PStack(u32),
    PField(Rc<Data>, u32),
    PIdx(Rc<Arr>, u32),
    PMap(Rc<(Rc<MapV>, V)>),
}

pub struct Ext { pub kind: &'static str, pub v: RefCell<Option<Box<dyn std::any::Any>>> }
impl Ext {
    pub fn new<X: 'static>(kind: &'static str, x: X) -> V { V::Ext(Rc::new(Ext { kind, v: RefCell::new(Some(Box::new(x))) })) }
    pub fn take<X: 'static>(&self) -> Option<X> { let b = self.v.borrow_mut().take()?; match b.downcast::<X>() { Ok(x) => Some(*x), Err(b) => { *self.v.borrow_mut() = Some(b); None } } }
    pub fn with<X: 'static, Y>(&self, f: impl FnOnce(&mut X) -> Y) -> Option<Y> { self.v.borrow_mut().as_mut()?.downcast_mut::<X>().map(f) }
}
pub struct Arr { pub v: RefCell<Vec<V>>, pub copy: bool }
pub struct Data { pub tid: u32, pub var: Cell<u32>, pub f: RefCell<Vec<V>> }
pub struct MapV { pub m: RefCell<BTreeMap<K, V>>, pub set: bool }
pub struct Clo { pub code: Rc<crate::lower::CloCode>, pub base: usize, pub env: Option<RefCell<Vec<V>>> }

pub const TUPLE: u32 = 0;
pub const OPTION: u32 = 1;
pub const RESULT: u32 = 2;
pub const ORDERING: u32 = 3;
pub const ENTRY: u32 = 4;
pub const ERROR: u32 = 5; // message, kind, cause
pub const UUID: u32 = 6;
pub const TIME: u32 = 7;

pub enum It {
    Range(i64, i64, T),
    RevRange(i64, i64, T),
    Arr(Rc<Arr>, usize, bool),
    Own(VecDeque<V>),
    Chars(Rc<str>, usize),
    Map(Box<It>, V),
    Filter(Box<It>, V),
    FilterMap(Box<It>, V),
    FlatMap(Box<It>, Option<V>, Option<Box<It>>),
    Enumerate(Box<It>, i64),
    Zip(Box<It>, Box<It>),
    Take(Box<It>, usize),
    Skip(Box<It>, usize),
    Chain(Box<It>, Box<It>, bool),
    TakeWhile(Box<It>, V, bool),
    SkipWhile(Box<It>, V, bool),
    StepBy(Box<It>, usize, bool),
    Peek(Box<It>, Option<Option<V>>),
    Cloned(Box<It>),
    Dyn(V),
    RepeatWith(V),
}

pub struct K(pub V);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { cmp_v(&self.0, &o.0) == Ordering::Equal } }
impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> Ordering { cmp_v(&self.0, &o.0) } }

pub fn str_of(v: &V) -> Option<Rc<str>> {
    match v { V::Str(s) => Some(s.clone()), V::S(s) => Some(Rc::from(s.borrow().as_str())), _ => None }
}

/// Structural comparison, i.e. what `#[derive(PartialOrd)]` gives.
pub fn cmp_v(a: &V, b: &V) -> Ordering {
    match (a, b) {
        (V::Int(x, t), V::Int(y, u)) => if t.big() || u.big() { (*x as u64).cmp(&(*y as u64)) } else { x.cmp(y) },
        (V::F(x), V::F(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (V::Bool(x), V::Bool(y)) => x.cmp(y),
        (V::Char(x), V::Char(y)) => x.cmp(y),
        (V::Str(x), V::Str(y)) => x.cmp(y),
        (V::Str(x), V::S(y)) => (**x).cmp(y.borrow().as_str()),
        (V::S(x), V::Str(y)) => x.borrow().as_str().cmp(y),
        (V::S(x), V::S(y)) => if Rc::ptr_eq(x, y) { Ordering::Equal } else { x.borrow().cmp(&y.borrow()) },
        (V::A(x), V::A(y)) => cmp_s(&x.v.borrow(), &y.v.borrow()),
        (V::D(x), V::D(y)) => x.var.get().cmp(&y.var.get()).then_with(|| cmp_s(&x.f.borrow(), &y.f.borrow())),
        (V::M(x), V::M(y)) => {
            let (x, y) = (x.m.borrow(), y.m.borrow());
            for ((k1, v1), (k2, v2)) in x.iter().zip(y.iter()) {
                let o = k1.cmp(k2).then_with(|| cmp_v(v1, v2));
                if o != Ordering::Equal { return o; }
            }
            x.len().cmp(&y.len())
        }
        (V::Range(x), V::Range(y)) => cmp_v(&x.0, &y.0).then_with(|| cmp_v(&x.1, &y.1)),
        _ => Ordering::Equal,
    }
}
fn cmp_s(a: &[V], b: &[V]) -> Ordering {
    for (x, y) in a.iter().zip(b) { let o = cmp_v(x, y); if o != Ordering::Equal { return o; } }
    a.len().cmp(&b.len())
}

pub fn some(v: V) -> V { data(OPTION, 1, vec![v]) }
pub fn none() -> V { data(OPTION, 0, vec![]) }
pub fn opt(v: Option<V>) -> V { match v { Some(v) => some(v), None => none() } }
pub fn ok(v: V) -> V { data(RESULT, 0, vec![v]) }
pub fn err(v: V) -> V { data(RESULT, 1, vec![v]) }
pub fn tuple(v: Vec<V>) -> V { data(TUPLE, 0, v) }
pub fn data(tid: u32, var: u32, f: Vec<V>) -> V { V::D(Rc::new(Data { tid, var: Cell::new(var), f: RefCell::new(f) })) }
pub fn string(s: impl Into<String>) -> V { V::S(Rc::new(RefCell::new(s.into()))) }
pub fn sstr(s: &str) -> V { V::Str(Rc::from(s)) }
pub fn arr(v: Vec<V>) -> V { V::A(Rc::new(Arr { v: RefCell::new(v), copy: false })) }
pub fn us(n: usize) -> V { V::Int(n as i64, T::Usize) }
pub fn map(m: BTreeMap<K, V>, set: bool) -> V { V::M(Rc::new(MapV { m: RefCell::new(m), set })) }
pub fn ord(o: Ordering) -> V { data(ORDERING, match o { Ordering::Less => 0, Ordering::Equal => 1, _ => 2 }, vec![]) }
pub fn it(i: It) -> V { V::It(Rc::new(RefCell::new(i))) }

impl V {
    pub fn is_ptr(&self) -> bool { matches!(self, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) }
    /// Has its own identity, so `&mut` can just share it.
    pub fn is_obj(&self) -> bool { matches!(self, V::S(_) | V::A(_) | V::D(_) | V::M(_) | V::It(_) | V::Ext(_)) }
    pub fn deep(&self) -> V {
        match self {
            V::S(s) => string(s.borrow().clone()),
            V::A(a) => V::A(Rc::new(Arr { v: RefCell::new(a.v.borrow().iter().map(V::deep).collect()), copy: a.copy })),
            V::D(d) => data(d.tid, d.var.get(), d.f.borrow().iter().map(V::deep).collect()),
            V::M(m) => map(m.m.borrow().iter().map(|(k, v)| (K(k.0.deep()), v.deep())).collect(), m.set),
            V::It(i) => it(i.borrow().dup()),
            v => v.clone(),
        }
    }
}
impl It {
    pub fn dup(&self) -> It {
        let b = |i: &Box<It>| Box::new(i.dup());
        match self {
            It::Range(a, e, t) => It::Range(*a, *e, *t),
            It::RevRange(a, e, t) => It::RevRange(*a, *e, *t),
            It::Arr(a, i, m) => It::Arr(a.clone(), *i, *m),
            It::Own(q) => It::Own(q.clone()),
            It::Chars(s, i) => It::Chars(s.clone(), *i),
            It::Map(i, f) => It::Map(b(i), f.clone()),
            It::Filter(i, f) => It::Filter(b(i), f.clone()),
            It::FilterMap(i, f) => It::FilterMap(b(i), f.clone()),
            It::FlatMap(i, f, c) => It::FlatMap(b(i), f.clone(), c.as_ref().map(b)),
            It::Enumerate(i, n) => It::Enumerate(b(i), *n),
            It::Zip(x, y) => It::Zip(b(x), b(y)),
            It::Take(i, n) => It::Take(b(i), *n),
            It::Skip(i, n) => It::Skip(b(i), *n),
            It::Chain(x, y, d) => It::Chain(b(x), b(y), *d),
            It::TakeWhile(i, f, d) => It::TakeWhile(b(i), f.clone(), *d),
            It::SkipWhile(i, f, d) => It::SkipWhile(b(i), f.clone(), *d),
            It::StepBy(i, n, d) => It::StepBy(b(i), *n, *d),
            It::Peek(i, p) => It::Peek(b(i), p.clone()),
            It::Cloned(i) => It::Cloned(b(i)),
            It::Dyn(v) => It::Dyn(v.deep()),
            It::RepeatWith(f) => It::RepeatWith(f.clone()),
        }
    }
}

/// Errors coming from compiled code (sqlx, anyhow, parse errors...).
pub fn error(msg: impl AsRef<str>, kind: &str, cause: V) -> V { data(ERROR, 0, vec![sstr(msg.as_ref()), sstr(kind), cause]) }
