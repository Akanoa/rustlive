use crate::lower::*;
use crate::prog::*;
use crate::value::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

macro_rules! methods { ($($m:ident)*) => {
    #[allow(non_camel_case_types)] #[derive(Clone, Copy, PartialEq, Debug)] pub enum M { Other, $($m),* }
    impl M { pub fn of(s: &str) -> M { match s { $(stringify!($m) => M::$m,)* _ => M::Other } } }
} }
methods! { clone to_owned to_string into eq ne cmp partial_cmp total_cmp borrow borrow_mut as_ref as_mut as_deref as_deref_mut as_str as_slice iter iter_mut into_iter by_ref
 abs pow min max clamp wrapping_add wrapping_sub wrapping_mul wrapping_neg checked_add checked_sub checked_mul checked_div saturating_add saturating_sub saturating_mul rem_euclid div_euclid count_ones leading_zeros trailing_zeros is_power_of_two signum abs_diff rotate_left rotate_right
 sqrt powi powf floor ceil round trunc fract sin cos tan atan2 exp ln log10 log2 is_nan to_radians hypot mul_add is_finite
 is_digit to_digit is_ascii_digit is_alphabetic is_ascii_alphabetic is_alphanumeric is_ascii_alphanumeric is_numeric is_whitespace is_ascii_whitespace is_uppercase is_lowercase is_ascii_uppercase is_ascii_lowercase is_ascii_punctuation to_ascii_uppercase to_ascii_lowercase to_uppercase to_lowercase len_utf8
 len is_empty chars bytes as_bytes char_indices trim trim_start trim_end trim_matches trim_start_matches trim_end_matches split split_whitespace lines contains starts_with ends_with find rfind replace parse push push_str pop clear insert remove truncate repeat strip_prefix strip_suffix split_once rsplit_once splitn eq_ignore_ascii_case write_str write_char
 swap_remove extend extend_from_slice append first last first_mut last_mut get get_mut sort sort_by sort_by_key sort_unstable sort_unstable_by sort_unstable_by_key dedup reverse swap join concat windows chunks to_vec binary_search drain splice retain resize fill capacity push_back push_front pop_front pop_back front back
 contains_key keys values values_mut into_values into_keys entry or_insert or_insert_with and_modify is_subset union intersection difference
 is_some is_none is_ok is_err is_some_and unwrap expect unwrap_or unwrap_or_else unwrap_or_default map map_err and_then or or_else ok_or ok_or_else ok err take get_or_insert get_or_insert_with filter fuse copied cloned unwrap_err expect_err map_or map_or_else zip flatten
 make_ascii_uppercase make_ascii_lowercase matches match_indices flatten_mut deque_remove front_mut back_mut into_owned
 filter_map flat_map enumerate rev skip chain take_while skip_while step_by peekable next peek next_if sum product count min_by max_by min_by_key max_by_key fold any all find_map position for_each collect nth partition unzip map_while inspect cycle try_fold try_for_each reduce rposition rfold inspect_err fill_with resize_with next_back nth_back is_none_or is_ok_and is_err_and
 elapsed as_secs_f64 as_millis as_micros then then_some then_with is_eq is_lt is_gt is_le is_ge }

pub enum Ctl { Break(u32, Option<V>), Continue(u32), Return(V), Panic(String), Unsupported(String), Exit(i32) }
pub type E = Box<Ctl>;
pub type R<X = V> = std::result::Result<X, E>;

/// Resolves to `None` when an argument did not have the type the wrapper expects.
pub type Fut = std::pin::Pin<Box<dyn std::future::Future<Output = Option<V>>>>;
/// A compiled function behind a wrapper that converts arguments and result.
pub type Native = fn(Vec<V>) -> Option<V>;
/// Compiled code the interpreted program can reach. `None` means "I don't know that one".
pub trait Host {
    fn call(&self, _i: &mut In, _path: &str, _a: &mut Vec<V>, _h: Option<&syn::Type>) -> Option<R> { None }
    fn method(&self, _i: &mut In, _r: &V, _name: &str, _a: &mut Vec<V>, _h: Option<&syn::Type>) -> Option<R> { None }
    /// The variables of a parameter like `State(db)`.
    fn undo(&self, _id: &str, _v: V) -> Option<Vec<V>> { None }
    /// A generic function of the app, compiled for the types of these values.
    fn instance(&self, _me: &mut In, _id: u32, _key: &str, _a: &[V], _which: Option<&str>) -> Option<R> { None }
    /// Is there a wrapper of this name for just this type?
    fn fits(&self, _name: &str, _v: &V) -> bool { false }
    /// The field of a type that is not ours.
    fn part(&self, _of: &Ext, _name: &str) -> Option<V> { None }
    fn put(&self, _of: &Ext, _name: &str, _v: V) -> Option<bool> { None }
    /// Could this function be interpreted?
    fn may(&self, _p: &Prog, _id: usize, _own: bool) -> Result<(), String> { Err(String::new()) }
    /// Runs compiled code of the app, which may call a closure that it is given.
    fn give(&self, _i: &mut In, f: Native, a: Vec<V>) -> Option<V> { crate::rt::give(f, a) }
    /// Has a wrapper for a method of this name.
    fn knows(&self, _name: &str) -> bool { false }
    /// The same, but only for the type parameters at hand.
    fn bound(&self, _name: &str) -> bool { false }
    /// The wrappers for the types of a generic function that is called now, until this is dropped. `None`: nobody knows them.
    fn frame(&self, _f: Option<&str>) -> Option<Box<dyn std::any::Any>> { None }
    fn framed(&self, _f: &str) -> bool { false }
    /// Those in use now, and to use them again.
    fn now(&self) -> Option<Rc<dyn std::any::Any>> { None }
    fn again(&self, _r: &Option<Rc<dyn std::any::Any>>) -> Option<Box<dyn std::any::Any>> { None }
    /// Is there a wrapper under this name here, and is it for such a value?
    fn bound_for(&self, _me: &mut In, _name: &str, _r: &V) -> bool { false }
    fn method_bound(&self, _i: &mut In, _r: &V, _name: &str, _a: &mut Vec<V>, _h: Option<&syn::Type>) -> Option<R> { None }
    /// There is no wrapper for this. Try to get one; `true` means look again.
    fn missing(&self, _what: &str) -> bool { false }
    /// The conversion `?` does, from the error at hand to type `t`.
    fn convert(&self, _t: &str, _e: &V) -> Option<V> { None }
    /// Names the compiled function about to run, for error messages.
    fn note(&self, _s: &str) {}
    /// Can this come to an `.await`, and go on later?
    fn pauses(&self) -> bool { false }
    fn wait(&self, _f: Fut) -> R { un("awaiting compiled code here") }
}
pub struct NoHost;
impl Host for NoHost {}

thread_local!(static INS: Cell<u64> = const { Cell::new(0) });
pub struct In { /** No other one of this thread has it, also after this one is gone. */ pub id: u64, /** Parts of lists that are being changed: which list, where, and the part. */ parts: Vec<(Rc<Arr>, usize, Rc<Arr>)>, /** The next constant has to be a new one. */ fresh: bool, /** The next call is one that compiled code sent us. */ pub direct: bool, /** Which compiled version of it, if it is generic. */ pub which: Option<Rc<str>>, pub host: Rc<dyn Host>, pub p: Rc<Prog>, pub stack: Vec<V>, pub base: usize, pub out: String, pub lowered: usize, pub depth: usize, pub capture: bool, /** Inside a compiled program: its output and ours go to the same place, in order. */ pub live: bool, /** Locks and the like that end with the current statement. */ temps: Vec<V> }

/// `"a".into()` is still a `&str` if nobody knew what it is for. Where a `String` was, there
/// can only be another one.
fn as_was(old: &V, new: V) -> V { match (old, &new) { (V::S(_), V::Str(s)) => string(&**s), (V::Int(_, t), V::Int(_, T::Lit)) => { let mut new = new; new.typed(*t); new } (V::W(x), V::Int(_, T::Lit)) => { let mut new = new; crate::wide::typed(&mut new, x.name()); new } (V::F32(_), V::F(x)) => V::F32(*x as f32), _ => new } }
pub fn pn<X>(s: impl Into<String>) -> R<X> { Err(Box::new(Ctl::Panic(s.into()))) }
pub fn un<X>(s: impl Into<String>) -> R<X> { Err(Box::new(Ctl::Unsupported(s.into()))) }
/// Where a number, say, of the interpreter is.
fn points(v: &V) -> bool { matches!(v, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) }
/// The function behind an operator.
pub fn sign(op: Op) -> &'static str { match op { Op::Add => "add", Op::Sub => "sub", Op::Mul => "mul", Op::Div => "div", Op::Rem => "rem", Op::And => "bitand", Op::Or => "bitor", Op::Xor => "bitxor", Op::Shl => "shl", Op::Shr => "shr", Op::Eq => "eq", Op::Ne => "ne", Op::Lt => "lt", Op::Le => "le", Op::Gt => "gt", Op::Ge => "ge" } }
/// `zero`: that is what it was divided by. If not, it was `MIN / -1`.
fn overflow<X>(op: Op, zero: bool) -> R<X> {
    pn(match op {
        Op::Add => "attempt to add with overflow", Op::Sub => "attempt to subtract with overflow", Op::Mul => "attempt to multiply with overflow", Op::Shl => "attempt to shift left with overflow", Op::Shr => "attempt to shift right with overflow",
        Op::Div if zero => "attempt to divide by zero", Op::Div => "attempt to divide with overflow", _ if zero => "attempt to calculate the remainder with a divisor of zero", _ => "attempt to calculate the remainder with overflow",
    })
}

/// Same-typed integer operations that cannot overflow silently.
#[inline(always)]
fn fast(op: Op, x: i64, tx: T, y: i64, ty: T) -> Option<V> {
    let t = if tx == T::Lit { ty } else { tx };
    if t.big() {
        let (x, y) = (x as u64, y as u64);
        return Some(match op {
            Op::Lt => V::Bool(x < y), Op::Le => V::Bool(x <= y), Op::Gt => V::Bool(x > y), Op::Ge => V::Bool(x >= y), Op::Eq => V::Bool(x == y), Op::Ne => V::Bool(x != y),
            Op::Add => V::Int(x.checked_add(y)? as i64, t), Op::Sub => V::Int(x.checked_sub(y)? as i64, t), Op::Mul => V::Int(x.checked_mul(y)? as i64, t),
            _ => return None,
        });
    }
    // `index == !0`
    if (x | y) < 0 && !t.signed() { return None; }
    let fit = |r: i64| if (t == T::I32 && r as i32 as i64 == r) || (t == T::U32 && r as u32 as i64 == r) || matches!(t, T::I64 | T::Isize) { Some(V::Int(r, t)) } else { None };
    match op {
        Op::Lt => Some(V::Bool(x < y)), Op::Le => Some(V::Bool(x <= y)), Op::Gt => Some(V::Bool(x > y)), Op::Ge => Some(V::Bool(x >= y)), Op::Eq => Some(V::Bool(x == y)), Op::Ne => Some(V::Bool(x != y)),
        Op::Add => fit(x.checked_add(y)?), Op::Sub => fit(x.checked_sub(y)?), Op::Mul => fit(x.checked_mul(y)?),
        _ => None,
    }
}

/// What compiled code gets to compare: the value where it is, and not what is in there one by one.
fn itself(v: &V, open: &V) -> V { if matches!((v, open), (V::Ext(x), V::D(_)) if x.opens() && !x.vt.key.is_empty()) { v.clone() } else { open.clone() } }

/// `l[i]`, if there is nothing more to it.
#[inline]
fn element(l: &V, i: i64) -> Option<V> { match l { V::A(a) => a.v.get(i as usize), V::Ext(x) => crate::list::nth(x, i as usize), _ => None } }
/// Where the interpreter was when compiled code called it back. A panic of compiled code goes right
/// through everything that runs in here, and somebody behind it may catch that and go on.
pub struct Place(*mut In, [usize; 5]);
impl Place { /** `i` is there as long as this is. */ pub unsafe fn new(i: *mut In) -> Place { let me = unsafe { &*i }; Place(i, [me.base, me.stack.len(), me.temps.len(), me.parts.len(), me.depth]) } }
impl Drop for Place {
    fn drop(&mut self) {
        if !std::thread::panicking() { return; } let (i, [base, stack, temps, parts, depth]) = (unsafe { &mut *self.0 }, self.1);
        i.settle(parts); i.release(temps); i.stack.truncate(stack); i.base = base; i.depth = depth; i.fresh = false; i.direct = false; i.which = None;
    }
}
impl In {
    pub fn new(p: Rc<Prog>, host: Rc<dyn Host>) -> In { In { id: INS.with(|n| { n.set(n.get() + 1); n.get() }), parts: vec![], fresh: false, direct: false, which: None, host, p, stack: Vec::with_capacity(1 << 10), base: 0, out: String::new(), lowered: 0, depth: 0, capture: false, live: false, temps: vec![] } }

    fn code(&mut self, id: u32) -> Rc<Code> {
        let f = &self.p.fns[id as usize];
        if let Some(c) = &*f.code.borrow() { return c.clone(); }
        let c = Rc::new(lower_fn(&self.p, f));
        *f.code.borrow_mut() = Some(c.clone());
        self.lowered += 1;
        c
    }
    pub fn call(&mut self, id: u32, args: Vec<V>) -> R { let nb = self.stack.len(); self.stack.extend(args); self.enter(id, nb) }
    /// `bump(&mut l[0])` after `l.push(1)`: the function says which kind of number that is.
    fn typed(&mut self, id: u32, nb: usize) -> R<()> {
        let p = self.p.clone(); let sig = &p.fns[id as usize].sig;
        for (i, a) in sig.inputs.iter().enumerate() {
            let Some(v) = self.stack.get(nb + i).filter(|v| points(v)).cloned() else { continue };
            let syn::FnArg::Typed(a) = a else { continue }; let syn::Type::Reference(r) = &*a.ty else { continue };
            if let V::Int(n, T::Lit) = self.strip(v.clone()) { let (mut x, t) = (V::Int(n, T::Lit), ty_name(&p.plain(&p.fns[id as usize].scope, &r.elem))); if let Some(t) = T::parse(&t) { x.typed(t); } else { crate::wide::typed(&mut x, &t); } if !matches!(x, V::Int(_, T::Lit)) { self.write(&v, x)?; } }
        }
        Ok(())
    }
    /// Arguments are already on the stack from `nb` up.
    fn enter(&mut self, id: u32, nb: usize) -> R {
        if self.live && !self.direct && self.stack[nb..].iter().any(points) { self.typed(id, nb)?; }
        let f = &self.p.fns[id as usize];
        // What `T` is, only its compiled version knows. If the function was edited, that one
        // comes back to us, with the wrappers for this `T`.
        let direct = std::mem::take(&mut self.direct);
        let which = self.which.take();
        // Where its `static` is, only the function itself can say. It comes back to us as well.
        if self.live && !direct && f.scope != f.module && f.native.get().is_some() && self.p.globals.iter().any(|g| g.fixed && g.module == f.scope) {
            let n = f.native.get().unwrap();
            let mut back = vec![]; moved_in();
            let mut a: Vec<V> = self.stack.drain(nb..).collect::<Vec<V>>().into_iter().map(|v| self.lend(here(v), &mut back)).collect(); written_back(&mut a);
            let key = f.key.clone();
            self.host.note(&key); if aliased() { settle_aliases(&a); }
            crate::again::did(); let r = self.host.clone().give(self, n, a); if let Some(r) = &r { self.back(back, r)?; }
            return match r { Some(_) if lost() => un(format!("what `{key}` changed")), Some(v) => Ok(v), None => un(format!("passing these values to `{key}`{}", crate::rt::missed())) };
        }
        // What it is given is of exactly these types then. If that cannot be, it runs right here, with the same wrappers.
        let generic = self.live && !direct && crate::prog::is_generic(f);
        let frame = if generic { which.as_deref().and_then(crate::sure::frame).filter(|f| self.host.framed(f)).map(String::from) } else { None };
        let edited = f.live.get() && !f.over.get();
        if generic && which.as_deref().map_or(true, |w| !crate::sure::version(w).is_empty()) {
            let mut back = vec![]; moved_in();
            let a: Vec<V> = self.stack[nb..].iter().map(|v| self.lend(here(v.clone()), &mut back)).collect();
            let h = self.host.clone();
            let key = f.key.clone();
            if aliased() { settle_aliases(&a); }
            if let Some(r) = h.instance(self, id, &key, &a, which.as_deref()) { if let Ok(r) = &r { self.back(back, r)?; } self.stack.truncate(nb); return r; }
            // It has something that only we can have. Nobody has checked if we can run it, unless it was edited.
            if !edited && which.is_some() { if let Err(e) = h.may(&self.p, id as usize, frame.is_some()) { return un(format!("passing these values to the compiled `{key}`{}, which {e}", crate::rt::missed())); } }
        }
        if generic { let _frame = self.host.frame(frame.as_deref()); return self.run(id, nb); }
        let f = &self.p.fns[id as usize];
        // `!`: what it gives, or changes later, only works if it runs in here.
        if !f.live.get() || f.over.get() { if let Some(n) = f.native.get().filter(|_| which.as_deref() != Some("!")) {
            moved_in(); let had = self.stack.split_off(nb); let mut back = vec![];
            let mut a: Vec<V> = had.iter().map(|v| self.lend(here(v.clone()), &mut back)).collect(); written_back(&mut a);
            self.host.note(&self.p.fns[id as usize].key); if aliased() { settle_aliases(&a); }
            let loud = crate::again::calls_ours(&self.p, id, &a);
            let r = self.host.clone().give(self, n, a.clone()); if loud && r.is_some() { crate::again::did(); } if let Some(r) = &r { self.back(back, r)?; }
            // Compiled code cannot have what we made ourselves, a closure in a struct, say. If
            // nothing is gone yet, we can as well go on in there.
            if r.is_none() && a.iter().all(crate::rt::intact) && self.host.may(&self.p, id as usize, true).is_ok() { crate::rt::missed(); self.stack.extend(had); return self.run(id, nb); }
            return match r { Some(_) if lost() => un(format!("what the compiled `{}` changed", self.p.fns[id as usize].key)), Some(v) => Ok(v), None => un(format!("passing these values to the compiled `{}`{}", self.p.fns[id as usize].key, crate::rt::missed())) };
        } }
        self.run(id, nb)
    }
    fn run(&mut self, id: u32, nb: usize) -> R {
        // An `async` one has a stack already, which it may leave in the middle of something.
        if self.live && !self.host.pauses() && !crate::rt::room() { return match crate::rt::roomy(|| self.run_in(id, nb)) { Some(r) => r, None => pn("stack overflow") }; }
        self.run_in(id, nb)
    }
    fn run_in(&mut self, id: u32, nb: usize) -> R {
        let c = self.code(id);
        self.depth += 1;
        if self.depth > 200_000 { return pn("stack overflow"); }
        for (i, t) in c.coerce.iter().enumerate() { if let (Some(t), Some(v)) = (t, self.stack.get_mut(nb + i)) { v.typed(*t); } }
        // `same(&atom)`, with a `name: &str` in there.
        for i in &c.texts { if let Some(v) = self.stack.get_mut(nb + *i as usize) { if let V::Ext(x) = v { if x.vt.text.is_some() { if let Some(s) = crate::rt::str_arg(v) { *v = V::Str(s); } } } } }
        for i in &c.small { if let Some(v) = self.stack.get_mut(nb + *i as usize) { if let V::F(x) = v { *v = V::F32(*x as f32); } } }
        for i in &c.mine { let v = std::mem::replace(&mut self.stack[nb + *i as usize], V::Unit); let v = self.copy(here(v)); self.stack[nb + *i as usize] = v; }
        self.stack.resize(nb + c.nslots, V::Unit);
        let old = std::mem::replace(&mut self.base, nb);
        let mut r = Ok(V::Unit);
        for (i, p) in &c.pats { let v = self.stack[nb + *i as usize].clone(); if let Err(e) = self.bind(p, v) { r = Err(e); } }
        let (n, k) = (self.temps.len(), self.parts.len());
        if r.is_ok() { r = self.ev(&c.body); }
        self.release(n); if self.parts.len() > k { self.settle(k); }
        match &r { Ok(v) => self.leave(v, nb, c.nslots), Err(e) => if let Ctl::Return(v) = &**e { self.leave(v, nb, c.nslots) } }
        self.stack.truncate(nb);
        self.base = old;
        self.depth -= 1;
        let mut v = match r { Ok(v) => v, Err(e) => match *e { Ctl::Return(v) => v, Ctl::Unsupported(s) if !s.ends_with(')') || !s.contains("(in `") => return un(format!("{s} (in `{}`)", self.p.fns[id as usize].key)), e => return Err(Box::new(e)) } };
        if let Some(t) = c.ret { v.typed(t); }
        Ok(v)
    }
    /// `self.items.iter().filter(|x| x.tag == tag)` is a result with a closure in it, and runs
    /// after the function whose variables it uses is gone. So it takes them along.
    fn leave(&self, v: &V, nb: usize, n: usize) {
        fn clo(i: &In, v: &V, at: (usize, usize), f: &mut Option<Rc<RefCell<Vec<V>>>>, deep: u32) {
            match v {
                V::It(x) => if let Ok(x) = x.try_borrow() { iter(i, &x, at, f, deep) },
                V::Clo(c) if c.code.shared => if c.base == at.0 && c.frame.borrow().is_none() {
                    let l = f.get_or_insert_with(|| Rc::new(RefCell::new(i.stack[at.0..(at.0 + at.1).min(i.stack.len())].iter().map(|v| if let V::PStack(_) = v { i.strip(v.clone()) } else { v.clone() }).collect()))).clone();
                    *c.frame.borrow_mut() = Some(l.clone());
                    // One of them may be a closure as well.
                    if deep < 4 { let l = l.borrow().clone(); for v in &l { if let V::Clo(_) | V::It(_) = v { clo(i, v, at, f, deep + 1); } } }
                },
                V::Clo(c) => if let Some(e) = c.env.as_ref().filter(|_| deep < 4) { for v in e.borrow().iter() { clo(i, v, at, f, deep + 1); } },
                V::D(d) if deep < 4 => for v in d.f.borrow().iter() { clo(i, v, at, f, deep + 1); },
                _ => {}
            }
        }
        fn iter(i: &In, x: &It, at: (usize, usize), f: &mut Option<Rc<RefCell<Vec<V>>>>, deep: u32) {
            match x {
                It::Map(a, v) | It::Filter(a, v) | It::FilterMap(a, v) | It::TakeWhile(a, v, _) | It::SkipWhile(a, v, _) | It::MapWhile(a, v, _) | It::Inspect(a, v) => { iter(i, a, at, f, deep); clo(i, v, at, f, deep) }
                It::FlatMap(a, v, b) => { iter(i, a, at, f, deep); if let Some(v) = v { clo(i, v, at, f, deep); } if let Some(b) = b { iter(i, b, at, f, deep); } }
                It::Enumerate(a, _) | It::Take(a, _) | It::Skip(a, _) | It::StepBy(a, ..) | It::Peek(a, _) | It::Cloned(a) => iter(i, a, at, f, deep),
                It::Zip(a, b) | It::Chain(a, b, _) | It::Cycle(a, b) => { iter(i, a, at, f, deep); iter(i, b, at, f, deep) }
                It::Dyn(v) | It::RepeatWith(v) | It::FromFn(v) | It::After(_, v) | It::Repeat(v) => clo(i, v, at, f, deep),
                It::Range(..) | It::RevRange(..) | It::Wide(..) | It::Arr(..) | It::Own(_) | It::Chars(..) | It::Indices(..) => {}
                It::Parts(_, _, c) => if let Cut::At(v) = c { clo(i, v, at, f, deep) },
            }
        }
        if let V::It(_) | V::Clo(_) | V::D(_) = v { clo(self, v, (nb, n), &mut None, 0); }
    }
    pub fn call_v(&mut self, f: &V, args: Vec<V>) -> R {
        match f {
            V::FnP(id) => self.call(*id, args),
            V::Ctor(t, v) => Ok(data(*t, *v, args)),
            V::Clo(c) => {
                let code = &c.code; let _regs = self.host.again(&c.regs);
                if code.params.len() != args.len() && !(code.params.is_empty() && code.nslots == 0) { return un(format!("a function that takes {} instead of {} arguments", args.len(), code.params.len())); }
                let old = self.base;
                let nb = self.stack.len();
                let frame = c.frame.borrow().clone();
                if let Some(f) = &frame { self.base = nb; self.stack.extend(f.borrow().iter().cloned()); }
                else if code.shared { self.base = c.base; } else {
                    self.base = nb;
                    self.stack.resize(nb + code.nslots, V::Unit);
                    if let Some(e) = &c.env { for (i, v) in e.borrow().iter().enumerate() { self.stack[nb + i] = v.clone(); } }
                }
                let mut r = Ok(V::Unit);
                for (p, a) in code.params.iter().zip(args) { if let Err(e) = self.bind(p, a) { r = Err(e); } }
                let n = self.temps.len();
                if r.is_ok() { r = self.ev(&code.body); }
                self.release(n);
                if let Some(e) = frame.as_deref().or(c.env.as_ref()) { for (i, v) in e.borrow_mut().iter_mut().enumerate() { *v = self.stack[nb + i].clone(); } }
                if let (false, Ok(v)) = (code.shared, &r) { self.leave(v, nb, code.nslots); }
                self.stack.truncate(nb);
                self.base = old;
                match r { Ok(v) => Ok(v), Err(e) => match *e { Ctl::Return(v) => Ok(v), e => Err(Box::new(e)) } }
            }
            V::Ext(x) => { let h = self.host.clone(); let mut a = args; h.method(self, f, "call!", &mut a, None).or_else(|| crate::rt::as_fn(f).iter().find_map(|f| h.method(self, f, "call!", &mut a, None))).unwrap_or_else(|| un(format!("calling a {}{}", x.vt.rust(), crate::rt::missed()))) }
            _ => un("calling this value"),
        }
    }

    /// Follows the interpreter's own pointers, but leaves a value in compiled memory where it is.
    /// For compiled code. A number behind a `&mut` gets a place in memory for the time of the call.
    pub fn lend(&self, v: V, back: &mut Vec<(V, V)>) -> V {
        if let V::Ext(x) = &v { if x.vt.prim && !x.shared { return v; } }
        // `Numbers { found: &mut found }`, with a `let mut found = false;`: that has a place for the time of the call as well.
        if let V::D(d) = &v { if d.tid > ERROR && d.f.try_borrow().is_ok_and(|f| f.iter().any(points)) {
            let n = d.f.borrow().len();
            for i in 0..n {
                let p = d.f.borrow()[i].clone(); if !points(&p) { continue; }
                if let Some(c) = crate::rt::cell(&self.strip(p.clone())) { d.f.borrow_mut()[i] = c.clone(); back.push((p.clone(), c)); back.push((V::PField(d.clone(), i as u32), p)); }
            }
        } }
        if !points(&v) { return self.strip(v); }
        let n = self.strip(v.clone());
        // It is a reference already.
        match crate::rt::cell(&n) { Some(c) => { back.push((v, c.clone())); c } None => n }
    }
    /// And what became of it goes back.
    pub fn back(&mut self, l: Vec<(V, V)>, got: &V) -> R<()> {
        for (to, c) in l {
            let V::Ext(x) = &c else { if let V::PField(d, i) = &to { d.f.borrow_mut()[*i as usize] = c; } continue };
            if matches!(got, V::Ext(g) if g.is::<Fut>() || g.addr() == x.addr()) { return un("a `&mut` to a number that compiled code keeps"); }
            if let Some(n) = x.prim().or_else(|| x.span()) { let old = self.strip(to.clone()); if !crate::value::same(&n, &old) { self.write(&to, n)?; } }
        }
        Ok(())
    }
    pub fn strip(&self, v: V) -> V {
        let v = here(v);
        match &v {
            V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_) => { let n = self.step(&v); self.strip(n) }
            V::Ext(x) if x.vt.prim => x.prim().unwrap_or(v),
            _ => v,
        }
    }
    fn step(&self, v: &V) -> V {
        match v {
            V::PStack(i) => self.stack[*i as usize].clone(),
            V::PField(d, i) => d.f.borrow()[*i as usize].clone(),
            V::PIdx(a, i) => a.v.get(*i as usize).unwrap_or(V::Unit),
            V::PMap(m) => m.0.m.get(&m.1).unwrap_or(V::Unit),
            v => v.clone(),
        }
    }
    pub fn d(&self, mut v: V) -> V {
        loop { v = here(v); v = match &v {
            V::PStack(i) => self.stack[*i as usize].clone(),
            V::PField(d, i) => d.f.borrow()[*i as usize].clone(),
            V::PIdx(a, i) => a.v.get(*i as usize).unwrap_or(V::Unit),
            V::PMap(m) => m.0.m.get(&m.1).unwrap_or(V::Unit),
            V::Ext(x) if x.vt.prim => return x.prim().unwrap_or(v),
            V::Ext(x) if x.opens() => return x.open().unwrap_or(v),
            _ => return v,
        } }
    }
    /// What has the fields: also through a guard, as in `lock().unwrap().x = 1`.
    fn inside(&mut self, v: V) -> V { let v = self.d(v); if let V::Ext(x) = &v { if let Some(o) = self.look(x) { return o; } } v }
    /// Looks into a value. A guard is then held to the end of the statement, as in Rust.
    fn look(&mut self, x: &Rc<Ext>) -> Option<V> {
        let o = x.open()?;
        if !x.opens() && !matches!(self.temps.last(), Some(V::Ext(y)) if Rc::ptr_eq(x, y)) { self.temps.push(V::Ext(x.clone())); }
        Some(o)
    }
    #[inline]
    fn release(&mut self, n: usize) { if self.temps.len() > n { self.release_cold(n) } }
    #[cold]
    fn release_cold(&mut self, n: usize) { while self.temps.len() > n { let v = self.temps.pop(); drop(v); } }
    /// A plain condition lets go of its locks before what depends on it runs; `if let` does not.
    fn test_only(&mut self, c: &N) -> R<bool> {
        let n = self.temps.len();
        let b = self.truth(c)?;
        fn has_let(c: &N) -> bool { match c { N::LetCond(..) => true, N::AndAnd(a, b) => has_let(a) || has_let(b), _ => false } }
        if self.temps.len() > n && !has_let(c) { self.release_cold(n); }
        Ok(b)
    }
    /// `*cell.borrow()` and `*rc`: what is copied is in there, and not the guard.
    fn behind(v: V) -> V { let mut i = v.clone(); while let V::Ext(x) = &i { if x.vt.copy { return i; } match x.inner() { Some(n) => i = n, None => break } } v }
    fn copy(&self, v: V) -> V {
        match &v {
            V::D(d) if self.p.types[d.tid as usize].copy => data(d.tid, d.var.get(), d.f.borrow().iter().map(|x| self.copy(x.clone())).collect()),
            V::Ext(x) if x.vt.copy => x.prim().or_else(|| x.dup()).unwrap_or(v),
            V::A(a) if a.copy => V::A(Rc::new(Arr { v: Items::new(a.v.borrow().iter().map(|x| self.copy(x.clone())).collect()), copy: true, part: false })),
            _ => v,
        }
    }
    fn field(&self, b: &V, f: &FieldRef) -> R<(Rc<Data>, u32)> {
        let V::D(d) = b else { return un(format!("field `{}` of {}", f.name, self.type_name(b))) };
        let key = d.tid << 8 | d.var.get();
        let (k, i) = f.cache.get();
        if k == key { return Ok((d.clone(), i)); }
        let i = if let Ok(n) = f.name.parse::<u32>() { n } else {
            match self.p.types[d.tid as usize].variants.get(d.var.get() as usize).and_then(|v| v.fields.iter().position(|x| **x == *f.name)) { Some(i) => i as u32, None => return un(format!("field `{}` of {}", f.name, self.p.types[d.tid as usize].key)) }
        };
        f.cache.set((key, i));
        Ok((d.clone(), i))
    }
    fn idx(&self, i: &V, len: usize) -> R<usize> {
        match i { V::Int(n, _) => if (*n as u64) < len as u64 { Ok(*n as usize) } else { pn(format!("index out of bounds: the len is {len} but the index is {}", *n as u64)) }, _ => un("this index type") }
    }
    fn bounds(&self, r: &(V, V, bool), len: usize) -> R<(usize, usize)> {
        let a = match self.d(r.0.clone()) { V::Int(a, _) => a as usize, V::Unit => 0, _ => return un("this range as an index") };
        let b = match self.d(r.1.clone()) { V::Int(b, _) => b as usize + r.2 as usize, V::Unit => len, _ => return un("this range as an index") };
        if a > b { return pn(format!("slice index starts at {a} but ends at {b}")); }
        if b > len { return pn(format!("range end index {b} out of range for slice of length {len}")); }
        Ok((a, b))
    }
    fn index(&mut self, b: V, i: V) -> R {
        match (&b, &i) {
            (V::A(a), V::Int(..)) => { let i = self.idx(&i, a.v.len())?; match a.v.get(i) { Some(v) => Ok(v), None => un("an element that is gone") } }
            (V::A(a), V::Range(r)) => { let (s, e) = self.bounds(r, a.v.len())?; Ok(a.v.slice(s..e, false).unwrap_or_else(|| arr(a.v.some(s..e)))) }
            (V::S(_) | V::Str(_), V::Range(r)) => { let s = str_of(&b).unwrap(); let (x, y) = self.bounds(r, s.len())?; match s.get(x..y) { Some(t) => Ok(V::Str(s.sub(t))), None => pn("byte index is not a char boundary") } }
            (V::M(m), _) => match m.m.get(&i) { Some(v) => Ok(v), None => if let Some(w) = crate::value::odd() { un(w) } else { pn("key not found in map") } },
            (V::D(d), _) => match self.deref_fn(d.tid) { Some(g) if self.p.method(&self.p.types[d.tid as usize].key, "index").is_none() => { let t = self.call(g, vec![b.clone()])?; let t = self.d(t); self.index(t, i) } _ => self.user(&b, "index", vec![b.clone(), i]) },
            // `bytes[found]`: somebody gave lists an index of their own kind.
            _ => match { let h = self.host.clone(); h.method(self, &b, "index", &mut vec![i.clone()], None) } { Some(r) => r, None => match if let V::Ext(x) = &b { x.inner().or_else(|| crate::rt::through(&b)) } else { None } { Some(t) => { let t = self.d(t); self.index(t, i) } None => { let of = if let V::Ext(x) = &b { format!("{}{}", x.vt.rust(), if x.addr().is_null() { ", which is gone" } else { "" }) } else { self.type_name(&b) }; un(format!("indexing a value of the type {of}")) } } },
        }
    }
    /// `b[i]`, to be changed. `me` is where `b` is.
    fn index_mut(&mut self, me: V, b: V, i: V) -> R {
        match &b {
            V::D(d) if self.p.method(&self.p.types[d.tid as usize].key, "index_mut").is_some() => { let me = self.strip(me); self.user(&b, "index_mut", vec![me, i]) }
            V::Ext(_) => { let me = self.strip(me); let h = self.host.clone(); match h.method(self, &me, "index_mut", &mut vec![i.clone()], None) { Some(r) => r, None => self.index(b, i) } }
            _ => self.index(b, i),
        }
    }
    /// `l[2..][i]` is `l[2 + i]`: the list itself, where that part of it starts and ends.
    fn part_at(&mut self, b: &N, r: &N) -> R<Option<(Rc<Arr>, usize, usize)>> {
        let (a, from, to) = match b { N::Part(b, r) => { let Some(x) = self.part_at(b, r)? else { return Ok(None) }; x } b => { let b = self.reach(b)?; let V::A(a) = self.list_mut(b)? else { return Ok(None) }; let n = a.v.len(); (a, 0, n) } };
        let V::Range(r) = self.evd(r)? else { return Ok(None) }; let (s, e) = self.bounds(&r, to - from)?; Ok(Some((a, from + s, from + e)))
    }
    fn store(&mut self, p: &Pl, v: V) -> R<()> {
        match p {
            Pl::Index(b, i) if matches!(**b, N::Part(..)) => { let N::Part(l, r) = &**b else { return un("this part") }; let i = self.evd(i)?; let Some((a, s, e)) = self.part_at(l, r)? else { return un("a part of something that is not a list") }; let n = s + self.idx(&i, e - s)?; self.write(&V::PIdx(a, n as u32), v)?; }
            Pl::Local(s) => { let i = self.base + *s as usize; self.stack[i] = as_was(&self.stack[i], v); }
            Pl::Field(at, f) if matches!(&*f.name, "start" | "end") && matches!(self.reach(at).map(|v| self.d(v))?, V::Range(_)) => {
                let V::Range(r) = self.evd(at)? else { return un("this range") };
                let v = self.d(v); let new = V::Range(Rc::new(if &*f.name == "start" { (as_was(&r.0, v), r.1.clone(), r.2) } else { (r.0.clone(), as_was(&r.1, v), r.2) }));
                match &**at {
                    N::Local(i) => { let t = V::PStack((self.base + *i as usize) as u32); self.write(&t, new)?; }
                    N::Field(b, f) => { let b = self.reach(b)?; let (d, i) = self.field_mut(b, f)?; d.f.borrow_mut()[i as usize] = new; }
                    N::Deref(x, _) => { let t = self.reach(x)?; self.write(&t, new)?; }
                    _ => return un(format!("assigning to the `{}` of this range", f.name)),
                }
            }
            Pl::Field(b, f) => { let b = self.reach(b)?; if let V::Ext(x) = &self.d(b.clone()) { let h = self.host.clone(); match h.put(x, &f.name, v.clone()) { Some(true) => return Ok(()), Some(false) => return un(format!("assigning this to `{}`", f.name)), None => {} } } if matches!(b, V::Ext(_)) && crate::value::lends(&v) { crate::value::put_in(&b); } let at = home(&b); let (d, i) = self.field_mut(b, f)?; let old = { let x = &mut d.f.borrow_mut()[i as usize]; let v = as_was(x, v); std::mem::replace(x, v) }; over(old, at); }
            Pl::Index(b, i) => {
                let me = self.reach(b)?; let i = self.ev(i)?; let i = self.d(i); let me = here(me); if matches!(me, V::Ext(_)) && crate::value::lends(&v) { crate::value::put_in(&me); } let at = home(&me); let b = self.list_mut(me.clone())?;
                match &b { V::A(a) => { let i = self.idx(&i, a.v.len())?; let v = match a.v.get(i) { Some(o) => as_was(&o, v), None => v }; if a.v.bars(&v) { return un("putting a new kind of value into a list"); } if a.v.set(i, &v) { return Ok(()); } let old = std::mem::replace(&mut a.v.borrow_mut()[i], v); over(old, at); } _ => { let t = self.index_mut(me, b, i)?; self.write(&t, v)?; } }
            }
            Pl::Deref(e, plain) => { let t = self.spot(e)?; let t = if *plain { t } else { self.target(t, Some(&v))? }; self.write(&t, v)?; }
            Pl::Wild => {}
            Pl::Temp(_) => return un("assigning to this expression"),
            Pl::Tuple(ps) => { let f = match &v { V::D(d) => d.f.borrow().clone(), V::A(l) => l.v.borrow().to_vec(), _ => return un("destructuring assignment") }; for (p, v) in ps.iter().zip(f) { self.store(p, v)?; } }
        }
        Ok(())
    }
    /// `*target = v`
    pub fn write(&mut self, t: &V, v: V) -> R<()> {
        let now = if crate::value::went_any() { crate::value::now_at(t, false) } else { None }; let t = now.as_ref().unwrap_or(t);
        match (t, &v) {
            (V::Ext(x), _) if !x.hole() && !matches!(&v, V::Ext(y) if y.vt.id == x.vt.id) && x.inner().is_some() => { let i = x.inner().unwrap(); x.sync(); let r = self.write(&i, v); x.touched(); return r; }
            (V::Ext(x), _) => { let v = self.strip(v); if let V::Ext(y) = &v { if x.at(y.addr(), y.vt.id) { return Ok(()); } } if !x.put(v) { return un(format!("assigning to {}", x.vt.rust())); } }
            (V::PStack(i), _) => { let cur = &self.stack[*i as usize]; if cur.is_ptr() && !matches!(cur, V::Ext(x) if x.shared) { let c = cur.clone(); return self.write(&c, v); } let v = as_was(cur, v); self.stack[*i as usize] = v; }
            (V::PField(d, i), _) => { let x = &mut d.f.borrow_mut()[*i as usize]; *x = as_was(x, v); }
            (V::PIdx(a, i), _) => { let i = *i as usize; let v = match a.v.get(i) { Some(o) => as_was(&o, v), None => v }; if a.v.bars(&v) { return un("putting a new kind of value into a list"); } if !a.v.set(i, &v) { a.v.borrow_mut()[i] = v; } }
            (V::S(a), V::Str(b)) => a.set(b.to_string()),
            (V::PMap(m), _) => { m.0.m.insert(m.1.clone(), v, None); }
            (V::D(a), V::D(b)) => if !Rc::ptr_eq(a, b) { for x in a.f.borrow().iter() { stays(x, 1); } let f = b.f.borrow().clone(); a.var.set(b.var.get()); *a.f.borrow_mut() = f; },
            (V::A(a), V::A(b)) => if !Rc::ptr_eq(a, b) { let f = b.v.borrow().clone(); *a.v.borrow_mut() = f; },
            (V::S(a), V::S(b)) => if !Rc::ptr_eq(a, b) { let f = b.borrow().clone(); a.set(f); },
            (V::M(a), V::M(b)) => if !Rc::ptr_eq(a, b) { let f = b.m.take(); *a.m.borrow_mut() = f; },
            // One of ours gets what is in one of theirs, which stays where it is as long as somebody has a part of it.
            (V::D(_) | V::A(_) | V::S(_) | V::M(_), V::Ext(_)) => { let o = self.d(v.clone()); if let V::Ext(_) = o { return un("assigning through this reference"); } return self.write(t, o); }
            _ => return un("assigning through this reference"),
        }
        Ok(())
    }
    /// What `*t` is, to be changed: `t` is a reference, or has a `DerefMut` of its own. The
    /// value that goes there tells which, if it is of the type that `t` is.
    fn target(&mut self, t: V, new: Option<&V>) -> R {
        let c = if t.is_ptr() { self.d(t.clone()) } else { t.clone() };
        let V::D(d) = &c else { return Ok(t) };
        let Some(g) = self.deref_mut_fn(d.tid) else { return Ok(t) };
        if let Some(v) = new { let v = self.d(v.clone()); if matches!(&v, V::D(e) if e.tid == d.tid) { return Ok(t); } }
        let me = self.strip(t); self.call(g, vec![me])
    }
    /// The field that is written to, which may be one of what the value points to. That is held
    /// to the end of the statement, when what changed in it is written back.
    fn field_mut(&mut self, b: V, f: &FieldRef) -> R<(Rc<Data>, u32)> {
        if self.p.guards { return match self.through(b, f)? { Ok(x) => Ok(x), Err(b) => { let o = self.inside(b); self.field(&o, f) } }; }
        let o = self.inside(b); self.field(&o, f)
    }
    /// What changed in parts of lists goes back to where it belongs.
    #[inline(never)]
    fn settle(&mut self, n: usize) { while self.parts.len() > n { let (to, at, l) = self.parts.pop().unwrap(); let l = l.v.borrow().to_vec(); let mut to = to.v.borrow_mut(); if let Some(t) = to.get_mut(at..at + l.len()) { t.clone_from_slice(&l); } } }
    /// What `*e` changes. A `Box` is what is in it, so for `**x` that may be where `x` points to.
    fn spot(&mut self, e: &N) -> R {
        fn still(n: &N) -> bool { match n { N::Local(_) => true, N::Deref(x, _) | N::Field(x, _) => still(x), _ => false } }
        if let Some(x) = if let N::Deref(x, _) = e { Some(x).filter(|x| still(x)) } else { None } { let v = self.spot(x)?; if matches!(&v, V::PStack(_) | V::PField(..) | V::PIdx(..) | V::PMap(_)) { let c = self.d(v.clone()); if !c.is_obj() && !c.is_ptr() { return Ok(v); } } else if matches!(&v, V::Ext(x) if x.vt.prim) { return Ok(v); }
            // `**self` in an `impl Tally for &mut T`, with a number for `T`.
            else if let V::Ext(x) = &v { if let Some(i) = x.inner().filter(|i| matches!(i, V::Ext(i) if i.vt.prim && !i.shared)) { return Ok(i); } } }
        // For a `Box<f64>` we have the number, so what is changed is the field that it is in.
        let there = |v: &V| v.is_obj() || v.is_ptr();
        match e {
            N::Field(b, f) => { let b = self.reach(b)?; let b = if b.is_ptr() { self.d(b) } else { b }; match self.through(b, f)? { Ok((d, i)) => { let v = d.f.borrow()[i as usize].clone(); Ok(if there(&v) { v } else { V::PField(d, i) }) } Err(b) => { let v = self.field_of(b.clone(), f)?; if there(&v) { return Ok(v); } match self.field_mut(b, f) { Ok((d, i)) => Ok(V::PField(d, i)), Err(_) => Ok(v) } } } }
            N::Deref(x, _) if matches!(&**x, N::RefMut(_)) => { let p = self.ev(x)?; let v = self.d(p.clone()); Ok(if there(&v) { v } else { p }) }
            e => self.reach(e),
        }
    }
    /// Goes through the `deref_mut` of somebody else's type. It may want to know, so this is not the same as to look where it points.
    #[inline(never)]
    fn stepped(&mut self, e: &N, s: &crate::sure::Step) -> R {
        // `**w`: the inner one only follows a reference, but what we have for that may be the number in there.
        let mut on = e; while let N::Deref(x, true) = on { on = x; }
        let v = self.reach(on)?; let mut t = self.strip(v.clone());
        for _ in 0..8 {
            let V::Ext(x) = &t else { break };
            if s.is(x.vt.id, x.vt.rust()) {
                crate::again::did();
                if let Some(l) = x.places() { return Ok(l); }
                if x.vt.key.is_empty() || x.vt.deref.is_none() { if !x.notices() { return un(format!("the `DerefMut` of {}", x.vt.rust())); }
                    // Nobody has another view of a number, so that is what it is from here on.
                    match x.derefs(false) { Some(V::Ext(i)) if !i.opens() => return Ok(V::Ext(i)), _ => break } }
                let Some(t) = x.derefs(true) else { return un(format!("the `DerefMut` of {}", x.vt.rust())) }; return Ok(t);
            }
            match x.inner() { Some(i) => t = i, None => break }
        }
        Ok(v)
    }
    /// What will be changed: on the way there, everything goes through `DerefMut`.
    fn reach(&mut self, n: &N) -> R {
        if !self.p.guards && !matches!(n, N::Index(..)) { return self.ev(n); }
        match n {
            N::Field(b, f) => { let b = self.reach(b)?; let b = if b.is_ptr() { self.d(b) } else { b }; match self.through(b, f)? { Ok((d, i)) => { let v = d.f.borrow()[i as usize].clone(); Ok(if v.is_obj() || v.is_ptr() { v } else { V::PField(d, i) }) } Err(b) => self.field_of(b, f) } }
            N::Index(b, i) if matches!(**b, N::Part(..)) => self.in_part(b, i),
            N::Index(b, i) => { let me = self.reach(b)?; let i = self.evd(i)?; let me = here(me); let b = self.list_mut(me.clone())?; if let (V::A(l), V::Int(..)) = (&b, &i) { let n = self.idx(&i, l.v.len())?; let Some(c) = l.v.get(n) else { return un("an element that is gone") }; return Ok(if c.is_obj() || c.is_ptr() { c } else { V::PIdx(l.clone(), n as u32) }); } self.index_mut(me, b, i) }
            // `**x`, where `x` is a reference: the inner one only follows that.
            N::Deref(x, _) if matches!(&**x, N::Local(_)) => { let v = self.ev(x)?; let c = self.d(v.clone()); if matches!(&c, V::D(d) if self.deref_mut_fn(d.tid).is_some()) { Ok(v) } else { self.ev(n) } }
            _ => self.ev(n),
        }
    }
    /// The field of what `b` points to, or `b` again if it has nothing of its own for that.
    fn through(&mut self, b: V, f: &FieldRef) -> R<Result<(Rc<Data>, u32), V>> {
        let o = self.inside(b.clone());
        if let V::D(d) = &o { if let Some(g) = self.deref_mut_fn(d.tid) { if self.field(&o, f).is_err() { let me = self.strip(b); let t = self.call(g, vec![me])?; self.temps.push(t.clone()); let t = self.inside(t); return self.field(&t, f).map(Ok); } } }
        Ok(Err(b))
    }
    /// The same for `b[i] = v`.
    fn list_mut(&mut self, b: V) -> R {
        let o = self.d(b.clone());
        if let V::D(d) = &o { if let Some(g) = self.deref_mut_fn(d.tid) { if self.p.method(&self.p.types[d.tid as usize].key, "index_mut").is_none() { let me = self.strip(b); let t = self.call(g, vec![me])?; self.temps.push(t.clone()); return Ok(self.d(t)); } } }
        if let Some(t) = self.elsewhere(&o, &b, "index_mut") { self.temps.push(t.clone()); return Ok(self.d(t)); }
        // `lock.lock().unwrap()[0] = x`
        if let V::Ext(x) = &o { if !x.opens() { if let Some(l @ (V::A(_) | V::M(_))) = self.look(x) { return Ok(l); } } }
        Ok(o)
    }
    fn in_part(&mut self, b: &N, i: &N) -> R {
        let N::Part(l, r) = b else { return un("this part") }; let Some((a, s, e)) = self.part_at(l, r)? else { return un("a part of something that is not a list") };
        let i = self.evd(i)?; let n = s + self.idx(&i, e - s)?; let Some(c) = a.v.get(n) else { return un("an element that is gone") }; Ok(if c.is_obj() || c.is_ptr() { c } else { V::PIdx(a, n as u32) })
    }
    fn ref_mut(&mut self, p: &Pl) -> R {
        Ok(match p {
            Pl::Local(s) => { let i = self.base + *s as usize; let c = &self.stack[i]; if c.is_obj() || c.is_ptr() { here(c.clone()) } else { V::PStack(i as u32) } }
            Pl::Field(b, f) => { let b = self.reach(b)?; if let V::Ext(x) = &self.d(b.clone()) { let h = self.host.clone(); if let Some(v) = h.part(x, &f.name) { return if v.is_obj() || v.is_ptr() { Ok(v) } else { un(format!("`&mut` to `{}`", f.name)) }; } } let (d, i) = self.field_mut(b, f)?; let c = d.f.borrow()[i as usize].clone(); if c.is_obj() || c.is_ptr() { c } else { V::PField(d, i) } }
            Pl::Index(b, i) if matches!(**b, N::Part(..)) => return self.in_part(b, i),
            Pl::Index(b, i) => {
                let me = self.reach(b)?; let b = self.list_mut(me.clone())?; let i = self.ev(i)?; let i = self.d(i);
                let V::A(a) = &b else { return self.index_mut(me, b, i) };
                let n = self.idx(&i, a.v.len())?; let Some(c) = a.v.get(n) else { return un("an element that is gone") };
                if c.is_obj() || c.is_ptr() { c } else { V::PIdx(a.clone(), n as u32) }
            }
            Pl::Deref(e, _) => self.spot(e)?,
            Pl::Temp(e) => { let v = self.ev(e)?; if v.is_obj() || v.is_ptr() { v } else { V::PField(Rc::new(Data { tid: TUPLE, var: Cell::new(0), f: RefCell::new(vec![v]) }), 0) } }
            _ => return un("&mut of this"),
        })
    }

    fn bind(&mut self, p: &P, v: V) -> R<bool> {
        // Matching looks inside; compiled code lent us the original.
        if let P::Undo(id, l) = p {
            let h = self.host.clone();
            let Some(vs) = h.undo(id, v).filter(|x| x.len() == l.len()) else { return un("taking this parameter apart") };
            for (p, v) in l.iter().zip(vs) { self.bind(p, v)?; }
            return Ok(true);
        }
        let v = match (&v, p) { (_, P::Wild | P::Bind(_, _, None) | P::Copy(_, None) | P::Or(_)) => v, (V::Ext(x), _) => self.look(x).unwrap_or(v), _ => v };
        Ok(match p {
            P::Wild => true,
            P::Copy(s, sub) => { if let Some(q) = sub { if !self.bind(q, v.clone())? { return Ok(false); } } let v = self.copy(v); let i = self.base + *s as usize; self.stack[i] = v; true }
            P::Bind(s, _, sub) => { if let Some(q) = sub { if !self.bind(q, v.clone())? { return Ok(false); } } let i = self.base + *s as usize; self.stack[i] = v; true }
            P::Lit(l) => { let v = self.d(v); cmp_v(l, &v) == Ordering::Equal }
            P::Range(a, b, inc) => {
                let v = self.d(v);
                a.as_ref().map_or(true, |a| cmp_v(a, &v) != Ordering::Greater) && b.as_ref().map_or(true, |b| { let o = cmp_v(&v, b); o == Ordering::Less || (*inc && o == Ordering::Equal) })
            }
            P::Data(_, var, fs) => {
                let v = if v.is_ptr() { self.d(v) } else { v };
                let V::D(d) = &v else { return un("matching this value") };
                if d.var.get() != *var { return Ok(false); }
                for (i, p) in fs { if !self.bind_in(p, d, *i)? { return Ok(false); } }
                true
            }
            P::Seq(ps, rest, slot, tup) => {
                let v = self.d(v);
                match &v {
                    V::D(d) if *tup => {
                        let n = d.f.borrow().len();
                        for (k, p) in ps.iter().enumerate() { let i = if rest.map_or(false, |r| k >= r) { n - ps.len() + k } else { k }; if !self.bind_in(p, d, i as u32)? { return Ok(false); } }
                        true
                    }
                    V::A(a) => {
                        let n = a.v.len();
                        if rest.is_none() && n != ps.len() || n < ps.len() { return Ok(false); }
                        for (k, p) in ps.iter().enumerate() {
                            let i = if rest.map_or(false, |r| k >= r) { n - ps.len() + k } else { k };
                            let Some(x) = a.v.get(i) else { return un("an element that is gone") };
                            let x = if matches!(p, P::Bind(_, r, _) if r.get()) && !x.is_obj() && !x.is_ptr() { V::PIdx(a.clone(), i as u32) } else { x };
                            if !self.bind(p, x)? { return Ok(false); }
                        }
                        if let (Some(s), Some(r)) = (slot, rest) { let to = n - (ps.len() - r); let x = a.v.slice(*r..to, false).unwrap_or_else(|| arr(a.v.some(*r..to))); let i = self.base + *s as usize; self.stack[i] = x; }
                        true
                    }
                    V::Unit if *tup && ps.is_empty() => true,
                    _ => return un("this pattern"),
                }
            }
            P::Eq(p) => { let h = self.host.clone(); let c = match h.call(self, p, &mut vec![], None) { Some(c) => c?, None => return un(format!("`{}` in a pattern", crate::rt::said(p))) }; let v = self.strip(v); self.eq(&c, &v)? }
            P::Is(n) => { let c = self.evd(n)?; let v = self.strip(v); self.eq(&c, &v)? }
            P::Within(r, closed) => { let v = self.d(v); if let Some(a) = &r.0 { let a = self.evd(a)?; if self.cmp(&a, &v)?.is_gt() { return Ok(false); } } if let Some(b) = &r.1 { let b = self.evd(b)?; let o = self.cmp(&v, &b)?; if o.is_gt() || o.is_eq() && !*closed { return Ok(false); } } true }
            P::Bad | P::Undo(..) => return un("this pattern"),
            P::Or(ps) => { for p in ps { if self.bind(p, v.clone())? { return Ok(true); } } false }
        })
    }
    #[inline]
    fn bind_in(&mut self, p: &P, d: &Rc<Data>, i: u32) -> R<bool> {
        if let P::Wild = p { return Ok(true); }
        let x = d.f.borrow()[i as usize].clone();
        let x = if matches!(p, P::Bind(_, r, _) if r.get()) && !x.is_obj() && !x.is_ptr() {
            // A number that should be a reference, in an `Option` that is gone afterwards: what is written there would be lost.
            if Rc::strong_count(d) == 1 { return un("a `&mut` that we only have the number of"); }
            V::PField(d.clone(), i)
        } else { x };
        self.bind(p, x)
    }

    /// Read a local or a constant in place, without recursing or cloning.
    #[inline(always)]
    fn leaf<'a>(&'a self, n: &'a N) -> Option<&'a V> {
        match n { N::Local(_) | N::Copy(_) if crate::value::went_any() => None, N::Local(s) => Some(&self.stack[self.base + *s as usize]), N::Const(v) => Some(v), N::Copy(b) => match &**b { N::Local(s) => Some(&self.stack[self.base + *s as usize]), _ => None }, _ => None }
    }
    #[inline(always)]
    fn leaf_bin(&self, op: Op, a: &N, b: &N) -> Option<V> { if let (Some(V::Int(x, tx)), Some(V::Int(y, ty))) = (self.leaf(a), self.leaf(b)) { fast(op, *x, *tx, *y, *ty) } else { None } }
    #[inline]
    fn truth(&mut self, n: &N) -> R<bool> { if let N::Bin(op, a, b) = n { if let Some(V::Bool(b)) = self.leaf_bin(*op, a, b) { return Ok(b); } } match self.ev(n)? { V::Bool(b) => Ok(b), v => match self.d(v) { V::Bool(b) => Ok(b), _ => un("condition") } } }
    #[inline]
    fn evd(&mut self, n: &N) -> R { let v = self.ev(n)?; Ok(if v.is_ptr() { self.d(v) } else { v }) }

    /// Hot path only: a small stack frame matters more than anything else here.
    pub fn ev(&mut self, n: &N) -> R {
        match n {
            N::Local(s) => Ok(here(self.stack[self.base + *s as usize].clone())),
            N::Const(v) => Ok(v.clone()),
            N::Copy(n) => match self.ev(n)? { v @ (V::Int(..) | V::Bool(_) | V::F(_) | V::F32(_)) => Ok(v), v => Ok(self.copy(if let N::Deref(..) = **n { Self::behind(v) } else { v })) },
            N::Bin(op, a, b) => {
                if let Some(v) = self.leaf_bin(*op, a, b) { return Ok(v); }
                let was = self.ev(a)?; let (a, was) = if let V::Ext(_) = &was { (self.d(was.clone()), Some(was)) } else { (if was.is_ptr() { self.d(was) } else { was }, None) };
                if let (V::Int(x, tx), Some(V::Int(y, ty))) = (&a, self.leaf(b)) { if let Some(v) = fast(*op, *x, *tx, *y, *ty) { return Ok(v); } }
                let is = self.ev(b)?; let (b, is) = if let (V::Ext(_), Some(_)) = (&is, &was) { (self.d(is.clone()), Some(is)) } else { (if is.is_ptr() { self.d(is) } else { is }, None) };
                if let (V::Int(x, tx), V::Int(y, ty)) = (&a, &b) { if let Some(v) = fast(*op, *x, *tx, *y, *ty) { return Ok(v); } }
                if let (V::D(d), Some(V::Ext(x)), Some(V::Ext(y))) = (&a, was, is) { if d.tid > ERROR && x.vt.id == y.vt.id && (self.unseen(d.tid, *op) || matches!(op, Op::Lt | Op::Le | Op::Gt | Op::Ge) && x.vt.cmp.is_none() && x.vt.part.is_some() && x.vt.id == y.vt.id) { return self.bin(*op, V::Ext(x), V::Ext(y)); } }
                self.bin(*op, a, b)
            }
            N::Scope(b, from, to) => { let r = self.ev(b); if HELD.with(|h| h.get()) { self.end_scope(*from, *to); } r }
            N::If(c, t, e) => if self.test_only(c)? { self.ev(t) } else { self.unnamed(t); match e { Some(e) => self.ev(e), None => Ok(V::Unit) } },
            N::Block(v, t) => { let (n, k) = (self.temps.len(), self.parts.len()); for s in v { self.ev(s)?; self.release(n); if self.parts.len() > k { self.settle(k); } if aliased() { settle_aliases(&[]); } } match t { Some(t) => self.ev(t), None => Ok(V::Unit) } }
            N::Call(f, a, w) => {
                let nb = self.stack.len();
                for x in a { let v = self.ev(x)?; self.stack.push(v); }
                if w.is_some() { self.which = w.clone(); }
                self.enter(*f, nb)
            }
            N::While(id, c, b) => {
                let n = self.temps.len();
                while self.test_only(c)? { let r = self.ev(b); self.release(n); if let Err(e) = r { if self.loop_exit(e, *id)? { break; } } }
                self.unnamed(b); Ok(V::Unit)
            }
            N::Index(b, i) => {
                if let (Some(b), Some(V::Int(k, _))) = (self.leaf(b), self.leaf(i)) { if let Some(v) = element(b, *k) { return Ok(v); } }
                let b = self.ev(b)?; let i = self.evd(i)?;
                if let V::Int(k, _) = &i { if let Some(v) = element(&b, *k) { return Ok(v); } }
                let b = if b.is_ptr() { let v = self.d(b.clone()); if self.own_index(&v, &b) { return self.user(&v, "index", vec![b, i]); } if let Some(t) = self.elsewhere(&v, &b, "index") { let t = self.d(t); return self.index(t, i); } v } else { b };
                self.index(b, i)
            }
            N::Field(b, f) => {
                let b = self.evd(b)?;
                if let V::D(d) = &b { let (k, i) = f.cache.get(); if k == d.tid << 8 | d.var.get() { return Ok(d.f.borrow()[i as usize].clone()); } }
                self.field_of(b, f)
            }
            N::Assign(Pl::Index(b, i), e) => {
                let v = self.ev(e)?;
                if let (Some(V::A(a)), Some(V::Int(k, _))) = (self.leaf(b), self.leaf(i)) { let k = *k as usize; if let Some(o) = a.v.get(k) { let v = as_was(&o, v); if a.v.bars(&v) { return un("putting a new kind of value into a list"); } if !a.v.set(k, &v) { a.v.borrow_mut()[k] = v; } return Ok(V::Unit); } }
                let N::Assign(p, _) = n else { unreachable!() };
                self.store(p, v)?; Ok(V::Unit)
            }
            N::OpAssign(op, Pl::Local(s), e) => {
                let i = self.base + *s as usize;
                if let (V::Int(x, tx), Some(V::Int(y, ty))) = (&self.stack[i], self.leaf(e)) { if let Some(v) = fast(*op, *x, *tx, *y, *ty) { self.stack[i] = v; return Ok(V::Unit); } }
                let r = self.evd(e)?;
                if let (V::Int(x, tx), V::Int(y, ty)) = (&self.stack[i], &r) { if let Some(v) = fast(*op, *x, *tx, *y, *ty) { self.stack[i] = v; return Ok(V::Unit); } }
                self.op_assign(*op, i, r)
            }
            N::LetSlot(s, e, t) => {
                let mut v = self.ev(e)?;
                if let Some(t) = t { v.typed(*t); }
                let i = self.base + *s as usize; self.stack[i] = v; Ok(V::Unit)
            }
            N::AndAnd(a, b) => Ok(V::Bool(self.truth(a)? && self.truth(b)?)),
            N::OrOr(a, b) => Ok(V::Bool(self.truth(a)? || self.truth(b)?)),
            _ => self.ev_cold(n),
        }
    }
    #[cold]
    /// The pattern did not fit after all, or the condition behind it did not: what it gave a name so far is not for this code.
    fn unnamed(&mut self, b: &N) { if HELD.with(|h| h.get()) { if let N::Scope(_, from, to) = b { self.end_scope(*from, *to); } } }
    fn end_scope(&mut self, from: u32, to: u32) { for i in (self.base + from as usize..self.base + to as usize).rev() { if let Some(v) = self.stack.get_mut(i) { if v.is_obj() || matches!(v, V::Clo(_)) { let v = std::mem::replace(v, V::Unit); drop(v); } } } }
    /// Field `f` of `b`, which has been evaluated: that must not happen twice.
    #[inline(never)]
    fn field_of(&mut self, mut b: V, f: &FieldRef) -> R {
        if let V::Ext(x) = &b { if x.vt.key.is_empty() { let h = self.host.clone(); if let Some(v) = h.part(x, &f.name) { if !x.opens() { self.temps.push(b.clone()); } return Ok(v); } } let Some(v) = self.look(x) else { return un(format!("field `{}` of {}", f.name, x.vt.rust())) }; b = v; }
        if let V::M(m) = &b { return match m.m.borrow().get(&K(sstr(&f.name))) { Some(v) => Ok(v.clone()), None => un(format!("column `{}`", f.name)) }; }
        // `web::Form(x)` and friends are represented by `x` itself.
        if &*f.name == "0" { match &b { V::D(d) if self.p.types[d.tid as usize].variants.get(d.var.get() as usize).map_or(true, |v| v.tuple) => {} V::Range(_) => {} _ => return Ok(b) } }
        if let V::D(d) = &b { if let Some(g) = self.deref_fn(d.tid) { if self.field(&b, f).is_err() { b = self.call(g, vec![b.clone()])?; if let V::Ext(x) = &b { if x.vt.key.is_empty() { let h = self.host.clone(); if let Some(v) = h.part(x, &f.name) { return Ok(v); } } if let Some(v) = x.open() { b = v; } } } } }
        if let V::Range(r) = &b { return Ok(if &*f.name == "start" { r.0.clone() } else { r.1.clone() }); }
        let (d, i) = self.field(&b, f)?;
        let v = d.f.borrow()[i as usize].clone();
        Ok(v)
    }
    #[inline(never)]
    fn loop_exit(&mut self, e: E, id: u32) -> R<bool> { match *e { Ctl::Break(l, _) if l == id => Ok(true), Ctl::Continue(l) if l == id => Ok(false), e => Err(Box::new(e)) } }
    #[inline(never)]
    fn op_assign(&mut self, op: Op, i: usize, r: V) -> R {
        let l = self.stack[i].clone();
        if !matches!(l, V::Int(..) | V::F(_) | V::F32(_) | V::S(_)) { let c = self.d(l.clone()); if let Some(r) = self.assigned(op, &l, &c, &r) { return r.map(|_| V::Unit); } }
        if l.is_ptr() { let c = self.d(l.clone()); let v = self.bin(op, c, r)?; self.write(&l, v)?; } else { self.stack[i] = V::Unit; let v = self.bin(op, l, r)?; self.stack[i] = v; }
        Ok(V::Unit)
    }

    #[inline(never)]
    fn ev_cold(&mut self, n: &N) -> R {
        Ok(match n {
            N::Local(s) => here(self.stack[self.base + *s as usize].clone()),
            N::Const(v) => v.clone(),
            N::Copy(n) => match self.ev(n)? { v @ (V::Int(..) | V::Bool(_) | V::F(_) | V::F32(_)) => v, v => self.copy(if let N::Deref(..) = **n { Self::behind(v) } else { v }) },
            N::Bin(op, a, b) => {
                let a = self.evd(a)?;
                let b = self.evd(b)?;
                return self.bin(*op, a, b);
            }
            N::Scope(..) => unreachable!("handled in ev"),
            N::If(c, t, e) => return if self.test_only(c)? { self.ev(t) } else { self.unnamed(t); match e { Some(e) => self.ev(e), None => Ok(V::Unit) } },
            N::Block(v, t) => { let (n, k) = (self.temps.len(), self.parts.len()); for s in v { self.ev(s)?; self.release(n); if self.parts.len() > k { self.settle(k); } if aliased() { settle_aliases(&[]); } } return match t { Some(t) => self.ev(t), None => Ok(V::Unit) }; }
            N::Call(f, a, w) => {
                let nb = self.stack.len();
                for x in a { let v = self.ev(x)?; self.stack.push(v); }
                if w.is_some() { self.which = w.clone(); }
                return self.enter(*f, nb);
            }
            N::LetSlot(s, e, t) => {
                let mut v = self.ev(e)?;
                if let Some(t) = t { v.typed(*t); }
                let i = self.base + *s as usize; self.stack[i] = v; V::Unit
            }
            N::Assign(p, e) => { let v = self.ev(e)?; self.store(p, v)?; V::Unit }
            N::OpAssign(op, p, e) => {
                let r = self.evd(e)?;
                match p {
                    Pl::Local(s) => { let i = self.base + *s as usize; self.op_assign(*op, i, r)?; }
                    Pl::Field(at, f) if matches!(&*f.name, "start" | "end") && matches!(self.reach(at).map(|v| self.d(v))?, V::Range(_)) => { let V::Range(x) = self.evd(at)? else { return un("this range") }; let was = self.d(if &*f.name == "start" { x.0.clone() } else { x.1.clone() }); let v = self.bin(*op, was, r)?; self.store(p, v)?; }
                    // The same of a range that is the app's: `range: &mut Range<usize>`.
                    Pl::Field(at, f) if matches!(&*f.name, "start" | "end") && matches!(self.reach(at).map(|v| self.d(v))?, V::Ext(x) if x.span().is_some()) => { let b = self.evd(at)?; let was = self.field_of(b, f)?; let was = self.d(was); let v = self.bin(*op, was, r)?; self.store(p, v)?; }
                    _ => { let t = self.ref_mut(p)?; let mut t = if let Pl::Deref(_, false) = p { self.target(t, None)? } else { t };
                        // A guard of somebody else: what it points to.
                        while let (Pl::Deref(..), V::Ext(x)) = (p, self.d(t.clone())) { let Some(i) = x.inner() else { break }; t = i; }
                        if let V::S(s) = &t { if let Some(x) = str_of(&r) { s.push_str(&x); return Ok(V::Unit); } } let c = self.d(t.clone()); if let Some(r) = self.assigned(*op, &t, &c, &r) { r?; } else { let v = self.bin(*op, c, r)?; self.write(&t, v)?; } }
                }
                V::Unit
            }
            N::Field(b, f) => { let b = self.evd(b)?; return self.field_of(b, f); }
            N::Index(b, i) => { let me = self.ev(b)?; let b = self.d(me.clone()); let i = self.evd(i)?; let b = if went_any() { self.d(b) } else { b };
                if self.own_index(&b, &me) { return self.user(&b, "index", vec![me, i]); }
                if let Some(t) = self.elsewhere(&b, &me, "index") { let t = self.d(t); return self.index(t, i); }
                return self.index(b, i); }
            N::Part(b, i) => {
                let b = self.reach(b)?; let b = self.list_mut(b)?; let i = self.evd(i)?;
                let (V::A(a), V::Range(r)) = (&b, &i) else { return if let V::Range(_) = &i { un("a `&mut` to a part of something that is not a list") } else { self.index(b, i) } };
                let (s, e) = self.bounds(r, a.v.len())?;
                if let Some(v) = a.v.slice(s..e, true) { return Ok(v); }
                let l = Rc::new(Arr { v: Items::new(a.v.some(s..e)), copy: false, part: true });
                self.parts.push((a.clone(), s, l.clone())); V::A(l)
            }
            N::Within(x) => {
                /// Is there something in it that still points into a list?
                fn holds(v: &V) -> bool { match v { V::It(_) => true, V::D(d) if d.tid <= ERROR || d.tid == TUPLE => d.f.borrow().iter().any(holds), v => v.is_ptr() } }
                let k = self.parts.len(); let v = self.ev(x)?; if !holds(&v) { self.settle(k); } return Ok(v);
            }
            N::Deref(e, plain) => { let v = self.ev(e)?; let v = self.strip(v);
                // Most likely `*r` of a reference. If it was `Deref`, the target is still found through it.
                if let (V::Ext(x), false) = (&v, plain) { if !x.vt.key.is_empty() && (x.vt.deref.is_some() || x.vt.text.is_some()) { if let Some(t) = x.open().and_then(|o| self.elsewhere(&o, &v, "deref")) { return Ok(t); } } }
                if let V::Ext(x) = &v { if let Some(V::Ext(i)) = x.inner() { if let Some(p) = i.prim() { return Ok(p); } } return Ok(v); } if let (V::D(d), false) = (&v, plain) { let t = &self.p.types[d.tid as usize]; /* Only a `Copy` type can come out of a reference this way. */ if d.tid > ERROR && !t.copy && t.traits.iter().any(|t| t == "Deref") { let f = self.p.method(&t.key, "deref").unwrap(); return self.call(f, vec![v]); } } v }
            N::Step(e, s) => return self.stepped(e, s),
            N::RefMut(p) => return self.ref_mut(p),
            N::Method(r, m, name, a, h, cache) => {
                let r = if self.p.guards && matches!(&**r, N::Field(..) | N::Index(..)) && changes(name.split('@').next().unwrap()) { self.reach(r)? } else { self.ev(r)? };
                return self.method(r, *m, name, a, h.as_deref(), cache);
            }
            N::AndAnd(a, b) => V::Bool(self.truth(a)? && self.truth(b)?),
            N::OrOr(a, b) => V::Bool(self.truth(a)? || self.truth(b)?),
            N::Not(a) => match self.evd(a)? { V::Bool(b) => V::Bool(!b), V::Int(x, t) => V::Int(if t == T::Lit { !x } else { t.wrap(!(x as i128)) }, t), V::W(x) => crate::wide::w(x.not()), v => return self.compiled(&v, "not", vec![]).unwrap_or_else(|| self.user(&v.clone(), "not", vec![v])) },
            N::Neg(a) => match self.evd(a)? { V::Int(x, t) if t != T::Lit && x as i128 == t.min() => return pn("attempt to negate with overflow"), V::Int(x, t) => V::Int(x.wrapping_neg(), t), V::W(x) => match x.neg() { Some(x) => crate::wide::w(x), None => return pn("attempt to negate with overflow") }, V::F(x) => V::F(-x), V::F32(x) => V::F32(-x), v => return self.compiled(&v, "neg", vec![]).unwrap_or_else(|| self.user(&v.clone(), "neg", vec![v])) },
            N::ForRange(id, s, a, b, inc, body) => {
                let (V::Int(a, ta), V::Int(b, tb)) = (match (self.evd(a)?, self.evd(b)?) {
                    (V::Char(a), V::Char(b)) => {
                        let slot = self.base + *s as usize;
                        for c in (a..=b).filter(|c| *inc || *c != b) { self.stack[slot] = V::Char(c); let n = self.temps.len(); let r = self.ev(body); self.release(n); if let Err(e) = r { match *e { Ctl::Break(l, _) if l == *id => break, Ctl::Continue(l) if l == *id => {} e => return Err(Box::new(e)) } } }
                        return Ok(V::Unit);
                    }
                    (a, b) if matches!(a, V::W(_)) || matches!(b, V::W(_)) => {
                        let slot = self.base + *s as usize; let mut it = self.to_it(crate::rt::range(a, b, *inc), false)?;
                        while let Some(x) = self.next(&mut it)? { self.stack[slot] = x; let n = self.temps.len(); let r = self.ev(body); self.release(n); if let Err(e) = r { match *e { Ctl::Break(l, _) if l == *id => break, Ctl::Continue(l) if l == *id => {} e => return Err(Box::new(e)) } } }
                        return Ok(V::Unit);
                    }
                    x => x,
                }) else { return un("this range") };
                let t = if ta == T::Lit { tb } else { ta };
                let end = t.wide(b) + *inc as i128;
                let mut i = t.wide(a);
                let slot = self.base + *s as usize;
                while i < end {
                    self.stack[slot] = V::Int(i as i64, t);
                    let n = self.temps.len(); let r = self.ev(body); self.release(n);
                    if let Err(e) = r { match *e { Ctl::Break(l, _) if l == *id => break, Ctl::Continue(l) if l == *id => {} e => return Err(Box::new(e)) } }
                    i += 1;
                }
                V::Unit
            }
            N::While(..) => unreachable!("handled in ev"),
            N::Loop(id, b) => loop { let n = self.temps.len(); let r = self.ev(b); self.release(n); if let Err(e) = r { match *e { Ctl::Break(l, v) if l == *id => return Ok(v.unwrap_or(V::Unit)), Ctl::Continue(l) if l == *id => {} e => return Err(Box::new(e)) } } },
            N::For(id, p, i, mutp, b) => {
                let v = self.ev(i)?; let v = self.strip(v);
                let mut it = self.to_it(v, *mutp)?;
                while let Some(x) = self.next(&mut it)? {
                    self.bind(p, x)?;
                    let n = self.temps.len(); let r = self.ev(b); self.release(n);
                    if let Err(e) = r { match *e { Ctl::Break(l, _) if l == *id => break, Ctl::Continue(l) if l == *id => {} e => return Err(Box::new(e)) } }
                }
                V::Unit
            }
            N::Match(s, arms) => {
                let v = self.ev(s)?;
                for (p, g, b) in arms {
                    if self.bind(p, v.clone())? { if let Some(g) = g { if !self.truth(g)? { self.unnamed(b); continue; } } return self.ev(b); }
                    self.unnamed(b);
                }
                return un("a pattern in this match");
            }
            N::LetCond(p, e) => { let v = self.ev(e)?; V::Bool(self.bind(p, v)?) }
            N::Let(p, e, els) => { let v = self.ev(e)?; if !self.bind(p, v)? { match els { Some(e) => { self.ev(e)?; } None => return un("this let pattern") } } V::Unit }
            N::Return(e) => { let v = match e { Some(e) => self.ev(e)?, None => V::Unit }; return Err(Box::new(Ctl::Return(v))); }
            N::Break(l, e) => { let v = match e { Some(e) => Some(self.ev(e)?), None => None }; return Err(Box::new(Ctl::Break(*l, v))); }
            N::Continue(l) => return Err(Box::new(Ctl::Continue(*l))),
            N::Try(e, et) => {
                let v = self.evd(e)?;
                let V::D(d) = &v else { return un("`?` on this value") };
                if (d.tid == RESULT) == (d.var.get() == 0) { let x = d.f.borrow()[0].clone(); return Ok(x); }
                if d.tid == OPTION { return Err(Box::new(Ctl::Return(none()))); }
                let e = d.f.borrow()[0].clone();
                let e = match et { Some(t) => self.conv(t, e)?, None => e };
                return Err(Box::new(Ctl::Return(err(e))));
            }
            N::NewStr(s) => string(&**s),
            N::Once(c, n) => match c.get() { Some(v) => v.clone(), None => { let v = self.ev(n)?; c.get_or_init(|| v).clone() } },
            N::Data(t, v, a) => { let mut f = Vec::with_capacity(a.len()); for x in a { f.push(self.ev(x)?); } data(*t, *v, f) }
            N::Struct(t, v, fs, rest) => {
                let k = self.p.types[*t as usize].variants[*v as usize].fields.len();
                let mut f = vec![V::Unit; k];
                if let Some(r) = rest { let r = self.evd(r)?; if let V::D(d) = &r { f.clone_from(&d.f.borrow()); } }
                for (i, e) in fs {
                    let mut x = self.ev(e)?;
                    if let V::Int(_, T::Lit) = &x { let ty = &self.p.types[*t as usize]; let of = &ty.variants[*v as usize].ftypes[*i as usize]; let mut n = ty_name(of); if self.p.aliases.contains_key(&n) { n = ty_name(&self.p.plain(&ty.module, of)); } if let Some(t) = T::parse(&n) { x.typed(t); } else { crate::wide::typed(&mut x, &n); } }
                    f[*i as usize] = x;
                }
                data(*t, *v, f)
            }
            N::Array(a, c) => { let mut f = Vec::with_capacity(a.len()); for x in a { f.push(self.ev(x)?); } V::A(Rc::new(Arr { v: Items::new(f), copy: *c, part: false })) }
            N::Repeat(e, k, c) => {
                // `[EMPTY; 3]` does not clone.
                if let N::Fresh(_) = **e { let V::Int(k, _) = self.evd(k)? else { return un("array length") }; let mut l = vec![]; for _ in 0..k { l.push(self.ev(e)?); } return Ok(V::A(Rc::new(Arr { v: Items::new(l), copy: *c, part: false }))); }
                let v = self.ev(e)?;
                let V::Int(k, _) = self.evd(k)? else { return un("array length") };
                let f = if v.is_obj() { let mut l = vec![]; for _ in 1..k { l.push(self.cloned(&v)?); } if k > 0 { l.push(v); } l } else { vec![v; k as usize] };
                V::A(Rc::new(Arr { v: Items::new(f), copy: *c, part: false }))
            }
            N::Closure(c, caps) => { let env = if c.ncap > 0 { Some(RefCell::new(caps.iter().zip(&c.own).map(|(s, own)| { let v = self.stack[self.base + *s as usize].clone(); if *own { self.copy(here(v)) } else { v } }).collect())) } else { None }; V::Clo(Rc::new(Clo { regs: self.host.now(), code: c.clone(), base: self.base, env, frame: RefCell::default() })) }
            N::Range(a, b, i) => { let a = match a { Some(a) => self.evd(a)?, None => V::Unit }; let b = match b { Some(b) => self.evd(b)?, None => V::Unit }; V::Range(Rc::new((a, b, *i))) }
            N::Cast(e, t) => { let v = self.evd(e)?; return self.cast(v, t); }
            // A number is a number. Of everything else there is a new one each time.
            N::Fresh(n) => match self.ev(n)? {
                v @ (V::Unit | V::Int(..) | V::Bool(_) | V::Char(_) | V::F(_) | V::F32(_) | V::Str(_) | V::FnP(_)) => v,
                _ => { let old = std::mem::replace(&mut self.fresh, true); let r = self.ev(n); self.fresh = old; return r; }
            },
            N::Global(g) => {
                let i = *g as usize; let fresh = std::mem::replace(&mut self.fresh, false);
                if !fresh { if let Some(v) = &*self.p.globals[i].val.borrow() { return Ok(v.clone()); } }
                let code = self.p.globals[i].code.borrow().clone(); let code = code.unwrap_or_else(|| { let c = Rc::new(lower_global(&self.p, &self.p.globals[i])); *self.p.globals[i].code.borrow_mut() = Some(c.clone()); c });
                let nb = self.stack.len();
                self.stack.resize(nb + code.1, V::Unit);
                let old = std::mem::replace(&mut self.base, nb);
                let r = self.ev(&code.0);
                self.base = old; self.stack.truncate(nb);
                let mut v = r?;
                if let V::Int(_, T::Lit) = &v { let g = &self.p.globals[i]; let n = ty_name(&self.p.plain(&g.module, &g.ty)); if let Some(t) = T::parse(&n) { v.typed(t); } else { crate::wide::typed(&mut v, &n); } }
                if !fresh { *self.p.globals[i].val.borrow_mut() = Some(v.clone()); } v
            }
            N::Default(t) => return self.default(t),
            N::From(t, e) => { let v = self.ev(e)?; let v = self.strip(v); return self.conv(t, v); }
            N::CallV(f, a) => { let f = self.evd(f)?; let a = self.args(a)?; return self.call_v(&f, a); }
            N::Builtin(b, a, _) => { let a = self.args(a)?; return self.builtin(b, a); }
            N::Format(k, dst, specs, a) => {
                let a = self.args(a)?;
                let mut s = String::new();
                self.fmt(specs, &a, &mut s)?;
                match k {
                    FK::Str => string(s),
                    FK::Print | FK::Println => { crate::again::did(); if self.live { print!("{s}"); return Ok(V::Unit); } self.out.push_str(&s); if !self.capture && self.out.len() > 8192 { print!("{}", std::mem::take(&mut self.out)); } V::Unit }
                    FK::Eprint | FK::Eprintln => { crate::again::did(); eprint!("{s}"); V::Unit }
                    FK::Panic => return pn(s),
                    FK::Write | FK::Writeln => { let d = self.ev(dst.as_ref().unwrap())?; if let Some(r) = self.write_ours(&d, &s) { return r; } let d = if d.is_ptr() { self.d(d) } else { d }; match &d { V::S(b) => b.push_str(&s), V::A(l) if !l.part && l.v.first().map_or(true, |v| matches!(v, V::Int(_, T::U8 | T::Lit))) => l.v.borrow_mut().extend(s.bytes().map(|b| V::Int(b as i64, T::U8))), V::Ext(_) if crate::eval::pen(&d).is_some() => { return Ok(crate::eval::tell(crate::eval::pen(&d).unwrap().write_str(&s))); } V::Ext(x) if !x.shared && x.find::<String>().is_some_and(|p| { if x.outside() { crate::again::did(); } unsafe { &mut *p }.push_str(&s); x.touched(); true }) => {} // In a function with a `W: Write`, nobody had to compile anything for that.
                    V::Ext(x) if !x.shared && x.is::<&'static mut dyn std::fmt::Write>() => { let Some(p) = x.find::<&'static mut dyn std::fmt::Write>() else { return un("write! to this target") }; crate::again::did(); let r = unsafe { &mut **p }.write_str(&s); x.touched(); return Ok(crate::eval::tell(r)); } V::Ext(_) => { let h = self.host.clone(); return h.method(self, &d, "write!", &mut vec![string(s)], None).unwrap_or_else(|| un(format!("write! to {}", self.type_name(&d)))); } _ => return un("write! to this target") } ok(V::Unit) }
                }
            }
            N::Assert(c, txt, m) => { if !self.truth(c)? { let m = match m { Some(m) => { let v = self.ev(m)?; self.txt(&v)?.to_string() } None => format!("assertion failed: {txt}") }; return pn(m); } V::Unit }
            N::AssertEq(a, b, eq, m) => {
                let (x, y) = (self.evd(a)?, self.evd(b)?);
                if self.eq(&x, &y)? != *eq {
                    let m = match m { Some(m) => { let v = self.ev(m)?; format!(": {}", self.txt(&v)?) } None => String::new() };
                    let (x, y) = (self.debug(&x, false, |d| format!("{d:?}"))?, self.debug(&y, false, |d| format!("{d:?}"))?);
                    return pn(format!("assertion `left {} right` failed{m}\n  left: {x}\n right: {y}", if *eq { "==" } else { "!=" }));
                }
                V::Unit
            }
            N::Await(e) => {
                let v = self.ev(e)?;
                if let V::Ext(x) = &v { let h = self.host.clone(); if x.is::<Fut>() { return h.wait(x.take().unwrap()); } if h.knows("await") { if let Some(r) = h.method(self, &v, "await", &mut vec![], None) { if let V::Ext(f) = &r? { if let Some(f) = f.take::<Fut>() { return h.wait(f); } } } } }
                v
            }
            N::Host(p, a, h) => {
                let mut a = self.args(a)?;
                let host = self.host.clone();
                for _ in 0..3 { if let Some(r) = host.call(self, p, &mut a, h.as_deref()) { return r; } if !host.missing(crate::rt::said(p)) { break; } }
                // The wrapper is for something else that becomes a text: `chars.map(String::from)`, and nobody said which.
                if let ("String::from", [V::S(_) | V::Str(_) | V::Char(_)]) = (crate::rt::said(p), &a[..]) { return Ok(string(match &a[0] { V::Char(c) => c.to_string(), v => str_of(v).unwrap().to_string() })); }
                return un(format!("`{}` (not in this crate)", crate::rt::said(p)));
            }
            N::Unsupported(s) => return un(s.clone()),
        })
    }
    fn args(&mut self, a: &[N]) -> R<Vec<V>> { let mut v = Vec::with_capacity(a.len()); for x in a { v.push(self.ev(x)?); } Ok(v) }

    #[inline(never)]
    fn bin(&mut self, op: Op, a: V, b: V) -> R {
        use Op::*;
        Ok(match (&a, &b) {
            (V::Int(x, tx), V::Int(y, ty)) => {
                let (x, y) = (*x, *y); let by = || if (0..256).contains(&y) { y as u32 } else { u32::MAX };
                let t = if *tx == T::Lit && !matches!(op, Shl | Shr) { *ty } else { *tx };
                if t.big() {
                    let (x, y) = (x as u64, y as u64);
                    let r = match op {
                        Add => x.checked_add(y), Sub => x.checked_sub(y), Mul => x.checked_mul(y), Div => x.checked_div(y), Rem => x.checked_rem(y),
                        And => Some(x & y), Or => Some(x | y), Xor => Some(x ^ y), Shl => x.checked_shl(by()), Shr => x.checked_shr(by()),
                        Eq => return Ok(V::Bool(x == y)), Ne => return Ok(V::Bool(x != y)), Lt => return Ok(V::Bool(x < y)), Le => return Ok(V::Bool(x <= y)), Gt => return Ok(V::Bool(x > y)), Ge => return Ok(V::Bool(x >= y)),
                    };
                    return match r { Some(r) => Ok(V::Int(r as i64, t)), None => overflow(op, y == 0) };
                }
                // `index == !0`
                let (x, y) = if (x | y) < 0 && !t.signed() && !matches!(op, Shl | Shr) { (t.wrap(x as i128), t.wrap(y as i128)) } else { (x, y) };
                let r = match op {
                    Add => x.checked_add(y), Sub => x.checked_sub(y), Mul => x.checked_mul(y), Div => x.checked_div(y), Rem if y == -1 && t != T::Lit && x as i128 == t.min() => None, Rem => x.checked_rem(y),
                    // `!1` that meets a `u8` here.
                    And | Or | Xor => { let r = match op { And => x & y, Or => x | y, _ => x ^ y }; return Ok(V::Int(if t == T::Lit { r } else { t.wrap(r as i128) }, t)); }
                    // `1 << 40` that meets its type later, as in `x |= 1 << n`: all bits are there.
                    Shl if t == T::Lit && (0..64).contains(&y) => return Ok(V::Int(x << y, t)),
                    // `1 << 100` of something that an edit brought: rustc has not said yet what it is.
                    Shl if t == T::Lit && (64..128).contains(&y) => return un("a number that may have 128 bits"),
                    Shl | Shr if by() >= if t == T::Lit { 64 } else { t.bits() } => return overflow(op, false),
                    Shl => { return Ok(V::Int(t.wrap((x as i128) << y), t)) }, Shr => Some(x >> y),
                    Eq => return Ok(V::Bool(x == y)), Ne => return Ok(V::Bool(x != y)), Lt => return Ok(V::Bool(x < y)), Le => return Ok(V::Bool(x <= y)), Gt => return Ok(V::Bool(x > y)), Ge => return Ok(V::Bool(x >= y)),
                };
                match r { Some(r) if matches!(t, T::I64 | T::Isize) || t.fits(r as i128) => V::Int(r, t), _ => return overflow(op, y == 0) }
            }
            (V::W(x), V::Int(..) | V::W(_)) if matches!(op, Shl | Shr) => { let n = match &b { V::Int(n, _) => u32::try_from(*n).unwrap_or(u32::MAX), V::W(n) => n.count(), _ => 0 }; return match x.shift(op == Shl, n) { Some(v) => Ok(v), None => pn(format!("attempt to shift {} with overflow", if op == Shl { "left" } else { "right" })) }; }
            (V::Int(..), V::W(n)) if matches!(op, Shl | Shr) => return self.bin(op, a, V::Int(n.count() as i64, T::U32)),
            (V::W(x), V::Int(..) | V::W(_)) => { let Some(y) = x.with(&b) else { return un("this number") }; return match x.calculate(op, y) { Some(v) => Ok(v), None => overflow(op, y.bits() == 0) }; }
            (V::Int(..), V::W(y)) => { let Some(x) = y.with(&a) else { return un("this number") }; return match x.calculate(op, **y) { Some(v) => Ok(v), None => overflow(op, y.bits() == 0) }; }
            // A plain `0.5` is whatever it meets.
            (V::F32(x), V::F(y)) => return self.bin(op, V::F32(*x), V::F32(*y as f32)), (V::F(x), V::F32(y)) => return self.bin(op, V::F32(*x as f32), V::F32(*y)),
            (V::F32(x), V::F32(y)) => match op {
                Add => V::F32(x + y), Sub => V::F32(x - y), Mul => V::F32(x * y), Div => V::F32(x / y), Rem => V::F32(x % y),
                Eq => V::Bool(x == y), Ne => V::Bool(x != y), Lt => V::Bool(x < y), Le => V::Bool(x <= y), Gt => V::Bool(x > y), Ge => V::Bool(x >= y),
                _ => return un("float operator"),
            },
            (V::F(x), V::F(y)) => match op {
                Add => V::F(x + y), Sub => V::F(x - y), Mul => V::F(x * y), Div => V::F(x / y), Rem => V::F(x % y),
                Eq => V::Bool(x == y), Ne => V::Bool(x != y), Lt => V::Bool(x < y), Le => V::Bool(x <= y), Gt => V::Bool(x > y), Ge => V::Bool(x >= y),
                _ => return un("float operator"),
            },
            (V::Bool(x), V::Bool(y)) if matches!(op, And | Or | Xor) => V::Bool(match op { And => x & y, Or => x | y, _ => x ^ y }),
            _ if op == Eq => V::Bool(self.eq(&a, &b)?),
            _ if op == Ne => V::Bool(!self.eq(&a, &b)?),
            _ if matches!(op, Lt | Le | Gt | Ge) => { if let (V::Ext(x), V::Ext(y)) = (&a, &b) { if x.vt.cmp.is_none() { if let Some(o) = x.partly(y) { return Ok(V::Bool(o.map_or(false, |o| match op { Lt => o.is_lt(), Le => o.is_le(), Gt => o.is_gt(), _ => o.is_ge() }))); } } } let o = self.cmp(&a, &b)?; V::Bool(match op { Lt => o.is_lt(), Le => o.is_le(), Gt => o.is_gt(), _ => o.is_ge() }) }
            (V::S(s), _) if op == Add => { let Some(t) = crate::rt::str_arg(&b) else { return un("adding this to a text") }; s.push_str(&t); a }
            (V::M(x), V::M(y)) if x.set => { let y = y.m.borrow(); let x = x.m.borrow(); let mut r = BTreeMap::new(); for k in x.keys() { if match op { And => y.contains_key(k), Sub => !y.contains_key(k), _ => true } { r.insert(K(k.0.clone()), V::Unit); } } if op == Or { for k in y.keys() { r.insert(K(k.0.clone()), V::Unit); } } map(r, true) }
            (V::D(_), _) => return self.user(&a.clone(), sign(op), vec![a, b]),
            _ => return self.compiled(&a.clone(), sign(op), vec![b]).unwrap_or_else(|| un("operator on these types")),
        })
    }
    /// An operator of a type that only compiled code knows.
    #[inline(never)]
    fn compiled(&mut self, a: &V, m: &str, mut b: Vec<V>) -> Option<R> { if !matches!(a, V::Ext(_)) && !b.iter().any(|b| matches!(b, V::Ext(_))) { return None; } let h = self.host.clone(); h.method(self, a, m, &mut b, None) }
    /// `a += b` with a type that has a function for it. Else it is `a = a + b`.
    fn assigned(&mut self, op: Op, to: &V, now: &V, b: &V) -> Option<R> {
        let m = format!("{}_assign", sign(op));
        match now { V::D(d) => { let t = self.p.types[d.tid as usize].key.clone(); let f = self.p.method_arg(&t, &m, &self.type_name(b)).or_else(|| self.p.method(&t, &m))?; Some(self.call(f, vec![to.clone(), b.clone()])) } V::Ext(_) => self.compiled(to, &m, vec![b.clone()]), _ => None }
    }
    fn eq(&mut self, a: &V, b: &V) -> R<bool> {
        let (a, b) = (&here(a.clone()), &here(b.clone())); let (a, b) = (&self.guarded(a, b), &self.guarded(b, a));
        match (a, b) { (V::F(x), V::F(y)) => return Ok(x == y), (V::F32(x), V::F32(y)) => return Ok(x == y), (V::F32(x), V::F(y)) | (V::F(y), V::F32(x)) => return Ok(*x == *y as f32), _ => {} }
        if let (V::Ext(x), V::S(_) | V::Str(_)) = (a, b) { if let Some(p) = x.find::<std::ffi::OsString>() { return Ok(unsafe { &*p }.as_os_str() == std::ffi::OsStr::new(&*str_of(b).unwrap())); } }
        if let Err(e) = self.comparable(a, b) { return match self.compiled(a, "eq", vec![b.clone()]) { Some(r) => Ok(matches!(r?, V::Bool(true))), None => Err(e) }; }
        let (oa, ob) = (self.d(a.clone()), self.d(b.clone())); let both = || vec![itself(a, &oa), itself(b, &ob)];
        let (a, b) = if matches!((a, b), (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.eq.is_some()) { (a, b) } else { (&oa, &ob) };
        if let (V::D(d), _) = (a, b) { if let Some(f) = self.p.method_arg(&self.p.types[d.tid as usize].key, "eq", &self.type_name(b)) { return Ok(matches!(self.call(f, both())?, V::Bool(true))); } if self.p.way(d.tid, crate::prog::EQ) { return un(format!("comparing two {}, which has its own way", self.p.types[d.tid as usize].key)); } }
        if let Some(o) = plainly(|| crate::value::same_v(a, b)) { return Ok(o); }
        // Something in there wants to be asked. Each part by itself, then.
        Ok(match (a, b) {
            (V::D(x), V::D(y)) if x.tid == y.tid => { if x.var.get() != y.var.get() { return Ok(false); } let (x, y) = (x.f.borrow().clone(), y.f.borrow().clone()); self.eq_all(&x, &y)? }
            (V::A(x), V::A(y)) => { let (x, y) = (x.v.borrow().clone(), y.v.borrow().clone()); self.eq_all(&x, &y)? }
            (V::M(x), V::M(y)) if x.m.borrow().keys().zip(y.m.borrow().keys()).all(|(a, b)| plainly(|| cmp_v(&a.0, &b.0)).is_some()) => {
                if x.m.borrow().len() != y.m.borrow().len() || !x.m.borrow().keys().eq(y.m.borrow().keys()) { return Ok(false); }
                let (x, y): (Vec<V>, Vec<V>) = (x.m.borrow().values().cloned().collect(), y.m.borrow().values().cloned().collect()); self.eq_all(&x, &y)?
            }
            _ => return un(format!("comparing {} with {}, which has its own way", self.type_name(a), self.type_name(b))),
        })
    }
    pub fn eq_all(&mut self, a: &[V], b: &[V]) -> R<bool> { if a.len() != b.len() { return Ok(false); } for (x, y) in a.iter().zip(b) { if !self.eq(x, y)? { return Ok(false); } } Ok(true) }
    pub fn cmp_all(&mut self, a: &[V], b: &[V]) -> R<Ordering> { for (x, y) in a.iter().zip(b) { let o = self.cmp(x, y)?; if o.is_ne() { return Ok(o); } } Ok(a.len().cmp(&b.len())) }
    /// `clone()`
    pub fn cloned(&mut self, v: &V) -> R {
        if let Some(c) = plainly(|| v.deep()) { return Ok(c); }
        Ok(match v {
            V::D(d) => {
                let key = &self.p.types[d.tid as usize].key;
                if let Some(f) = self.p.method(key, "clone") { return self.call(f, vec![v.clone()]); }
                if self.p.way(d.tid, crate::prog::CLONE) { return un(format!("cloning a {key}, which has its own way")); }
                let f = d.f.borrow().clone(); data(d.tid, d.var.get(), self.copy_all(&f)?)
            }
            V::A(a) => { let l = a.v.borrow().to_vec(); V::A(Rc::new(Arr { v: Items::new(self.copy_all(&l)?), copy: a.copy, part: false })) }
            _ => return un(format!("cloning a {} with something in it that has its own way", self.type_name(v))),
        })
    }
    fn copy_all(&mut self, l: &[V]) -> R<Vec<V>> { l.iter().map(|v| self.cloned(v)).collect() }
    /// Two compiled values of different types, or a compiled one and one of ours:
    /// Rust may well have an `==` for them, but we do not know it. Never say "different".
    /// It does that in its own way, which we may not even have seen, if a macro made it. Compiled code knows.
    fn unseen(&self, t: u32, op: Op) -> bool {
        if t <= ERROR { return false; }
        match op { Op::Eq | Op::Ne => self.p.way(t, crate::prog::EQ), Op::Lt | Op::Le | Op::Gt | Op::Ge => self.p.way(t, crate::prog::NO_ORD | crate::prog::ORD), _ => false }
    }
    /// What is behind an `Rc` or a lock, if `b` is no such thing: `*rc == b`.
    fn guarded(&self, a: &V, b: &V) -> V {
        let mut a = a.clone();
        // `*cow == *"text"`
        if let (V::Ext(x), V::Str(_) | V::S(_)) = (&a, b) { if !x.opens() && !x.vt.prim { if let Some(s) = crate::rt::known_str(&a) { return V::Str(s); } } }
        while let V::Ext(x) = &a { if x.opens() || x.vt.prim || matches!(b, V::Ext(y) if y.vt.id == x.vt.id && (x.vt.eq.is_some() || x.vt.cmp.is_some()) || y.vt.id != x.vt.id && !y.opens() && !x.leads_to(y.vt.id)) { break; } match x.inner() { Some(i) => a = i, None => break } }
        a
    }
    fn comparable(&self, a: &V, b: &V) -> R<()> {
        match (a, b) {
            (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && (x.vt.eq.is_some() || x.vt.cmp.is_some()) => Ok(()),
            (V::Ext(x), V::D(_) | V::A(_) | V::M(_) | V::S(_) | V::Str(_)) | (V::D(_) | V::A(_) | V::M(_) | V::S(_) | V::Str(_), V::Ext(x)) if x.opens() => Ok(()),
            (V::Ext(x), V::Ext(y)) if x.opens() && y.opens() && !x.vt.key.is_empty() && x.vt.name() == y.vt.name() => Ok(()),
            (V::Ext(_), _) | (_, V::Ext(_)) => un(format!("comparing {} with {}", self.type_name(a), self.type_name(b))),
            _ => Ok(()),
        }
    }
    pub fn cmp(&mut self, a: &V, b: &V) -> R<Ordering> { self.cmp_as(a, b, false) }
    /// `full`: what `cmp` says, for a type that has none that we can see. Its `partial_cmp` may
    /// well ask for that.
    pub fn cmp_as(&mut self, a: &V, b: &V, full: bool) -> R<Ordering> {
        let (a, b) = (&here(a.clone()), &here(b.clone())); let (a, b) = (&self.guarded(a, b), &self.guarded(b, a));
        self.comparable(a, b)?;
        let (oa, ob) = (self.d(a.clone()), self.d(b.clone())); let both = || vec![itself(a, &oa), itself(b, &ob)];
        let (a, b) = if matches!((a, b), (V::Ext(x), V::Ext(y)) if x.vt.id == y.vt.id && x.vt.cmp.is_some()) { (a, b) } else { (&oa, &ob) };
        if let (V::D(d), V::D(_)) = (a, b) {
            if d.tid > ERROR { let tb = self.type_name(b); let has = self.p.types[d.tid as usize].derived; if full && has & crate::prog::FULL_ORD != 0 { let (V::D(x), V::D(y)) = (a, b) else { unreachable!() }; if x.tid == y.tid { let o = x.var.get().cmp(&y.var.get()); if o.is_ne() { return Ok(o); } let (x, y) = (x.f.borrow().clone(), y.f.borrow().clone()); return self.cmp_all(&x, &y); } } for m in ["cmp", "partial_cmp"] { if full && m == "partial_cmp" { return un(format!("the order of {}, which has its own", self.p.types[d.tid as usize].key)); } if let Some(f) = self.p.method_arg(&self.p.types[d.tid as usize].key, m, &tb) { let v = self.call(f, both())?; return self.ordering(&v); } } if self.p.types[d.tid as usize].derived & crate::prog::ORD == 0 { return un(format!("the order of {}, which has its own", self.p.types[d.tid as usize].key)); } }
        }
        if let (V::Ext(x), V::Ext(y)) = (a, b) { if x.vt.cmp.is_none() { if let Some(Some(o)) = x.partly(y) { return Ok(o); } } }
        if let Some(o) = ordered(a, b) { return Ok(o); }
        match (a, b) {
            (V::D(x), V::D(y)) if x.tid == y.tid => { let o = x.var.get().cmp(&y.var.get()); if o.is_ne() { return Ok(o); } let (x, y) = (x.f.borrow().clone(), y.f.borrow().clone()); self.cmp_all(&x, &y) }
            (V::A(x), V::A(y)) => { let (x, y) = (x.v.borrow().clone(), y.v.borrow().clone()); self.cmp_all(&x, &y) }
            _ => un(format!("the order of {} and {}, which have their own", self.type_name(a), self.type_name(b))),
        }
    }
    fn ordering(&self, v: &V) -> R<Ordering> {
        let V::D(d) = v else { return un("ordering") };
        if d.tid == OPTION { let x = d.f.borrow()[0].clone(); return self.ordering(&x); }
        Ok([Ordering::Less, Ordering::Equal, Ordering::Greater][d.var.get() as usize])
    }
    /// Which type is asked for: the full name of one of ours, or just the last part.
    pub fn wanted(&self, t: &syn::Type) -> String {
        if let syn::Type::Path(p) = t { if p.path.segments.len() > 1 { let k = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"); if self.p.ty_id(&k).is_some() { return k; } } }
        ty_name(t)
    }
    pub fn conv(&mut self, t: &str, v: V) -> R {
        if self.type_name(&v) == t && t != "Error" { return Ok(v); }
        if let Some(l) = self.p.froms.get(t) { let n = self.type_name(&v); if let Some(f) = l.iter().find(|x| x.0 == n).or_else(|| l.iter().find(|x| x.0 == "str" && n == "String")).map(|x| x.1) { return self.call(f, vec![v]); } }
        if t == "String" { if let Some(s) = str_of(&v) { return Ok(string(&*s)); } }
        let host = self.host.clone();
        if let Some(r) = host.convert(t, &v) { return Ok(r); }
        if t == "anyhow::Error" && !matches!(&v, V::Ext(_)) && !matches!(&v, V::D(d) if d.tid == ERROR) { let mut s = String::new(); self.show(&v, &mut s)?; return Ok(error(s, "Error", v)); }
        // Not one of ours, or it is one already.
        if self.p.ty_id(t).map_or(false, |i| i > ERROR && self.p.types[i as usize].src.is_some()) && !matches!(&v, V::Ext(x) if x.vt.name() == t) { return un(format!("turning a {} into a {t}", self.type_name(&v))); }
        Ok(v)
    }
    /// `write!` to a type of ours, which has a function for it.
    fn write_ours(&mut self, d: &V, s: &str) -> Option<R> {
        let me = self.strip(d.clone());
        let t = match &me { V::D(d) if d.tid > ERROR => self.p.types[d.tid as usize].key.clone(), V::Ext(x) if crate::eval::pen(&me).is_none() => { let t = self.type_name(&me); if !self.p.tnames.contains_key(&t) || matches!(x.open(), Some(V::S(_) | V::A(_))) { return None; } t } _ => return None };
        if let Some(f) = self.p.method(&t, "write_str") { return Some(self.call(f, vec![me, V::Str(s.into())])); }
        self.write_bytes(&t, me, s.as_bytes())
    }
    /// The `write_all` of `std`, for a type that only has a `write`.
    pub fn write_bytes(&mut self, t: &str, me: V, s: &[u8]) -> Option<R> {
        let bytes = |s: &[u8]| arr(s.iter().map(|b| V::Int(*b as i64, T::U8)).collect());
        if let Some(f) = self.p.method(t, "write_all") { return Some(self.call(f, vec![me, bytes(s)])); }
        let f = self.p.method(t, "write")?;
        let mut rest = s;
        while !rest.is_empty() {
            let r = match self.call(f, vec![me.clone(), bytes(rest)]) { Ok(r) => self.d(r), Err(e) => return Some(Err(e)) };
            let V::D(r) = &r else { return Some(un("what `write` gave")) };
            if r.var.get() == 1 { return Some(Ok(V::D(r.clone()))); }
            let n = r.f.borrow()[0].clone();
            match self.d(n) { V::Int(n, _) if n > 0 && n as usize <= rest.len() => rest = &rest[n as usize..], _ => return Some(un("a `write` that takes nothing")) }
        }
        Some(Ok(ok(V::Unit)))
    }
    pub fn type_name(&self, v: &V) -> String {
        match v { V::Int(_, t) => t.name().into(), V::F(_) => "f64".into(), V::F32(_) => "f32".into(), V::Bool(_) => "bool".into(), V::Char(_) => "char".into(), V::Str(_) => "str".into(), V::S(_) => "String".into(), V::A(_) => "Vec".into(), V::D(d) if d.tid == ERROR => str_of(&d.f.borrow()[1]).unwrap().to_string(), V::D(d) => self.p.types[d.tid as usize].key.clone(), V::M(_) => "HashMap".into(), V::Range(r) => if r.2 { "RangeInclusive" } else { "Range" }.into(), V::Ext(x) if !x.vt.key.is_empty() => x.vt.name().into(), V::Ext(x) => self.p.ours(x.vt.rust()), _ => "?".into() }
    }
    /// `me[i]`, with one of ours that is in the memory of the app: it goes to its `index` as it is.
    #[inline(never)]
    fn own_index(&self, v: &V, me: &V) -> bool { matches!((v, me), (V::D(d), V::Ext(_)) if self.deref_fn(d.tid).is_none() && self.p.method(&self.p.types[d.tid as usize].key, "index").is_some()) }
    /// `number[0]`, `number.len()`, whose type is one of another crate of ours: what it derefs to there.
    #[inline(never)]
    pub fn elsewhere(&self, v: &V, me: &V, name: &str) -> Option<V> {
        let V::D(d) = v else { return None }; if d.tid <= ERROR || self.deref_fn(d.tid).is_some() || self.p.method(&self.p.types[d.tid as usize].key, name).is_some() { return None; }
        if let V::Ext(x) = &self.strip(me.clone()) { if x.vt.key.is_empty() { return None; } if x.vt.deref.is_none() { return x.text().map(|s| V::Str(Str::at(unsafe { &*s }, Keep::Ours(me.clone())))); } x.derefs(changes(name)) } else { None }
    }
    fn user(&mut self, v: &V, m: &str, args: Vec<V>) -> R {
        let t = self.type_name(v);
        // `impl Neg for Point` and `impl Neg for &Point`: for a `T` nobody says which, and they do the same.
        let own = |p: &Prog| { let mut l = p.every(&t, m).into_iter().filter(|i| p.fns[*i as usize].imp.as_ref().map_or(false, |x| x.1.is_some() && !matches!(x.0, syn::Type::Reference(_)))); match (l.next(), l.next()) { (Some(f), None) => Some(f), _ => None } };
        // `v * 2.0` and `v * w` may each have an `impl`.
        let by_right = |i: &In| args.get(1).and_then(|b| i.p.method_arg(&t, m, &i.type_name(b)));
        match self.p.method(&t, m).or_else(|| if matches!(m, "neg" | "not") { own(&self.p) } else { by_right(self) }) {
            // `old[i]` with an `old: Old`: the function that we are in has it for the type that this is, and only that one knows its `T`.
            Some(f) if self.live && self.host.bound(m) && crate::prog::is_generic(&self.p.fns[f as usize]) => { let h = self.host.clone(); let mut a = args.clone(); let me = a.remove(0); match h.method_bound(self, &me, m, &mut a, None) { Some(Err(e)) if matches!(&*e, Ctl::Unsupported(s) if s.starts_with("these arguments for ")) => self.call(f, args), Some(r) => r, None => self.call(f, args) } }
            Some(f) => self.call(f, args), None => un(format!("method `{t}::{m}`")) }
    }
    fn cast(&mut self, v: V, t: &str) -> R {
        // `n as _`: some number, and nothing says which.
        if t == "_" && matches!(v, V::Int(..) | V::W(_) | V::F(_) | V::F32(_)) { return un("`as _` into something that is not written there"); }
        // C types, on the platforms we run on.
        let t = match t { "c_int" => "i32", "c_uint" => "u32", "c_long" => "i64", "c_ulong" => "u64", "c_short" => "i16", "c_ushort" => "u16", "c_schar" => "i8", "c_uchar" => "u8", t => t };
        if let Some(t) = T::parse(t) {
            if let V::F32(x) = v { return self.cast(V::F(x as f64), t.name()); }
            if let V::W(x) = &v { return Ok(V::Int(t.wrap(x.bits()), t)); }
            // `self.end as usize`: where a pointer points to.
            if let V::Ext(x) = &v { if x.vt.size == std::mem::size_of::<usize>() && (x.vt.ty)().starts_with('*') { if let Some(p) = x.find_as(x.vt.id) { return Ok(V::Int(t.wrap(unsafe { *(p as *const usize) } as i128), t)); } } }
            return Ok(match &v { V::Int(x, s) => V::Int(t.wrap(s.wide(*x)), t), V::F(f) => { let x = if f.is_nan() { 0 } else { (*f).clamp(t.min() as f64, t.max() as f64) as i128 }; V::Int(x.clamp(t.min(), t.max()) as i64, t) } V::Char(c) => V::Int(t.wrap(*c as i128), t), V::Bool(b) => V::Int(*b as i64, t), V::D(d) if d.tid == ORDERING => V::Int(t.wrap(d.var.get() as i128 - 1), t), V::D(d) => match &self.p.types[d.tid as usize].discs { Some(l) => V::Int(t.wrap(l[d.var.get() as usize] as i128), t), None => return un("`as` on an enum with computed values") }, _ => return un("cast") });
        }
        if crate::wide::is(t) { if let Some(x) = crate::wide::cast(&v, t) { return Ok(x); } let n = self.cast(v, "i64")?; return match crate::wide::cast(&n, t) { Some(x) => Ok(x), None => un("cast") }; }
        if let V::W(x) = &v { match t { "f64" => return Ok(V::F(x.float())), "f32" => return Ok(V::F32(x.float32())), _ => {} } }
        Ok(match (t, &v) { ("f64", V::Int(x, s)) => V::F(s.wide(*x) as f64), ("f32", V::Int(x, s)) => V::F32(s.wide(*x) as f32), ("f32", V::F(x)) => V::F32(*x as f32), ("f64", V::F32(x)) => V::F(*x as f64), ("char", V::Int(x, _)) => V::Char(*x as u8 as char), _ => v })
    }
    fn default(&mut self, t: &syn::Type) -> R {
        if let syn::Type::Tuple(t) = t { let mut f = vec![]; for e in &t.elems { f.push(self.default(e)?); } return Ok(if f.is_empty() { V::Unit } else { tuple(f) }); }
        let n = ty_name(t);
        if let Some(t) = T::parse(&n) { return Ok(V::Int(0, t)); }
        if let Some(x) = crate::wide::cast(&V::Int(0, T::Lit), &n).filter(|_| crate::wide::is(&n)) { return Ok(x); }
        Ok(match n.as_str() {
            "f64" => V::F(0.0), "f32" => V::F32(0.0), "bool" => V::Bool(false), "char" => V::Char('\0'), "String" => string(""), "str" => sstr(""), "Vec" | "VecDeque" => arr(vec![]),
            "HashMap" | "BTreeMap" => map(BTreeMap::new(), false), "HashSet" | "BTreeSet" => map(BTreeMap::new(), true), "Option" => none(),
            "Box" => { let t = generic(t, 0).unwrap().clone(); return self.default(&t); }
            _ => {
                let ty = self.p.tnames.get(&quote::quote!(#t).to_string().replace(' ', "")).copied().or_else(|| self.p.resolve_ty("", &n));
                if let Some(f) = ty.and_then(|i| self.p.method(&self.p.types[i as usize].key, "default")) { return self.call(f, vec![]); }
                if let Some(i) = ty { let h = self.host.clone(); if let Some(r) = h.call(self, &format!("default::{}", self.p.types[i as usize].key.replace("::", ".")), &mut vec![], None) { return r; } }
                let Some(id) = ty else { return un(format!("{n}::default()")) };
                let derived = match &self.p.types[id as usize].src { Some(syn::Item::Struct(s)) => crate::prog::derives(&s.attrs, "Default"), Some(syn::Item::Enum(s)) => crate::prog::derives(&s.attrs, "Default"), _ => false };
                if !derived { return un(format!("{n}::default(): several, or none that we can see")); }
                let var = self.p.types[id as usize].default_var;
                let tys = self.p.types[id as usize].variants[var].ftypes.clone();
                let mut f = vec![]; for t in &tys { f.push(self.default(t)?); }
                data(id, var as u32, f)
            }
        })
    }
    fn empty_like(&mut self, v: &V) -> R { Ok(match v { V::Char(_) => V::Char('\0'), V::A(a) if a.copy => { let l = { let l = a.v.borrow().clone(); let mut o = vec![]; for x in l { let x = self.d(x); o.push(self.empty_like(&x)?); } o }; V::A(Rc::new(Arr { v: Items::new(l), copy: true, part: false })) } V::D(d) if d.tid == TUPLE => { let l = d.f.borrow().clone(); let mut o = vec![]; for x in l { let x = self.d(x); o.push(self.empty_like(&x)?); } tuple(o) }, V::D(d) if d.tid > ERROR => { let t = syn::parse_str(&self.p.types[d.tid as usize].key).unwrap(); return self.default(&t); } V::Int(_, t) => V::Int(0, *t), V::W(x) => x.with(&V::Int(0, T::Lit)).map_or_else(|| v.clone(), crate::wide::w), V::Bool(_) => V::Bool(false), V::F(_) => V::F(0.0), V::F32(_) => V::F32(0.0), V::S(_) => string(""), V::Str(_) => sstr(""), V::A(_) => arr(vec![]), V::M(m) => map(BTreeMap::new(), m.set), V::D(d) if d.tid == OPTION => none(), _ => return un("mem::take on this type") }) }
    /// Current value of `*r`, detached so that writing through `r` cannot change it.
    fn detach(&self, r: &V) -> V {
        let v = self.strip(r.clone()); if !matches!(v, V::Ext(_) | V::S(_)) { stays(&v, 0); }
        match v { V::Ext(x) => x.move_out().unwrap_or(V::Ext(x)), V::S(s) => string(s.borrow().clone()), V::A(a) => V::A(Rc::new(Arr { v: Items::new(a.v.borrow().to_vec()), copy: a.copy, part: false })), V::D(d) => data(d.tid, d.var.get(), d.f.borrow().clone()), V::M(m) => { let m2 = m.m.borrow().iter().map(|(k, v)| (K(k.0.clone()), v.clone())).collect(); map(m2, m.set) } v => v }
    }
    /// Something goes where `old` was taken from. If it cannot, that is put back: nobody
    /// must find a hole in memory of others.
    fn fill(&mut self, at: &V, v: V, old: &V) -> R<()> { let r = self.write(at, v); if r.is_err() { self.refill(at, old); } r }
    fn refill(&mut self, at: &V, old: &V) { if let V::Ext(x) = self.strip(at.clone()) { if x.hole() { x.put(old.clone()); } } }
    fn builtin(&mut self, b: &str, mut a: Vec<V>) -> R {
        // `mem::take(&mut *lock)`: what is behind it, not the guard.
        if matches!(b, "take" | "swap" | "replace") { let n = if b == "swap" { 2 } else { 1 }; for v in a.iter_mut().take(n) { while let V::Ext(x) = self.strip(v.clone()) { if x.opens() || !["Ref", "RefMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard", "MappedMutexGuard", "OwnedMutexGuard"].contains(&x.vt.rust().split('<').next().unwrap().rsplit("::").next().unwrap()) { break; } match x.inner() { Some(i) => *v = i, None => break } } } }
        // Values of others: only compiled code can make another one, or put one where another was.
        if matches!(b, "take" | "swap" | "replace") && matches!(self.d(a[0].clone()), V::Ext(_)) { let h = self.host.clone(); if let Some(r) = h.call(self, &format!("mem::{b}\nstd::mem::{b}"), &mut a, None) { return r; } }
        Ok(match b {
            // Compiled code that gets this takes it, and whoever lent it still has it.
            "borrowed" => { fn ours(v: &V) -> bool { match v { V::Ext(x) => x.whole(), V::A(a) => a.v.any(ours), V::D(d) => d.f.borrow().iter().any(ours), V::M(m) => m.m.borrow().iter().any(|(k, v)| ours(&k.0) || ours(v)), _ => false } } let v = self.strip(a.remove(0)); let v = if ours(&v) { v.twin().unwrap_or(v) } else { v };
                // A `&String` in there is a `&str`. A whole `String` would be `Owned` for compiled code.
                match crate::rt::known_str(&v) { Some(s) => V::Str(s), None => v } }
            "own" => own_text(a.remove(0)),
            "map_new" => map(BTreeMap::new(), false), "set_new" => map(BTreeMap::new(), true),
            "take" => { let now = self.d(a[0].clone()); let fixed = matches!(self.strip(a[0].clone()), V::Ext(x) if x.vt.rust().starts_with('[')); let e = match &now { V::A(l) if fixed => { let l = l.v.borrow().clone(); let mut o = vec![]; for x in l { let x = self.d(x); o.push(self.empty_like(&x)?); } arr(o) } V::D(d) if d.tid > ERROR => { let t = syn::parse_str(&self.p.types[d.tid as usize].key).unwrap(); self.default(&t)? } now => self.empty_like(now)? }; let old = self.detach(&a[0]); self.fill(&a[0], e, &old)?; old }
            "replace" => { let old = self.detach(&a[0]); let v = a.remove(1); self.fill(&a[0], v, &old)?; old }
            "swap" => { let x = self.detach(&a[0]); let y = self.detach(&a[1]); if let Err(e) = self.fill(&a[0], y.clone(), &x) { self.refill(&a[1], &y); return Err(e); } self.fill(&a[1], x, &y)?; V::Unit }
            "iter_eq" | "iter_ne" | "iter_lt" | "iter_le" | "iter_gt" | "iter_ge" | "iter_cmp" | "iter_partial_cmp" => {
                let (y, x) = (a.pop().unwrap(), a.pop().unwrap()); let (mut x, mut y) = (self.to_it(x, false)?, self.to_it(y, false)?);
                if matches!(b, "iter_eq" | "iter_ne") { let same = loop { match (self.next(&mut x)?, self.next(&mut y)?) { (None, None) => break true, (Some(a), Some(b)) => { let (a, b) = (self.strip(a), self.strip(b)); if !self.eq(&a, &b)? { break false; } } _ => break false } }; return Ok(V::Bool(same == (b == "iter_eq"))); }
                let o = loop { match self.next(&mut x)? { None => break if self.next(&mut y)?.is_none() { Ordering::Equal } else { Ordering::Less }, Some(a) => match self.next(&mut y)? { None => break Ordering::Greater, Some(b) => { let (a, b) = (self.strip(a), self.strip(b)); let o = self.cmp(&a, &b)?; if o.is_ne() { break o; } } } } };
                match b { "iter_cmp" => ord(o), "iter_partial_cmp" => some(ord(o)), "iter_lt" => V::Bool(o.is_lt()), "iter_le" => V::Bool(o.is_le()), "iter_gt" => V::Bool(o.is_gt()), _ => V::Bool(o.is_ge()) }
            }
            "max" | "min" => { let (x, y) = (self.strip(a[0].clone()), self.strip(a[1].clone())); let o = self.cmp(&x, &y)?; if (b == "max") == o.is_gt() { x } else { y } }
            "now" => V::F(crate::t0().elapsed().as_secs_f64()),
            "exit" => { let c = if let V::Int(c, _) = a[0] { c as i32 } else { 0 }; return Err(Box::new(Ctl::Exit(c))); }
            "repeat_with" => it(It::RepeatWith(a.remove(0))), "from_fn" => it(It::FromFn(a.remove(0))), "repeat" => it(It::Repeat(a.remove(0))),
            "repeat_n" => { let V::Int(n, _) = self.d(a.remove(1)) else { return un("repeat_n") }; let mut l = VecDeque::new(); for _ in 0..n { l.push_back(self.cloned(&a[0])?); } it(It::Own(l)) }
            "successors" => { let f = a.pop().unwrap(); let V::D(d) = self.d(a.remove(0)) else { return un("successors") }; let x = d.f.borrow().first().filter(|_| d.var.get() == 1).cloned(); it(It::After(x, f)) }
            "from_digit" => { let (V::Int(x, _), V::Int(r, _)) = (self.d(a[0].clone()), self.d(a[1].clone())) else { return un("from_digit") }; opt(char::from_digit(x as u32, r as u32).map(V::Char)) }
            "from_u32" => { let V::Int(x, _) = self.d(a[0].clone()) else { return un("from_u32") }; opt(char::from_u32(x as u32).map(V::Char)) }
            _ => return un(b),
        })
    }
}

include!("iter.rs");
include!("methods.rs");
include!("fmt.rs");
