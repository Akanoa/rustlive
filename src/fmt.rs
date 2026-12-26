use std::fmt::{self, Write as _};
/// Not a value but what one looks like, for a type with its own `Debug`.
const TEXT: u32 = u32::MAX;
pub struct Dbg<'a>(pub &'a V, pub &'a Prog);
impl fmt::Debug for Dbg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = self.1;
        if let V::D(d) = self.0 { if d.tid == TEXT { return f.write_str(&str_of(&d.f.borrow()[0]).unwrap()); } }
        match self.0 {
            V::Unit => f.write_str("()"),
            V::Bool(b) => fmt::Debug::fmt(b, f), V::Char(c) => fmt::Debug::fmt(c, f), V::F(x) => fmt::Debug::fmt(x, f),
            V::Int(x, t) => if t.big() { fmt::Debug::fmt(&(*x as u64), f) } else { fmt::Debug::fmt(x, f) },
            V::Str(s) => fmt::Debug::fmt(&**s, f), V::S(s) => fmt::Debug::fmt(s.borrow().as_str(), f),
            V::A(a) => f.debug_list().entries(a.v.borrow().iter().map(|v| Dbg(v, p))).finish(),
            V::M(m) if m.set => f.debug_set().entries(m.m.borrow().keys().map(|k| Dbg(&k.0, p))).finish(),
            V::M(m) => f.debug_map().entries(m.m.borrow().iter().map(|(k, v)| (Dbg(&k.0, p), Dbg(v, p)))).finish(),
            V::D(d) => {
                let t = &p.types[d.tid as usize];
                let fs = d.f.borrow();
                if d.tid == TUPLE { let mut b = f.debug_tuple(""); for v in fs.iter() { b.field(&Dbg(v, p)); } return b.finish(); }
                let var = &t.variants[d.var.get() as usize];
                if fs.is_empty() { return f.write_str(&var.name); }
                if var.tuple { let mut b = f.debug_tuple(&var.name); for v in fs.iter() { b.field(&Dbg(v, p)); } b.finish() } else { let mut b = f.debug_struct(&var.name); for (n, v) in var.fields.iter().zip(fs.iter()) { b.field(n, &Dbg(v, p)); } b.finish() }
            }
            V::Range(r) => { if !matches!(r.0, V::Unit) { Dbg(&r.0, p).fmt(f)?; } f.write_str(if r.2 { "..=" } else { ".." })?; if !matches!(r.1, V::Unit) { Dbg(&r.1, p).fmt(f)?; } Ok(()) }
            V::Ext(x) => match x.shown(true) { Some(s) => fmt::Display::fmt(&s, f), None => write!(f, "<{}>", x.vt.rust()) },
            _ => f.write_str("<value>"),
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
impl In {
    pub fn show(&mut self, v: &V, out: &mut String) -> R<()> {
        match v {
            V::Str(s) => out.push_str(s), V::S(s) => out.push_str(&s.borrow()), V::Char(c) => out.push(*c),
            V::Int(x, t) => { let _ = if t.big() { write!(out, "{}", *x as u64) } else { write!(out, "{x}") }; } V::F(x) => { let _ = write!(out, "{x}"); } V::Bool(b) => { let _ = write!(out, "{b}"); }
            V::Ext(x) => { if !x.show(false, out) { return un(format!("Display for {}", x.vt.rust())); } }
            V::D(d) if d.tid == ERROR => { let x = d.f.borrow()[0].clone(); return self.show(&x, out); }
            V::It(i) => { let mut c = i.borrow().dup(); while let Some(x) = self.next(&mut c)? { self.show(&x, out)?; } }
            V::D(d) => {
                let n = self.p.types[d.tid as usize].key.clone();
                // One for `Alias<A>` and one for `Alias<B>`: we cannot tell which this is.
                if self.p.multi.contains_key(&format!("{n}::fmt@Display")) { return un(format!("Display for {n}, which has several")); }
                let Some(&f) = self.p.fnames.get(&format!("{n}::fmt@Display")) else { return un(format!("Display for {n}")) };
                let b = Rc::new(RefCell::new(std::mem::take(out)));
                let r = self.call(f, vec![v.clone(), V::S(b.clone())]);
                *out = std::mem::take(&mut *b.borrow_mut());
                r?;
            }
            _ => return un("Display for this value"),
        }
        Ok(())
    }
    /// `{:?}`, in the way of `f`.
    pub fn debug(&mut self, v: &V, f: impl Fn(&Dbg) -> String) -> R<String> { let v = self.dressed(v)?.unwrap_or_else(|| v.clone()); Ok(f(&Dbg(&v, &self.p))) }
    fn dressed_all(&mut self, l: Vec<V>) -> R<Option<Vec<V>>> { let mut out = vec![]; let mut any = false; for x in &l { let n = self.dressed(x)?; any |= n.is_some(); out.push(n.unwrap_or_else(|| x.clone())); } Ok(if any { Some(out) } else { None }) }
    /// The same with texts for whatever has a `Debug` of its own, if there is any in it.
    fn dressed(&mut self, v: &V) -> R<Option<V>> {
        Ok(match v {
            V::D(d) if d.tid == ERROR => None,
            V::D(d) if self.p.way(d.tid, crate::prog::DEBUG) => {
                let n = &self.p.types[d.tid as usize].key;
                let Some(&f) = self.p.fnames.get(&format!("{n}::fmt@Debug")).filter(|_| !self.p.multi.contains_key(&format!("{n}::fmt@Debug"))) else { return un(format!("Debug for {n}, which has its own")) };
                let b = Rc::new(RefCell::new(String::new())); self.call(f, vec![v.clone(), V::S(b.clone())])?;
                let t = b.borrow().clone(); Some(data(TEXT, 0, vec![string(t)]))
            }
            V::D(d) => { let l = d.f.borrow().clone(); self.dressed_all(l)?.map(|l| data(d.tid, d.var.get(), l)) }
            V::A(a) => { let l = a.v.borrow().clone(); if matches!(l.first(), Some(V::D(_) | V::A(_) | V::M(_) | V::Ext(_))) { self.dressed_all(l)?.map(arr) } else { None } }
            V::M(m) => {
                let l: Vec<V> = m.m.borrow().keys().map(|k| k.0.clone()).collect();
                if self.dressed_all(l)?.is_some() { return un("Debug for a map with keys that have their own"); }
                let l: Vec<V> = m.m.borrow().values().cloned().collect();
                self.dressed_all(l)?.map(|l| map(m.m.borrow().keys().map(|k| K(k.0.clone())).zip(l).collect(), m.set))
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
            let num = matches!(v, V::Int(..) | V::F(_));
            let mut t = String::new();
            if s.debug {
                t = self.debug(&v, |d| match (s.alt, p) { (true, None) => format!("{d:#?}"), (true, Some(p)) => format!("{d:#.p$?}"), (_, None) => format!("{d:?}"), (_, Some(p)) => format!("{d:.p$?}") })?;
            } else { match (&v, s.kind) {
                (V::Int(x, k), 'x' | 'X' | 'b' | 'o') => { let u = *x as u64 & if k.bits() == 64 { u64::MAX } else { (1 << k.bits()) - 1 }; let _ = match (s.kind, s.alt) { ('x', false) => write!(t, "{u:x}"), ('x', _) => write!(t, "{u:#x}"), ('X', false) => write!(t, "{u:X}"), ('X', _) => write!(t, "{u:#X}"), ('b', false) => write!(t, "{u:b}"), ('b', _) => write!(t, "{u:#b}"), (_, false) => write!(t, "{u:o}"), _ => write!(t, "{u:#o}") }; }
                (V::F(x), _) => { let _ = match p { Some(p) => write!(t, "{x:.p$}"), None => write!(t, "{x}") }; }
                (_, _) => { self.show(&v, &mut t)?; if let (Some(p), false) = (p, num) { t = t.chars().take(p).collect(); } }
            } }
            if s.plus && num && !t.starts_with('-') { t.insert(0, '+'); }
            let n = t.chars().count();
            match w {
                Some(w) if n < w && !matches!(&v, V::D(_)) && !matches!(&v, V::Ext(x) if !x.vt.key.is_empty()) => {
                    let pad = w - n;
                    if s.zero && num { let k = if t.starts_with(['-', '+']) { 1 } else if t.starts_with("0x") || t.starts_with("0b") { 2 } else { 0 }; t.insert_str(k, &"0".repeat(pad)); out.push_str(&t); continue; }
                    let (l, r) = match s.align { '<' => (0, pad), '>' => (pad, 0), '^' => (pad / 2, pad - pad / 2), _ => if num { (pad, 0) } else { (0, pad) } };
                    out.extend(std::iter::repeat(s.fill).take(l)); out.push_str(&t); out.extend(std::iter::repeat(s.fill).take(r));
                }
                _ => out.push_str(&t),
            }
        }
        Ok(())
    }
}
