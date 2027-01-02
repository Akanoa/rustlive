//! Turns one function's syntax tree into a compact tree with resolved slots.
//! This is the only per-function "compile" step, and it runs on first call.
use crate::prog::*;
use crate::value::*;
use std::cell::Cell;
use std::rc::Rc;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op { Add, Sub, Mul, Div, Rem, And, Or, Xor, Shl, Shr, Eq, Ne, Lt, Le, Gt, Ge }

/// Whose method it is, if rustc said so.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum To { /** Nobody said: the value decides. */ Any, /** This function of ours. */ Ours(u32), /** One of `std`, whatever we have under that name. */ Std, /** That of a trait, for a `T`. */ Bound, /** With a `T` in what it takes: `number.serialize(to)`. */ Here }
pub struct Who { pub to: To, /** What rustc has in front of the dot, by its name: `Vec` and not the `Arc` that it is in. */ pub on: Option<Rc<str>>, /** The type that had it last time, and the function. */ pub hit: Cell<(u32, u32)>, /** Which compiled version of a generic function of ours, see `Site`. */ pub which: Option<Rc<str>>, /** Rustc knows it all, and there is no `T` in it. */ pub plain: bool }
impl Who { pub fn any() -> Who { Who::is(To::Any) } pub fn is(to: To) -> Who { Who { to, on: None, which: None, hit: Cell::new((u32::MAX, 0)), plain: false } } }
pub struct FieldRef { pub name: Rc<str>, pub cache: Cell<(u32, u32)> }
pub enum Pl { Local(u32), Field(Box<N>, FieldRef), Index(Box<N>, Box<N>), /** Is it surely no `Deref` of a type? */ Deref(Box<N>, bool), Temp(Box<N>), Wild, Tuple(Vec<Pl>) }

pub enum P {
    Wild,
    Bind(u32, Rc<Cell<bool>>, Option<Box<P>>),
    /// One with a value of its own: `(_, span)` out of something that stays where it is.
    Copy(u32, Option<Box<P>>),
    Lit(V),
    Range(Option<V>, Option<V>, bool),
    Data(u32, u32, Vec<(u32, P)>),
    Seq(Vec<P>, Option<usize>, Option<u32>, bool), // items, position of `..`, slot for `rest @ ..`, tuple?
    Or(Vec<P>),
    Eq(Rc<str>), // a value only compiled code knows, like `ErrorKind::NotFound`
    Is(Box<N>), // a `const` of ours
    Within(Box<(Option<N>, Option<N>)>, bool), // a range between those
    Undo(Rc<str>, Vec<P>), // a parameter that only compiled code can take apart, and the names in it
    Bad, // not supported: reported when reached, never silently skipped
}
/// `.fold(0.0, f64::max)`: how many arguments a function of `std` takes that is handed over by name.
fn takes(t: &str, name: &str) -> u32 {
    if matches!(name, "default" | "now") || name == "new" && !matches!(t, "Box" | "Rc" | "Arc" | "Cell" | "RefCell" | "Mutex" | "RwLock" | "Some" | "Cow" | "Wrapping" | "Reverse" | "Path" | "OsStr") { return 0; }
    let n = name.strip_prefix("wrapping_").or(name.strip_prefix("saturating_")).or(name.strip_prefix("checked_")).or(name.strip_prefix("overflowing_")).unwrap_or(name);
    if matches!(n, "max" | "min" | "add" | "sub" | "mul" | "div" | "rem" | "pow" | "powf" | "powi" | "atan2" | "hypot" | "copysign" | "shl" | "shr" | "rem_euclid" | "div_euclid" | "abs_diff" | "eq" | "ne" | "lt" | "le" | "gt" | "ge" | "cmp" | "partial_cmp" | "total_cmp" | "bitand" | "bitor" | "bitxor" | "push" | "push_str" | "push_back" | "extend" | "append" | "contains" | "starts_with" | "ends_with" | "eq_ignore_ascii_case" | "join" | "chain" | "zip") { 2 } else { 1 }
}
fn f64_const(n: &str) -> Option<f64> { use std::f64::consts::*; Some(match n { "PI" => PI, "E" => E, "TAU" => TAU, "SQRT_2" => SQRT_2, "LN_2" => LN_2, "LN_10" => LN_10, "FRAC_PI_2" => FRAC_PI_2, "FRAC_PI_4" => FRAC_PI_4, "FRAC_1_SQRT_2" => FRAC_1_SQRT_2, _ => return None }) }
/// Is there something in it that is not supported?
fn is_bad(p: &P) -> bool { match p { P::Bad => true, P::Bind(_, _, Some(q)) | P::Copy(_, Some(q)) => is_bad(q), P::Data(_, _, l) => l.iter().any(|q| is_bad(&q.1)), P::Seq(l, ..) | P::Or(l) => l.iter().any(is_bad), _ => false } }
/// The variables of a pattern, in order.
pub fn names_in(p: &Pat) -> Vec<String> {
    struct F(Vec<String>);
    impl<'a> syn::visit::Visit<'a> for F { fn visit_pat_ident(&mut self, i: &'a PatIdent) { let n = i.ident.to_string(); if !n.starts_with(|c: char| c.is_uppercase()) { self.0.push(n); } syn::visit::visit_pat_ident(self, i); } }
    let mut f = F(vec![]); syn::visit::Visit::visit_pat(&mut f, p); f.0
}

pub struct Spec { pub arg: Option<usize>, pub lit: String, pub debug: bool, pub alt: bool, pub plus: bool, pub zero: bool, pub fill: char, pub align: char, pub width: Option<Cnt>, pub prec: Option<Cnt>, pub kind: char }
#[derive(Clone, Copy)]
pub enum Cnt { N(usize), Arg(usize) }
#[derive(Clone, Copy, PartialEq)]
pub enum FK { Str, Print, Println, Eprint, Eprintln, Panic, Write, Writeln }

pub enum N {
    Const(V),
    NewStr(Rc<str>),
    Local(u32),
    Copy(Box<N>),
    Bin(Op, Box<N>, Box<N>),
    AndAnd(Box<N>, Box<N>),
    OrOr(Box<N>, Box<N>),
    Not(Box<N>),
    Neg(Box<N>),
    /// Is it surely no `Deref` of a type?
    Deref(Box<N>, bool),
    /// Goes through the `deref_mut` of somebody else's type, if this is one.
    Step(Box<N>, Rc<crate::sure::Step>),
    Assign(Pl, Box<N>),
    OpAssign(Op, Pl, Box<N>),
    RefMut(Pl),
    LetSlot(u32, Box<N>, Option<T>),
    Let(P, Box<N>, Option<Box<N>>),
    LetCond(P, Box<N>),
    Block(Vec<N>, Option<Box<N>>),
    /// A block with variables of its own, in these slots: they end with it.
    Scope(Box<N>, u32, u32),
    If(Box<N>, Box<N>, Option<Box<N>>),
    While(u32, Box<N>, Box<N>),
    Loop(u32, Box<N>),
    ForRange(u32, u32, Box<N>, Box<N>, bool, Box<N>),
    For(u32, P, Box<N>, bool, Box<N>),
    Match(Box<N>, Vec<(P, Option<N>, N)>),
    /// A function of ours, and which compiled version of it if it is generic.
    Call(u32, Vec<N>, Option<Rc<str>>),
    CallV(Box<N>, Vec<N>),
    Method(Box<N>, crate::eval::M, Rc<str>, Vec<N>, Option<Rc<Type>>, Who),
    Builtin(&'static str, Vec<N>, Option<Rc<Type>>),
    From(String, Box<N>),
    Default(Rc<Type>),
    Field(Box<N>, FieldRef),
    Index(Box<N>, Box<N>),
    /** `x[a..b]` that something changes in place. */ Part(Box<N>, Box<N>),
    /** With that in it. What changed is back in `x` when this is over. */ Within(Box<N>),
    Struct(u32, u32, Vec<(u32, N)>, Option<Box<N>>),
    Data(u32, u32, Vec<N>),
    Array(Vec<N>, bool),
    /// `let mut c = Self::EMPTY;`: what a constant gives is new each time, also a part of it.
    Fresh(Box<N>),
    /// `&Color::Red`: rustc makes one of them for the whole program, and so do we.
    Once(std::cell::OnceCell<V>, Box<N>),
    Repeat(Box<N>, Box<N>, bool),
    Closure(Rc<CloCode>, Vec<u32>),
    Range(Option<Box<N>>, Option<Box<N>>, bool),
    Cast(Box<N>, Rc<str>),
    Try(Box<N>, Option<String>),
    Return(Option<Box<N>>),
    Break(u32, Option<Box<N>>),
    Continue(u32),
    Global(u32),
    Format(FK, Option<Box<N>>, Vec<Spec>, Vec<N>),
    Assert(Box<N>, String, Option<Box<N>>),
    AssertEq(Box<N>, Box<N>, bool, Option<Box<N>>),
    Await(Box<N>),
    /// Something that is not in this crate: ask the host (compiled code).
    Host(Rc<str>, Vec<N>, Option<Rc<Type>>),
    Unsupported(String),
}

pub struct Code { pub nslots: usize, pub coerce: Vec<Option<T>>, /** Parameters that are an `f32`. */ pub small: Vec<u32>, /** Those that are a `&str`. */ pub texts: Vec<u32>, /** Those that it may change, and nobody else sees that: `mut self`. */ pub mine: Vec<u32>, pub pats: Vec<(u32, P)>, pub body: N, pub ret: Option<T> }
pub struct CloCode { pub params: Vec<P>, pub body: N, pub nslots: usize, pub shared: bool, pub ncap: usize, /** Which of what it took with it is a value of its own. */ pub own: Vec<bool> }

#[derive(Clone)]
struct Loc { name: String, slot: u32, byref: Rc<Cell<bool>>, owned: bool }
struct Lw<'p> { /** See `Known`. */ bigs: std::collections::HashMap<String, Option<Type>>, /** See `Known`. */ shapes: std::collections::HashMap<(usize, usize), Type>, /** See `Known`. */ wides: std::collections::HashMap<((usize, usize), (usize, usize)), Type>, /** See `Known`. */ moves: std::collections::HashSet<((usize, usize), (usize, usize))>, /** It makes a `Cow`, and to us that is what is in it. */ cow: bool, /** See `Known`. */ refs: std::collections::HashSet<(usize, usize)>, /** See `Known`. */ own: std::collections::HashSet<(usize, usize)>, /** Variables that look like a constant: rustc said so, or it is how a type parameter is called. */ caps: Vec<String>, /** See `Step`. */ steps: std::collections::HashMap<((usize, usize), (usize, usize)), Vec<Rc<crate::sure::Step>>>, /** What `Self::Output` is, in an `impl`. */ /** Its const parameters. */ numbers: Vec<String>, assoc: Option<Rc<(Type, Option<Path>, Generics, Vec<(String, Type)>)>>, /** Each `*x` that is no `Deref` of a type. */ plain: std::collections::HashSet<((usize, usize), (usize, usize))>, /** Variables that are a `&mut` to a number or the like, by where they are made. */ muts: std::collections::HashSet<(usize, usize)>, /** Variables with an iterator that we made. */ iters: std::collections::HashSet<u32>, /** Is there a part of a list that something changes, in what we are at? */ part: bool, /** How many of those so far. */ parts: usize, /** Variables that are numbers. */ nums: std::collections::HashMap<(usize, usize), Type>, /** What rustc said about places in it. */ known: std::collections::HashMap<((usize, usize), (usize, usize)), Rc<crate::sure::Site>>, at: Vec<(String, (usize, usize))>, key: &'p str, p: &'p Prog, scopes: Vec<Vec<Loc>>, n: u32, me: Option<String>, module: &'p str, /** Its type parameters. */ open: Vec<String>, /** The next call of `std` needs no wrapper. */ mine: bool, /** The last call only gave on what it got. */ same: bool, ret: Option<Type>, loops: Vec<(Option<String>, u32)>, nl: u32, in_or: u32 }

/// A list or so whose parts are written there.
fn spelled(e: &Expr) -> bool {
    match e { Expr::Array(_) | Expr::Repeat(_) | Expr::Tuple(_) => true, Expr::Paren(p) => spelled(&p.expr), Expr::Reference(r) => spelled(&r.expr), Expr::Macro(m) => m.mac.path.is_ident("vec"), Expr::Call(c) => matches!(&*c.func, Expr::Path(p) if p.path.get_ident().map_or(false, |i| matches!(i.to_string().as_str(), "Some" | "Ok" | "Err"))), _ => false }
}
/// There is a number in it, and maybe not of which kind.
fn numeric(e: &Expr) -> bool {
    match e { Expr::Lit(l) => matches!(l.lit, Lit::Int(_) | Lit::Float(_)), Expr::Unary(u) => numeric(&u.expr), Expr::Paren(p) => numeric(&p.expr), Expr::Binary(b) => numeric(&b.left) || numeric(&b.right), Expr::Reference(r) => numeric(&r.expr), Expr::Array(a) => a.elems.iter().any(numeric), Expr::Tuple(t) => t.elems.iter().any(numeric), _ => spelled(e) }
}
/// `[1u8, 2]`: the others are of the same kind.
fn suffix<'a>(l: impl IntoIterator<Item = &'a Expr>) -> Option<Type> { l.into_iter().find_map(|e| match e { Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) if !i.suffix().is_empty() => syn::parse_str(i.suffix()).ok(), _ => None }) }
fn int_ty(t: &Type) -> Option<T> { if let Type::Path(p) = t { p.path.get_ident().and_then(|i| T::parse(&i.to_string())) } else { None } }
fn bx(n: N) -> Box<N> { Box::new(n) }
/// What is known of an `f64` or `f32`, other than the numbers that most people use.
fn float_const(large: bool, n: &str) -> Option<V> {
    macro_rules! of { ($t:ident, $v:ident) => { match n {
        "MIN_POSITIVE" => V::$v($t::MIN_POSITIVE), "RADIX" => V::Int($t::RADIX as i64, T::U32), "MANTISSA_DIGITS" => V::Int($t::MANTISSA_DIGITS as i64, T::U32), "DIGITS" => V::Int($t::DIGITS as i64, T::U32),
        "MAX_EXP" => V::Int($t::MAX_EXP as i64, T::I32), "MIN_EXP" => V::Int($t::MIN_EXP as i64, T::I32), "MAX_10_EXP" => V::Int($t::MAX_10_EXP as i64, T::I32), "MIN_10_EXP" => V::Int($t::MIN_10_EXP as i64, T::I32), _ => return None,
    } } }
    Some(if large { of!(f64, F) } else { of!(f32, F32) })
}
fn fixed(n: &N) -> bool { match n { N::Const(_) | N::Once(..) => true, N::Data(_, _, l) | N::Array(l, _) => l.iter().all(fixed), N::Struct(_, _, l, None) => l.iter().all(|n| fixed(&n.1)), N::Repeat(a, b, _) => fixed(a) && fixed(b), _ => false } }
fn once(n: N) -> N { if matches!(n, N::Data(..) | N::Array(..) | N::Struct(..) | N::Repeat(..)) && fixed(&n) { N::Once(Default::default(), bx(n)) } else { n } }
/// What a `zip` or a `chain` goes through: a `&mut [T]` gives a `&mut T` each time.
fn all_of(n: N, t: Option<&String>) -> N { let (m, name) = if t.map_or(false, |t| crate::sure::lends(t) && !crate::sure::behind_text(t).starts_with("std::iter::")) { (crate::eval::M::iter_mut, "iter_mut") } else { (crate::eval::M::into_iter, "into_iter") }; N::Method(bx(n), m, Rc::from(name), vec![], None, Who::any()) }
/// Who is first, of two iterators.
fn iter_order(name: &str) -> Option<&'static str> { ["iter_eq", "iter_ne", "iter_lt", "iter_le", "iter_gt", "iter_ge", "iter_cmp", "iter_partial_cmp"].into_iter().find(|b| b[5..] == *name) }
fn plain(n: &N) -> bool { matches!(n, N::Const(V::Int(_, T::Lit))) }
/// A number like `!0` or `!0 - 1` that still has no type.
fn loose(n: &N) -> bool { match n { N::Not(a) => plain(a) || loose(a), N::Neg(a) => loose(a), N::Bin(Op::Shl | Op::Shr, a, _) => loose(a), N::Bin(Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge, ..) => false, N::Bin(_, a, b) => loose(a) && (loose(b) || plain(b)) || plain(a) && loose(b), _ => false } }
fn fref(s: &str) -> FieldRef { FieldRef { name: Rc::from(s), cache: Cell::new((u32::MAX, 0)) } }
fn is_ref(t: &Type) -> bool { matches!(t, Type::Reference(_)) }

/// Everything in it, from the outside in.
pub fn walk(n: &N, f: &mut dyn FnMut(&N)) {
    f(n);
    let mut all = |l: &[N]| l.iter().for_each(|n| walk(n, f));
    match n {
        N::Once(_, a) | N::Fresh(a) | N::Within(a) | N::Copy(a) | N::Not(a) | N::Neg(a) | N::Deref(a, _) | N::Step(a, _) | N::Cast(a, _) | N::Try(a, _) | N::Await(a) | N::From(_, a) | N::Field(a, _) | N::LetSlot(_, a, _) | N::Loop(_, a) | N::LetCond(_, a) => walk(a, f),
        N::Bin(_, a, b) | N::AndAnd(a, b) | N::OrOr(a, b) | N::Index(a, b) | N::Part(a, b) | N::Repeat(a, b, _) | N::While(_, a, b) | N::For(_, _, a, _, b) => { walk(a, f); walk(b, f) }
        N::Assign(p, a) | N::OpAssign(_, p, a) => { place(p, f); walk(a, f) }
        N::RefMut(p) => place(p, f),
        N::Let(_, a, b) | N::Assert(a, _, b) => { walk(a, f); if let Some(b) = b { walk(b, f) } }
        N::Scope(b, ..) => walk(b, f),
        N::Block(l, t) => { all(l); if let Some(t) = t { walk(t, f) } }
        N::If(a, b, c) => { walk(a, f); walk(b, f); if let Some(c) = c { walk(c, f) } }
        N::ForRange(_, _, a, b, _, c) => { walk(a, f); walk(b, f); walk(c, f) }
        N::Match(a, arms) => { walk(a, f); for (_, g, b) in arms { if let Some(g) = g { walk(g, f) } walk(b, f) } }
        N::Call(_, l, _) | N::Builtin(_, l, _) | N::Data(_, _, l) | N::Array(l, _) | N::Host(_, l, _) => all(l),
        N::CallV(a, l) | N::Method(a, _, _, l, _, _) => { walk(a, f); l.iter().for_each(|n| walk(n, f)) }
        N::Struct(_, _, l, r) => { l.iter().for_each(|n| walk(&n.1, f)); if let Some(r) = r { walk(r, f) } }
        N::Closure(c, _) => walk(&c.body, f),
        N::Range(a, b, _) => { for n in [a, b].into_iter().flatten() { walk(n, f) } }
        N::Return(a) | N::Break(_, a) => if let Some(a) = a { walk(a, f) },
        N::Format(_, d, _, l) => { if let Some(d) = d { walk(d, f) } l.iter().for_each(|n| walk(n, f)) }
        N::AssertEq(a, b, _, m) => { walk(a, f); walk(b, f); if let Some(m) = m { walk(m, f) } }
        N::Const(_) | N::NewStr(_) | N::Local(_) | N::Default(_) | N::Continue(_) | N::Global(_) | N::Unsupported(_) => {}
    }
}
fn place(p: &Pl, f: &mut dyn FnMut(&N)) { match p { Pl::Field(a, _) | Pl::Deref(a, _) | Pl::Temp(a) => walk(a, f), Pl::Index(a, b) => { walk(a, f); walk(b, f) } Pl::Tuple(l) => l.iter().for_each(|p| place(p, f)), Pl::Local(_) | Pl::Wild => {} } }
pub fn lower_fn(p: &Prog, f: &FnE) -> Code {
    let ret = if let ReturnType::Type(_, t) = &f.sig.output { Some(p.plain(&f.scope, t)) } else { None };
    let k = (*crate::sure::known(p, f)).clone(); let open: Vec<String> = crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect();
    let mut l = Lw { cow: false, bigs: k.bigs, shapes: k.shapes, wides: k.wides, moves: k.moves, refs: k.refs, own: k.own, caps: k.caps.into_iter().chain(open.iter().cloned()).collect(), iters: Default::default(), part: false, parts: 0, nums: k.nums, muts: k.muts, plain: k.plain, steps: k.steps, known: k.calls, at: vec![], key: "", p, scopes: vec![vec![]], n: 0, me: f.self_ty.clone(), module: &f.scope, open, assoc: f.imp.clone(), numbers: f.sig.generics.const_params().chain(f.imp.iter().flat_map(|i| i.2.const_params())).chain(f.of_trait.iter().flat_map(|t| t.1.const_params())).map(|c| c.ident.to_string()).collect(), mine: false, same: false, ret: ret.clone(), loops: vec![], nl: 0, in_or: 0 };
    l.at = sites(&f.body); l.key = &f.key;
    let (mut coerce, mut pats) = (vec![], vec![]);
    l.n = f.sig.inputs.len() as u32; let mut mine = vec![];
    for (i, a) in f.sig.inputs.iter().enumerate() {
        let i = i as u32;
        match a {
            FnArg::Receiver(r) => { coerce.push(None); l.bind("self", i, r.reference.is_none()); if r.reference.is_none() && r.mutability.is_some() { mine.push(i); } }
            FnArg::Typed(t) => {
                coerce.push(int_ty(&p.plain(&f.scope, &t.ty)));
                match &*t.pat {
                    Pat::Ident(p) if p.subpat.is_none() => { let own = l.owns(p, !is_ref(&t.ty) && !matches!(&*t.ty, Type::Path(q) if q.path.get_ident().map_or(false, |i| l.open.iter().any(|o| i == o)))); l.bind(&p.ident.to_string(), i, own); if p.mutability.is_some() && own { mine.push(i); } }
                    p => {
                        let had = l.scopes[0].len();
                        let mut q = l.pat(p);
                        if is_bad(&q) {
                            l.scopes[0].truncate(had);
                            q = P::Undo(Rc::from(format!("{}#{i}", f.key)), names_in(p).iter().map(|n| { let s = l.slot(); P::Bind(s, l.bind(n, s, false), None) }).collect());
                        }
                        pats.push((i, q));
                    }
                }
            }
        }
    }
    // `Heap(xs)` of an `xs: Vec<u64>` has the room that it came with.
    let body = if f.sig.inputs.iter().any(|a| matches!(a, FnArg::Typed(t) if matches!(ty_name(&t.ty).as_str(), "Vec" | "String") && !matches!(&*t.ty, Type::Reference(_)))) && p.book.as_ref().map_or(false, |b| b.asks_room(&f.scope)) { N::Unsupported("a list that it was given, and somebody here asks for the capacity".into()) }
        else { l.block(&f.body, ret.as_ref()) };
    let small = f.sig.inputs.iter().enumerate().filter(|a| matches!(a.1, FnArg::Typed(t) if ty_name(&p.plain(&f.scope, &t.ty)) == "f32")).map(|a| a.0 as u32).collect();
    let texts = f.sig.inputs.iter().enumerate().filter(|a| matches!(a.1, FnArg::Typed(t) if matches!(&*t.ty, Type::Reference(r) if matches!(&*r.elem, Type::Path(p) if p.path.is_ident("str"))))).map(|a| a.0 as u32).collect();
    Code { small, texts, mine, nslots: l.n as usize, coerce, pats, body, ret: ret.as_ref().and_then(int_ty) }
}
/// `src/main.rs`, or `crates/web/src/main.rs` in a workspace: what `file!()` says.
fn from_root(f: &std::path::Path) -> String { f.ancestors().find(|d| d.join("Cargo.lock").exists()).and_then(|d| f.strip_prefix(d).ok()).unwrap_or(f).display().to_string() }
/// What `stringify!` makes of this: the text as it is, with one space where there are more. `None`: where rustc would leave one out, or put one in.
fn written(t: proc_macro2::TokenStream) -> Option<String> { spelled_out(t, false) }
/// `any`: as it is there, with one space wherever there is something between two words.
fn spelled_out(t: proc_macro2::TokenStream, any: bool) -> Option<String> {
    use proc_macro2::TokenTree as T;
    fn go(t: proc_macro2::TokenStream, end: &mut Option<proc_macro2::LineColumn>, out: &mut String, any: bool) -> Option<()> {
        for t in t {
            let (s, e) = (t.span().start(), t.span().end());
            if end.map_or(false, |e| e != s) { if !any && (matches!(&t, T::Punct(p) if matches!(p.as_char(), ',' | ';' | '.')) || matches!(&t, T::Group(_)) || out.ends_with(['(', '[', '$', '#', '!'])) { return None; } out.push(' '); }
            match t {
                T::Group(g) => { let (a, z) = match g.delimiter() { proc_macro2::Delimiter::Parenthesis => ('(', ')'), proc_macro2::Delimiter::Bracket => ('[', ']'), proc_macro2::Delimiter::Brace if any => ('{', '}'), _ => return None }; out.push(a); *end = Some(g.span_open().end()); go(g.stream(), end, out, any)?; if *end != Some(g.span_close().start()) { if !any { return None; } out.push(' '); } out.push(z); }
                t => out.push_str(&t.to_string()),
            }
            *end = Some(e);
        }
        Some(())
    }
    let mut out = String::new(); go(t, &mut None, &mut out, any)?; Some(out)
}
pub fn lower_global(p: &Prog, g: &Global) -> (N, usize) {
    let mut l = Lw { cow: false, bigs: Default::default(), shapes: Default::default(), wides: Default::default(), moves: Default::default(), refs: Default::default(), own: Default::default(), caps: vec![], iters: Default::default(), numbers: vec![], part: false, parts: 0, nums: Default::default(), muts: Default::default(), plain: Default::default(), steps: Default::default(), known: Default::default(), at: vec![], key: "", p, scopes: vec![vec![]], n: 0, me: g.self_ty.clone(), module: &g.module, open: vec![], assoc: None, mine: false, same: false, ret: None, loops: vec![], nl: 0, in_or: 0 };
    let n = l.e(&g.expr, Some(&p.plain(&g.module, &g.ty)));
    (n, l.n as usize)
}

/// Calls whose type only rustc knows: `.unwrap_or_default()`, and `Arena::new()`
/// or the like, without arguments. By name, with their places in the source.
pub fn sites(b: &Block) -> Vec<(String, (usize, usize))> {
    struct F(Vec<(String, (usize, usize))>);
    impl<'a> syn::visit::Visit<'a> for F {
        fn visit_expr_method_call(&mut self, m: &'a ExprMethodCall) { if m.method == "unwrap_or_default" || m.method == "or_default" { let s = m.method.span().start(); self.0.push((m.method.to_string(), (s.line, s.column))); } syn::visit::visit_expr_method_call(self, m); }
        // `write!(f, "{}", x.unwrap_or_default())`: what a macro is given is code as well.
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            let l: Vec<Expr> = if let Ok(l) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) { l.into_iter().collect() } else if let Ok(MatchesArgs(e, _, g)) = m.parse_body() { std::iter::once(e).chain(g).collect() } else if let Ok(RepeatArgs(a, b)) = m.parse_body() { vec![a, b] } else { return };
            for e in &l { let mut f = F(vec![]); syn::visit::Visit::visit_expr(&mut f, e); self.0.append(&mut f.0); }
        }
        fn visit_expr_call(&mut self, c: &'a ExprCall) { if let (Expr::Path(p), true) = (&*c.func, c.args.is_empty()) { let s = p.path.segments[0].ident.span().start(); let n: Vec<String> = p.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).collect(); if n.len() == 2 { self.0.push((format!("{}.{}", n[1], n[0]), (s.line, s.column))); } } syn::visit::visit_expr_call(self, c); }
    }
    let mut f = F(vec![]);
    syn::visit::Visit::visit_block(&mut f, b);
    f.0.sort();
    f.0
}
/// Its name among the values that compiled code provides. The number of such calls
/// is part of it, so that an edit which adds or removes one is noticed.
pub fn site_name(key: &str, at: &[(String, (usize, usize))], this: (usize, usize)) -> Option<String> {
    let me = at.iter().find(|x| x.1 == this)?;
    let l: Vec<_> = at.iter().filter(|x| x.0 == me.0).collect();
    Some(format!("site!{}/{}/{}/{}", key.replace("::", "."), me.0, l.len(), l.iter().position(|x| x.1 == this)?))
}
/// `SELECT x as "x!: MyType"`
fn typed_columns(l: &Punctuated<Expr, Token![,]>) -> bool { l.iter().any(|e| if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = e { s.value().split('"').skip(1).step_by(2).any(|n| n.contains(':')) } else { false }) }
struct MatchesArgs(Expr, Pat, Option<Expr>);
impl Parse for MatchesArgs {
    fn parse(i: ParseStream) -> Result<Self> {
        let e = i.parse()?; i.parse::<Token![,]>()?;
        let p = Pat::parse_multi_with_leading_vert(i)?;
        let g = if i.peek(Token![if]) { i.parse::<Token![if]>()?; Some(i.parse()?) } else { None };
        let _ = i.parse::<Option<Token![,]>>();
        Ok(MatchesArgs(e, p, g))
    }
}
struct RepeatArgs(Expr, Expr);
impl Parse for RepeatArgs { fn parse(i: ParseStream) -> Result<Self> { let e = i.parse()?; i.parse::<Token![;]>()?; Ok(RepeatArgs(e, i.parse()?)) } }

/// Methods of `std` that the interpreter has for this kind of value: the name of the function
/// here that does them. What it says is what it has.
pub fn has_method(kind: &str, name: &str) -> bool {
    let (all, iter) = (include_str!("methods.rs"), include_str!("iter.rs"));
    let part = |t: &'static str, f: &str| -> &'static str { t.find(&format!("    fn {f}(")).map_or("", |i| { let r = &t[i + 7..]; &r[..r.find("\n    fn ").or(r.find("\n    /// ")).unwrap_or(r.len())] }) };
    let says = |t: &str| t.match_indices("M::").any(|(i, _)| t[i + 3..].strip_prefix(name).map_or(false, |r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_')));
    // For everybody, but an iterator is not compared as a value.
    if (kind != "iter_method" || matches!(name, "clone" | "by_ref")) && matches!(name, "clone" | "to_owned" | "to_string" | "into" | "as_ref" | "as_mut" | "borrow" | "borrow_mut" | "as_deref" | "as_deref_mut" | "as_slice" | "by_ref" | "eq" | "ne" | "cmp" | "partial_cmp" | "total_cmp" | "fmt" | "max" | "min" | "clamp") { return true; }
    says(if kind == "iter_method" { part(iter, kind) } else { part(all, kind) }) || matches!(kind, "array" | "mapm") && says(part(iter, "iter_method"))
}
/// Macros of clap that are only `env!`.
pub const OF_CLAP: [(&str, &str); 3] = [("crate_version", "CARGO_PKG_VERSION"), ("crate_name", "CARGO_PKG_NAME"), ("crate_description", "CARGO_PKG_DESCRIPTION")];
/// Functions of `std` that the interpreter has itself. The others are compiled code like any other.
pub fn has_static(t: &str, f: &str) -> bool {
    matches!((t, f), ("String", "from") | ("String" | "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet", "new" | "with_capacity") | ("Box" | "Some" | "Cow", "new" | "pin" | "from") | ("mem", "take" | "swap" | "replace") | ("cmp", "max" | "min") | ("process", "exit") | ("char", "from_digit" | "from_u32" | "from") | (_, "default") | ("hint", "black_box") | ("iter", "repeat_with" | "repeat" | "repeat_n" | "from_fn" | "successors" | "once" | "empty") | ("Cow", "Owned" | "Borrowed") | ("Display", "fmt") | ("Rc" | "Arc", "clone") | ("Option", "Some") | ("Result", "Ok" | "Err"))
        || crate::value::int(t) && f == "from" || (t == "f64" || t == "f32") && f == "from"
        || (crate::value::int(t) || matches!(t, "f64" | "f32" | "char" | "str" | "String" | "Vec" | "Option" | "Result" | "ToString" | "ToOwned" | "Clone" | "Iterator" | "slice")) && crate::eval::M::of(f) != crate::eval::M::Other
}
impl<'p> Lw<'p> {
    /// It is a value, and no reference to one. rustc knows. To it, a `mut x` starts with the `mut`.
    fn owns(&self, i: &PatIdent, guess: bool) -> bool { let s = i.ident.span().start(); let at = [(s.line, s.column + 1), crate::sure::start(i)]; if at.iter().any(|a| self.refs.contains(a)) { false } else { at.iter().any(|a| self.own.contains(a)) || guess } }
    fn bind(&mut self, name: &str, slot: u32, owned: bool) -> Rc<Cell<bool>> {
        let byref = Rc::new(Cell::new(false));
        self.scopes.last_mut().unwrap().push(Loc { name: name.into(), slot, byref: byref.clone(), owned });
        byref
    }
    fn slot(&mut self) -> u32 { self.n += 1; self.n - 1 }
    fn find(&self, name: &str) -> Option<&Loc> { self.scopes.iter().rev().find_map(|s| s.iter().rev().find(|l| l.name == name)) }
    /// What a pattern gave a name goes away with the code that it is for: `for x in l { .. }` lets go of each `x` before it asks for the next.
    fn scoped(&self, first: u32, b: N) -> N { if self.n == first { return b; } match b { N::Scope(b, ..) => N::Scope(b, first, self.n), b => N::Scope(bx(b), first, self.n) } }
    fn block(&mut self, b: &Block, h: Option<&Type>) -> N {
        self.scopes.push(vec![]);
        let first = self.n;
        let mut v = vec![];
        let mut tail = None;
        for (i, s) in b.stmts.iter().enumerate() {
            let last = i + 1 == b.stmts.len();
            match s {
                Stmt::Local(l) => v.push(self.local(l)),
                Stmt::Expr(e, None) if last => tail = Some(bx(self.e(e, h))),
                Stmt::Expr(e, _) => v.push(self.e(e, None)),
                Stmt::Macro(m) => { let n = self.mac(&m.mac, h); if last && m.semi_token.is_none() { tail = Some(bx(n)) } else { v.push(n) } }
                Stmt::Item(_) => {}
            }
        }
        self.scopes.pop();
        let b = N::Block(v, tail);
        if self.n > first { N::Scope(bx(b), first, self.n) } else { b }
    }
    fn local(&mut self, l: &Local) -> N {
        let (pat, ty) = match &l.pat { Pat::Type(t) => (&*t.pat, Some(self.p.plain(self.module, &t.ty))), p => (p, None) }; let ty = ty.as_ref();
        let Some(init) = &l.init else {
            if let Pat::Ident(i) = pat { let s = self.slot(); self.bind(&i.ident.to_string(), s, true); }
            return N::Block(vec![], None);
        };
        // `let mut n = 0;`: rustc knows what `n` is.
        let known = if ty.is_none() { self.of_nums(pat) } else { None }; let ty = ty.or(known.as_ref());
        let shape = if let (None, Pat::Ident(i), true) = (ty, pat, spelled(&init.expr)) { let s = i.ident.span().start(); self.shapes.get(&(s.line, s.column + 1)).or_else(|| self.shapes.get(&crate::sure::start(i))).cloned() } else { None };
        let parts = self.parts; let v = self.e(&init.expr, ty.or(shape.as_ref()));
        // `let i = x[1..].iter_mut();` would still be there when we have put it back.
        if self.parts > parts { let mut e = &*init.expr; while let Expr::Paren(p) = e { e = &p.expr; } if let Expr::MethodCall(m) = e { let s = m.method.span().start(); if self.known.get(&((s.line, s.column + 1), (0, 0))).map_or(crate::eval::changes(&m.method.to_string()) && m.method.to_string().ends_with("_mut"), |s| s.ret.contains("&mut ") || s.ret.contains("Mut<")) { return N::Unsupported("a `&mut` to a part of a list that is kept".into()); } } }
        if let (Pat::Ident(i), None) = (pat, &init.diverge) {
            if i.subpat.is_none() && self.unit_variant(&i.ident.to_string()).is_none() {
                let refish = ty.map_or(false, is_ref) || matches!(&*init.expr, Expr::Reference(_))
                    || (i.mutability.is_none() && ty.is_none() && matches!(&*init.expr, Expr::MethodCall(_) | Expr::Call(_) | Expr::Try(_) | Expr::Match(_) | Expr::If(_)));
                let own = self.owns(i, !refish); let v = if i.mutability.is_some() && own && matches!(&*init.expr, Expr::Path(_)) { N::Copy(bx(v)) } else { v };
                let s = self.slot();
                if self.made_here(&init.expr) { self.iters.insert(s); } else { self.iters.remove(&s); }
                self.bind(&i.ident.to_string(), s, own);
                return N::LetSlot(s, bx(v), ty.and_then(int_ty));
            }
        }
        let els = init.diverge.as_ref().map(|(_, e)| bx(self.e(e, None)));
        let p = self.pat(pat);
        N::Let(p, bx(v), els)
    }
    fn of_nums(&self, p: &Pat) -> Option<Type> {
        match p {
            // To rustc, a `mut x` starts with the `mut`.
            Pat::Ident(i) if i.subpat.is_none() => { let s = i.ident.span().start(); self.nums.get(&(s.line, s.column + 1)).or_else(|| self.nums.get(&crate::sure::start(i))).cloned() }
            Pat::Paren(p) => self.of_nums(&p.pat),
            Pat::Tuple(t) if !t.elems.iter().any(|e| matches!(e, Pat::Rest(_))) => { let l: Vec<Option<Type>> = t.elems.iter().map(|p| self.of_nums(p)).collect(); if l.iter().all(|t| t.is_none()) { return None; } let l = l.into_iter().map(|t| t.unwrap_or(parse_quote!(_))); Some(parse_quote!((#(#l,)*))) }
            _ => None,
        }
    }
    fn unit_variant(&self, name: &str) -> Option<(u32, u32)> {
        if name == "None" { return Some((OPTION, 0)); }
        if !name.starts_with(|c: char| c.is_uppercase()) { return None; }
        if let Some(t) = self.p.resolve_ty(self.module, name) { if !self.p.types[t as usize].is_enum && self.p.types[t as usize].variants.first().map_or(false, |v| v.fields.is_empty()) { return Some((t, 0)); } }
        self.bare_variant(name).filter(|&(t, v)| self.p.types[t as usize].variants[v as usize].fields.is_empty())
    }
    fn bare_variant(&self, name: &str) -> Option<(u32, u32)> { self.find_variant(name).ok().flatten() }
    /// `Err` if several enums have it and no `use` says which one is meant.
    fn find_variant(&self, name: &str) -> std::result::Result<Option<(u32, u32)>, ()> {
        match name { "None" => return Ok(Some((OPTION, 0))), "Some" => return Ok(Some((OPTION, 1))), "Ok" => return Ok(Some((RESULT, 0))), "Err" => return Ok(Some((RESULT, 1))), _ => {} }
        let far = |m: &str, path: &str| { let i = self.p.kin_at(m, &path.split("::").map(String::from).collect::<Vec<_>>())?; let t = &self.p.types[i as usize]; if !t.is_enum { return None; } t.variants.iter().position(|v| v.name == name).map(|v| (i, v as u32)) };
        let l: Vec<(u32, u32)> = self.p.types.iter().enumerate().skip(3).filter(|t| t.1.is_enum && !t.1.kin).filter_map(|(t, ty)| ty.variants.iter().position(|v| v.name == name).map(|v| (t as u32, v as u32))).collect();
        let is = |t: u32, path: &str| { if self.p.types[t as usize].src.is_some() && self.of_others(path) { return false; } let n = path.rsplit("::").next().unwrap(); let t = &self.p.types[t as usize]; t.key == self.ty_of(n) || t.name == n };
        for m in self.p.around(self.module) {
            if let Some(u) = self.p.uses.get(m).and_then(|u| u.get(name)) { let e = u.rsplit_once("::").map_or("", |x| x.0); if let Some(x) = far(m, e) { return Ok(Some(x)); } return Ok(l.iter().find(|x| is(x.0, e)).copied()); }
            if let Some(g) = self.p.globs.get(m) { let v: Vec<_> = l.iter().filter(|x| g.iter().any(|g| is(x.0, g))).copied().chain(g.iter().filter_map(|g| far(m, g))).collect(); match v.as_slice() { [] => {} [x] => return Ok(Some(*x)), _ => return Err(()) } }
        }
        // By way of another module: `use super::*`, and that one has a `use Kind::*`.
        let at = |k: &str| { let (t, v) = k.rsplit_once("::")?; let i = self.p.ty_id(t)?; let t = &self.p.types[i as usize]; if !t.is_enum { return None; } t.variants.iter().position(|x| x.name == v).map(|v| (i, v as u32)) };
        if let Some(x) = self.p.imported(self.module, name, &at) { return Ok(Some(x)); }
        Ok(None)
    }
    /// `termcolor::ColorChoice` is not our own `ColorChoice`.
    fn of_others(&self, path: &str) -> bool { let s: Vec<String> = path.split("::").map(String::from).collect(); s.len() > 1 && self.p.type_at(self.module, &s).is_none() && self.p.other_crate(self.module, &s[0]) }
    /// A variant that some `use` brings in closer to here than any type of that name.
    fn nearer_variant(&self, name: &str) -> Option<(u32, u32)> {
        // A type that is not in scope at all is no reason either.
        let far = self.p.distance(self.module, name).unwrap_or(usize::MAX);
        for m in self.p.around(self.module).take(far) {
            let of = |path: &str| { let i = self.p.kin_at(self.module, &path.split("::").map(String::from).collect::<Vec<_>>()).or_else(|| self.p.resolve_ty(self.module, path.rsplit("::").next().unwrap()).filter(|i| self.p.types[*i as usize].src.is_none() || !self.of_others(path)))?; let t = &self.p.types[i as usize]; if !t.is_enum { return None; } t.variants.iter().position(|v| v.name == name).map(|v| (i, v as u32)) };
            if let Some(v) = self.p.uses.get(m).and_then(|u| u.get(name)).and_then(|u| of(u.rsplit_once("::")?.0)) { return Some(v); }
            if let Some(v) = self.p.globs.get(m).and_then(|g| g.iter().find_map(|g| of(g))) { return Some(v); }
        }
        None
    }
    fn vague(&self, p: &Path) -> bool { p.segments.len() == 1 && self.find_variant(&p.segments[0].ident.to_string()).is_err() }
    fn ty_of(&self, seg: &str) -> String {
        if seg == "Self" { return self.me.clone().unwrap_or_default(); }
        self.p.resolve_ty(self.module, seg).map(|i| self.p.types[i as usize].key.clone()).or_else(|| self.p.alias_of(self.module, seg).map(|a| ty_name(&a.1.ty))).unwrap_or(seg.into())
    }
    /// The same for a path that may lead into another crate: `config::HtmlConfig`.
    fn ty_at(&self, s: &[String]) -> String {
        if s.len() > 1 {
            if let Some(i) = self.p.kin_at(self.module, s) { return self.p.types[i as usize].key.clone(); }
            if let Some(i) = self.p.type_at(self.module, s) { return self.p.types[i as usize].key.clone(); }
            // `std::fs::File` is not our own `File`.
            if self.p.outer(self.module, &s[0]) { return s.last().unwrap().clone(); }
        }
        self.ty_of(s.last().unwrap())
    }
    /// A type's full path, following the module's imports.
    fn full(&self, t: &Type) -> String {
        // There may be several of those.
        if ty_name(t) == "Box" { return format!("std::boxed::{}", crate::prog::box_key(t)); }
        let Type::Path(p) = t else { return ty_name(t) };
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        if let Some(i) = self.p.kin_at(self.module, &s) { return self.p.types[i as usize].key.clone(); }
        if s.len() > 1 { if let Some(i) = self.p.type_at(self.module, &s) { return self.p.types[i as usize].key.clone(); } }
        let k = self.ty_of(s.last().unwrap());
        if k != *s.last().unwrap() && self.p.ty_id(&k).is_some() && (s.len() == 1 || !self.p.around(self.module).any(|m| self.p.uses.get(m).map_or(false, |u| u.contains_key(&s[0])))) { return k; }
        match self.p.around(self.module).find_map(|m| self.p.used(m, &s[0], s.len() > 1)) { Some(f) => std::iter::once(f.clone()).chain(s[1..].iter().cloned()).collect::<Vec<_>>().join("::"), None => s.join("::") }
    }
    fn ctor(&self, p: &Path) -> Option<(u32, u32)> {
        let s: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = s.last().unwrap();
        if s.len() >= 2 {
            if let Some(i) = self.p.kin_at(self.module, &s) { let t = &self.p.types[i as usize]; return if t.is_enum || t.variants.is_empty() { None } else { Some((i, 0)) }; }
            if let Some(i) = self.p.type_at(self.module, &s) { let t = &self.p.types[i as usize]; if !t.is_enum && !t.variants.is_empty() && i > ERROR { return Some((i, 0)); } }
            let t = self.p.ty_id(&self.ty_at(&s[..s.len() - 1]))?;
            if self.p.types[t as usize].src.is_some() && self.of_others(&s[..s.len() - 1].join("::")) { return None; }
            return self.p.types[t as usize].variants.iter().position(|v| &v.name == last && self.p.types[t as usize].is_enum).map(|v| (t, v as u32));
        }
        // `use Error::*` in a function hides a `struct Config` of the module around it.
        if let Some(v) = self.nearer_variant(last) { return Some(v); }
        if let Some(t) = self.p.ty_id(&self.ty_of(last)).filter(|t| *t > ERROR) { let t0 = &self.p.types[t as usize]; if !t0.is_enum && !t0.variants.is_empty() { return Some((t, 0)); } }
        self.bare_variant(last)
    }

    fn lit(&self, l: &Lit, h: Option<&Type>) -> N {
        N::Const(match l {
            Lit::Int(i) => {
                if i.suffix() == "f64" { return N::Const(V::F(i.base10_parse().unwrap())); } if i.suffix() == "f32" { return N::Const(V::F32(i.base10_parse().unwrap())); }
                // Nothing else is that large.
                let large = || { let n = i.base10_digits(); if n.len() < 20 || n.parse::<u64>().is_ok() { None } else if n.parse::<i128>().is_err() { Some("u128".into()) } else { self.bigs.get(n)?.as_ref().map(ty_name) } };
                let wide = if i.suffix().is_empty() { h.map(ty_name).filter(|n| crate::wide::is(n)).or_else(large) } else { Some(i.suffix().to_string()).filter(|n| crate::wide::is(n)) };
                if let Some(n) = wide { return crate::wide::read(i.base10_digits(), &n).map_or_else(|| N::Unsupported("a number with more than 128 bits".into()), N::Const); }
                let t = T::parse(i.suffix()).or(h.and_then(int_ty)).unwrap_or(T::Lit);
                match i.base10_digits().parse::<i128>() { Ok(x) if x <= u64::MAX as i128 && x >= i64::MIN as i128 => V::Int(x as i64, if t == T::Lit && x > i64::MAX as i128 { T::U64 } else { t }), _ => return N::Unsupported("a number with 128 bits, and nothing says of which type".into()) }
            }
            Lit::Float(f) if f.suffix() == "f32" || f.suffix().is_empty() && h.map_or(false, |h| crate::prog::norm(h) == "f32") => V::F32(f.base10_parse().unwrap()),
            Lit::Float(f) => V::F(f.base10_parse().unwrap()),
            Lit::Str(s) => sstr(&s.value()),
            Lit::Char(c) => V::Char(c.value()),
            Lit::Bool(b) => V::Bool(b.value),
            Lit::Byte(b) => V::Int(b.value() as i64, T::U8),
            Lit::ByteStr(b) => arr(b.value().into_iter().map(|b| V::Int(b as i64, T::U8)).collect()),
            _ => return N::Unsupported("literal".into()),
        })
    }

    pub fn pat(&mut self, p: &Pat) -> P {
        let named = matches!(p, Pat::Ident(i) if self.caps.iter().any(|c| i.ident == c));
        match p {
            Pat::Ident(i) if !named && i.subpat.is_none() && i.ident.to_string().starts_with(|c: char| c.is_uppercase()) && self.vague(&i.ident.clone().into()) => P::Bad,
            Pat::Ident(i) if !named && i.subpat.is_none() && self.p.provided.contains(&i.ident.to_string()) && i.ident.to_string().starts_with(|c: char| c.is_uppercase()) && self.unit_variant(&i.ident.to_string()).is_none() => P::Eq(Rc::from(self.p.outside(self.module, &[i.ident.to_string()]))),
            Pat::TupleStruct(t) if self.vague(&t.path) => P::Bad, Pat::Struct(t) if self.vague(&t.path) => P::Bad, Pat::Path(t) if self.vague(&t.path) => P::Bad,
            Pat::Wild(_) | Pat::Rest(_) => P::Wild,
            // A name like that is a constant. Nobody calls a variable so, and it would match everything.
            Pat::Ident(i) if !named && i.subpat.is_none() && i.by_ref.is_none() && i.mutability.is_none() && i.ident.to_string().starts_with(|c: char| c.is_uppercase()) && self.unit_variant(&i.ident.to_string()).is_none() => match self.path(&i.ident.clone().into()) { N::Host(p, ..) => P::Eq(p), N::Const(v) => P::Lit(v), n @ (N::Global(_) | N::Fresh(_)) => P::Is(Box::new(self.seen(n))), _ => P::Bad },
            Pat::Ident(i) => {
                let n = i.ident.to_string();
                if !named && i.subpat.is_none() { if let Some((t, v)) = self.unit_variant(&n) { return P::Data(t, v, vec![]); } }
                let sub = i.subpat.as_ref().map(|s| Box::new(self.pat(&s.1)));
                // Alternatives of an or-pattern share the slot of the first one.
                if let Some(l) = self.scopes.last().unwrap().iter().find(|l| l.name == n && self.in_or > 0) { return P::Bind(l.slot, l.byref.clone(), sub); }
                let s = self.slot();
                let own = i.by_ref.is_none() && self.owns(i, false); let r = self.bind(&n, s, own);
                let at = i.ident.span().start(); let at = (at.line, at.column + 1); if self.muts.contains(&at) || self.muts.contains(&crate::sure::start(i)) { r.set(true); }
                if own { P::Copy(s, sub) } else { P::Bind(s, r, sub) }
            }
            Pat::Lit(l) => match self.lit(&l.lit, None) { N::Const(v) => P::Lit(v), _ => P::Bad },
            Pat::Reference(r) => self.pat(&r.pat),
            Pat::Paren(r) => self.pat(&r.pat),
            Pat::Type(r) => self.pat(&r.pat),
            Pat::Or(o) => {
                self.scopes.push(vec![]);
                self.in_or += 1;
                let v = o.cases.iter().map(|c| self.pat(c)).collect();
                self.in_or -= 1;
                let s = self.scopes.pop().unwrap();
                self.scopes.last_mut().unwrap().extend(s);
                P::Or(v)
            }
            Pat::Path(q) => match self.ctor(&q.path) { Some((t, v)) => P::Data(t, v, vec![]), None => match self.path(&q.path) { N::Host(p, ..) => P::Eq(p), n @ (N::Global(_) | N::Fresh(_)) => P::Is(Box::new(self.seen(n))), _ => self.const_pat(&Expr::Path(q.clone())) } },
            Pat::TupleStruct(t) => match self.ctor(&t.path) {
                Some((ty, v)) => {
                    let total = self.p.types[ty as usize].variants[v as usize].fields.len();
                    let rest = t.elems.iter().position(|e| matches!(e, Pat::Rest(_)));
                    let k = t.elems.len();
                    let f = t.elems.iter().enumerate().filter(|(i, _)| Some(*i) != rest).map(|(i, e)| (if rest.map_or(false, |r| i > r) { total + i - k } else { i } as u32, self.pat(e))).collect();
                    P::Data(ty, v, f)
                }
                None => P::Bad,
            },
            Pat::Struct(s) => match self.ctor(&s.path) {
                Some((ty, v)) => {
                    let names = self.p.types[ty as usize].variants[v as usize].fields.clone();
                    P::Data(ty, v, s.fields.iter().map(|f| {
                        let n = match &f.member { Member::Named(i) => i.to_string(), Member::Unnamed(i) => i.index.to_string() };
                        (names.iter().position(|x| *x == n).unwrap_or(0) as u32, self.pat(&f.pat))
                    }).collect())
                }
                None => P::Bad,
            },
            Pat::Tuple(t) => self.seq(&t.elems, true),
            Pat::Slice(t) => self.seq(&t.elems, false),
            Pat::Range(r) => {
                let mut f = |e: &Option<Box<Expr>>| e.as_ref().and_then(|e| match self.e(e, None) { N::Const(v) => Some(v), N::Neg(n) => match *n { N::Const(V::Int(x, t)) => Some(V::Int(-x, t)), N::Const(V::W(x)) => x.neg().map(crate::wide::w), _ => None }, N::Global(_) => None, _ => None });
                let (a, b) = (f(&r.start), f(&r.end));
                let closed = matches!(r.limits, RangeLimits::Closed(_));
                if a.is_some() != r.start.is_some() || b.is_some() != r.end.is_some() {
                    let mut f = |e: &Option<Box<Expr>>| match e { None => Some(None), Some(e) => match { let n = self.e(e, None); self.seen(n) } { n @ (N::Const(_) | N::Global(_)) => Some(Some(n)), N::Neg(n) if matches!(*n, N::Const(_)) => Some(Some(N::Neg(n))), _ => None } };
                    return match (f(&r.start), f(&r.end)) { (Some(a), Some(b)) => P::Within(Box::new((a, b)), closed), _ => P::Bad };
                }
                P::Range(a, b, matches!(r.limits, RangeLimits::Closed(_)))
            }
            _ => P::Bad,
        }
    }
    fn const_pat(&mut self, e: &Expr) -> P {
        if let N::Const(v) = self.e(e, None) { return P::Lit(v); }
        P::Bad
    }
    fn seq(&mut self, elems: &Punctuated<Pat, Token![,]>, tup: bool) -> P {
        let (mut v, mut rest, mut slot) = (vec![], None, None);
        for (i, e) in elems.iter().enumerate() {
            match e {
                Pat::Rest(_) => rest = Some(i),
                Pat::Ident(id) if id.subpat.as_ref().map_or(false, |s| matches!(&*s.1, Pat::Rest(_))) => { rest = Some(i); let s = self.slot(); self.bind(&id.ident.to_string(), s, false); slot = Some(s); }
                e => v.push(self.pat(e)),
            }
        }
        P::Seq(v, rest, slot, tup)
    }

    /// `&'a mut u32`, or `&'a mut T`, which may be one.
    fn changes_plain(&self, p: &str) -> bool {
        let Some(t) = p.strip_prefix('&') else { return false }; let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t };
        let Some(t) = t.strip_prefix("mut ") else { return false };
        crate::value::int(t) || matches!(t, "bool" | "char" | "f64" | "f32") || t.starts_with('&') && !t.contains("mut ") && (t.ends_with(" str") || t == "&str" || t.ends_with(']')) || self.open.iter().any(|o| o == t)
    }
    fn is_place(e: &Expr) -> bool {
        match e { Expr::Field(_) | Expr::Index(_) | Expr::Unary(ExprUnary { op: UnOp::Deref(_), .. }) => true, Expr::Path(p) => p.path.get_ident().is_some(), Expr::Paren(p) => Self::is_place(&p.expr), _ => false }
    }
    /// Lower without copying `Copy` aggregates: receivers, `&x`, scrutinees.
    fn raw(&mut self, e: &Expr) -> N {
        match e {
            Expr::Paren(p) => self.raw(&p.expr),
            Expr::Path(p) if p.path.get_ident().is_some() => match self.find(&p.path.get_ident().unwrap().to_string()) { Some(l) => N::Local(l.slot), None => self.path(&p.path) },
            Expr::Field(f) => {
                if let Some(w) = self.no_field(f) { return w; }
                let b = self.raw(&f.base); let b = self.step(e, b); let (b, new) = match b { N::Fresh(b) => (b, true), b => (bx(b), false) };
                let n = N::Field(b, fref(&match &f.member { Member::Named(i) => i.to_string(), Member::Unnamed(i) => i.index.to_string() })); if new { N::Fresh(bx(n)) } else { n }
            }
            Expr::Index(i) => { if let Some(u) = self.only("[..]", crate::sure::brackets(i)) { return u; } let b = self.look(&i.expr); let b = bx(self.step_out(&i.expr, b));
                if let Some((n, who)) = self.operator_of(crate::sure::brackets(i)) { return N::Method(b, crate::eval::M::Other, n, vec![self.e(&i.index, None)], None, who); }
                let t = self.place_of(i); N::Index(b, bx(self.e(&i.index, Some(&t)))) }
            Expr::Unary(u @ ExprUnary { op: UnOp::Deref(_), expr, .. }) => { let x = self.raw(expr); let x = self.step(e, x); match self.derefs(crate::sure::start(u), crate::sure::finish(u)) { Some(f) => N::Call(f, vec![x], None), None => N::Deref(bx(x), self.plain.contains(&(crate::sure::start(u), crate::sure::finish(u)))) } }
            _ => self.e(e, None),
        }
    }
    /// Somebody who only looks does not need a constant of his own.
    fn look(&mut self, e: &Expr) -> N { let n = self.raw(e); self.seen(n) }
    fn seen(&self, n: N) -> N { match n { N::Fresh(n) if !self.p.globals.iter().enumerate().any(|(i, g)| { let mut in_it = false; if g.inner() { walk(&n, &mut |n| in_it |= matches!(n, N::Global(g) if *g as usize == i)); } in_it }) => *n, n => n } }
    /// What kind of number says where: `diagonals[-1]` of a type with its own `Index<isize>`.
    fn place_of(&self, i: &ExprIndex) -> Type { self.known.get(&crate::sure::brackets(i)).and_then(|s| crate::sure::parse(s.params.get(1)?)).filter(|t| int_ty(t).is_some()).unwrap_or_else(|| parse_quote!(usize)) }
    fn place(&mut self, e: &Expr) -> Pl {
        match e {
            Expr::Paren(p) => self.place(&p.expr),
            Expr::Infer(_) => Pl::Wild,
            Expr::Tuple(t) => Pl::Tuple(t.elems.iter().map(|e| self.place(e)).collect()),
            Expr::Array(t) if !t.elems.iter().any(|e| matches!(e, Expr::Range(_))) => Pl::Tuple(t.elems.iter().map(|e| self.place(e)).collect()),
            Expr::Unary(u @ ExprUnary { op: UnOp::Deref(_), expr, .. }) => {
                let mut on = &**expr; while let Expr::Unary(ExprUnary { op: UnOp::Deref(_), expr, .. }) | Expr::Paren(ExprParen { expr, .. }) = on { on = expr; }
                if let Expr::Path(p) = on { if let Some(l) = p.path.get_ident().and_then(|i| self.find(&i.to_string())) { l.byref.set(true); } }
                let x = self.raw(expr);
                Pl::Deref(bx(self.step(e, x)), self.plain.contains(&(crate::sure::start(u), crate::sure::finish(u))))
            }
            e if Self::is_place(e) => match self.raw(e) { N::Local(s) => Pl::Local(s), N::Field(b, f) => Pl::Field(bx(self.parts_in(*b)), f), N::Index(b, i) => Pl::Index(bx(self.parts_in(*b)), i), n @ N::Method(..) if matches!(e, Expr::Index(_)) => Pl::Deref(bx(n), true), n => Pl::Temp(bx(n)) },
            e => Pl::Temp(bx(self.e(e, None))),
        }
    }
    /// `l[1..][0] = x`: what is changed is in `l`.
    fn parts_in(&mut self, n: N) -> N { match n { N::Field(b, f) => N::Field(bx(self.parts_in(*b)), f), N::Index(b, i) => { let b = bx(self.parts_in(*b)); if let N::Range(..) = *i { self.part = true; N::Part(b, i) } else { N::Index(b, i) } } n => n } }
    /// `&mut x[a..b]`, or `x[a..b]` in front of `.reverse()`: not a copy.
    fn part_of(&mut self, e: &Expr) -> Option<N> {
        match e {
            Expr::Paren(p) => self.part_of(&p.expr), Expr::Group(p) => self.part_of(&p.expr),
            Expr::Reference(r) if r.mutability.is_some() => self.part_of(&r.expr),
            Expr::Index(i) if self.known.get(&crate::sure::brackets(i)).map_or(true, |s| s.kind != 'g') => { let mut on = &*i.expr; while let Expr::Paren(p) = on { on = &p.expr; } let b = bx(if let Expr::Index(_) = on { self.part_of(on)? } else { self.raw(on) }); let r = bx(self.e(&i.index, Some(&parse_quote!(usize)))); self.part = true; Some(N::Part(b, r)) }
            _ => None,
        }
    }
    /// The `deref_mut`s of others that rustc calls at `e`, for a part of it or for what it gives.
    fn step(&self, e: &Expr, n: N) -> N { if self.steps.is_empty() { return n; } match self.steps.get(&(crate::sure::start(e), crate::sure::finish(e))) { Some(l) => l.iter().fold(n, |n, s| N::Step(bx(n), s.clone())), None => n } }
    /// The same for what comes out of `e`. In `health.heal(1)` it is `health` that has it, and `heal` may give that back.
    fn step_out(&self, e: &Expr, n: N) -> N {
        if self.steps.is_empty() { return n; }
        let at = match e { Expr::MethodCall(m) => { let s = m.method.span().start(); (s.line, s.column + 1) } Expr::Call(c) => crate::sure::start(c), _ => return self.step(e, n) };
        match (self.known.get(&(at, (0, 0))), self.steps.get(&(crate::sure::start(e), crate::sure::finish(e)))) { (Some(s), Some(l)) if !l.iter().any(|l| l.in_(&s.ret)) => n, _ => self.step(e, n) }
    }
    /// Lowers something that may have one of those in it.
    fn within(&mut self, f: impl FnOnce(&mut Self) -> N) -> N { let had = std::mem::replace(&mut self.part, false); let n = f(self); if std::mem::replace(&mut self.part, had) { self.parts += 1; N::Within(bx(n)) } else { n } }
    /// The `deref` of ours that rustc has put there.
    fn derefs(&self, from: (usize, usize), to: (usize, usize)) -> Option<u32> { let s = self.known.get(&(from, to)).filter(|s| s.kind == 'f' && matches!(crate::sure::last(&s.path), "deref" | "deref_mut"))?; self.p.fnames.get(&s.path).copied() }
    fn is_part(e: &Expr) -> bool { match e { Expr::Paren(p) => Self::is_part(&p.expr), Expr::Reference(r) if r.mutability.is_some() => matches!(&*r.expr, Expr::Index(i) if matches!(&*i.index, Expr::Range(_))), _ => false } }
    fn args(&mut self, a: &Punctuated<Expr, Token![,]>, tys: &[Option<Type>]) -> Vec<N> { a.iter().enumerate().map(|(i, e)| if Self::is_part(e) { self.part_of(e).unwrap() } else { let n = self.e(e, tys.get(i).and_then(|t| t.as_ref())); self.coerced(e, n) }).collect() }
    /// `l.push(1)` and `l.starts_with(&[1, 2])`: which kind of number that is, rustc has said for the call. Of a
    /// method, the first one is what it is called on.
    fn args_of(&mut self, a: &Punctuated<Expr, Token![,]>, tys: &[Option<Type>], site: Option<&crate::sure::Site>, skip: usize) -> Vec<N> {
        let Some(s) = site.filter(|_| a.iter().any(numeric)) else { return self.args(a, tys) };
        let tys: Vec<Option<Type>> = a.iter().enumerate().map(|(i, e)| if !numeric(e) { None } else { s.params.get(i + skip).and_then(|t| syn::parse_str(t).ok()).filter(crate::sure::has_num) }.or_else(|| tys.get(i).cloned().flatten())).collect();
        self.args(a, &tys)
    }
    /// `add_to(self.digits_mut(), b)`, where that is a `&mut Digits` and a `&mut [u64]` is wanted.
    /// For `l.iter()` rustc says the same about `l`. So it has to be for what the call gives.
    fn coerced(&self, e: &Expr, n: N) -> N {
        let at = match e { Expr::MethodCall(m) => { let s = m.method.span().start(); (s.line, s.column + 1) } Expr::Call(c) => crate::sure::start(&c.func), _ => return n };
        let to = (crate::sure::start(e), crate::sure::finish(e)); let behind = crate::sure::behind_text;
        match (self.derefs(to.0, to.1), self.known.get(&to), self.known.get(&(at, (0, 0)))) { (Some(f), Some(d), Some(c)) if d.params.first().map_or(false, |p| behind(p) == behind(&c.ret)) => N::Call(f, vec![n], None), _ => n }
    }

    pub fn e(&mut self, x: &Expr, h: Option<&Type>) -> N {
        // `grown(health)`, where that takes a `&mut Health`.
        if !self.steps.is_empty() && matches!(x, Expr::Path(_) | Expr::Field(_) | Expr::Index(_) | Expr::Reference(_) | Expr::Call(_) | Expr::MethodCall(_)) && self.steps.contains_key(&(crate::sure::start(x), crate::sure::finish(x))) { let n = self.e_in(x, h); return self.step_out(x, n); }
        self.e_in(x, h)
    }
    /// `iter.fold(Big::ZERO, <Big>::add)` and `<Big as Start>::FIRST`.
    fn of_type(&mut self, p: &ExprPath, q: &QSelf) -> N {
        let name = p.path.segments.last().unwrap().ident.to_string(); let site = self.known.get(&(crate::sure::start(p), (0, 0))).cloned();
        if let Some(k) = site.filter(|k| matches!(k.kind, 'f' | 'F' | '?')) {
            if let (Some(&f), true) = (self.p.fnames.get(&k.path), k.which.is_none()) { if self.p.fns[f as usize].of_trait.is_none() { return N::Const(V::FnP(f)); } }
            // One of ours that is called on its first argument.
            if let Some(f) = k.path.strip_prefix('<').and_then(|p| p.split_once(" as ")).filter(|(t, _)| k.params.first().map_or(false, |p| crate::sure::behind_text(p) == *t)).and_then(|(t, _)| self.p.said(&crate::sure::parse(t)?)).and_then(|t| { let t = &self.p.types[t as usize].key; self.p.method(t, &name).or_else(|| self.p.fnames.get(&format!("{t}::{name}")).copied()) }) {
                if matches!(self.p.fns[f as usize].sig.inputs.first(), Some(FnArg::Receiver(_))) {
                    let n = k.params.len() as u32; let who = Who { to: if k.kind == '?' { To::Bound } else { To::Any }, which: k.exact().cloned(), ..Who::any() };
                    return N::Closure(Rc::new(CloCode { params: (0..n).map(|i| P::Bind(i, Rc::new(Cell::new(false)), None)).collect(), body: N::Method(bx(N::Local(0)), crate::eval::M::Other, Rc::from(&*name), (1..n).map(N::Local).collect(), None, who), nslots: n as usize, shared: false, ncap: 0, own: vec![] }), vec![]);
                }
            }
        }
        if let Type::Path(t) = &*q.ty { if t.qself.is_none() {
            // `<T as Start>::FIRST` is `T::FIRST`.
            if q.position == 0 || t.path.get_ident().map_or(false, |i| self.open.iter().any(|o| i == o)) { let mut l = t.path.clone(); l.segments.extend(p.path.segments.iter().skip(q.position).cloned()); return self.path(&l); }
            let of: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect(); let of = match (&*of[0], &self.me) { ("Self", Some(m)) if of.len() == 1 => m.clone(), _ => self.ty_at(&of) };
            if let Some(g) = self.p.gnames.get(&format!("{of}::{name}")) { return self.global(*g); }
        } }
        self.path(&p.path)
    }
    fn lent(&mut self, r: &ExprReference, h: Option<&Type>) -> N {
        // `&mut *self.data`: that is where its `deref_mut` is called.
        if let (Expr::Unary(u @ ExprUnary { op: UnOp::Deref(_), .. }), true) = (&*r.expr, r.mutability.is_some()) { if let Some(f) = self.derefs(crate::sure::start(u), crate::sure::finish(u)) { let x = N::RefMut(self.place(&u.expr)); return N::Call(f, vec![x], None); } }
        if r.mutability.is_some() { if self.theirs(&r.expr).map_or(false, |s| !self.p.provided.contains(&format!("&mut {}", crate::sure::field_name(&s.ret, &s.path)))) { return N::Unsupported("`&mut` to a field of a type that only compiled code knows".into()); } if let Expr::Index(i) = &*r.expr { if matches!(&*i.index, Expr::Range(_)) { return N::Unsupported("&mut slices".into()); } } let to = if let Expr::Tuple(_) = &*r.expr { Pl::Temp(bx(self.e(&r.expr, None))) } else if !Self::is_place(&r.expr) { Pl::Temp(bx(self.e(&r.expr, match h { Some(Type::Reference(t)) => Some(&*t.elem), _ => None }))) } else { self.place(&r.expr) }; N::RefMut(to) } else if Self::is_place(&r.expr) { once(self.look(&r.expr)) } else { let h = if let Some(Type::Reference(t)) = h { Some(&*t.elem) } else { None }; let n = self.e(&r.expr, h); once(self.seen(n)) }
    }
    /// `pair.1` is a `&mut` to something: then it is the same one, and no copy.
    fn moved(&self, x: &Expr) -> bool { !self.moves.is_empty() && self.moves.contains(&(crate::sure::start(x), crate::sure::finish(x))) }
    fn e_in(&mut self, x: &Expr, h: Option<&Type>) -> N {
        match x {
            Expr::Lit(l) => self.lit(&l.lit, h),
            Expr::Paren(p) => self.e(&p.expr, h),
            Expr::Group(p) => self.e(&p.expr, h),
            Expr::Path(p) => {
                if let Some(f) = p.path.get_ident().and_then(|_| self.derefs(crate::sure::start(p), crate::sure::finish(p))) { let x = self.raw(x); return N::Call(f, vec![x], None); }
                if let Some(l) = p.path.get_ident().and_then(|i| self.find(&i.to_string())) { let n = N::Local(l.slot); return if l.owned && !self.moved(x) { N::Copy(bx(n)) } else { n }; }
                // `<Big>::add`: without the type it would be any `add`.
                if let Some(q) = p.qself.as_ref() { return self.of_type(p, q); }
                self.path(&p.path)
            }
            Expr::Field(_) | Expr::Index(_) => { let n = self.raw(x); if self.moved(x) { n } else { N::Copy(bx(n)) } }
            Expr::Unary(u) => { let wide = self.wides.get(&(crate::sure::start(u), crate::sure::finish(u))).cloned(); let h = wide.as_ref().or(h); match u.op {
                UnOp::Deref(_) => { let n = self.raw(x); if self.moved(x) { n } else { N::Copy(bx(n)) } }
                UnOp::Not(_) | UnOp::Neg(_) if self.known.get(&(crate::sure::start(u), crate::sure::finish(u))).map_or(false, |s| s.kind == 'g') => self.only(if let UnOp::Not(_) = u.op { "!" } else { "-" }, (crate::sure::start(u), crate::sure::finish(u))).unwrap(),
                UnOp::Not(_) | UnOp::Neg(_) if self.operator_of((crate::sure::start(u), crate::sure::finish(u))).is_some() => { let (n, who) = self.operator_of((crate::sure::start(u), crate::sure::finish(u))).unwrap(); N::Method(bx(self.e(&u.expr, None)), crate::eval::M::Other, n, vec![], None, who) }
                UnOp::Not(_) => N::Not(bx(self.e(&u.expr, h))),
                UnOp::Neg(_) => match self.e(&u.expr, h) { N::Const(V::Int(i, t)) => N::Const(V::Int(i.wrapping_neg(), t)), N::Const(V::W(x)) if matches!(*x, crate::wide::Wide::I(_)) => N::Const(crate::wide::w(crate::wide::Wide::I(x.bits().wrapping_neg()))), N::Const(V::F(f)) => N::Const(V::F(-f)), N::Const(V::F32(f)) => N::Const(V::F32(-f)), n => N::Neg(bx(n)) },
                _ => N::Unsupported("operator".into()),
            } },
            // `add_to(&mut self.data, b)`: rustc goes through its `deref_mut` for a `&mut [u64]`.
            Expr::Reference(r) => match self.derefs(crate::sure::start(r), crate::sure::finish(r)) { Some(f) => { let x = if r.mutability.is_some() { self.lent(r, None) } else { self.raw(&r.expr) }; N::Call(f, vec![x], None) } None => self.lent(r, h) },
            Expr::Binary(b) => if let Some(u) = self.only(quote::ToTokens::to_token_stream(&b.op), (crate::sure::start(b), crate::sure::finish(b))) { u } else { self.binary(b, h) },
            Expr::Assign(a) => { let v = bx(self.e(&a.right, None)); N::Assign(self.place(&a.left), v) }
            Expr::If(i) => {
                self.scopes.push(vec![]); let first = self.n;
                let c = bx(self.e(&i.cond, None));
                let t = self.block(&i.then_branch, h); let t = bx(self.scoped(first, t));
                self.scopes.pop();
                N::If(c, t, i.else_branch.as_ref().map(|e| bx(self.e(&e.1, h))))
            }
            Expr::Let(l) => { let v = bx(self.raw(&l.expr)); N::LetCond(self.pat(&l.pat), v) }
            Expr::Block(b) => self.block(&b.block, h),
            Expr::Unsafe(b) => self.block(&b.block, h),
            Expr::While(w) => {
                let id = self.push_loop(&w.label);
                self.scopes.push(vec![]); let first = self.n;
                let c = bx(self.e(&w.cond, None));
                let b = self.block(&w.body, None); let b = bx(self.scoped(first, b));
                self.scopes.pop(); self.loops.pop();
                N::While(id, c, b)
            }
            Expr::Loop(w) => { let id = self.push_loop(&w.label); let b = bx(self.block(&w.body, None)); self.loops.pop(); N::Loop(id, b) }
            Expr::ForLoop(f) => if let Some(u) = self.only("for", (crate::sure::start(&f.expr), crate::sure::finish(&f.expr))) { u } else { self.for_loop(f) },
            Expr::Match(m) => {
                let s = bx(self.raw(&m.expr));
                let arms = m.arms.iter().map(|a| {
                    self.scopes.push(vec![]); let first = self.n;
                    let p = self.pat(&a.pat);
                    let g = a.guard.as_ref().map(|g| self.e(&g.1, None));
                    let b = self.e(&a.body, h); let b = self.scoped(first, b);
                    self.scopes.pop();
                    (p, g, b)
                }).collect();
                N::Match(s, arms)
            }
            Expr::Return(r) => { let t = self.ret.clone(); N::Return(r.expr.as_ref().map(|e| bx(self.e(e, t.as_ref())))) }
            Expr::Break(b) => { let id = self.loop_id(&b.label); N::Break(id, b.expr.as_ref().map(|e| bx(self.e(e, None)))) }
            Expr::Continue(c) => N::Continue(self.loop_id(&c.label)),
            Expr::Call(c) => self.call(c, h),
            Expr::MethodCall(m) => self.method(m, h),
            Expr::Struct(s) => {
                let Some((t, v)) = self.ctor(&s.path) else { return N::Unsupported(format!("unknown type {}", s.path.segments.last().unwrap().ident)) };
                if self.p.way(t, crate::prog::DROP) { return N::Unsupported(format!("making a {}, which has a `Drop`", self.p.types[t as usize].key)); }
                let p = self.p;
                let var = &p.types[t as usize].variants[v as usize];
                let f = s.fields.iter().filter_map(|f| {
                    let n = match &f.member { Member::Named(i) => i.to_string(), Member::Unnamed(i) => i.index.to_string() };
                    let i = var.fields.iter().position(|x| *x == n)?;
                    Some((i as u32, self.e(&f.expr, var.ftypes.get(i).map(|x| self.p.plain(&self.p.types[t as usize].module, x)).as_ref())))
                }).collect();
                N::Struct(t, v, f, s.rest.as_ref().map(|r| { let ty: Type = parse_str(&p.types[t as usize].key).unwrap(); bx(self.e(r, Some(&ty))) }))
            }
            Expr::Tuple(t) => {
                if t.elems.is_empty() { return N::Const(V::Unit); }
                let hs: Vec<Option<Type>> = if let Some(Type::Tuple(h)) = h { h.elems.iter().cloned().map(Some).collect() } else { vec![] };
                N::Data(TUPLE, 0, self.args(&t.elems, &hs))
            }
            Expr::Array(a) => { let h = h.and_then(|h| generic(h, 0)).cloned().or_else(|| suffix(&a.elems)); N::Array(a.elems.iter().map(|e| self.e(e, h.as_ref())).collect(), true) }
            Expr::Repeat(r) => { let h = h.and_then(|h| generic(h, 0)).cloned(); let a = bx(self.e(&r.expr, h.as_ref())); N::Repeat(a, bx(self.e(&r.len, None)), true) }
            Expr::Closure(c) => self.closure(c),
            Expr::Range(r) => { let h = h.map(|h| if ty_name(h).starts_with("Range") { crate::prog::generic(h, 0).unwrap_or(h) } else { h }); let a = r.start.as_ref().map(|e| bx(self.e(e, h))); let b = r.end.as_ref().map(|e| bx(self.e(e, h))); N::Range(a, b, matches!(r.limits, RangeLimits::Closed(_))) }
            // `x as Self::Float`
            Expr::Cast(c) if self.means(&c.ty).is_some() => { let mut c = c.clone(); *c.ty = self.means(&c.ty).unwrap(); self.e(&Expr::Cast(c), h) }
            Expr::Cast(c) if matches!(&*c.ty, Type::Ptr(_)) => N::Unsupported("a raw pointer".into()),
            Expr::Cast(c) if matches!(&*c.ty, Type::Infer(_)) => { let n = h.map(|h| ty_name(h)).filter(|n| crate::value::int(n) || matches!(n.as_str(), "f32" | "f64")).unwrap_or("_".into()); N::Cast(bx(self.e(&c.expr, None)), Rc::from(n)) }
            // `x as Word`, where only the other crate knows what a `Word` is.
            Expr::Cast(c) if matches!(&*c.ty, Type::Path(_)) && { let n = self.ty_of(&ty_name(&c.ty)); !crate::value::int(&n) && !matches!(n.as_str(), "f64" | "f32" | "char" | "bool" | "Box" | "Rc" | "Arc" | "c_int" | "c_uint" | "c_long" | "c_ulong" | "c_short" | "c_ushort" | "c_schar" | "c_uchar") } => N::Unsupported(format!("`as {}`", quote::ToTokens::to_token_stream(&c.ty))),
            Expr::Cast(c) => { let n = ty_name(&c.ty); N::Cast(bx(self.e(&c.expr, None)), Rc::from(self.ty_of(&n).as_str())) }
            Expr::Try(t) => { let e = bx(self.e(&t.expr, h)); let s = t.question_token.spans[0].start(); let at = ((s.line, s.column + 1), (s.line, s.column + 2));
                // Rustc said what the error has to become.
                if let Some(t) = self.known.get(&at).and_then(|s| crate::sure::parse(&s.ret)) { if ty_name(&t) == "Result" { if let Some(t) = generic(&t, 1) { let n = match self.p.said(t) { Some(i) if i > ERROR => self.p.types[i as usize].key.clone(), _ => self.full(t) }; return N::Try(e, Some(n)); } } }
                let r = self.ret.as_ref().map(|r| self.p.unfold(self.module, r)); N::Try(e, r.as_ref().and_then(|r| generic(r, 1)).map(|t| self.full(t))) }
            Expr::Await(a) => N::Await(bx(self.e(&a.base, h))),
            Expr::Macro(m) => self.mac(&m.mac, h),
            // A `;` for itself.
            Expr::Verbatim(t) if t.is_empty() => N::Const(V::Unit),
            _ => N::Unsupported("this kind of expression".into()),
        }
    }
    fn push_loop(&mut self, l: &Option<Label>) -> u32 { self.nl += 1; self.loops.push((l.as_ref().map(|l| l.name.ident.to_string()), self.nl)); self.nl }
    fn loop_id(&self, l: &Option<Lifetime>) -> u32 {
        match l { None => self.loops.last().map_or(0, |l| l.1), Some(l) => { let n = l.ident.to_string(); self.loops.iter().rev().find(|x| x.0.as_ref() == Some(&n)).map_or(0, |l| l.1) } }
    }
    fn binary(&mut self, b: &ExprBinary, h: Option<&Type>) -> N {
        use BinOp::*; let wide = self.wides.get(&(crate::sure::start(b), crate::sure::finish(b))).cloned(); let h = wide.as_ref().or(h);
        let asg = |o| Some(o);
        let (op, assign) = match b.op {
            Add(_) => (Op::Add, None), Sub(_) => (Op::Sub, None), Mul(_) => (Op::Mul, None), Div(_) => (Op::Div, None), Rem(_) => (Op::Rem, None),
            BitAnd(_) => (Op::And, None), BitOr(_) => (Op::Or, None), BitXor(_) => (Op::Xor, None), Shl(_) => (Op::Shl, None), Shr(_) => (Op::Shr, None),
            Eq(_) => (Op::Eq, None), Ne(_) => (Op::Ne, None), Lt(_) => (Op::Lt, None), Le(_) => (Op::Le, None), Gt(_) => (Op::Gt, None), Ge(_) => (Op::Ge, None),
            And(_) => { let l = bx(self.e(&b.left, None)); return N::AndAnd(l, bx(self.e(&b.right, None))); }
            Or(_) => { let l = bx(self.e(&b.left, None)); return N::OrOr(l, bx(self.e(&b.right, None))); }
            AddAssign(_) => (Op::Add, asg(())), SubAssign(_) => (Op::Sub, asg(())), MulAssign(_) => (Op::Mul, asg(())), DivAssign(_) => (Op::Div, asg(())), RemAssign(_) => (Op::Rem, asg(())),
            BitAndAssign(_) => (Op::And, asg(())), BitOrAssign(_) => (Op::Or, asg(())), BitXorAssign(_) => (Op::Xor, asg(())), ShlAssign(_) => (Op::Shl, asg(())), ShrAssign(_) => (Op::Shr, asg(())),
            _ => return N::Unsupported("operator".into()),
        };
        if !matches!(op, Op::Lt | Op::Le | Op::Gt | Op::Ge) { if let Some((n, who)) = self.operator_of((crate::sure::start(b), crate::sure::finish(b))) {
            let same = matches!(op, Op::Eq | Op::Ne); let l = if same { self.look(&b.left) } else if assign.is_some() { /* `*n %= d`, with an own `RemAssign<Big> for u32`. */ if self.known.get(&(crate::sure::start(b), crate::sure::finish(b))).map_or(false, |s| s.params.first().map_or(false, |p| self.changes_plain(p))) { N::RefMut(self.place(&b.left)) } else { self.raw(&b.left) } } else { self.e(&b.left, None) }; let r = if same { self.look(&b.right) } else { self.e(&b.right, None) };
            let no = op == Op::Ne && &*n == "eq"; let n = N::Method(bx(l), crate::eval::M::Other, n, vec![r], None, who); return if no { N::Not(bx(n)) } else { n };
        } }
        if assign.is_some() {
            let r = bx(self.e(&b.right, None));
            // Its number has no address here.
            if self.theirs(&b.left).is_some() { let l = bx(self.e(&b.left, None)); return N::Assign(self.place(&b.left), bx(N::Bin(op, l, r))); }
            // `*text += "more"`: nobody has to make the whole text again.
            if !matches!(&*b.left, Expr::Path(_)) && self.known.get(&(crate::sure::start(b), crate::sure::finish(b))).map_or(false, |s| s.path == "<std::string::String as std::ops::AddAssign<&str>>::add_assign") { return N::Method(bx(self.raw(&b.left)), crate::eval::M::push_str, Rc::from("push_str"), vec![*r], None, Who::is(To::Std)); }
            return N::OpAssign(op, self.place(&b.left), r);
        }
        let cmp = matches!(op, Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge);
        // `n > 1 << 100`
        let side = |l: &mut Self, x: &Expr| if let (Some(_), Expr::Lit(_) | Expr::Binary(_) | Expr::Unary(_) | Expr::Paren(_)) = (&wide, x) { l.e(x, wide.as_ref()) } else { l.look(x) };
        let l = if cmp { side(self, &b.left) } else { self.e(&b.left, h) };
        let r = if cmp { side(self, &b.right) } else { self.e(&b.right, if matches!(op, Op::Shl | Op::Shr) { None } else { h }) };
        // `x < !0 % 10`: only rustc knows how many bits that has.
        if match op { Op::Shr => loose(&l), Op::Div | Op::Rem => loose(&l) && (loose(&r) || plain(&r)) || plain(&l) && loose(&r), _ => false } { return N::Unsupported("`!0` of a type that is not written".into()); }
        N::Bin(op, bx(l), bx(r))
    }
    fn for_loop(&mut self, f: &ExprForLoop) -> N { self.within(|l| l.for_in(f)) }
    fn for_in(&mut self, f: &ExprForLoop) -> N {
        let mut it = &*f.expr;
        while let Expr::Paren(p) = it { it = &p.expr; }
        if let (Pat::Ident(_) | Pat::Wild(_), Expr::Range(ExprRange { start: Some(a), end: Some(b), limits, .. })) = (&*f.pat, it) {
            let (a, b) = (bx(self.e(a, None)), bx(self.e(b, None)));
            let id = self.push_loop(&f.label);
            self.scopes.push(vec![]);
            let s = self.slot();
            if let Pat::Ident(i) = &*f.pat { self.bind(&i.ident.to_string(), s, false); }
            let body = bx(self.block(&f.body, None));
            self.scopes.pop(); self.loops.pop();
            return N::ForRange(id, s, a, b, matches!(limits, RangeLimits::Closed(_)), body);
        }
        let mutp = matches!(it, Expr::Reference(ExprReference { mutability: Some(_), .. })) || self.known.get(&(crate::sure::start(&f.expr), crate::sure::finish(&f.expr))).map_or(false, |s| s.ret.contains("::IterMut<"))
            // `for x in l`, where nobody knows more than that an `x` is a `&mut u64`.
            || matches!(&*f.pat, Pat::Ident(i) if { let at = i.ident.span().start(); self.muts.contains(&(at.line, at.column + 1)) });
        // An array is a copy. Whoever has the original may still need it.
        let i = bx(if Self::is_part(it) { self.part_of(it).unwrap() } else if let Expr::Path(_) | Expr::Field(_) = it { self.e(it, None) } else { self.raw(it) });
        let id = self.push_loop(&f.label);
        self.scopes.push(vec![]); let first = self.n;
        let p = self.pat(&f.pat);
        let body = self.block(&f.body, None); let body = bx(self.scoped(first, body));
        self.scopes.pop(); self.loops.pop();
        N::For(id, p, i, mutp, body)
    }
    fn closure(&mut self, c: &ExprClosure) -> N {
        struct Ids(Vec<String>);
        impl<'a> visit::Visit<'a> for Ids {
            fn visit_path(&mut self, p: &'a Path) { if let Some(i) = p.get_ident() { self.0.push(i.to_string()); } visit::visit_path(self, p); }
            fn visit_macro(&mut self, m: &'a Macro) { ids(m.tokens.clone(), &mut self.0); }
        }
        fn ids(t: proc_macro2::TokenStream, out: &mut Vec<String>) {
            for t in t { match t {
                proc_macro2::TokenTree::Ident(i) => out.push(i.to_string()),
                proc_macro2::TokenTree::Group(g) => ids(g.stream(), out),
                proc_macro2::TokenTree::Literal(l) => { let s = l.to_string(); for p in s.split('{').skip(1) { let n: String = p.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if !n.is_empty() { out.push(n); } } }
                _ => {}
            } }
        }
        let mut v = Ids(vec![]);
        visit::Visit::visit_expr(&mut v, &c.body);
        let mut caps: Vec<Loc> = vec![];
        for n in &v.0 { if let Some(l) = self.find(n) { if !caps.iter().any(|c| c.slot == l.slot) { caps.push(l.clone()); } } }
        let (ret, loops) = (self.ret.take(), std::mem::take(&mut self.loops));
        self.ret = if let ReturnType::Type(_, t) = &c.output { Some((**t).clone()) } else { None };
        let shared = !caps.is_empty() && c.capture.is_none();
        let r = if shared {
            self.scopes.push(vec![]); let first = self.n;
            let params = c.inputs.iter().map(|p| self.pat(p)).collect();
            let body = self.e(&c.body, None); let body = self.scoped(first, body);
            self.scopes.pop();
            N::Closure(Rc::new(CloCode { params, body, nslots: 0, shared: true, ncap: 0, own: vec![] }), vec![])
        } else {
            let (sc, n) = (std::mem::replace(&mut self.scopes, vec![vec![]]), std::mem::replace(&mut self.n, 0));
            for l in &caps { let s = self.slot(); self.bind(&l.name, s, l.owned); }
            self.scopes.push(vec![]);
            let params = c.inputs.iter().map(|p| self.pat(p)).collect();
            let body = self.e(&c.body, None);
            let nslots = self.n as usize;
            self.scopes = sc; self.n = n;
            N::Closure(Rc::new(CloCode { params, body, nslots, shared: false, ncap: caps.len(), own: caps.iter().map(|l| l.owned).collect() }), caps.iter().map(|l| l.slot).collect())
        };
        self.ret = ret; self.loops = loops;
        r
    }

    fn means(&self, t: &Type) -> Option<Type> {
        let Type::Path(p) = t else { return None }; if p.qself.is_some() || p.path.segments.len() != 2 || p.path.segments[0].ident != "Self" { return None; }
        self.assoc.as_ref()?.3.iter().find(|x| p.path.segments[1].ident == x.0).map(|x| x.1.clone())
    }
    fn path(&mut self, p: &Path) -> N {
        // `const P: usize` of this function, whatever else has that name.
        if let Some(i) = p.get_ident() { let i = i.to_string(); if self.numbers.contains(&i) && self.find(&i).is_none() { return N::Host(Rc::from(self.p.outside(self.module, &[i])), vec![], None); } }
        // `T::MAX`: only the wrappers for this `T` know. For a function, rustc has something to say.
        if p.segments.len() == 2 && self.open.iter().any(|o| p.segments[0].ident == o) && !self.known.contains_key(&(crate::sure::start(p), (0, 0))) { return N::Host(Rc::from(self.p.outside(self.module, &p.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>())), vec![], None); }
        // It is nothing at all, and `make_at` knows how to make one of that.
        if p.segments.last().map_or(false, |l| l.ident == "PhantomData") { return N::Const(V::Unit); }
        let mut s: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
        if let ("Self", Some(m)) = (s[0].as_str(), &self.me) { s[0] = m.rsplit([':', '.']).next().unwrap().into(); }
        let last = s.last().unwrap().clone();
        if self.vague(p) { return N::Unsupported(format!("`{last}`, which several enums have")); }
        if s.len() == 1 && self.find(&last).is_none() && self.func_id(&s).is_none() { if let Some(l) = self.of_std(&s) { s = l; } }
        // `const B: usize` here, and a `struct B` in another module.
        if s.len() == 1 && self.nearer_variant(&last).is_none() { if let Some(g) = self.p.global_of(self.module, &s) { return self.global(g); } }
        if let Some((t, v)) = self.ctor(p).filter(|(t, v)| { let v = &self.p.types[*t as usize].variants[*v as usize]; v.fields.is_empty() || v.tuple }) {
            if self.p.way(t, crate::prog::DROP) { return N::Unsupported(format!("making a {}, which has a `Drop`", self.p.types[t as usize].key)); }
            return if self.p.types[t as usize].variants[v as usize].fields.is_empty() { N::Data(t, v, vec![]) } else { N::Const(V::Ctor(t, v)) };
        }
        if s.len() == 1 {
            // `use std::f64::consts::PI;`
            if let Some(x) = self.p.spelled(self.module, &s).strip_prefix("std::f64::consts::").and_then(f64_const) { return N::Const(V::F(x)); }
            if let Some(x) = self.p.spelled(self.module, &s).strip_prefix("std::f32::consts::").and_then(f64_const) { return N::Const(V::F32(x as f32)); }
        } else {
            let t = self.ty_at(&s[..s.len() - 1]);
            if let Some(g) = self.p.gnames.get(&format!("{t}::{last}")) { return self.global(*g); }
            if let Some(x) = crate::wide::limit(&t, &last) { return N::Const(x); }
            if let Some(i) = T::parse(&t) { match last.as_str() { "MAX" => return N::Const(V::Int(i.max() as i64, i)), "MIN" => return N::Const(V::Int(i.min() as i64, i)), "BITS" => return N::Const(V::Int(i.bits() as i64, T::U32)), _ => {} } }
            match (t.as_str(), last.as_str()) {
                ("f64", "MAX") => return N::Const(V::F(f64::MAX)), ("f64", "MIN") => return N::Const(V::F(f64::MIN)), ("f64", "INFINITY") => return N::Const(V::F(f64::INFINITY)),
                (t @ ("f64" | "f32"), n) if float_const(t == "f64", n).is_some() => return N::Const(float_const(t == "f64", n).unwrap_or(V::Unit)),
                ("char", "MAX") => return N::Const(V::Char(char::MAX)), ("char", "REPLACEMENT_CHARACTER") => return N::Const(V::Char(char::REPLACEMENT_CHARACTER)),
                ("f64", "NEG_INFINITY") => return N::Const(V::F(f64::NEG_INFINITY)), ("f64", "NAN") => return N::Const(V::F(f64::NAN)), ("f64", "EPSILON") => return N::Const(V::F(f64::EPSILON)),
                ("f32", "MAX") => return N::Const(V::F32(f32::MAX)), ("f32", "MIN") => return N::Const(V::F32(f32::MIN)), ("f32", "INFINITY") => return N::Const(V::F32(f32::INFINITY)),
                ("f32", "NEG_INFINITY") => return N::Const(V::F32(f32::NEG_INFINITY)), ("f32", "NAN") => return N::Const(V::F32(f32::NAN)), ("f32", "EPSILON") => return N::Const(V::F32(f32::EPSILON)),
                ("consts", n) if self.p.spelled(self.module, &s).starts_with("std::f32::") => if let Some(x) = f64_const(n) { return N::Const(V::F32(x as f32)); },
                ("consts", n) => if let (Some(x), true) = (f64_const(n), self.p.spelled(self.module, &s).starts_with("std::f64::")) { return N::Const(V::F(x)); },
                _ => {}
            }
            if let Some(g) = self.p.global_of(self.module, &s) { return self.global(g); }
            // `impl Named for Box<T>` does not make it one of ours.
            let t = match self.p.ty_id(&t) { Some(i) if i > ERROR && self.p.types[i as usize].src.is_none() => t.rsplit("::").next().unwrap().to_string(), _ => t };
            // Wrapping changes nothing for us.
            if matches!((t.as_str(), last.as_str()), ("Cow", "Borrowed" | "Owned") | ("Box", "new")) { return N::Closure(Rc::new(CloCode { params: vec![P::Bind(0, Rc::new(Cell::new(false)), None)], body: N::Local(0), nslots: 1, shared: false, ncap: 0, own: vec![] }), vec![]); }
            // `String::from`, `char::is_whitespace`, `u64::from` used as a value
            if self.func_id(&s).is_none() {
                // Rustc knows what `Default::default` is about here.
                let site = self.known.get(&(crate::sure::start(p), (0, 0))); let gives = site.and_then(|s| crate::sure::parse(&s.ret));
                if let ("Default", "default", Some(g)) = (t.as_str(), last.as_str(), &gives) { return N::Closure(Rc::new(CloCode { params: vec![], body: N::Default(Rc::new(self.p.full_names(self.module, g))), nslots: 0, shared: false, ncap: 0, own: vec![] }), vec![]); }
                // `.map(Value::Bool)`
                if let Some(x) = site.filter(|x| x.kind == 'w' && !x.params.is_empty() && last.starts_with(|c: char| c.is_uppercase())) { return self.called(x, Rc::from(self.p.outside(self.module, &s))); }
                if last.starts_with(|c: char| c.is_uppercase()) || self.p.provided.contains(&format!("={}::{last}", s[s.len() - 2])) { return N::Host(Rc::from(self.p.outside(self.module, &s)), vec![], None); }
                let n = site.map_or_else(|| takes(&t, &last), |s| s.params.len() as u32);
                return N::Closure(Rc::new(CloCode { params: (0..n).map(|i| P::Bind(i, Rc::new(Cell::new(false)), None)).collect(), body: { let b = self.static_call(&t, &last, (0..n).map(N::Local).collect(), gives.as_ref()); self.same = false; b }, nslots: n as usize, shared: false, ncap: 0, own: vec![] }), vec![]); }
        }
        if let Some(f) = self.func_id(&s) { return if self.p.fns[f as usize].of_trait.is_some() { N::Unsupported(format!("`{}` as a function", s.join("::"))) } else { N::Const(V::FnP(f)) }; }
        let to: Rc<str> = Rc::from(self.p.outside(self.module, &s));
        // The name of a function that is not ours, where a function is wanted.
        if let Some(x) = self.known.get(&(crate::sure::start(p), (0, 0))).filter(|x| x.kind == 'w' && s.len() == 1) {
            return self.called(x, to);
        }
        N::Host(to, vec![], None)
    }
    /// A wrapper as a function of its own.
    fn called(&self, x: &crate::sure::Site, to: Rc<str>) -> N {
        let n = x.params.len() as u32; let how = crate::sure::exact(&x.params, crate::sure::parse(&x.ret), x.plain(&self.open));
        N::Closure(Rc::new(CloCode { params: (0..n).map(|i| P::Bind(i, Rc::new(Cell::new(false)), None)).collect(), body: N::Host(to, (0..n).map(N::Local).collect(), Some(Rc::new(how))), nslots: n as usize, shared: false, ncap: 0, own: vec![] }), vec![])
    }
    fn global(&self, g: u32) -> N { let x = &self.p.globals[g as usize]; if x.fixed { N::Host(Rc::from(format!("static {}", x.key.replace("::", "."))), vec![], None) } else if x.same() { N::Global(g) } else { N::Fresh(bx(N::Global(g))) } }
    /// `max`, after a `use std::cmp::max;`, if that is something that the interpreter has itself.
    fn of_std(&self, s: &[String]) -> Option<Vec<String>> {
        let full: Vec<String> = self.p.spelled(self.module, s).split("::").map(String::from).collect();
        match full.as_slice() { [lib, .., t, f] if lib == "std" && has_static(t, f) => Some(full), _ => None }
    }
    fn func_id(&self, s: &[String]) -> Option<u32> {
        if s.len() >= 2 { if let Some(f) = self.p.method(&self.ty_at(&s[..s.len() - 1]), s.last().unwrap()) { return Some(f); } }
        self.p.resolve_fn(self.module, s)
    }
    /// Rustc said that this is for compiled code only.
    /// `x.f` of a type that is not ours.
    fn theirs(&self, e: &Expr) -> Option<&Rc<crate::sure::Site>> { match e { Expr::Paren(p) => self.theirs(&p.expr), Expr::Field(f) => self.known.get(&(crate::sure::start(f), crate::sure::finish(f))).filter(|s| s.kind == 'x'), _ => None } }
    fn no_field(&self, f: &ExprField) -> Option<N> {
        let s = self.known.get(&(crate::sure::start(f), crate::sure::finish(f))).filter(|s| matches!(s.kind, 'x' | 'g') && s.params.is_empty())?;
        if s.kind == 'x' && self.p.provided.contains(&crate::sure::field_name(&s.ret, &s.path)) { return None; }
        Some(N::Unsupported(format!("`.{}` of a {}, which only compiled code knows", s.path, s.ret.replace(' ', ""))))
    }
    /// An iterator that the interpreter makes, or a variable with one.
    fn made_here(&self, e: &Expr) -> bool {
        match e {
            Expr::Paren(p) => self.made_here(&p.expr),
            Expr::Path(p) => p.path.get_ident().and_then(|i| self.find(&i.to_string())).map_or(false, |l| self.iters.contains(&l.slot)),
            Expr::MethodCall(m) => { let s = m.method.span().start(); self.known.get(&((s.line, s.column + 1), (0, 0))).map_or(false, |s| s.kind == 'i' && ["std::iter::", "std::slice::Iter", "std::str::"].iter().any(|i| s.ret.starts_with(i))) }
            _ => false,
        }
    }
    fn only(&self, what: impl std::fmt::Display, at: ((usize, usize), (usize, usize))) -> Option<N> { let s = self.known.get(&at).filter(|s| s.kind == 'g')?; Some(N::Unsupported(format!("`{what}` ({}), which only compiled code can do here", crate::sure::last(&s.path)))) }
    /// The type that comes out here, as far as rustc said so.
    fn gives(&self, at: (usize, usize)) -> Option<Type> {
        let t = crate::sure::parse(&self.known.get(&(at, (0, 0)))?.ret)?;
        Some(match self.p.said(&t) { Some(i) if i > ERROR && !matches!(t, Type::Reference(_)) => parse_str(&self.p.types[i as usize].key).unwrap_or(t), _ => t })
    }
    fn call(&mut self, c: &ExprCall, h: Option<&Type>) -> N { self.within(|l| l.call_in(c, h)) }
    fn call_in(&mut self, c: &ExprCall, h: Option<&Type>) -> N {
        let place = if let Expr::Path(p) = &*c.func { crate::sure::start(p) } else { (0, 0) };
        if let Some(u) = self.only(quote::ToTokens::to_token_stream(&c.func), (place, (0, 0))) { return u; }
        // Also where it has a wrapper of its own: the list is ours afterwards.
        if self.known.get(&(place, (0, 0))).map_or(false, |s| crate::sure::last(&s.path) == "with_capacity" && crate::sure::of_std(&s.path)) && self.p.book.as_ref().map_or(false, |b| b.asks_room(self.module)) { return N::Unsupported("`with_capacity`, and somebody here asks for the capacity".into()); }
        let gives = self.gives(place); let h = gives.as_ref().or(h);
        let n = self.call_of(c, h);
        // `Box::new(f(x))` is `f(x)`, and what rustc said about the one is not true for the other.
        if std::mem::take(&mut self.same) { return n; }
        match (n, self.known.get(&(place, (0, 0)))) { (N::Host(p, a, h), Some(s)) if matches!(s.kind, 'w' | 'i' | '?') => N::Host(p, a, Some(Rc::new(crate::sure::exact(&s.params, crate::sure::parse(&s.ret).or(h.map(|t| (*t).clone())), s.plain(&self.open))))), (n, _) => n }
    }
    /// `mem::replace(&mut self.one, other)`, where that is a `&X`: a reference is what it points to here, and that is not what
    /// changes. So it is an assignment, and the same for `mem::swap`.
    fn by_reference(&self, c: &ExprCall) -> Option<Expr> {
        let Expr::Path(p) = &*c.func else { return None }; let s = self.known.get(&(crate::sure::start(p), (0, 0)))?;
        let f = crate::sure::last(&s.path); if !matches!(f, "replace" | "swap") || !s.path.contains("mem::") { return None; }
        let to = s.params.first()?.split_once("mut ")?.1; if !to.starts_with('&') || to.starts_with("&str") || to.starts_with("&[") || to.trim_start_matches('&').split_once(' ').map_or(false, |x| x.0 == "mut" || x.0.starts_with('\'') && x.1.starts_with("mut ")) { return None; }
        fn place(e: &Expr) -> Option<&Expr> { match e { Expr::Path(_) => Some(e), Expr::Field(f) => place(&f.base).map(|_| e), Expr::Paren(p) => place(&p.expr), _ => None } }
        let at = |e: &Expr| if let Expr::Reference(r) = e { place(&r.expr).filter(|_| r.mutability.is_some()).cloned() } else { None };
        let (a, b) = (at(c.args.first()?)?, c.args.get(1)?);
        Some(if f == "swap" { let b = at(b)?; syn::parse_quote!({ let old__ = #a; #a = #b; #b = old__; }) } else { syn::parse_quote!({ let old__ = #a; #a = #b; old__ }) })
    }
    fn call_of(&mut self, c: &ExprCall, h: Option<&Type>) -> N {
        // In bare mode (no rustc analysis in `p.book`), `by_reference` cannot rewrite
        // `mem::replace`/`mem::swap` on `&mut` reference fields as assignments.
        // The generic builtin path gives wrong results for nested `&mut` field access
        // inside closures, so refuse these calls instead. Only field accesses
        // (e.g. `self.field`) are refused; bare local variables may hold non-reference
        // types that the builtin path handles correctly.
        if self.p.book.is_none() {
            if let Expr::Path(p) = &*c.func {
                let path = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
                let last = p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                if matches!(last.as_str(), "replace" | "swap") && (path.contains("mem::") || path == "replace" || path == "swap") {
                    fn is_mut_field(e: &Expr) -> bool {
                        match e {
                            Expr::Reference(r) if r.mutability.is_some() => matches!(&*r.expr, Expr::Field(_)),
                            Expr::Paren(p) => is_mut_field(&p.expr),
                            _ => false,
                        }
                    }
                    if c.args.first().map_or(false, is_mut_field) {
                        return N::Unsupported(format!("`mem::{last}` on a `&mut` field, which needs rustc analysis (use `hybrid` mode)"));
                    }
                }
            }
        }
        if let Some(e) = self.by_reference(c) { return self.e(&e, h); }
        if let Expr::Path(p) = &*c.func { if self.vague(&p.path) && self.find(&p.path.segments[0].ident.to_string()).is_none() { return N::Unsupported(format!("`{}`, which several enums have", p.path.segments[0].ident)); } }
        if let (Expr::Path(p), true) = (&*c.func, c.args.is_empty()) { let s = p.path.segments[0].ident.span().start(); if let Some(d) = site_name(self.key, &self.at, (s.line, s.column)).filter(|d| self.p.provided.contains(d)) { return N::Host(Rc::from(d), vec![], None); } }
        let Expr::Path(p) = &*c.func else { let f = bx(self.raw(&c.func)); let a = self.args(&c.args, &[]); return N::CallV(f, a); };
        if let Some(l) = p.path.get_ident().and_then(|i| self.find(&i.to_string())) { let f = bx(N::Local(l.slot)); let a = self.args(&c.args, &[]); return N::CallV(f, a); }
        // `Fixed(7)` after `use ansi_term::Color::*` is not our own `Fixed`, if rustc says that it is theirs.
        let theirs = self.known.get(&(crate::sure::start(p), (0, 0))).map_or(false, |s| s.kind == 'w');
        if let Some((t, v)) = self.ctor(&p.path).filter(|c| c.0 <= ERROR || !theirs) {
            if self.p.way(t, crate::prog::DROP) { return N::Unsupported(format!("making a {}, which has a `Drop`", self.p.types[t as usize].key)); }
            let known = if t == OPTION || t == RESULT { h.map(|h| self.p.unfold(self.module, h)) } else { None };
            let h = known.as_ref();
            let tys: Vec<Option<Type>> = if t == OPTION { vec![h.and_then(|h| generic(h, 0)).cloned()] } else if t == RESULT { vec![h.and_then(|h| generic(h, v as usize)).cloned()] } else { self.p.types[t as usize].variants[v as usize].ftypes.iter().map(|x| Some(self.p.plain(&self.p.types[t as usize].module, x))).collect() };
            return N::Data(t, v, self.args(&c.args, &tys));
        }
        let mut s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        // `<char as TryFrom<u32>>::try_from(n)` is `char::try_from(n)`, unless the trait is ours.
        if let Some(q) = p.qself.as_ref().filter(|q| q.position > 0 && s.len() > 1 && matches!(&*q.ty, Type::Path(t) if t.qself.is_none()) && self.func_id(&s).is_none()) { s = vec![ty_name(&q.ty), s.pop().unwrap()]; }
        // Rustc said which function it is.
        let site = self.known.get(&(crate::sure::start(p), (0, 0))).cloned();
        let kind = site.as_ref().map_or('?', |s| s.kind);
        // `i64::try_from(small)`, which cannot fail. In newer versions of Rust, `Infallible` is `!`.
        if let (Some(k), true, 1) = (&site, s.last().is_some_and(|n| n == "try_from"), c.args.len()) { if let Some(to) = k.ret.strip_prefix("std::result::Result<").and_then(|r| r.strip_suffix(", std::convert::Infallible>").or_else(|| r.strip_suffix(", !>"))).filter(|_| crate::sure::of_std(&k.path)) {
            let mut a = self.args_of(&c.args, &[], site.as_deref(), 0); if k.params[0] == to { return N::Data(RESULT, 0, a); } if crate::value::int(to) { return N::Data(RESULT, 0, vec![N::Cast(bx(a.remove(0)), Rc::from(to))]); }
        } }
        if let (Some(k), 'f' | 'F') = (&site, kind) { if let Some(&f) = self.p.fnames.get(&k.path).filter(|f| self.p.fns[**f as usize].of_trait.is_none() || k.which.is_some()) { let tys: Vec<Option<Type>> = self.p.fns[f as usize].sig.inputs.iter().map(|a| if let FnArg::Typed(t) = a { Some(self.p.plain(&self.p.fns[f as usize].scope, &t.ty)) } else { None }).collect(); let a = self.args_of(&c.args, &tys, site.as_deref(), 0); return N::Call(f, a, k.which.clone()); } }
        // `zip(a, b)` and `Iterator::cmp(a, b)`: two iterators, whoever makes them.
        if let (Some(k), 2) = (&site, c.args.len()) {
            if k.path.starts_with("std::iter::zip::<") { if let Ok([a, b]) = <[N; 2]>::try_from(self.args_of(&c.args, &[], site.as_deref(), 0)) { return N::Method(bx(all_of(a, k.params.first())), crate::eval::M::zip, Rc::from("zip"), vec![all_of(b, k.params.get(1))], None, Who::any()); } }
            if let Some(b) = Some(&k.path).filter(|p| p.contains(" as std::iter::Iterator>::")).and_then(|_| iter_order(s.last()?)) { let a = self.args_of(&c.args, &[], site.as_deref(), 0); return N::Builtin(b, a, None); }
        }
        // `iter::repeat(x)` is ours, whatever `x` is.
        let at = if site.as_ref().map_or(false, |s| s.exact().is_some()) { self.p.outside(self.module, &s) } else { String::new() };
        if let Some(w) = site.as_ref().and_then(|s| s.exact().filter(|_| s.only() || !at.split('\n').next().and_then(|n| n.rsplit_once("::")).map_or(false, |(a, b)| has_static(a, b)))) { let a = self.args_of(&c.args, &[], site.as_deref(), 0); return N::Host(Rc::from(format!("{w}\n{at}")), a, h.cloned().map(Rc::new)); }
        if kind == 'w' && (s.len() < 2 || !has_static(&s[s.len() - 2], &s[s.len() - 1])) { let a = self.args_of(&c.args, &[], site.as_deref(), 0); return N::Host(Rc::from(self.p.outside(self.module, &s)), a, h.cloned().map(Rc::new)); }
        // `ser::Serializer::serialize_f32(self.ser, v)`: what that looks like here is not what rustc took.
        if let (Some(k), '?', Some(f)) = (&site, kind, self.func_id(&s)) { if let (Some((t, _)), Some(me)) = (k.path.strip_prefix('<').and_then(|p| p.split_once(" as ")), &self.p.fns[f as usize].self_ty) { if let Some(t) = crate::sure::parse(t).and_then(|t| self.p.said(&t)).map(|t| &self.p.types[t as usize].key) { if t != me && self.p.ty_id(me).is_some() { return N::Unsupported(format!("`{}`, which is that of `{t}`", s.join("::"))); } } } }
        // `i64::try_from(n)` may be that of `std`, though we have one that takes a `Value`.
        let theirs = |f: &u32| site.is_some() && !matches!(kind, 'f' | 'F') && { let f = &self.p.fns[*f as usize]; f.imp.as_ref().map_or(false, |i| i.1.is_some()) && f.self_ty.as_ref().map_or(false, |t| !self.p.has(t)) };
        let of_std = self.func_id(&s).map_or(false, |f| theirs(&f) || site.is_none() && crate::sure::std_first(self.p, f, &s));
        if let Some(mut f) = self.func_id(&s).filter(|_| !matches!(kind, 'i' | 'w') && !of_std) {
            let q = p.qself.as_ref();
            let p = self.p;
            if p.fns[f as usize].of_trait.is_some() {
                // `Named::hello(&shop)`: a shop may have its own.
                let name = s.last().unwrap();
                if matches!(p.fns[f as usize].sig.inputs.first(), Some(FnArg::Receiver(_))) && !c.args.is_empty() {
                    let mut a = self.args_of(&c.args, &[], site.as_deref(), 0); let r = a.remove(0);
                    let to = if p.shared_name(name) { p.fns[f as usize].key.rsplit_once("::").map(|k| k.0) } else { None };
                    return N::Method(bx(r), if to.is_some() { crate::eval::M::Other } else { crate::eval::M::of(name) }, Rc::from(to.map_or(name.clone(), |k| format!("{name}@{k}"))), a, None, Who::any());
                }
                match q.and_then(|q| p.method(&self.ty_at(&[ty_name(&q.ty)]), name)) { Some(g) => f = g, None => return N::Unsupported(format!("`{}` without a type", s.join("::"))) }
            }
            let tys: Vec<Option<Type>> = p.fns[f as usize].sig.inputs.iter().map(|a| if let FnArg::Typed(t) = a { Some(p.plain(&p.fns[f as usize].scope, &t.ty)) } else { None }).collect();
            let a = self.args_of(&c.args, &tys, site.as_deref(), 0);
            return N::Call(f, a, None);
        }
        // `use std::cmp::max;`
        if s.len() < 2 { if let Some(l) = self.of_std(&s) { s = l; } }
        if s.len() < 2 { let a = self.args_of(&c.args, &[], site.as_deref(), 0); return N::Host(Rc::from(self.p.outside(self.module, &s)), a, h.cloned().map(Rc::new)); }
        let t = self.ty_at(&s[..s.len() - 1]);
        let hint = p.path.segments.iter().nth(s.len() - 2).is_none_or(|s| s.arguments.is_empty()).then_some(()).map_or_else(|| { let mut q = p.path.clone(); q.segments.pop(); let l = q.segments.pop().unwrap().into_value(); q.segments.push_value(l); let q: Type = parse_quote!(#q); Some(q) }, |_| h.cloned());
        let elem = hint.as_ref().filter(|_| t == "Box").and_then(|h| generic(h, 0)).cloned();
        let a = self.args_of(&c.args, &[elem.or_else(|| T::parse(&t).map(|_| parse_quote!(i64)).filter(|_| false))], site.as_deref(), 0);
        self.mine = kind == 'i';
        match self.static_call(&t, s.last().unwrap(), a, hint.as_ref()) {
            N::Method(r, m, n, a, h, w) if of_std && w.to == To::Any => N::Method(r, m, n, a, h, Who::is(To::Std)),
            // Unless an alias or a type of ours is behind that name.
            N::Host(p, a, h) if *p == *s[s.len() - 2..].join("::") => N::Host(Rc::from(self.p.outside(self.module, &s)), a, h),
            n => n,
        }
    }
    fn static_call(&mut self, t: &str, f: &str, mut a: Vec<N>, h: Option<&Type>) -> N {
        // The wrapper of that name is for something else, if rustc says that this one is for us.
        let mine = std::mem::take(&mut self.mine) && has_static(t.rsplit("::").next().unwrap(), f);
        // `impl Keyed for Arc<T>` does not make `Arc` one of ours.
        let t = match self.p.ty_id(t) { Some(i) if i > ERROR && self.p.types[i as usize].src.is_none() => t.rsplit("::").next().unwrap(), _ => t };
        let path = format!("{t}::{f}");
        if f == "with_capacity" && self.p.ty_id(t).is_none() && self.p.book.as_ref().map_or(false, |b| b.asks_room(self.module)) { return N::Unsupported("`with_capacity`, and somebody here asks for the capacity".into()); }
        let ours = matches!((t, f), ("String" | "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet", "new" | "with_capacity") | ("iter", "once" | "empty" | "repeat_with" | "repeat" | "repeat_n" | "from_fn" | "successors") | ("mem", "take" | "swap" | "replace") | ("cmp", "max" | "min"));
        // `Ord::cmp(a, b)` is `a.cmp(b)`.
        if let ("Ord", "cmp" | "max" | "min") | ("PartialOrd", "partial_cmp" | "lt" | "le" | "gt" | "ge") | ("PartialEq", "eq" | "ne") | ("Clone", "clone") | ("ToString", "to_string") | ("ToOwned", "to_owned") = (t, f) { if self.p.ty_id(t).is_none() && !a.is_empty() { let r = a.remove(0); return N::Method(bx(r), crate::eval::M::of(f), Rc::from(f), a, None, Who::any()); } }
        // A function in an `Rc<dyn Fn()>` is that function.
        if let ("Rc" | "Arc" | "Box", "new", [N::Closure(..) | N::Const(V::Clo(_) | V::FnP(_) | V::Ctor(..))]) = (t, f, a.as_slice()) { return a.remove(0); }
        if t == "Cow" { self.cow = true; } if let ("Cow", "Borrowed", 1) = (t, f, a.len()) { return N::Builtin("borrowed", a, None); }
        if let ("Cow", "Owned", 1) = (t, f, a.len()) { self.same = true; return a.remove(0); }
        // Somebody has a wrapper to put a closure or something else into a box. We need none.
        if self.p.provided.contains(&path) && !ours && !mine && path != "Box::new" { return N::Host(Rc::from(path), a, h.cloned().map(Rc::new)); }
        let b = |n: &'static str, a| N::Builtin(n, a, h.cloned().map(Rc::new));
        match (t, f) {
            ("String", "new" | "with_capacity") => N::NewStr(Rc::from("")),
            ("String", "from") => N::Method(bx(a.remove(0)), crate::eval::M::to_string, Rc::from("to_string"), vec![], None, Who::any()),
            ("Vec" | "VecDeque", "new" | "with_capacity") => N::Array(vec![], false),
            ("HashMap" | "BTreeMap", "new" | "with_capacity") => b("map_new", vec![]),
            ("HashSet" | "BTreeSet", "new" | "with_capacity") => b("set_new", vec![]),
            ("Box", "from") => { self.same = true; b("own", a) }
            ("Box" | "Some" | "Cow", "new" | "pin" | "from") => { self.same = true; a.remove(0) }
            ("mem", "take") => b("take", a), ("mem", "swap") => b("swap", a), ("mem", "replace") => b("replace", a),
            ("cmp", "max") => b("max", a), ("cmp", "min") => b("min", a),
            ("Instant", "now") => b("now", a), ("process", "exit") => b("exit", a),
            ("char", "from_digit") => b("from_digit", a), ("char", "from_u32") => b("from_u32", a), ("char", "from") => N::Cast(bx(a.remove(0)), Rc::from("char")),
            ("Default", "default") => match h { Some(h) => N::Default(Rc::new(self.p.full_names(self.module, h))), None => N::Unsupported("Default::default() with no known type".into()) },
            ("hint", "black_box") => { self.same = true; a.remove(0) }
            ("iter", "repeat_with") => b("repeat_with", a), ("iter", "repeat") => b("repeat", a), ("iter", "repeat_n") if a.len() == 2 => b("repeat_n", a), ("iter", "from_fn") => b("from_fn", a), ("iter", "successors") if a.len() == 2 => b("successors", a),
            ("iter", "once" | "empty") => N::Method(bx(N::Array(a, false)), crate::eval::M::into_iter, Rc::from("into_iter"), vec![], None, Who::any()),
            ("iter", "successors") => N::Unsupported(format!("std::iter::{f}")),
            ("Display" | "Debug", "fmt") if a.len() == 2 => { let r = a.remove(0); N::Method(bx(r), crate::eval::M::of(f), Rc::from(if t == "Debug" { "fmt Debug" } else { "fmt" }), a, None, Who::any()) }
            ("Rc" | "Arc", "clone") => N::Method(bx(a.remove(0)), crate::eval::M::clone, Rc::from("clone"), vec![], None, Who::any()),
            ("Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock", _) => N::Unsupported(format!("{t}::{f}")),
            (_, "default") if self.p.tnames.contains_key(t) || matches!(t, "String" | "Vec" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet") => N::Default(Rc::new(parse_str(t).unwrap())),
            (t, "from") if crate::value::int(t) || t == "f64" || t == "f32" => N::Cast(bx(a.remove(0)), Rc::from(t)),
            (t, "from") if self.p.froms.contains_key(t) => N::From(t.into(), bx(a.remove(0))),
            _ if !a.is_empty() && (crate::value::int(t) || matches!(t, "f64" | "f32" | "char" | "str" | "String" | "Vec" | "Option" | "Result" | "ToString" | "ToOwned" | "Clone" | "Iterator" | "u8")) => { let r = a.remove(0); N::Method(bx(r), crate::eval::M::of(f), Rc::from(f), a, h.cloned().map(Rc::new), Who::any()) }
            _ => N::Host(Rc::from(format!("{t}::{f}")), a, h.cloned().map(Rc::new)),
        }
    }
    /// `s[0]` or `a + b`, if a generic function of ours does that: there may be a compiled version for these very types, and
    /// that is the one that the check has relied on.
    fn operator_of(&self, at: ((usize, usize), (usize, usize))) -> Option<(Rc<str>, Who)> {
        let s = self.known.get(&at)?;
        // `n == *cell`, with an `impl PartialEq<Cell> for i64`: nothing about an `i64` says that there is one.
        if s.kind == 'f' && s.which.is_none() { let f = *self.p.fnames.get(&s.path)?; self.p.fns[f as usize].self_ty.as_ref().filter(|t| !self.p.has(t) || self.p.one_of_several(&s.path))?; return Some((Rc::from(crate::sure::last(&s.path)), Who { to: To::Ours(f), ..Who::any() })); }
        s.which.as_ref()?;
        // `Mod<u64, Q>`, with a `Q` of this function: it has a wrapper for that.
        if s.kind == '?' { let t = s.path.strip_prefix('<')?; let t = t[..t.find(['<', ' '])?].trim_start_matches('&'); if s.exact().is_none() || !self.p.tnames.contains_key(t) { return None; } return Some((Rc::from(crate::sure::last(&s.path)), Who { to: To::Bound, which: s.exact().cloned(), ..Who::any() })); }
        if !matches!(s.kind, 'f' | 'F') { return None; } let f = *self.p.fnames.get(&s.path)?;
        crate::prog::is_generic(&self.p.fns[f as usize]).then(|| (Rc::from(crate::sure::last(&s.path).split(['@', '#']).next().unwrap()), Who { to: To::Ours(f), which: s.which.clone(), ..Who::any() }))
    }
    /// Which function rustc said is called here.
    /// Nobody knows whose it is, but there may be a wrapper for this very place.
    fn at_place(&self, place: (usize, usize)) -> Who { Who { which: self.known.get(&(place, (0, 0))).and_then(|s| s.exact().cloned()), ..Who::any() } }
    fn whose(&self, place: (usize, usize)) -> To {
        let Some(s) = self.known.get(&(place, (0, 0))) else { return To::Any };
        if s.only() { return To::Here; }
        match s.kind {
            // One in the trait itself is for many types.
            'f' | 'F' => self.p.fnames.get(&s.path).filter(|f| { let f = &self.p.fns[**f as usize]; f.of_trait.is_none() || f.imp.is_some() || s.which.is_some() }).map_or(To::Any, |f| To::Ours(*f)),
            // `self.pow(n)` of a trait that is not ours, for a type that also has a `pow` without any trait. That is another one.
            'w' if s.path.strip_prefix('<').and_then(|p| p.split_once(" as ")).and_then(|(t, _)| self.p.said(&crate::sure::parse(t)?)).map_or(false, |t| self.p.fnames.get(&format!("{}::{}", self.p.types[t as usize].key, crate::sure::last(&s.path))).map_or(false, |f| self.p.fns[*f as usize].imp.as_ref().map_or(false, |i| i.1.is_none()))) => To::Std,
            // `self.bits()` in our `impl Bits for BigInt` is the one that `BigInt` has without us.
            'w' if !s.path.starts_with('<') && s.path.rsplit_once("::").map_or(false, |(t, n)| self.p.tsimple.get(crate::sure::last(t)).map_or(false, |l| l.iter().any(|i| { let t = &self.p.types[*i as usize]; t.src.is_none() && self.p.method(&t.key, n).is_some() }))) => To::Std,
            // Two `Cow`s or `Box`es are compared by what is in them, and that may be ours.
            'i' | '?' | 'w' if matches!(crate::sure::last(&s.path), "cmp" | "partial_cmp" | "eq" | "ne" | "lt" | "le" | "gt" | "ge") && ["<std::borrow::Cow<", "<std::boxed::Box<", "<std::rc::Rc<", "<std::sync::Arc<"].iter().any(|t| s.path.starts_with(t)) => To::Any,
            'i' | '?' | 'w' if crate::sure::of_std(&s.path) => To::Std,
            '?' if s.path.strip_prefix('<').and_then(|p| p.split_once(" as ")).map_or(false, |(t, _)| t.starts_with("impl ") || self.open.iter().any(|o| o == t)) => To::Bound,
            '?' if s.path.starts_with('<') && !self.open.is_empty() && s.params.iter().any(|p| p.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| self.open.iter().any(|o| o == w))) => To::Here,
            _ => To::Any,
        }
    }
    fn step_of(&self, m: &ExprMethodCall, n: N) -> N { if self.steps.is_empty() { n } else { self.step(&Expr::MethodCall(m.clone()), n) } }
    fn method(&mut self, m: &ExprMethodCall, h: Option<&Type>) -> N { self.within(|l| l.method_in(m, h)) }
    fn method_in(&mut self, m: &ExprMethodCall, h: Option<&Type>) -> N {
        let name = m.method.to_string();
        let place = { let s = m.method.span().start(); (s.line, s.column + 1) };
        if let Some(u) = self.only(&m.method, (place, (0, 0))) { let open = || self.known.get(&(place, (0, 0))).map_or(false, |s| self.p.fnames.get(self.key).map_or(false, |i| crate::prog::type_params(&self.p.fns[*i as usize]).contains(&s.ret))); if !(has_method("iter_method", &name) && !matches!(name.as_str(), "sum" | "product") && self.made_here(&m.receiver) && /* Into a `C` that only whoever calls us knows. */ !(name == "collect" && open())) { return u; } }
        // How much room there is in a list, we do not know. Nobody can tell, unless somebody asks.
        if matches!(name.as_str(), "capacity" | "reserve" | "reserve_exact" | "shrink_to" | "shrink_to_fit") && self.known.get(&(place, (0, 0))).map_or(false, |s| crate::sure::of_std(&s.path)) && (name == "capacity" || self.p.book.as_ref().map_or(false, |b| b.asks_room(self.module))) { return N::Unsupported(format!("`.{name}()`, and somebody here asks for the capacity")); }
        if name == "to_mut" && self.cow { return N::Unsupported("`.to_mut()` of a `Cow` that was made here".into()); }
        // `boxed.as_mut()` of a `Box<Option<u8>>` is the `Option`, and not what is in that.
        if let ("as_ref" | "as_mut" | "borrow" | "borrow_mut", true, Some(s)) = (name.as_str(), m.args.is_empty(), self.known.get(&(place, (0, 0)))) { if let Some((t, _)) = s.path.strip_prefix('<').and_then(|p| p.split_once("> as std::")) { if ["std::boxed::Box<", "std::rc::Rc<", "std::sync::Arc<"].iter().any(|b| t.strip_prefix(b).map_or(false, |t| t.starts_with("std::option::Option<") || t.starts_with("std::result::Result<"))) { return self.raw(&m.receiver); } } }
        // `map.get(k).copied()` of a map of references: another reference, and nothing of what it points to.
        if m.args.is_empty() && matches!(name.as_str(), "copied" | "cloned" | "clone") && self.known.get(&(place, (0, 0))).is_some_and(|s| crate::sure::copies_reference(s, &name)) { return self.raw(&m.receiver); }
        // Two iterators, not two values.
        if let (Some(s), [o]) = (self.known.get(&(place, (0, 0))), &m.args.iter().collect::<Vec<_>>()[..]) { if s.path.contains(" as std::iter::Iterator>::") { if let Some(b) = iter_order(&name) { let a = vec![self.raw(&m.receiver), self.raw(o)]; return N::Builtin(b, a, None); } } }
        let gives = self.gives(place); let h = gives.as_ref().or(h);
        let tf: Option<Type> = m.turbofish.as_ref().and_then(|t| t.args.iter().find_map(|a| if let GenericArgument::Type(t) = a { Some(self.p.plain(self.module, t)) } else { None }));
        let k = crate::eval::M::of(&name);
        // The expected type flows through `x.parse().unwrap()` and friends.
        let pass = matches!(name.as_str(), "unwrap" | "expect" | "unwrap_or" | "unwrap_or_else" | "unwrap_or_default" | "clone" | "wrapping_add" | "wrapping_mul" | "wrapping_sub" | "pow" | "min" | "max" | "abs" | "map_err" | "ok" | "saturating_sub");
        let inner = if matches!(name.as_str(), "map_err" | "ok") && h.map_or(false, |h| matches!(ty_name(h).as_str(), "Result" | "Option")) { h.and_then(|h| generic(h, 0)) } else { h };
        if name == "unwrap_or_default" || name == "or_default" {
            let s = m.method.span().start();
            // One of ours, whatever is in it.
            let ours = || { let t = match gives.clone()? { Type::Reference(r) => *r.elem, t => t }; matches!(ty_name(&t).as_str(), "Vec" | "VecDeque" | "String" | "Option" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet").then(|| N::Default(Rc::new(self.p.full_names(self.module, &t)))) };
            if let Some(body) = site_name(self.key, &self.at, (s.line, s.column)).filter(|d| self.p.provided.contains(d)).map(|d| N::Host(Rc::from(d), vec![], None)).or_else(ours) {
                let r = self.raw(&m.receiver);
                let f = N::Closure(Rc::new(CloCode { params: vec![], body, nslots: 0, shared: true, ncap: 0, own: vec![] }), vec![]);
                let (m, n) = if name == "or_default" { (crate::eval::M::or_insert_with, "or_insert_with") } else { (crate::eval::M::unwrap_or_else, "unwrap_or_else") };
                return N::Method(bx(r), m, Rc::from(n), vec![f], None, Who::any());
            }
        }
        let mut on = &*m.receiver; while let Expr::Paren(p) = on { on = &p.expr; }
        let to_part = matches!(on, Expr::Index(_)) && match self.known.get(&(place, (0, 0))) { Some(s) => s.params.first().map_or(false, |p| p.starts_with("&mut [") || p.starts_with("&'") && p.split_once(' ').map_or(false, |p| p.1.starts_with("mut ["))), None => crate::eval::changes(&name) };
        let r = if to_part || Self::is_part(on) { self.part_of(on).unwrap() } else if pass && !Self::is_place(&m.receiver) { self.e(&m.receiver, inner) } else { self.raw(&m.receiver) };
        // `text[2..].make_ascii_lowercase()`: the whole text, and which part of it.
        if let (true, Expr::Index(i)) = (name.starts_with("make_ascii_"), on) { if matches!(&*i.index, Expr::Range(_)) && Self::is_place(&i.expr) && self.known.get(&(place, (0, 0))).is_some_and(|s| s.path.contains("str::<impl str>::")) { let (t, r) = (self.raw(&i.expr), self.e(&i.index, None)); return N::Method(bx(t), crate::eval::M::of(&name), Rc::from(&*name), vec![r], None, Who::any()); } }
        // `l[1..][0].push(4)`
        let r = if Self::is_place(on) && matches!(r, N::Index(..) | N::Field(..)) && self.known.get(&(place, (0, 0))).map_or(crate::eval::changes(&name), |s| s.params.first().map_or(false, |p| p.starts_with("&mut ") || p.starts_with("&'") && p.split_once(' ').map_or(false, |p| p.1.starts_with("mut ")))) { self.parts_in(r) } else { r };
        // rustc says whether it only looks. Where it says nothing, a new one is never wrong.
        let looks = match self.known.get(&(place, (0, 0))) { Some(s) => s.params.first().map_or(false, |p| p.starts_with('&') && !crate::sure::lends(p)), None => false };
        let r = if looks { self.seen(r) } else { r };
        let r = self.step_of(m, r);
        // `s.eat()` with a `&str` or a number in `s`, which changes `s`.
        let r = if !to_part && Self::is_place(on) && self.known.get(&(place, (0, 0))).map_or(false, |s| s.params.first().map_or(false, |p| self.changes_plain(p))) { N::RefMut(self.place(on)) } else { r };
        let ptys: Vec<Option<Type>> = if matches!(name.as_str(), "wrapping_add" | "wrapping_mul" | "wrapping_sub" | "min" | "max" | "unwrap_or") { vec![h.cloned()] } else { vec![] };
        let site = self.known.get(&(place, (0, 0))).cloned(); let mut a = self.args_of(&m.args, &ptys, site.as_deref(), 1);
        if let ("zip" | "chain", 1, Some(t)) = (name.as_str(), a.len(), self.known.get(&(place, (0, 0))).and_then(|s| s.params.get(1)).filter(|t| crate::sure::lends(t) && matches!(crate::sure::head(t), None | Some("Vec" | "VecDeque")))) { let n = a.remove(0); a.push(all_of(n, Some(t))); }
        // `v.extend(&others)` and `dots.iter().partition(..)`, with a `Vec<Dot>` and not a `Vec<&Dot>`: what it gets are copies.
        let (mut r, copied) = (r, |n: N| N::Method(bx(n), crate::eval::M::copied, Rc::from("copied"), vec![], None, Who::any()));
        if let Some(s) = self.known.get(&(place, (0, 0))) { let of = |t: &str| !t.contains("<&");
            if name == "extend" && a.len() == 1 && s.path.contains(" as std::iter::Extend<&") && !s.path.contains("Extend<&mut ") && s.params.first().map_or(false, |p| of(p)) { let n = a.remove(0); a.push(copied(all_of(n, None))); }
            if name == "partition" && s.ret.starts_with("(std::vec::Vec<") && of(&s.ret) && s.params.first().map_or(false, |p| p.starts_with("std::slice::Iter<")) { r = copied(r); } }
        // `collect::<Counter<_>>()`: rustc knows the rest of it.
        let tf = tf.filter(|t| !(gives.is_some() && matches!(name.as_str(), "collect" | "sum" | "product") && crate::prog::idents(quote::quote!(#t)).iter().any(|i| i == "_")));
        let hint = tf.or(h.cloned()).map(|t| { let t = self.p.unfold(self.module, &t); if let (Type::Path(q), Some(i)) = (&t, self.p.type_of(self.module, &t)) { if q.path.segments.last().unwrap().arguments.is_empty() && i > ERROR { return Rc::new(parse_str(&self.p.types[i as usize].key).unwrap()); } } Rc::new(t) });
        let hint = match self.known.get(&(place, (0, 0))) { Some(s) if matches!(s.kind, 'w' | 'i' | '?') => Some(Rc::new(crate::sure::exact(&s.params, crate::sure::parse(&s.ret).or(hint.map(|t| (*t).clone())), s.plain(&self.open)))), _ => hint };
        // `cow.as_ref()` as a `&str`: a text is a text.
        if a.is_empty() && matches!(name.as_str(), "as_ref" | "borrow") && self.known.get(&(place, (0, 0))).map_or(false, |s| (s.path.ends_with("AsRef<str>>::as_ref") || s.path.ends_with("Borrow<str>>::borrow")) && ["<std::string::String as", "<str as", "<std::borrow::Cow<"].iter().any(|p| s.path.starts_with(p))) { return match self.derefs(crate::sure::start(m), crate::sure::finish(m)) { Some(f) => N::Call(f, vec![r], None), None => r }; }
        // `bytes()` of a trait of ours, for a type that has one in `std` as well.
        if k != crate::eval::M::Other { if let Some(t) = self.known.get(&(place, (0, 0))).filter(|s| s.path.starts_with('<')).and_then(|s| { let (t, _) = s.path.split_once(" as ")?.1.rsplit_once(">::")?; let t = t.split('<').next().unwrap(); ["", "lib::", "main::"].iter().find_map(|r| self.p.trait_named(&format!("{r}{t}"), &name)) }) { return N::Method(bx(r), crate::eval::M::Other, Rc::from(format!("{name}@{t}")), a, None, self.at_place(place)); } }
        if name == "fmt" && a.len() == 1 {
            let of = self.known.get(&(place, (0, 0))).and_then(|s| Some(s.path.split_once(" as std::fmt::")?.1.split('>').next()?.to_string())).unwrap_or_else(|| if self.key.ends_with("fmt@Debug") { "Debug" } else { "Display" }.into());
            return N::Method(bx(r), k, if of == "Display" { Rc::from("fmt") } else { Rc::from(format!("fmt {of}")) }, a, hint, Who::any());
        }
        // The same name does something else for these.
        let (k, name) = match self.known.get(&(place, (0, 0))) {
            Some(s) if name == "remove" && s.path.starts_with("std::collections::VecDeque::<") => (crate::eval::M::deque_remove, "deque_remove".to_string()),
            // `l.into_iter()` of a `&mut Vec<T>`.
            Some(s) if name == "into_iter" && s.ret.split('<').next().map_or(false, |t| t.ends_with("::IterMut")) && s.params.first().map_or(false, |p| crate::sure::lends(p)) => (crate::eval::M::iter_mut, "iter_mut".to_string()),
            // `.flat_map(|v| v)`, with a `v: &mut Vec<T>`.
            Some(s) if name == "flat_map" && s.path.contains("::flat_map::<&mut ") => { let all = N::Method(bx(r), crate::eval::M::map, Rc::from("map"), a, None, Who::any()); return N::Method(bx(all), crate::eval::M::flatten_mut, Rc::from("flatten_mut"), vec![], hint, Who::any()); }
            Some(s) if name == "flatten" && s.params.first().map_or(false, |p| p.contains("IterMut<") || p.contains("ValuesMut<")) => (crate::eval::M::flatten_mut, "flatten_mut".to_string()),
            _ => (k, name),
        };
        // `*a = b.clone()`
        if name == "clone_from" && a.len() == 1 && self.known.get(&(place, (0, 0))).map_or(false, |s| s.path.contains(" as std::clone::Clone>::")) { let mut a = a; let b = N::Method(bx(a.remove(0)), crate::eval::M::clone, Rc::from("clone"), vec![], None, Who::any()); let at = self.place(&m.receiver); return N::Assign(Pl::Deref(bx(N::RefMut(at)), false), bx(b)); }
        let to = self.whose(place);
        let to = if to == To::Any && self.known.get(&(place, (0, 0))).map_or(false, |s| s.exact().is_some()) { To::Here } else { to };
        // What rustc has in front of the dot: `(*rc).clone()` is that of what is in there, and `rc.clone()` is not.
        let on = self.known.get(&(place, (0, 0))).and_then(|s| { let p = s.params.first()?; /* What changes in there, the guard has to know. */ if crate::sure::lends(p) { return None; } crate::sure::head(p).or_else(|| /* One of ours from the root of the crate has no path. */ { let t = crate::sure::behind_text(p); let n = t.split('<').next()?; self.p.said(&crate::sure::parse(t)?).map(|_| n) }) }).map(Rc::from);
        if to != To::Any { return N::Method(bx(r), k, Rc::from(name.as_str()), a, hint, Who { on, which: self.known.get(&(place, (0, 0))).and_then(|s| s.which.clone()), plain: self.known.get(&(place, (0, 0))).map_or(false, |s| s.plain(&self.open)), ..Who::is(to) }); }
        // Two traits have it. Rust takes the one that can be seen from here.
        if let Some(t) = self.p.meant_trait(self.module, &name) { return N::Method(bx(r), k, Rc::from(format!("{name}@{t}")), a, hint, self.at_place(place)); }
        N::Method(bx(r), k, Rc::from(name.as_str()), a, hint, Who { on, ..Who::any() })
    }

    fn mac(&mut self, m: &Macro, h: Option<&Type>) -> N {
        let name = m.path.segments.last().unwrap().ident.to_string();
        let list = || m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated);
        let bad = |n: &str| N::Unsupported(format!("macro {n}!"));
        match name.as_str() {
            "vec" => {
                let eh = h.and_then(|h| generic(h, 0)).cloned();
                if let Ok(r) = m.parse_body::<RepeatArgs>() { let a = bx(self.e(&r.0, eh.as_ref())); return N::Repeat(a, bx(self.e(&r.1, None)), false); }
                match list() { Ok(l) => { let eh = eh.or_else(|| suffix(&l)); N::Array(l.iter().map(|e| self.e(e, eh.as_ref())).collect(), false) } _ => bad("vec") }
            }
            "cfg" => match m.parse_body::<Meta>().ok().and_then(|m| self.p.cfgs.is(&m)) { Some(b) => N::Const(V::Bool(b)), None => bad("cfg") },
            "matches" => match m.parse_body::<MatchesArgs>() {
                Ok(MatchesArgs(e, p, g)) => {
                    self.scopes.push(vec![]);
                    let v = bx(self.raw(&e));
                    let c = N::LetCond(self.pat(&p), v);
                    let r = match g { Some(g) => N::AndAnd(bx(c), bx(self.e(&g, None))), None => c };
                    self.scopes.pop();
                    r
                }
                _ => bad("matches"),
            },
            "format" | "print" | "println" | "eprint" | "eprintln" | "panic" | "write" | "writeln" | "unreachable" | "todo" | "unimplemented" => {
                let Ok(l) = list() else { return bad(&name) };
                let mut l: Vec<Expr> = l.into_iter().collect();
                let k = match name.as_str() { "format" => FK::Str, "print" => FK::Print, "println" => FK::Println, "eprint" => FK::Eprint, "eprintln" => FK::Eprintln, "write" => FK::Write, "writeln" => FK::Writeln, _ => FK::Panic };
                let dst = if matches!(k, FK::Write | FK::Writeln) { let e = l.remove(0); Some(bx(self.raw(&e))) } else { None };
                let pre = match name.as_str() { "unreachable" => "internal error: entered unreachable code", "todo" => "not yet implemented", "unimplemented" => "not implemented", _ => "" };
                self.format(k, dst, l, pre)
            }
            // `[src/main.rs:3:5] x = 7`, and it is the `7` again.
            "dbg" => {
                let Ok(l) = list() else { return bad(&name) }; let at = crate::sure::start(&m.path); let spec = |arg, lit: String| Spec { arg, lit, debug: true, alt: true, plus: false, zero: false, fill: ' ', align: ' ', width: None, prec: None, kind: ' ' };
                let place = format!("[{}:{}:{}]", self.p.fnames.get(self.key).map_or_else(String::new, |f| from_root(&self.p.fns[*f as usize].file)), at.0, at.1);
                if l.is_empty() { return N::Format(FK::Eprintln, None, vec![spec(None, place + "\n")], vec![]); }
                let mut all: Vec<N> = l.iter().map(|e| {
                    self.scopes.push(vec![]); let v = self.e(e, h.filter(|_| l.len() == 1)); let s = self.slot(); self.bind("dbg!", s, false);
                    let said = spelled_out(quote::ToTokens::to_token_stream(e), true).unwrap_or_default();
                    let said = N::Format(FK::Eprintln, None, vec![spec(Some(0), format!("{place} {said} = ")), spec(None, "\n".into())], vec![N::Local(s)]);
                    self.scopes.pop(); N::Block(vec![N::LetSlot(s, bx(v), None), said], Some(bx(N::Local(s))))
                }).collect();
                if all.len() == 1 { all.remove(0) } else { N::Data(TUPLE, 0, all) }
            }
            "ensure" => {
                let Ok(l) = list() else { return bad(&name) };
                let mut l: Vec<Expr> = l.into_iter().collect();
                if l.is_empty() || !matches!(l.get(1), None | Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. }))) { return bad(&name); }
                let c = l.remove(0);
                let m = if l.is_empty() { N::NewStr(Rc::from(format!("Condition failed: `{}`", quote::ToTokens::to_token_stream(&c)))) } else { self.format(FK::Str, None, l, "") };
                N::If(bx(N::Not(bx(self.e(&c, None)))), bx(N::Return(Some(bx(N::Data(RESULT, 1, vec![N::Host(Rc::from("anyhow!"), vec![m], None)]))))), None)
            }
            "bail" | "anyhow" => {
                let Ok(l) = list() else { return bad(&name) };
                // `anyhow!(e)`: an error, or something to say.
                let m = match l.first() { Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. })) | None => self.format(FK::Str, None, l.into_iter().collect(), ""), Some(e) if l.len() == 1 => self.e(e, None), _ => return bad(&name) };
                let e = N::Host(Rc::from("anyhow!"), vec![m], None);
                if name == "bail" { N::Return(Some(bx(N::Data(RESULT, 1, vec![e])))) } else { e }
            }
            "query_as" => {
                let Ok(l) = list() else { return bad(&name) };
                if typed_columns(&l) { return N::Unsupported(format!("a column with its own type in {name}!")); }
                let mut l: Vec<Expr> = l.into_iter().collect();
                let Some(Expr::Path(t)) = l.first().cloned() else { return bad(&name) };
                let key = self.ty_of(&t.path.segments.last().unwrap().ident.to_string());
                l.remove(0);
                let mut a = vec![N::Const(sstr(&key))];
                a.extend(l.iter().map(|e| self.e(e, None)));
                N::Host(Rc::from("sqlx::query_as!"), a, None)
            }
            "query" | "query_scalar" => {
                let Ok(l) = list() else { return bad(&name) };
                if typed_columns(&l) { return N::Unsupported(format!("a column with its own type in {name}!")); }
                let a = self.args(&l, &[]);
                N::Host(Rc::from(format!("sqlx::{name}!")), a, None)
            }
            "concat" => {
                let Ok(l) = list() else { return bad(&name) };
                let mut s = String::new();
                for e in &l { match e { Expr::Lit(ExprLit { lit, .. }) => match lit { Lit::Str(x) => s += &x.value(), Lit::Int(x) => s += x.base10_digits(), Lit::Float(x) => s += x.base10_digits(), Lit::Char(x) => s.push(x.value()), Lit::Bool(x) => s += if x.value { "true" } else { "false" }, _ => return bad(&name) },
                    // Mostly `env!`.
                    Expr::Macro(_) => { let mut all = vec![{ let t = "{}".repeat(l.len()); parse_quote!(#t) }]; all.extend(l); return self.format(FK::Str, None, all, ""); }
                    _ => return bad(&name) } }
                N::Const(sstr(&s))
            }
            "stringify" => written(m.tokens.clone()).map_or_else(|| bad(&name), |s| N::Const(sstr(&s))),
            "env" | "option_env" => match m.parse_body::<syn::LitStr>() { Ok(n) => N::Host(Rc::from(format!("{name} {}", n.value())), vec![], None), _ => bad(&name) },
            n if m.tokens.is_empty() && OF_CLAP.iter().any(|c| c.0 == n) => N::Host(Rc::from(format!("env {}", OF_CLAP.iter().find(|c| c.0 == n).unwrap().1)), vec![], None),
            "include_bytes" => {
                let Ok(f) = m.parse_body::<syn::LitStr>() else { return N::Unsupported("include_bytes! of this".into()) };
                match self.p.dirs.get(self.module).and_then(|d| std::fs::read(d.join(f.value())).ok()) { Some(s) => N::Const(V::A(Rc::new(Arr { v: crate::value::Items::new(s.into_iter().map(|b| V::Int(b as i64, T::U8)).collect()), copy: true, part: false }))), None => N::Unsupported("include_bytes! file".into()) }
            }
            "include_str" => {
                let Ok(f) = m.parse_body::<LitStr>() else { return bad(&name) };
                match self.p.dirs.get(self.module).and_then(|d| std::fs::read_to_string(d.join(f.value())).ok()) { Some(s) => N::Const(sstr(&s)), None => N::Unsupported("include_str! file".into()) }
            }
            "info" | "warn" | "error" | "debug" | "trace" => self.logged(m, &name).unwrap_or(N::Block(vec![], None)),
            "assert" | "debug_assert" => {
                let Ok(l) = list() else { return bad(&name) };
                let mut l: Vec<Expr> = l.into_iter().collect();
                let c = l.remove(0);
                let txt = quote::quote!(#c).to_string();
                let c = bx(self.e(&c, None));
                let msg = if l.is_empty() { None } else { Some(bx(self.format(FK::Str, None, l, ""))) };
                N::Assert(c, txt, msg)
            }
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                let Ok(l) = list() else { return bad(&name) };
                let mut l: Vec<Expr> = l.into_iter().collect();
                if l.len() < 2 { return bad(&name); }
                let (a, b) = (bx(self.look(&l[0])), bx(self.look(&l[1])));
                l.drain(..2);
                let msg = if l.is_empty() { None } else { Some(bx(self.format(FK::Str, None, l, ""))) };
                N::AssertEq(a, b, !name.ends_with("_ne"), msg)
            }
            _ => bad(&name),
        }
    }
    /// `warn!(target: "x", "text {}", a)`. `None` if it says it in fields, or with macros that nobody knows.
    fn logged(&mut self, m: &Macro, level: &str) -> Option<N> {
        struct L(Option<Expr>, Vec<Expr>);
        impl syn::parse::Parse for L { fn parse(i: syn::parse::ParseStream) -> syn::Result<Self> {
            let mut t = None; if i.peek(Ident) && i.peek2(Token![:]) && !i.peek2(Token![::]) { let n: Ident = i.parse()?; if n != "target" { return Err(i.error("")); } i.parse::<Token![:]>()?; t = Some(i.parse()?); i.parse::<Token![,]>()?; }
            Ok(L(t, Punctuated::<Expr, Token![,]>::parse_terminated(i)?.into_iter().collect()))
        } }
        let segs = |p: &str| ["log", "tracing"].into_iter().find(|k| p.split("::").next() == Some(k));
        let from = if m.path.segments.len() > 1 { segs(&m.path.segments[0].ident.to_string())? } else { let u = self.p.around(self.module).find_map(|n| self.p.uses.get(n)?.get(level).cloned()); match u { Some(u) => segs(&u)?, None => ["log", "tracing"].into_iter().find(|k| self.p.provided.contains(&format!("log! {k}")))? } };
        let name = format!("log! {from}"); if !self.p.provided.contains(&name) { return None; }
        let L(target, l) = m.parse_body().ok()?;
        if !matches!(l.first(), Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. }))) { return None; }
        let given = target.is_some();
        let to = match target { Some(t) => self.e(&t, None), None => N::Const(sstr(self.module.trim_start_matches("lib").trim_start_matches("main").trim_start_matches("::"))) };
        let text = self.format(FK::Str, None, l, ""); if matches!(text, N::Unsupported(_)) { return None; }
        let level = ["error", "warn", "info", "debug", "trace"].iter().position(|l| *l == level)? as i64 + 1;
        // Below zero: this is the whole target.
        Some(N::Host(Rc::from(name), vec![N::Const(V::Int(if given { -level } else { level }, T::Lit)), to, text], None))
    }
    fn format(&mut self, k: FK, dst: Option<Box<N>>, l: Vec<Expr>, pre: &str) -> N {
        let mut args: Vec<N> = vec![];
        let mut names: Vec<(String, usize)> = vec![];
        let mut it = l.into_iter();
        let fs = match it.next() { Some(Expr::Lit(ExprLit { lit: Lit::Str(s), .. })) => s.value(), None => String::new(), _ => return N::Unsupported("format string".into()) };
        for e in it {
            if let Expr::Assign(a) = &e { if let Expr::Path(p) = &*a.left { if let Some(i) = p.path.get_ident() { names.push((i.to_string(), args.len())); args.push(self.look(&a.right)); continue; } } }
            args.push(self.look(&e));
        }
        let mut specs = vec![];
        let mut lit = String::from(pre);
        if !pre.is_empty() && !fs.is_empty() { lit += ": "; }
        let mut next = 0;
        let c: Vec<char> = fs.chars().collect();
        let mut i = 0;
        let mut arg_of = |me: &mut Self, args: &mut Vec<N>, s: &str| -> usize {
            if let Ok(n) = s.parse::<usize>() { return n; }
            if let Some(n) = names.iter().find(|n| n.0 == s) { return n.1; }
            let id = quote::format_ident!("{}", s);
            let e: Expr = parse_quote!(#id);
            let n = me.raw(&e); args.push(n);
            names.push((s.into(), args.len() - 1));
            args.len() - 1
        };
        while i < c.len() {
            match c[i] {
                '{' if c.get(i + 1) == Some(&'{') => { lit.push('{'); i += 2; }
                '}' => { lit.push('}'); i += 2; }
                '{' => {
                    let end = (i..c.len()).find(|&j| c[j] == '}').unwrap_or(c.len() - 1);
                    let s: String = c[i + 1..end].iter().collect();
                    i = end + 1;
                    let (nm, sp) = s.split_once(':').unwrap_or((&s, ""));
                    let mut sp_ = Spec { arg: None, lit: std::mem::take(&mut lit), debug: false, alt: false, plus: false, zero: false, fill: ' ', align: ' ', width: None, prec: None, kind: ' ' };
                    let mut q: Vec<char> = sp.trim().chars().collect();
                    if q.len() > 1 && matches!(q[1], '<' | '>' | '^') { sp_.fill = q[0]; sp_.align = q[1]; q.drain(..2); } else if !q.is_empty() && matches!(q[0], '<' | '>' | '^') { sp_.align = q.remove(0); }
                    if q.first() == Some(&'+') { sp_.plus = true; q.remove(0); }
                    if q.first() == Some(&'#') { sp_.alt = true; q.remove(0); }
                    if q.first() == Some(&'0') && q.get(1) != Some(&'$') { sp_.zero = true; q.remove(0); }
                    let rest: String = q.into_iter().collect();
                    let kind = rest.chars().last().filter(|k| matches!(k, '?' | 'x' | 'X' | 'b' | 'o' | 'e' | 'E' | 'p')).filter(|_| !rest.trim_end_matches(['?', 'x', 'X', 'b', 'o', 'e', 'E', 'p']).ends_with(|c: char| c.is_alphabetic()));
                    let body = if kind.is_some() { &rest[..rest.len() - 1] } else { &rest };
                    let body = body.strip_suffix('#').map(|b| { sp_.alt = true; b }).unwrap_or(body);
                    if kind == Some('?') { sp_.debug = true } else if let Some(k) = kind { sp_.kind = k }
                    let (w, p) = match body.split_once('.') { Some((w, p)) => (w, Some(p)), None => (body, None) };
                    if p == Some("*") { let n = next; next += 1; sp_.prec = Some(Cnt::Arg(n)); }
                    sp_.arg = Some(if nm.trim().is_empty() { next += 1; next - 1 } else { arg_of(self, &mut args, nm.trim()) });
                    let mut cnt = |me: &mut Self, args: &mut Vec<N>, s: &str| if s.is_empty() { None } else if let Some(n) = s.strip_suffix('$') { Some(Cnt::Arg(arg_of(me, args, n))) } else { s.parse().ok().map(Cnt::N) };
                    sp_.width = cnt(self, &mut args, w);
                    if let Some(p) = p.filter(|p| *p != "*") { sp_.prec = cnt(self, &mut args, p); }
                    specs.push(sp_);
                }
                ch => { lit.push(ch); i += 1; }
            }
        }
        if matches!(k, FK::Println | FK::Eprintln | FK::Writeln) { lit.push('\n'); }
        specs.push(Spec { arg: None, lit, debug: false, alt: false, plus: false, zero: false, fill: ' ', align: ' ', width: None, prec: None, kind: ' ' });
        N::Format(k, dst, specs, args)
    }
}
