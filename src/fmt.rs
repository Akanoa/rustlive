use std::fmt::{self, Write as _};
use syn::Type;
/// Not a value but what one looks like, for a type with its own `Debug`.
const TEXT: u32 = u32::MAX;
pub struct Dbg<'a>(pub &'a V, pub &'a Prog);
impl fmt::Debug for Dbg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = self.1;
        if let V::D(d) = self.0 { if d.tid == TEXT { return f.write_str(&str_of(&d.f.borrow()[0]).unwrap()); } }
        match self.0 {
            V::Unit => f.write_str("()"),
            V::Bool(b) => fmt::Debug::fmt(b, f), V::Char(c) => fmt::Debug::fmt(c, f), V::F(x) => fmt::Debug::fmt(x, f), V::F32(x) => fmt::Debug::fmt(x, f),
            V::Int(x, t) => if t.big() { fmt::Debug::fmt(&(*x as u64), f) } else { fmt::Debug::fmt(x, f) }, V::W(x) => match **x { crate::wide::Wide::I(x) => fmt::Debug::fmt(&x, f), crate::wide::Wide::U(x) => fmt::Debug::fmt(&x, f) },
            V::Str(s) => fmt::Debug::fmt(&**s, f), V::S(s) => fmt::Debug::fmt(s.borrow().as_str(), f),
            // Not while the list is held: compiled code prints what is in there, and everything that waits is written back before.
            V::A(a) => { let l = a.v.borrow().clone(); f.debug_list().entries(l.iter().map(|v| Dbg(v, p))).finish() }
            V::M(m) if m.set => { let l: Vec<V> = m.m.borrow().keys().map(|k| k.0.clone()).collect(); f.debug_set().entries(l.iter().map(|k| Dbg(k, p))).finish() }
            V::M(m) => { let l: Vec<(V, V)> = m.m.borrow().iter().map(|(k, v)| (k.0.clone(), v.clone())).collect(); f.debug_map().entries(l.iter().map(|(k, v)| (Dbg(k, p), Dbg(v, p)))).finish() }
            V::D(d) => {
                let t = &p.types[d.tid as usize];
                let fs = d.f.borrow().clone();
                if d.tid == TUPLE { let mut b = f.debug_tuple(""); for v in fs.iter() { b.field(&Dbg(v, p)); } return b.finish(); }
                let var = &t.variants[d.var.get() as usize];
                if fs.is_empty() { return f.write_str(&var.name); }
                if var.tuple { let mut b = f.debug_tuple(&var.name); for v in fs.iter() { b.field(&Dbg(v, p)); } b.finish() } else { let mut b = f.debug_struct(&var.name); for (n, v) in var.fields.iter().zip(fs.iter()) { b.field(n, &Dbg(v, p)); } b.finish() }
            }
            V::Range(r) => { if !matches!(r.0, V::Unit) { Dbg(&r.0, p).fmt(f)?; } f.write_str(if r.2 { "..=" } else { ".." })?; if !matches!(r.1, V::Unit) { Dbg(&r.1, p).fmt(f)?; } Ok(()) }
            V::Ext(x) => match x.shown(true) { Some(s) => fmt::Display::fmt(&s, f), None => { crate::value::unseen(); write!(f, "<{}>", x.vt.rust()) } },
            _ => { crate::value::unseen(); f.write_str("<value>") }
        }
    }
}
/// The same for something that is printed by compiled code. A format string is made when that is compiled, so
/// here is one for every way. The only thing that has to come later is what to fill up with.
fn asked(x: &dyn fmt::Display, s: &Spec, w: Option<usize>, p: Option<usize>, out: &mut String) {
    const FILL: char = '\u{10FFFE}';
    let mut t = String::new();
    macro_rules! one { ($($a:tt)*) => { match (w, p) { (Some(w), Some(p)) => write!(t, concat!("{x:", $($a)*, "w$.p$}"), x = x, w = w, p = p), (Some(w), None) => write!(t, concat!("{x:", $($a)*, "w$}"), x = x, w = w), (None, Some(p)) => write!(t, concat!("{x:", $($a)*, ".p$}"), x = x, p = p), (None, None) => write!(t, concat!("{x:", $($a)*, "}"), x = x) } } }
    macro_rules! two { ($a:literal) => { match (s.plus, s.alt, s.zero) { (false, false, false) => one!($a, ""), (false, true, false) => one!($a, "#"), (true, false, false) => one!($a, "+"), (true, true, false) => one!($a, "+#"), (false, false, true) => one!($a, "0"), (false, true, true) => one!($a, "#0"), (true, false, true) => one!($a, "+0"), (true, true, true) => one!($a, "+#0") } } }
    let _ = match s.align { '<' => two!("\u{10FFFE}<"), '>' => two!("\u{10FFFE}>"), '^' => two!("\u{10FFFE}^"), _ => two!("") };
    if t.contains(FILL) { out.extend(t.chars().map(|c| if c == FILL { s.fill } else { c })); } else { out.push_str(&t); }
}
/// A value for `{}`, `{:?}`, `{:x}` and so on, in the way that the formatter was asked for.
struct As<'a>(&'a V, bool, char, &'a Prog);
/// `!(1 << 40)`, and nothing said yet how many bits that has.
fn unclear(v: &V) -> bool { matches!(v, V::Int(x, crate::value::T::Lit) if *x < i32::MIN as i64) }
impl As<'_> {
    fn can(v: &V, debug: bool, kind: char) -> bool {
        if unclear(v) { return false; }
        match kind { _ if debug => kind == ' ', ' ' => matches!(v, V::Str(_) | V::S(_) | V::Char(_) | V::Bool(_) | V::Int(..) | V::W(_) | V::F(_) | V::F32(_)), 'e' | 'E' => matches!(v, V::Int(..) | V::W(_) | V::F(_) | V::F32(_)), 'x' | 'X' | 'b' | 'o' => matches!(v, V::Int(..) | V::W(_)), _ => false }
    }
}
impl fmt::Display for As<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.1 { return fmt::Debug::fmt(&Dbg(self.0, self.3), f); }
        macro_rules! way { ($x:expr) => { match self.2 { 'x' => fmt::LowerHex::fmt($x, f), 'X' => fmt::UpperHex::fmt($x, f), 'b' => fmt::Binary::fmt($x, f), 'o' => fmt::Octal::fmt($x, f), 'e' => fmt::LowerExp::fmt($x, f), 'E' => fmt::UpperExp::fmt($x, f), _ => fmt::Display::fmt($x, f) } } }
        macro_rules! real { ($x:expr) => { match self.2 { 'e' => fmt::LowerExp::fmt($x, f), 'E' => fmt::UpperExp::fmt($x, f), _ => fmt::Display::fmt($x, f) } } }
        match self.0 {
            V::Str(s) => fmt::Display::fmt(&**s, f), V::S(s) => fmt::Display::fmt(s.borrow().as_str(), f), V::Char(c) => fmt::Display::fmt(c, f), V::Bool(b) => fmt::Display::fmt(b, f), V::F(x) => real!(x), V::F32(x) => real!(x),
            // A negative number shows the bits that its type has.
            V::Int(x, t) => match (t.big(), t.bits()) { (true, _) => way!(&(*x as u64)), (_, 8) if *x < 0 => way!(&(*x as i8)), (_, 16) if *x < 0 => way!(&(*x as i16)), (_, 32) if *x < 0 => way!(&(*x as i32)), _ => way!(x) },
            V::W(x) => match **x { crate::wide::Wide::I(x) => way!(&x), crate::wide::Wide::U(x) => way!(&x) },
            _ => Err(fmt::Error),
        }
    }
}
type Pen = fmt::Formatter<'static>;
/// The formatter that somebody was handed: always the real one, which knows how it was asked for.
#[allow(clippy::mut_from_ref)]
pub fn pen(v: &V) -> Option<&mut Pen> { if let V::Ext(x) = v { x.find::<Pen>().map(|p| { crate::again::did(); unsafe { &mut *p } }) } else { None } }
/// For as long as the call that it is made for.
fn lent(f: &mut fmt::Formatter<'_>) -> V { lending(None, || Ext::lend(f as *mut fmt::Formatter<'_> as *const (), <Pen as crate::rt::Known>::VT, false)) }
/// What a `fmt` gave.
pub fn told(v: &V) -> fmt::Result { if matches!(v, V::D(d) if d.tid == RESULT && d.var.get() == 1) { Err(fmt::Error) } else { Ok(()) } }
pub fn tell(r: fmt::Result) -> V { match r { Ok(()) => ok(V::Unit), Err(e) => err(Ext::own(e, <fmt::Error as crate::rt::Known>::VT)) } }
/// A value that prints itself with a function that the interpreter runs.
struct Own<'a>(RefCell<&'a mut In>, &'a V, bool, RefCell<Option<Box<Ctl>>>);
impl fmt::Display for Own<'_> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { match self.0.borrow_mut().print(self.1, f, self.2) { Ok(r) => r, Err(e) => { *self.3.borrow_mut() = Some(e); Err(fmt::Error) } } } }
/// The methods of a `Formatter` that need no wrapper.
pub fn pens(name: &str) -> bool { matches!(name, "write_str" | "write_char" | "pad" | "alternate" | "width" | "precision" | "fill" | "sign_plus" | "sign_minus" | "sign_aware_zero_pad") }
impl In {
    pub fn pen(&mut self, f: &mut Pen, name: &str, a: &[V]) -> R {
        let size = |n: Option<usize>| opt(n.map(|n| us(n)));
        Ok(match name {
            "write_str" => { let s = self.txt_in(a[0].clone())?; tell(f.write_str(&s)) }
            "pad" => { let s = self.txt_in(a[0].clone())?; tell(f.pad(&s)) }
            "write_char" => { let V::Char(c) = self.d(a[0].clone()) else { return un("write_char") }; tell(f.write_char(c)) }
            "alternate" => V::Bool(f.alternate()), "sign_plus" => V::Bool(f.sign_plus()), "sign_minus" => V::Bool(f.sign_minus()), "sign_aware_zero_pad" => V::Bool(f.sign_aware_zero_pad()),
            "width" => size(f.width()), "precision" => size(f.precision()), "fill" => V::Char(f.fill()),
            _ => return un(format!("`Formatter::{name}`")),
        })
    }
    /// The function of ours that prints this.
    fn printer(&self, v: &V, debug: bool) -> R<Option<u32>> {
        let V::D(d) = v else { return Ok(None) };
        if d.tid <= ERROR || debug && !self.p.way(d.tid, crate::prog::DEBUG) { return Ok(None); }
        let (n, how) = (&self.p.types[d.tid as usize].key, if debug { "Debug" } else { "Display" }); let k = format!("{n}::fmt@{how}");
        if self.p.multi.contains_key(&k) { return match self.meant(n, &k[n.len() + 2..], v) { Some(f) => Ok(Some(f)), None => un(format!("{how} for {n}, which has several")) }; }
        match self.p.fnames.get(&k) { Some(&f) => Ok(Some(f)), None => un(format!("{how} for {n}")) }
    }
    /// There is one for `Alias<Path>` and another for `Alias<Recipe>`: what is in this value tells which.
    fn meant(&self, ty: &str, name: &str, v: &V) -> Option<u32> {
        let (mut sure, mut open) = (vec![], vec![]);
        for i in self.p.every(ty, name) {
            let f = &self.p.fns[i as usize]; let x = f.imp.as_ref()?; let any: Vec<String> = x.2.type_params().map(|p| p.ident.to_string()).collect();
            match self.looks(&f.module, &x.0, &any, v) { Some(true) => sure.push(i), None => open.push(i), Some(false) => {} }
        }
        match (&sure[..], &open[..]) { ([i], []) | ([], [i]) => Some(*i), _ => None }
    }
    /// Is it a value of this type, written like that in `m`? `None` if we cannot tell, as with the `T` of an empty list. `any` are the types that can be everything.
    fn looks(&self, m: &str, t: &Type, any: &[String], v: &V) -> Option<bool> {
        use crate::prog::{generic, idents, ty_name};
        let t = self.p.unfold(m, t); let n = ty_name(&t); let v = self.strip(v.clone());
        let part = |i: usize, v: Option<&V>| -> Option<bool> { self.looks(m, generic(&t, i)?, any, v?) };
        match &t { Type::Reference(r) => return self.looks(m, &r.elem, any, &v), Type::Paren(p) => return self.looks(m, &p.elem, any, &v), Type::Group(p) => return self.looks(m, &p.elem, any, &v), Type::Path(p) if p.qself.is_none() => {} Type::Slice(_) | Type::Array(_) | Type::Tuple(_) => {} _ => return None }
        if any.contains(&n) { return None; }
        if let V::Ext(x) = &v {
            // The names say it, whatever it is kept in.
            fn bare(t: &Type) -> &Type { match t { Type::Reference(r) => bare(&r.elem), Type::Paren(p) => bare(&p.elem), Type::Group(p) => bare(&p.elem), t if matches!(ty_name(t).as_str(), "Box" | "Rc" | "Arc") => generic(t, 0).map_or(t, bare), t => t } }
            let of = crate::sure::parse(x.vt.rust())?; let (a, b) = (bare(&t), bare(&of));
            let Type::Path(l) = b else { return None }; let of = l.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
            return match (self.p.said(a).or_else(|| self.p.type_of(m, a)), self.p.ty_id(&self.p.ours(&of))) { (Some(a), Some(b)) if a != b => Some(false), (Some(_), Some(_)) | (None, None) if !crate::prog::alike(a, b, any) => Some(false), (Some(_), Some(_)) | (None, None) => (generic(a, 0).is_none() && generic(b, 0).is_none()).then_some(true), _ => Some(false) };
        }
        if matches!(n.as_str(), "Box" | "Rc" | "Arc" | "Cow") { return part(0, Some(&v)); }
        let id = self.p.said(&t).or_else(|| self.p.type_of(m, &t)); let ours = id.map_or(false, |i| i > ERROR); let number = crate::value::T::parse(&n);
        // A type of others may look like anything in here.
        let known = ours || crate::value::int(&n) || matches!(t, Type::Slice(_) | Type::Array(_) | Type::Tuple(_)) || matches!(n.as_str(), "f64" | "f32" | "bool" | "char" | "str" | "String" | "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "Option" | "Result" | "Ordering");
        if !known { return None; }
        match &v {
            V::Int(_, crate::value::T::Lit) => if number.is_some() { None } else { Some(false) }, V::Int(_, k) => Some(number == Some(*k)), V::W(x) => Some(x.name() == n),
            V::F(_) => if n == "f32" { None } else { Some(n == "f64") }, V::F32(_) => Some(n == "f32"), V::Bool(_) => Some(n == "bool"), V::Char(_) => Some(n == "char"), V::Str(_) | V::S(_) => Some(n == "str" || n == "String"),
            V::A(a) => match &t { Type::Slice(s) => self.looks(m, &s.elem, any, a.v.borrow().first()?), Type::Array(s) => self.looks(m, &s.elem, any, a.v.borrow().first()?), _ if n == "Vec" || n == "VecDeque" => part(0, a.v.borrow().first()), _ => Some(false) },
            V::M(l) if l.set == n.ends_with("Set") && (n.ends_with("Set") || n.ends_with("Map")) => { let l = l.m.borrow(); let (k, v) = l.iter().next()?; match part(0, Some(&k.0)) { Some(true) if n.ends_with("Map") => part(1, Some(v)), r => r } }
            V::M(_) => Some(false),
            V::D(d) if d.tid == TUPLE => { let Type::Tuple(l) = &t else { return Some(false) }; let f = d.f.borrow(); if l.elems.len() != f.len() { return Some(false); } let r: Vec<_> = l.elems.iter().zip(f.iter()).map(|(t, v)| self.looks(m, t, any, v)).collect(); if r.contains(&Some(false)) { Some(false) } else { r.iter().all(|r| r.is_some()).then_some(true) } }
            V::D(d) if d.tid == ERROR => None,
            V::D(d) if Some(d.tid) != id => Some(false),
            V::D(d) if d.tid == crate::value::OPTION => part(0, d.f.borrow().first()), V::D(d) if d.tid == RESULT => part(d.var.get() as usize, d.f.borrow().first()).filter(|r| !r), V::D(d) if d.tid < ERROR => Some(true),
            V::D(d) => {
                let ty = &self.p.types[d.tid as usize]; let g = match ty.src.as_ref()? { syn::Item::Struct(s) => &s.generics, syn::Item::Enum(s) => &s.generics, _ => return None };
                // With its defaults, and with names that mean the same in the module of that type.
                let with: std::collections::HashMap<String, Type> = g.type_params().enumerate().filter_map(|(i, p)| Some((p.ident.to_string(), generic(&t, i).map(|t| self.p.full_names(m, t)).or_else(|| p.default.as_ref().map(|t| self.p.full_names(&ty.module, t)))?))).collect();
                let put = with.iter().map(|(k, t)| (k.clone(), quote::ToTokens::to_token_stream(t))).collect(); let mut told = std::collections::HashSet::new();
                for (f, v) in ty.variants.get(d.var.get() as usize)?.ftypes.iter().zip(d.f.borrow().iter()) {
                    let has: Vec<String> = idents(quote::quote!(#f)).into_iter().filter(|i| with.contains_key(i)).collect(); if has.is_empty() { continue; }
                    match self.looks(&ty.module, &crate::prog::subst(f, &put), any, v) { Some(true) => told.extend(has), Some(false) => return Some(false), None => {} }
                }
                g.params.iter().all(|p| match p { syn::GenericParam::Lifetime(_) => true, syn::GenericParam::Type(p) => told.contains(&p.ident.to_string()), _ => false }).then_some(true)
            }
            _ => None,
        }
    }
    /// In the way that `f` was asked for.
    pub fn print(&mut self, v: &V, f: &mut fmt::Formatter<'_>, debug: bool) -> R<fmt::Result> {
        let v = self.strip(v.clone());
        if let Some(k) = self.printer(&v, debug)? { let r = self.call(k, vec![v, lent(f)])?; return Ok(told(&r)); }
        if let V::Ext(x) = &v { return match x.shown(debug) { Some(x) => Ok(fmt::Display::fmt(&x, f)), None => { let o = self.d(v.clone()); if let V::Ext(x) = &o { return un(format!("{} for {}", if debug { "Debug" } else { "Display" }, x.vt.rust())); } self.print(&o, f, debug) } }; }
        if debug { let v = self.dressed(&v, f.alternate())?.unwrap_or(v); return Ok(fmt::Debug::fmt(&Dbg(&v, &self.p), f)); }
        Ok(match &v {
            V::Str(s) => fmt::Display::fmt(&**s, f), V::S(s) => fmt::Display::fmt(s.borrow().as_str(), f), V::Char(c) => fmt::Display::fmt(c, f), V::Bool(b) => fmt::Display::fmt(b, f), V::F(x) => fmt::Display::fmt(x, f), V::F32(x) => fmt::Display::fmt(x, f),
            V::Int(x, t) => if t.big() { fmt::Display::fmt(&(*x as u64), f) } else { fmt::Display::fmt(x, f) }, V::W(x) => fmt::Display::fmt(&**x, f),
            v => { let mut s = String::new(); self.show(v, &mut s)?; f.write_str(&s) }
        })
    }
    /// One that has a function of ours for it.
    fn with_own(&mut self, v: &V, debug: bool, g: impl FnOnce(&dyn fmt::Display)) -> R<()> {
        let o = Own(RefCell::new(self), v, debug, RefCell::new(None)); let ended = std::cell::Cell::new(false);
        struct Seen<'a>(&'a dyn fmt::Display, &'a std::cell::Cell<bool>); impl fmt::Display for Seen<'_> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { let r = self.0.fmt(f); self.1.set(r.is_err()); r } }
        g(&Seen(&o, &ended));
        match o.3.into_inner() { Some(e) => Err(e), None if ended.get() => un("a `fmt` that returned an error"), None => Ok(()) }
    }
    pub fn show(&mut self, v: &V, out: &mut String) -> R<()> {
        if unclear(v) { return un("printing a number, and nothing says how many bits it has"); }
        match v {
            V::Str(s) => out.push_str(s), V::S(s) => out.push_str(&s.borrow()), V::Char(c) => out.push(*c),
            V::Int(x, t) => { let _ = if t.big() { write!(out, "{}", *x as u64) } else { write!(out, "{x}") }; } V::W(x) => { let _ = write!(out, "{x}"); } V::F(x) => { let _ = write!(out, "{x}"); } V::F32(x) => { let _ = write!(out, "{x}"); } V::Bool(b) => { let _ = write!(out, "{b}"); }
            V::Ext(x) => { if !x.show(false, out) { return un(format!("Display for {}", x.vt.rust())); } }
            V::D(d) if d.tid == ERROR => { let x = d.f.borrow()[0].clone(); return self.show(&x, out); }
            V::It(i) => { let mut c = i.borrow().dup(); while let Some(x) = self.next(&mut c)? { self.show(&x, out)?; } }
            V::D(d) => {
                if self.printer(v, false)?.is_none() { return un(format!("Display for {}", self.p.types[d.tid as usize].key)); }
                return self.with_own(v, false, |x| { let _ = write!(out, "{x}"); });
            }
            _ => return un("Display for this value"),
        }
        Ok(())
    }
    /// `{:?}`, in the way of `f`.
    pub fn debug(&mut self, v: &V, alt: bool, f: impl Fn(&Dbg) -> String) -> R<String> { let v = self.dressed(v, alt)?.unwrap_or_else(|| v.clone()); Ok(f(&Dbg(&v, &self.p))) }
    fn dressed_all(&mut self, l: Vec<V>, alt: bool) -> R<Option<Vec<V>>> { let mut out = vec![]; let mut any = false; for x in &l { let n = self.dressed(x, alt)?; any |= n.is_some(); out.push(n.unwrap_or_else(|| x.clone())); } Ok(if any { Some(out) } else { None }) }
    /// The same with texts for whatever has a `Debug` of its own, if there is any in it.
    fn dressed(&mut self, v: &V, alt: bool) -> R<Option<V>> {
        Ok(match v {
            V::D(d) if d.tid == ERROR => None,
            V::D(d) if self.p.way(d.tid, crate::prog::DEBUG) => {
                let mut t = String::new(); self.printer(v, true)?;
                self.with_own(v, true, |x| { let _ = if alt { write!(t, "{x:#}") } else { write!(t, "{x}") }; })?;
                Some(data(TEXT, 0, vec![string(t)]))
            }
            V::D(d) => { let l = d.f.borrow().clone(); self.dressed_all(l, alt)?.map(|l| data(d.tid, d.var.get(), l)) }
            V::A(a) => { let l = a.v.borrow().clone(); if matches!(l.first(), Some(V::D(_) | V::A(_) | V::M(_) | V::Ext(_))) { self.dressed_all(l, alt)?.map(arr) } else { None } }
            V::M(m) => {
                let l: Vec<V> = m.m.borrow().keys().map(|k| k.0.clone()).collect();
                if self.dressed_all(l, alt)?.is_some() { return un("Debug for a map with keys that have their own"); }
                let l: Vec<V> = m.m.borrow().values().cloned().collect();
                self.dressed_all(l, alt)?.map(|l| map(m.m.borrow().keys().map(|k| K(k.0.clone())).zip(l).collect(), m.set))
            }
            _ => None,
        })
    }
    fn cnt(&self, c: Option<Cnt>, a: &[V]) -> Option<usize> { match c? { Cnt::N(n) => Some(n), Cnt::Arg(i) => if let V::Int(n, _) = self.d(a[i].clone()) { Some(n as usize) } else { None } } }
    fn fmt(&mut self, specs: &[Spec], a: &[V], out: &mut String) -> R<()> {
        for s in specs {
            out.push_str(&s.lit);
            let Some(i) = s.arg else { continue };
            let Some(v) = a.get(i) else { return un("format argument") };
            let v = self.strip(v.clone());
            let v = if let V::Ext(x) = &v { if x.opens() && (s.debug && (s.alt || x.vt.debug.is_none()) || x.vt.id == std::any::TypeId::of::<String>()) { self.d(v) } else { v } } else { v };
            let (w, p) = (self.cnt(s.width, a), self.cnt(s.prec, a));
            if w.is_none() && p.is_none() && !s.debug && !s.plus && !s.alt && s.kind == ' ' { self.show(&v, out)?; continue; }
            // Compiled code prints it, and it is up to that what a width means.
            if let V::Ext(x) = &v { if x.vt.id != std::any::TypeId::of::<String>() { if let Some(x) = x.shown(s.debug) {
                if s.kind != ' ' { return un(format!("{{:{}}} of a type that only compiled code knows", s.kind)); }
                asked(&x, s, w, p, out); continue;
            } } }
            if s.kind == ' ' && self.printer(&v, s.debug)?.is_some() { self.with_own(&v, s.debug, |x| asked(x, s, w, p, out))?; continue; }
            // Everything else prints itself with the formatter it gets, so `{:>5?}` means the same as in Rust.
            let v = if s.debug { self.dressed(&v, s.alt)?.unwrap_or(v) } else { v };
            if !As::can(&v, s.debug, s.kind) { return un(format!("{{:{}}} of this value", s.kind)); }
            asked(&As(&v, s.debug, s.kind, &self.p), s, w, p, out);
        }
        Ok(())
    }
}
