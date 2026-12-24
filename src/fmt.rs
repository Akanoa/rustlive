use std::fmt::{self, Write as _};
pub struct Dbg<'a>(pub &'a V, pub &'a Prog);
impl fmt::Debug for Dbg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = self.1;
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
            V::Ext(x) => { let mut s = String::new(); if x.show(true, &mut s) { f.write_str(&s) } else { write!(f, "<{}>", x.vt.name) } }
            _ => f.write_str("<value>"),
        }
    }
}
impl In {
    pub fn show(&mut self, v: &V, out: &mut String) -> R<()> {
        match v {
            V::Str(s) => out.push_str(s), V::S(s) => out.push_str(&s.borrow()), V::Char(c) => out.push(*c),
            V::Int(x, t) => { let _ = if t.big() { write!(out, "{}", *x as u64) } else { write!(out, "{x}") }; } V::F(x) => { let _ = write!(out, "{x}"); } V::Bool(b) => { let _ = write!(out, "{b}"); }
            V::Ext(x) => { if !x.show(false, out) { return un(format!("Display for {}", x.vt.name)); } }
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
    fn cnt(&self, c: Option<Cnt>, a: &[V]) -> Option<usize> { match c? { Cnt::N(n) => Some(n), Cnt::Arg(i) => if let V::Int(n, _) = self.d(a[i].clone()) { Some(n as usize) } else { None } } }
    fn fmt(&mut self, specs: &[Spec], a: &[V], out: &mut String) -> R<()> {
        for s in specs {
            out.push_str(&s.lit);
            let Some(i) = s.arg else { continue };
            let Some(v) = a.get(i) else { return un("format argument") };
            let v = self.strip(v.clone());
            let v = if let V::Ext(x) = &v { if x.opens() && (s.debug && (s.alt || x.vt.debug.is_none()) || x.vt.id == std::any::TypeId::of::<String>()) { self.d(v) } else { v } } else { v };
            let (w, p) = (self.cnt(s.width, a), self.cnt(s.prec, a));
            if w.is_none() && p.is_none() && !s.debug && !s.plus && s.kind == ' ' { self.show(&v, out)?; continue; }
            let num = matches!(v, V::Int(..) | V::F(_));
            let mut t = String::new();
            if s.debug {
                let uf = if let V::D(d) = &v { self.p.fnames.get(&format!("{}::fmt@Debug", self.p.types[d.tid as usize].key)).copied() } else { None };
                if let Some(f) = uf { let b = Rc::new(RefCell::new(String::new())); self.call(f, vec![v.clone(), V::S(b.clone())])?; t = b.borrow().clone(); }
                else { let d = Dbg(&v, &self.p); let _ = match (s.alt, p) { (true, None) => write!(t, "{d:#?}"), (true, Some(p)) => write!(t, "{d:#.p$?}"), (_, None) => write!(t, "{d:?}"), (_, Some(p)) => write!(t, "{d:.p$?}") }; }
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
