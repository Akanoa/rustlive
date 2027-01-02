/// Taken out of an `Option` that lives in memory: it needs a place of its own.
/// Only these stay in the list.
fn sift(v: &Rc<Arr>, stay: Vec<bool>, at: Home) { let l = std::mem::take(&mut *v.v.borrow_mut()); let mut out = vec![]; let mut o = Vec::with_capacity(l.len()); for (x, s) in l.into_iter().zip(stay) { if s { o.push(x); } else { out.push(x); } } *v.v.borrow_mut() = o; for x in out { over(x, at); } }
/// What is in it, moved out. It has to look unchanged until that is done.
fn lift(d: &Data, at: Home) -> Vec<V> { let l = d.f.borrow().clone(); l.into_iter().map(|v| leave(v, at)).collect() }
/// What a list or an `Option` is a part of, if it is in compiled memory.
type Home = Option<crate::value::Home>;
/// Methods of the standard library that take `&mut self`, for what a type can point to.
pub fn changes(name: &str) -> bool {
    name.ends_with("_mut") || name.starts_with("sort") || name.starts_with("get_or_insert") || name.starts_with("make_ascii") || matches!(name, "push" | "push_str" | "push_back" | "push_front" | "pop" | "pop_back" | "pop_front" | "clear" | "insert" | "insert_str" | "remove" | "truncate" | "swap_remove" | "swap" | "extend" | "extend_from_slice" | "extend_from_within" | "append" | "dedup" | "dedup_by" | "dedup_by_key" | "reverse" | "swap_with_slice" | "drain" | "retain" | "resize" | "resize_with" | "reserve" | "shrink_to_fit" | "fill" | "fill_with" | "split_off" | "splice" | "entry" | "remove_entry" | "take" | "replace" | "copy_from_slice" | "clone_from_slice" | "rotate_left" | "rotate_right" | "next" | "next_back" | "write_str" | "write_fmt" | "write_all" | "write" | "flush" | "read_line" | "read_to_end" | "read_to_string")
}
impl In {
    fn method(&mut self, r: V, m: M, name: &Rc<str>, an: &[N], h: Option<&syn::Type>, who: &Who) -> R {
        let r = self.method_in(r, m, name, an, h, who)?;
        // Maps compare their keys without asking us.
        if let Some(what) = odd() { return un(what); }
        Ok(r)
    }
    #[inline(never)]
    fn method_in(&mut self, r: V, m: M, name: &Rc<str>, an: &[N], said: Option<&syn::Type>, who: &Who) -> R {
        let h = crate::sure::out_of(said);
        // `(**list).clone()` is that of the list, not of the `Arc` that it is in.
        // Everything else means the same wherever it is looked at.
        let r = if let (Some(on), V::Ext(_), M::clone | M::to_owned | M::into) = (&who.on, &r, m) { let mut r = r; while let V::Ext(x) = &r { if x.opens() || x.vt.prim || crate::sure::head(x.vt.rust()) == Some(on) { break; } x.sync(); match x.inner() { Some(i) => r = i, None => break } } r } else { r };
        if let (M::len, V::Ext(x), true) = (m, &r, an.is_empty()) { if let Some(n) = crate::list::count(x) { return Ok(us(n)); } }
        // Rustc said which wrapper it is, and only for the `T` at hand.
        // An iterator that we made is no `Peekable<T::IntoIter>`, but it can do all that one can.
        let ours = |r: &V| matches!(r, V::It(_)) && (matches!(m, M::next | M::peek | M::next_if) || crate::lower::has_method("iter_method", name));
        if let Some(w) = who.which.as_ref().filter(|w| w.starts_with('=') && !ours(&self.d(r.clone()))) { let mut a = self.args(an)?; let host = self.host.clone(); return host.method_bound(self, &r, w, &mut a, said).unwrap_or_else(|| un(format!("`{name}` for this type"))); }
        let exact = who.which.as_ref().and_then(|w| w.strip_prefix('~')).map(|w| format!("={w}")).filter(|w| { let h = self.host.clone(); h.bound_for(self, w, &r) });
        // User-defined methods first: inline cache keyed on the receiver's type.
        let me = if r.is_ptr() { self.strip(r.clone()) } else { r.clone() };
        // `me` stays where it is in memory; `r0` is what is in it.
        let r0 = if let V::Ext(_) = &me { self.d(me.clone()) } else { me.clone() };
        // A number is where it is, for a method of ours that changes it.
        let placed = crate::value::placed(&r) && !me.is_obj(); let at = if placed { r.clone() } else { me.clone() };
        let made = ours(&r0);
        if let Some(w) = exact.as_ref().filter(|_| !made) {
            let mut a = self.args(an)?; let host = self.host.clone();
            if let Some(r) = host.method_bound(self, &r, w, &mut a, said) { return r; }
            let (n, tr) = name.split_once('@').map_or((&**name, None), |x| (x.0, Some(x.1)));
            let t = if let V::D(d) = &r0 { self.p.types[d.tid as usize].key.clone() } else { self.type_name(&r0) };
            return match tr.and_then(|tr| self.p.method_of(&t, tr, n)).or_else(|| self.method_with(&t, n, &a)) { Some(f) => { a.insert(0, at); self.call(f, a) } None => host.method(self, if placed { &at } else { &me }, n, &mut a, said).unwrap_or_else(|| un(format!("`{n}` of a type parameter"))) };
        }
        // Several traits have it, and this is the one that is meant.
        let own; let name = if let Some((n, tr)) = name.split_once('@') {
            let t = if let V::D(d) = &r0 { self.p.types[d.tid as usize].key.clone() } else { self.type_name(&r0) };
            if let Some(f) = self.p.method_of(&t, tr, n).or_else(|| if t == "String" { self.p.method_of("str", tr, n) } else { None }) { let mut a = self.args(an)?; a.insert(0, at); return self.call(f, a); }
            own = Rc::from(n); &own
        } else { name };
        // Rustc said it is this one. It may take a few `deref` to get to what it is for.
        if let To::Ours(f) = who.to {
            let e = &self.p.fns[f as usize];
            let there = match (&r0, &e.self_ty) { (V::D(d), Some(t)) if d.tid > ERROR => self.p.types[d.tid as usize].key == *t || self.deref_fn(d.tid).is_none(), _ => true };
            if there {
                if !e.live.get() && e.native.get().is_none() && who.which.is_none() && self.host.knows(name) && e.self_ty.as_ref().map_or(true, |t| self.p.has(t)) { let mut a = self.args(an)?; let host = self.host.clone(); if let Some(r) = host.method(self, if placed { &at } else { &me }, name, &mut a, said) { return r; } a.insert(0, if let V::D(_) = &r0 { me } else { r }); return self.call(f, a); }
                let nb = self.stack.len();
                self.stack.push(if let V::D(_) = &r0 { me } else { r });
                for x in an { let v = self.ev(x)?; self.stack.push(v); }
                self.which = who.which.clone();
                return self.enter(f, nb);
            }
        }
        // `x.name()` with an `x: T`. A `&Own` is an `Own` here, and has a `name` of its own for rustc:
        // only what was compiled for this `T` knows. An iterator that the interpreter has made goes on here.
        if !made && matches!(who.to, To::Bound | To::Here) && self.host.bound(name) {
            let mut a = self.args(an)?; let host = self.host.clone();
            if let Some(r) = host.method_bound(self, &r, name, &mut a, said) { return r; }
            let t = if let V::D(d) = &r0 { self.p.types[d.tid as usize].key.clone() } else { self.type_name(&r0) };
            return match self.method_with(&t, name, &a) { Some(f) => { a.insert(0, at); self.call(f, a) } None => host.method(self, if placed { &at } else { &me }, name, &mut a, said).unwrap_or_else(|| un(format!("`{name}` of a type parameter"))) };
        }
        if let (V::D(d), To::Any | To::Bound | To::Here) = (&r0, who.to) {
            let (k, f) = who.hit.get();
            let f = if k == d.tid { f } else { let f = self.p.method(&self.p.types[d.tid as usize].key, name).unwrap_or(u32::MAX); who.hit.set((d.tid, f)); f };
            if f != u32::MAX {
                let nb = self.stack.len();
                self.stack.push(me);
                for x in an { let v = self.ev(x)?; self.stack.push(v); }
                return self.enter(f, nb);
            }
        }
        if let V::D(d) = &r0 { if let Some(f) = self.deref_fn(d.tid) { let own = match m { M::clone | M::to_owned | M::into | M::eq | M::ne | M::cmp | M::partial_cmp => true, M::to_string => self.p.fnames.contains_key(&format!("{}::fmt@Display", self.p.types[d.tid as usize].key)) || matches!(&me, V::Ext(x) if x.vt.display.is_some()), _ => false }; if !own {
            // What changes it goes through `DerefMut`. What `deref` gives is only to look at.
            let shared = matches!(&me, V::Ext(x) if x.shared);
            let g = if shared { None } else { self.deref_mut_fn(d.tid) };
            let mut t = self.call(match g { Some(g) if changes(name) => g, _ => f }, vec![me.clone()])?;
            if let (Some(g), false) = (g, changes(name)) { let n = self.type_name(&t); if self.p.method(&n, name).map_or(false, |i| matches!(self.p.fns[i as usize].sig.inputs.first(), Some(syn::FnArg::Receiver(r)) if r.reference.is_some() && r.mutability.is_some())) { t = self.call(g, vec![me.clone()])?; } }
            if !matches!(&t, V::D(e) if e.tid == d.tid) { return self.method(t, m, name, an, said, &Who::is(who.to)); }
        } } }
        // `Vec` fast paths, no argument vector.
        if let V::A(v) = &r0 {
            match m { M::len => return Ok(us(v.v.len())), M::push if an.len() == 1 => { let x = self.ev(&an[0])?; let (me, r0) = self.still(me, r0.clone()); if let V::A(v) = &r0 { if v.v.push(&x) { return Ok(V::Unit); } let put = matches!(me, V::Ext(_)) && crate::value::lends(&x); v.v.borrow_mut().push(x); if put { crate::value::put_in(&me); } } return Ok(V::Unit); } _ => {} }
        }
        let mut a = self.args(an)?; let (me, r0) = self.still(me, r0);
        if let (V::D(d), [x], To::Any | To::Bound | To::Here) = (&r0, &a[..], who.to) { let t = &self.p.types[d.tid as usize].key; if self.p.one_of_several(&format!("{t}::{name}")) { if let Some(f) = self.p.method_arg(t, name, &self.type_name(x)) { a.insert(0, me); return self.call(f, a); } } }
        if let ("write_all", [b]) = (&**name, &a[..]) {
            let t = match &r0 { V::D(d) if d.tid > ERROR => self.p.types[d.tid as usize].key.clone(), V::Ext(_) => self.type_name(&r0), _ => String::new() };
            if self.p.tnames.contains_key(&t) && self.p.method(&t, "write_all").is_none() && self.p.method(&t, "write").is_some() { let b = self.d(b.clone()); let l: Option<Vec<u8>> = match &b { V::A(l) => l.v.borrow().iter().map(|x| if let V::Int(n, _) = self.d(x.clone()) { Some(n as u8) } else { None }).collect(), b => crate::rt::str_arg(b).map(|s| s.as_bytes().to_vec()) }; if let Some(l) = l { if let Some(r) = self.write_bytes(&t, me.clone(), &l) { return r; } } }
        }
        if let (V::It(i), M::len) = (&r0, m) { return match Self::left(&i.borrow()) { Some(n) => Ok(us(n)), None => un("how many this iterator gives") }; }
        if let (V::It(i), "next_back" | "nth_back") = (&r0, &**name) { let skip = if let Some(V::Int(n, _)) = a.first().map(|x| self.d(x.clone())) { n } else { 0 }; let mut c = std::mem::replace(&mut *i.borrow_mut(), It::Own(VecDeque::new())); let mut x = self.from_end(&mut c)?; for _ in 0..skip { if x.is_none() { break; } x = self.from_end(&mut c)?; } *i.borrow_mut() = c; return Ok(opt(x)); }
        // `number.parse(text)`, with a trait that has methods for everything that can be called.
        if let V::FnP(_) | V::Clo(_) = &r0 { let h = self.host.clone(); if h.knows(name) { if let Some(v) = h.method(self, &r0, name, &mut a, said) { return v; } } return un(format!("method `{name}` on a function")); }
        if !matches!(r0, V::D(_)) && !self.p.fnames.is_empty() && m == M::Other && matches!(who.to, To::Any | To::Bound | To::Here) {
            let t = self.type_name(&r0);
            // Our methods on a type that is not ours, or that a macro made.
            let foreign = if let V::Ext(_) | V::Range(_) = &me { self.p.tsimple.get(&t).and_then(|l| l.iter().filter(|i| self.p.types[**i as usize].src.is_none()).find_map(|i| self.p.method(&self.p.types[*i as usize].key, name))) } else { None };
            if let Some(f) = foreign.or_else(|| self.p.method(&t, name)).or_else(|| if t == "String" { self.p.method("str", name) } else { None }) {
                // Nobody edited it, and there is compiled code for it: no need to run it ourselves.
                let e = &self.p.fns[f as usize];
                if !e.live.get() && e.native.get().is_none() && self.host.knows(name) { let host = self.host.clone(); if let Some(r) = host.method(self, if placed { &at } else { &me }, name, &mut a, said) { return r; } }
                a.insert(0, if foreign.is_some() { me } else { r }); return self.call(f, a);
            }
        }
        // The name says which trait: `fmt` is `Display`, `fmt Debug` is not.
        if let (true, [f]) = (name.starts_with("fmt"), &a[..]) { if let Some(f) = crate::eval::pen(f) { match &**name { "fmt" | "fmt Debug" => return Ok(crate::eval::tell(self.print(&me, f, &**name != "fmt")?)), n if n.starts_with("fmt ") => return un(format!("`{n}`")), _ => {} } } }
        if crate::eval::pens(name) { if let Some(f) = crate::eval::pen(&me) { return self.pen(f, name, &a); } }
        if &**name == "source" { match &r0 { V::D(d) if d.tid == ERROR => { let c = d.f.borrow()[2].clone(); return Ok(if let V::Unit = c { none() } else { some(c) }); } _ => {} } if let V::Ext(x) = &me { if let Some(v) = x.source() { return Ok(v); } } }
        if &**name == "try_into" {
            let mut from = self.type_name(&r0);
            if from == "str" && !self.p.tryfroms.contains_key("str") { from = "String".into(); }
            let want = h.map(|h| quote::quote!(#h).to_string().replace(' ', ""));
            // The app's own conversion, if it is the one asked for or the only one there is.
            if let Some(l) = self.p.tryfroms.get(&from) { if let Some(f) = l.iter().find(|x| Some(&x.0) == want.as_ref()).or(l.first().filter(|_| l.len() == 1 && want.is_none())).map(|x| x.1) { return self.call(f, vec![me]); } }
        }
        if let (V::Ext(x), "is_terminal") = (&me, &**name) { use std::io::*; macro_rules! t { ($($t:ty)*) => { $(if let Some(p) = x.find::<$t>() { return Ok(V::Bool(unsafe { &*p }.is_terminal())); })* } } t!(Stdin Stdout Stderr); }
        // Wrappers around compiled code come before our own versions.
        let host = self.host.clone();
        // One for another type does not help. These names mean nothing to us, so there
        // is nothing below that could still work.
        let only = m == M::Other && matches!(&me, V::Ext(x) if x.open().is_none()) && !matches!(&**name, "try_into" | "fmt" | "fmt Debug" | "source");
        // The wrappers of that name are for others, and this one we can look into: it stays what it is.
        // Another `Option`, with references to what is in this one.
        if let (M::as_ref | M::as_mut | M::as_deref | M::as_deref_mut, V::D(d)) = (m, &r0) { if d.tid == OPTION || d.tid == RESULT { let f = d.f.borrow().iter().enumerate().map(|(i, x)| if matches!(m, M::as_mut | M::as_deref_mut) && !x.is_obj() && !x.is_ptr() { V::PField(d.clone(), i as u32) } else { x.clone() }).collect(); return Ok(data(d.tid, d.var.get(), f)); } }
        let same = a.is_empty() && (matches!(m, M::as_ref | M::as_mut | M::borrow | M::borrow_mut) || matches!(&**name, "deref" | "deref_mut")) && !matches!(&r0, V::S(_) | V::Str(_)) && match &me { V::Ext(x) => x.open().is_some(), _ => true };
        // `(0..n).rfind(..)`: nobody has that range, and what is left of it is of no use.
        let gone = !placed && matches!(&r0, V::Range(_)) && matches!(m, M::find | M::rfind | M::find_map | M::position | M::rposition | M::any | M::all | M::nth | M::next | M::try_fold | M::try_for_each);
        if !gone && host.knows(name) { for _ in 0..3 { if let Some(v) = host.method(self, if placed { &at } else { &me }, name, &mut a, said) { match v { Err(e) if same && matches!(&*e, Ctl::Unsupported(_)) => if !matches!(m, M::Other) { break } else { return Ok(me) }, v => return v } } if !only || !host.missing(&format!(".{name}() of {}", self.type_name(&me))) { break; } } }
        if let V::Ext(x) = &me { match m {
            // Of a `&[X]`, that is a list and not another reference to this one.
            M::to_owned if x.vt.row.is_some() && x.vt.rust().starts_with('&') => return self.cloned(&r0),
            M::clone | M::to_owned => { if let Some(c) = x.dup().or_else(|| if x.opens() && x.vt.key.is_empty() { Some(self.cloned(&r0)) } else { None }.map(|r| r.ok()).flatten()) { return Ok(c); } return match crate::rt::through(&me) { /* A guard has no `clone`, so that is one of what it guards. */ Some(t) => self.again(t, m, name, a, h, who.to), None => un(format!("cloning {}", x.vt.rust())) }; }
            M::to_string if !matches!(r0, V::S(_)) => { let mut s = String::new(); self.show(&me, &mut s)?; return Ok(string(s)); }
            M::into => { let t = h.map(|h| self.wanted(h)).unwrap_or_default(); if self.p.froms.contains_key(&t) { return self.conv(&t, me); } if t.is_empty() || t == "?" { return Ok(me); } if t == "String" { if let Some(s) = crate::rt::str_arg(&me) { return Ok(string(&*s)); } } }
            M::as_ref | M::as_mut | M::borrow | M::borrow_mut if same => return Ok(me),
            M::as_ref | M::as_mut | M::borrow | M::borrow_mut | M::as_deref | M::as_deref_mut | M::as_slice | M::by_ref if x.opens() => return Ok(me),
            _ => {}
        } }
        // A `Cow<str>` is a text like any other.
        let r0 = if let (V::Ext(x), true) = (&r0, m != M::Other && !changes(name) && !matches!(m, M::clone | M::to_owned | M::into | M::eq | M::ne | M::cmp | M::partial_cmp)) { if x.opens() { r0 } else if let Some(r) = x.span().filter(|_| matches!(m, M::is_empty | M::len | M::contains)) { r } else { crate::rt::str_arg(&r0).map_or(r0, V::Str) } } else { r0 };
        if let V::Ext(x) = &r0 {
            if let Some(o) = self.look(x) {
                let t = self.type_name(&o);
                // Behind an `Arc` or the like, with a `Deref` of its own.
                if let V::D(d) = &o { if self.p.method(&t, name).is_none() && self.deref_fn(d.tid).is_some() && !matches!(m, M::clone | M::to_owned | M::into | M::eq | M::ne | M::cmp | M::partial_cmp | M::to_string) { return self.again(o, m, name, a, h, who.to); } }
                // What `std` has itself wins over a trait of ours: `list.first()`.
                if let Some(f) = self.p.method(&t, name).filter(|_| m == M::Other || matches!(o, V::D(_))) { a.insert(0, r0.clone()); if self.p.fns[f as usize].live.get() || self.p.fns[f as usize].native.get().is_none() { a[0] = o; } return self.call(f, a); }
            }
            match m {
                M::clone | M::to_owned => return x.dup().map_or_else(|| un(format!("cloning {}", x.vt.rust())), Ok),
                M::to_string => { let mut s = String::new(); self.show(&r0, &mut s)?; return Ok(string(s)); }
                M::eq | M::ne | M::cmp | M::partial_cmp | M::into | M::as_ref | M::as_mut | M::borrow | M::borrow_mut | M::by_ref => {}
                _ if x.open().is_some() => {}
                _ => {
                    // A method of what is behind it.
                    if let Some(t) = crate::rt::through(&r0) { return self.again(t, m, name, a, h, who.to); }
                    let (mut b, i) = (a.clone(), self.to_it(me.clone(), false)?);
                    let r = self.finish_iter(i, m, &mut a, h, name);
                    // `headers.len()`: not an iterator, but something that has a `len` of its own.
                    let Err(e) = &r else { return r };
                    if !matches!(&**e, Ctl::Unsupported(s) if s.starts_with("iterating ") || s.starts_with("iterator method ")) { return r; }
                    for _ in 0..3 { if !host.missing(&format!(".{name}() of {}", self.type_name(&me))) { break; } if let Some(v) = host.method(self, &me, name, &mut b, said) { return v; } }
                    return r;
                }
            }
        }
        // Text is also a list of bytes, if that is what it is wanted as.
        if let (M::as_ref | M::into | M::borrow, Some(s), true) = (m, str_of(&r0), h.map_or(false, |h| matches!(crate::prog::norm(h).as_str(), "[u8]" | "Vec<u8>"))) { return Ok(arr(s.bytes().map(|b| V::Int(b as i64, T::U8)).collect())); }
        // `lock().unwrap().entry(..)`: the map itself.
        let r0 = if let V::Ext(x) = &r0 { self.look(x).unwrap_or(r0) } else { r0 };
        match m {
            M::clone | M::to_owned if !matches!(r0, V::Str(_)) => return self.cloned(&r0),
            M::clone => return Ok(r0),
            M::to_owned => return Ok(string(&*str_of(&r0).unwrap())),
            M::to_string => { let mut s = String::new(); self.show(&r0, &mut s)?; return Ok(string(s)); }
            M::into => { let t = h.map(|h| self.wanted(h)).unwrap_or_default(); if self.p.froms.contains_key(&t) || t == "String" || t == "Error" { return self.conv(&t, r0); } if t.is_empty() || t == "?" { return Ok(own_text(r0)); } if let V::D(d) = &r0 { if d.tid > ERROR && t != "Box" && self.type_name(&r0).rsplit("::").next() != t.rsplit("::").next() { return un(format!("turning {} into {t}", self.type_name(&r0))); } } if crate::value::int(&t) || t == "f64" { return self.cast(r0, &t); } return Ok(if t == "Cow" { r0 } else { own_text(r0) }); }
            M::borrow | M::as_ref | M::as_mut | M::borrow_mut | M::as_deref | M::as_deref_mut | M::as_slice | M::by_ref => return Ok(r),
            M::eq | M::ne | M::cmp if matches!(r0, V::It(_)) => { let own = self.to_it(r0, false)?; return self.finish_iter(own, m, &mut a, h, name); }
            M::eq | M::ne => { let b = self.d(a.remove(0)); let e = self.eq(&r0, &b)?; return Ok(V::Bool(e == (m == M::eq))); }
            M::cmp | M::partial_cmp | M::total_cmp => { let b = self.strip(a.remove(0));
                if m == M::total_cmp { match (&self.d(me.clone()), &self.d(b.clone())) { (V::F(x), V::F(y)) => return Ok(ord(x.total_cmp(y))), (V::F32(x), V::F32(y)) => return Ok(ord(x.total_cmp(y))), _ => {} } }
                // Only here `None` is an answer: one of them is no number.
                if m == M::partial_cmp { if let Some(o) = match (&self.d(me.clone()), &self.d(b.clone())) { (V::F(x), V::F(y)) => Some(x.partial_cmp(y)), (V::F32(x), V::F32(y)) => Some(x.partial_cmp(y)), _ => None } { return Ok(opt(o.map(ord))); } }
                if let (M::partial_cmp, V::Ext(x), V::Ext(y)) = (m, &me, &b) { if x.vt.cmp.is_none() { if let Some(o) = x.partly(y) { return Ok(opt(o.map(ord))); } } } let o = ord(self.cmp_as(&me, &b, m == M::cmp)?); return Ok(if m == M::partial_cmp { some(o) } else { o }); }
            _ => {}
        }
        // What any `Ord` has. The second one if they are equal, for `max`.
        if let (M::max | M::min, [_], false) = (m, &a[..], matches!(r0, V::It(_) | V::Int(..) | V::F(_) | V::F32(_))) { let b = a.remove(0); let b0 = self.strip(b.clone()); let o = self.cmp_as(&me, &b0, true)?; return Ok(if (m == M::max) == o.is_gt() { r } else { b }); }
        if let (M::clamp, [_, _], false) = (m, &a[..], matches!(r0, V::It(_) | V::Int(..) | V::F(_) | V::F32(_))) { let (hi, lo) = (a.pop().unwrap(), a.pop().unwrap()); let (h0, l0) = (self.strip(hi.clone()), self.strip(lo.clone())); return Ok(if self.cmp_as(&me, &l0, true)?.is_lt() { lo } else if self.cmp_as(&me, &h0, true)?.is_gt() { hi } else { r }); }
        let put = matches!(me, V::Ext(_)) && a.iter().any(crate::value::lends);
        let res = match &r0 {
            V::Int(x, t) => { a.iter_mut().for_each(|v| if v.is_ptr() { *v = self.d(v.clone()) }); self.int(*x, *t, m, &a)? }
            V::W(x) => { a.iter_mut().for_each(|v| if v.is_ptr() { *v = self.d(v.clone()) }); match x.method(m, &a)? { Ok(v) => v, Err(op) => return overflow(op, matches!(a.first(), Some(V::Int(0, _))) || matches!(a.first(), Some(V::W(y)) if y.bits() == 0)) } }
            V::F32(x) => { a.iter_mut().for_each(|v| if v.is_ptr() { *v = self.d(v.clone()) }); self.small(*x, m, &a)? }
            V::F(x) => { a.iter_mut().for_each(|v| if v.is_ptr() { *v = self.d(v.clone()) }); self.float(*x, m, &a)? }
            V::Bool(b) => match m { M::then => Some(if *b { some(self.call_v(&a[0], vec![])?) } else { none() }), M::then_some => Some(if *b { some(a.remove(0)) } else { none() }), _ => None },
            V::Char(c) => self.chr(*c, m, &a)?,
            V::Str(_) | V::S(_) => self.string(&r0, m, &mut a, h)?,
            V::A(v) => self.array(v, m, &mut a, h, home(&me))?,
            V::M(v) => self.mapm(v, m, &mut a, home(&me))?,
            V::D(d) if d.tid == OPTION || d.tid == RESULT => self.optm(&r0, d, m, &mut a, h, home(&me))?,
            V::D(d) if d.tid == ENTRY => {
                let (V::M(mp), key) = (d.f.borrow()[0].clone(), d.f.borrow()[1].clone()) else { return un("entry") };
                let has = mp.m.has(&key);
                // Not even the same as itself.
                let _ = K(key.clone()).cmp(&K(key.clone())); if let Some(w) = odd() { return un(w); }
                if m == M::and_modify { if has { let c = mp.m.get(&key).unwrap(); let p = if c.is_obj() { c } else { V::PMap(Rc::new((mp, key))) }; self.call_v(&a[0], vec![p])?; } return Ok(r0.clone()); }
                if !has { let v = match m { M::or_insert => a.remove(0), M::or_insert_with => self.call_v(&a[0], vec![])?, _ => return un(format!("entry().{name}()")) }; mp.m.insert(key.clone(), v, None); }
                let Some(c) = mp.m.get(&key) else { return un("an entry that is gone") };
                Some(if c.is_obj() { c } else { V::PMap(Rc::new((mp, key))) })
            }
            V::D(d) if d.tid == ORDERING => { let o = self.ordering(&r0)?; Some(match m { M::reverse => ord(o.reverse()), M::then => if o.is_eq() { a.remove(0) } else { r0.clone() }, M::then_with => if o.is_eq() { self.call_v(&a[0], vec![])? } else { r0.clone() }, M::is_eq => V::Bool(o.is_eq()), M::is_lt => V::Bool(o.is_lt()), M::is_gt => V::Bool(o.is_gt()), M::is_le => V::Bool(o.is_le()), M::is_ge => V::Bool(o.is_ge()), _ => { let _ = d; return un(format!("Ordering::{name}")) } }) }
            V::It(i) => match m {
                _ if &**name == "as_str" => { if let It::Chars(s, k) | It::Indices(s, k) = &*i.borrow() { Some(V::Str(s.sub(&s[*k..]))) } else { None } }
                M::next => { let mut c = It::Dyn(r0.clone()); Some(opt(self.next(&mut c)?)) }
                M::peek | M::next_if => {
                    let mut c = std::mem::replace(&mut *i.borrow_mut(), It::Own(VecDeque::new()));
                    let r = if let It::Peek(inner, p) = &mut c { if p.is_none() { *p = Some(self.next(inner)?); } p.clone().unwrap() } else { None };
                    let r = if m == M::next_if { match r { Some(x) if self.test(&a[0], x.clone())? => { if let It::Peek(_, p) = &mut c { *p = None; } Some(x) } _ => None } } else { r };
                    *i.borrow_mut() = c;
                    Some(opt(r))
                }
                _ => { let i = i.clone(); drop(r); let v = r0; let own = self.to_it({ let x = v; x }, false)?; drop(i); return self.finish_iter(own, m, &mut a, h, name); }
            },
            V::Range(rg) if m == M::contains => { let x = self.d(a.remove(0)); let lo = matches!(rg.0, V::Unit) || self.cmp(&rg.0, &x)?.is_le(); let hi = matches!(rg.1, V::Unit) || { let o = self.cmp(&x, &rg.1)?; o.is_lt() || rg.2 && o.is_eq() }; Some(V::Bool(lo && hi)) }
            V::Range(rg) if matches!(&**name, "start" | "end") => Some(if &**name == "start" { rg.0.clone() } else { rg.1.clone() }),
            V::Range(rg) if m == M::is_empty => Some(V::Bool({ let o = self.cmp(&rg.0, &rg.1)?; !(o.is_lt() || rg.2 && o.is_eq()) })),
            V::Range(rg) if m == M::len => { let (V::Int(a, _), V::Int(b, _)) = (&rg.0, &rg.1) else { return un("len") }; Some(us((b - a + rg.2 as i64).max(0) as usize)) }
            _ => None,
        };
        if let Some(v) = res { if put { crate::value::put_in(&me); } return Ok(v); }
        if matches!(&r0, V::Range(_)) || matches!(&r0, V::D(d) if d.tid <= ERROR || self.p.method(&self.p.types[d.tid as usize].key, "next").is_some()) { let i = self.to_it(me.clone(), false)?; return self.finish_iter(i, m, &mut a, h, &format!("{}::{name}", self.type_name(&r0))); }
        // A method of a trait of ours, with a name that some type of `std` uses as well.
        if who.to != To::Std && !matches!(r0, V::D(_)) && m != M::Other { let t = self.type_name(&r0); if let Some(f) = self.p.method(&t, name).or_else(|| if t == "String" { self.p.method("str", name) } else { None }) { a.insert(0, me); return self.call(f, a); } }
        // Compiled code got it as `impl AsRef<OsStr>`, and we still have the text.
        if let (V::Str(_) | V::S(_), true) = (&r0, m == M::Other && host.knows(name)) { let s = str_of(&r0).unwrap(); for v in [crate::rt::Of::own(std::ffi::OsString::from(&*s)), crate::rt::Of::own(std::path::PathBuf::from(&*s))] { if let Some(r) = host.method(self, &v, name, &mut a, h) { return r; } } }
        // `impl<T: Text> AsText for T`
        if let Some(f) = self.p.for_all(name).filter(|_| who.to != To::Std) { let mut a = a; a.insert(0, me); return self.call(f, a); }
        // `impl io::Write for Vec<u8>`, for a `w: &mut impl Write`. A `&mut [u8]` would not grow.
        if let (V::A(l), "write_all" | "write" | "flush") = (&r0, &**name) {
            let grows = !l.part;
            let ours = l.v.first().map_or(true, |x| matches!(self.d(x), V::Int(_, T::U8 | T::Lit)));
            let new = match a.first() { Some(b) => match self.d(b.clone()) { V::A(b) => Some(b.v.borrow().iter().map(|x| self.d(x.clone())).collect::<Vec<_>>()), _ => None }, None => Some(vec![]) };
            if let (true, true, Some(new)) = (grows, ours, new) { let n = new.len(); l.v.borrow_mut().extend(new); return Ok(ok(if &**name == "write" { us(n) } else { V::Unit })); }
        }
        // Nothing of its own, so it is one of what it derefs to.
        if let Some(t) = self.elsewhere(&r0, &me, name) { return self.again(t, m, name, a, h, who.to); }
        // An iterator of another crate of ours: `found.lines().count()`.
        if let (V::D(_), V::Ext(x)) = (&r0, &me) { let host = self.host.clone(); if crate::lower::has_method("iter_method", name) && host.fits("next", &V::Ext(x.clone())) { return self.finish_iter(It::Dyn(me.clone()), m, &mut a, h, name); } }
        un(format!("method `{}::{name}`", self.type_name(&r0)))
    }
    /// The same method of something else, with arguments that are there already.
    fn again(&mut self, v: V, m: M, name: &Rc<str>, a: Vec<V>, h: Option<&syn::Type>, to: To) -> R { let a: Vec<N> = a.into_iter().map(N::Const).collect(); self.method_in(v, m, name, &a, h, &Who::is(to)) }
    /// The same, looking first at the value as it is: one of ours may deref to a text.
    fn txt_in(&self, v: V) -> R<Str> { if let V::Ext(x) = &self.strip(v.clone()) { if x.vt.text.is_some() { if let Some(s) = crate::rt::str_arg(&V::Ext(x.clone())) { return Ok(s); } } } self.txt(&self.d(v)) }
    /// The text of a value that has to be one. Compiled code has more kinds of text than we do.
    fn txt(&self, v: &V) -> R<Str> { match str_of(v).or_else(|| crate::rt::str_arg(v)) { Some(s) => Ok(s), None => un(format!("the text of a {}", self.type_name(v))) } }
    /// The app's own `impl Deref` for a type, if it has one.
    /// `l.push(f(&other))`: `l` is known before `f` runs, and when that writes back what the interpreter
    /// changed, `l` may have got a place in memory.
    fn still(&self, me: V, r0: V) -> (V, V) {
        if !crate::value::went_any() { return (me, r0); }
        match crate::value::now_at(&me, false) { Some(n) => { let r0 = if let V::Ext(_) = &n { self.d(n.clone()) } else { n.clone() }; (n, r0) } None => (me, r0) }
    }
    /// `sum.add(x)`, with an `impl Add<u64> for Sum` and an `impl Add<&Sum> for Sum`: `x` says which one.
    fn method_with(&self, ty: &str, name: &str, a: &[V]) -> Option<u32> { let [x] = a else { return self.p.method(ty, name) }; self.p.method(ty, name).or_else(|| self.p.method_arg(ty, name, &self.type_name(x))) }
    pub fn deref_fn(&self, tid: u32) -> Option<u32> { let t = &self.p.types[tid as usize]; if tid > ERROR && t.traits.iter().any(|t| t == "Deref") { self.p.method(&t.key, "deref") } else { None } }
    pub fn deref_mut_fn(&self, tid: u32) -> Option<u32> { let t = &self.p.types[tid as usize]; if tid > ERROR && t.traits.iter().any(|t| t == "DerefMut") { self.p.method(&t.key, "deref_mut") } else { None } }
    fn finish_iter(&mut self, i: It, m: M, a: &mut Vec<V>, h: Option<&syn::Type>, name: &str) -> R { match self.iter_method(i, m, a, h)? { Some(v) => Ok(v), None => un(format!("iterator method `{name}`")) } }

    fn int(&mut self, x: i64, t: T, m: M, a: &[V]) -> R<Option<V>> {
        let w = t.wide(x);
        let (y, yt) = match a.first() { Some(V::Int(y, u)) => (u.wide(*y), *u), _ => (0, t) };
        let t = if t == T::Lit { yt } else { t };
        if t == T::Lit && (i32::try_from(w).is_err() || i32::try_from(y).is_err()) && !matches!(m, M::min | M::max | M::signum | M::to_string) { return un("a number, and nothing says how many bits it has"); }
        let mk = |v: i128| V::Int(v as i64, t);
        let chk = |v: Option<i128>| opt(v.filter(|v| t.fits(*v)).map(|v| V::Int(v as i64, t)));
        let sat = |v: i128| V::Int(v.clamp(t.min(), t.max()) as i64, t);
        Ok(Some(match m {
            M::abs => if t.fits(w.abs()) { mk(w.abs()) } else { return crate::eval::pn("attempt to negate with overflow") }, M::signum => mk(w.signum()), M::min => mk(w.min(y)), M::max => mk(w.max(y)), M::abs_diff => V::Int((w - y).unsigned_abs() as i64, match t { T::I8 => T::U8, T::I16 => T::U16, T::I32 => T::U32, T::I64 => T::U64, T::Isize => T::Usize, t => t }),
            M::clamp => { let V::Int(z, u) = a[1] else { return un("clamp") }; mk(w.clamp(y, u.wide(z))) }
            M::pow => { let mut r: i128 = 1; for _ in 0..y { r = match r.checked_mul(w) { Some(r) if t.fits(r) => r, _ => return crate::eval::pn(crate::wide::no_power()) }; } mk(r) }
            M::wrapping_add => V::Int(t.wrap(w + y), t), M::wrapping_sub => V::Int(t.wrap(w - y), t), M::wrapping_mul => V::Int(t.wrap(w.wrapping_mul(y)), t), M::wrapping_neg => V::Int(t.wrap(-w), t),
            M::checked_add => chk(Some(w + y)), M::checked_sub => chk(Some(w - y)), M::checked_mul => chk(w.checked_mul(y)), M::checked_div => chk(w.checked_div(y)),
            M::saturating_add => sat(w + y), M::saturating_sub => sat(w - y), M::saturating_mul => sat(w.saturating_mul(y)),
            M::rem_euclid | M::div_euclid if y == 0 || y == -1 && w == t.min() => return overflow(if m == M::rem_euclid { Op::Rem } else { Op::Div }, y == 0), M::rem_euclid => mk(w.rem_euclid(y)), M::div_euclid => mk(w.div_euclid(y)),
            M::count_ones => V::Int((w & ((1 << t.bits()) - 1)).count_ones() as i64, T::U32),
            M::leading_zeros => V::Int(((w as u128) << (128 - t.bits())).leading_zeros().min(t.bits()) as i64, T::U32), M::trailing_zeros => V::Int((w.trailing_zeros().min(t.bits())) as i64, T::U32),
            M::is_power_of_two => V::Bool(w > 0 && w & (w - 1) == 0),
            M::rotate_left | M::rotate_right => { let b = t.bits(); let k = if m == M::rotate_left { y as u32 % b } else { (b - y as u32 % b) % b }; let mask = if b == 64 { u64::MAX } else { (1 << b) - 1 }; let u = x as u64 & mask; let r = if k == 0 { u } else { (u << k | u >> (b - k)) & mask }; V::Int(t.wrap(r as i128), t) }
            _ if t == T::U8 => return Ok(self.chr(x as u8 as char, m, a)?.map(|v| if let V::Char(c) = v { V::Int(c as i64, T::U8) } else { v })),
            _ => return Ok(None),
        }))
    }
    fn float(&mut self, x: f64, m: M, a: &[V]) -> R<Option<V>> {
        let y = match a.first() { Some(V::F(y)) => *y, Some(V::Int(y, _)) => *y as f64, _ => 0.0 };
        Ok(Some(V::F(match m {
            M::sqrt => x.sqrt(), M::abs => x.abs(), M::floor => x.floor(), M::ceil => x.ceil(), M::round => x.round(), M::trunc => x.trunc(), M::fract => x.fract(), M::sin => x.sin(), M::cos => x.cos(), M::tan => x.tan(), M::atan2 => x.atan2(y), M::exp => x.exp(), M::ln => x.ln(), M::log10 => x.log10(), M::log2 => x.log2(),
            M::powi => x.powi(y as i32), M::powf => x.powf(y), M::min => x.min(y), M::max => x.max(y), M::signum => x.signum(), M::to_radians => x.to_radians(), M::hypot => x.hypot(y),
            M::clamp => { let V::F(z) = a[1] else { return un("clamp") }; x.clamp(y, z) }
            M::mul_add => { let V::F(z) = a[1] else { return un("mul_add") }; x.mul_add(y, z) }
            M::is_nan => return Ok(Some(V::Bool(x.is_nan()))), M::is_finite => return Ok(Some(V::Bool(x.is_finite()))),
            M::elapsed => crate::t0().elapsed().as_secs_f64() - x, M::as_secs_f64 => x, M::as_millis => return Ok(Some(V::Int((x * 1e3) as i64, T::U64))), M::as_micros => return Ok(Some(V::Int((x * 1e6) as i64, T::U64))),
            _ => return Ok(None),
        })))
    }
    /// The same for an `f32`: its functions are others, and round differently.
    fn small(&mut self, x: f32, m: M, a: &[V]) -> R<Option<V>> {
        let y = match a.first() { Some(V::F32(y)) => *y, Some(V::F(y)) => *y as f32, Some(V::Int(y, _)) => *y as f32, _ => 0.0 };
        Ok(Some(V::F32(match m {
            M::sqrt => x.sqrt(), M::abs => x.abs(), M::floor => x.floor(), M::ceil => x.ceil(), M::round => x.round(), M::trunc => x.trunc(), M::fract => x.fract(), M::sin => x.sin(), M::cos => x.cos(), M::tan => x.tan(), M::atan2 => x.atan2(y), M::exp => x.exp(), M::ln => x.ln(), M::log10 => x.log10(), M::log2 => x.log2(),
            M::powi => x.powi(y as i32), M::powf => x.powf(y), M::min => x.min(y), M::max => x.max(y), M::signum => x.signum(), M::to_radians => x.to_radians(), M::hypot => x.hypot(y),
            M::clamp => { let z = match a[1] { V::F32(z) => z, V::F(z) => z as f32, _ => return un("clamp") }; x.clamp(y, z) }
            M::mul_add => { let z = match a[1] { V::F32(z) => z, V::F(z) => z as f32, _ => return un("mul_add") }; x.mul_add(y, z) }
            M::is_nan => return Ok(Some(V::Bool(x.is_nan()))), M::is_finite => return Ok(Some(V::Bool(x.is_finite()))),
            _ => return Ok(None),
        })))
    }
    fn chr(&mut self, c: char, m: M, a: &[V]) -> R<Option<V>> {
        let r = match a.first() { Some(V::Int(r, _)) => *r as u32, _ => 10 };
        Ok(Some(match m {
            M::to_digit => opt(c.to_digit(r).map(|d| V::Int(d as i64, T::U32))),
            M::to_ascii_uppercase => V::Char(c.to_ascii_uppercase()), M::to_ascii_lowercase => V::Char(c.to_ascii_lowercase()),
            M::to_uppercase => it(It::Own(c.to_uppercase().map(V::Char).collect())), M::to_lowercase => it(It::Own(c.to_lowercase().map(V::Char).collect())), M::len_utf8 => us(c.len_utf8()),
            _ => V::Bool(match m {
                M::is_digit => c.is_digit(r), M::is_ascii_digit => c.is_ascii_digit(), M::is_alphabetic => c.is_alphabetic(), M::is_ascii_alphabetic => c.is_ascii_alphabetic(), M::is_alphanumeric => c.is_alphanumeric(), M::is_ascii_alphanumeric => c.is_ascii_alphanumeric(), M::is_numeric => c.is_numeric(),
                M::is_whitespace => c.is_whitespace(), M::is_ascii_whitespace => c.is_ascii_whitespace(), M::is_uppercase => c.is_uppercase(), M::is_lowercase => c.is_lowercase(), M::is_ascii_uppercase => c.is_ascii_uppercase(), M::is_ascii_lowercase => c.is_ascii_lowercase(), M::is_ascii_punctuation => c.is_ascii_punctuation(),
                _ => return Ok(None),
            }),
        }))
    }
    /// Does char `c` match a pattern argument (char, closure, slice of chars)?
    fn cpat(&mut self, p: &V, c: char) -> R<bool> { match p { V::Char(d) => Ok(c == *d), V::A(a) => Ok(a.v.borrow().iter().any(|x| matches!(x, V::Char(d) if *d == c))), V::Clo(_) | V::FnP(_) => self.test(p, V::Char(c)), _ => un("this string pattern") } }
    /// Byte ranges where pattern `p` matches in `s`: all, or only the first ones, or the last.
    fn matches(&mut self, s: &str, p: &V) -> R<Vec<(usize, usize)>> { self.found(s, p, usize::MAX, false) }
    pub fn found(&mut self, s: &str, p: &V, most: usize, back: bool) -> R<Vec<(usize, usize)>> {
        let to = |(i, t): (usize, &str)| (i, i + t.len());
        if let Some(q) = str_of(p) { return Ok(if back { s.rmatch_indices(&*q).take(most).map(to).collect() } else { s.match_indices(&*q).take(most).map(to).collect() }); }
        let mut v = vec![]; let (mut a, mut b) = (s.char_indices(), s.char_indices().rev());
        while v.len() < most { let Some((i, c)) = (if back { b.next() } else { a.next() }) else { break }; if self.cpat(p, c)? { v.push((i, i + c.len_utf8())); } } Ok(v)
    }
    fn string(&mut self, r: &V, m: M, a: &mut Vec<V>, h: Option<&syn::Type>) -> R<Option<V>> {
        if let V::S(b) = r {
            match m {
                M::push | M::write_char => { let V::Char(c) = self.d(a.remove(0)) else { return un("push") }; b.push_str(c.encode_utf8(&mut [0; 4])); return Ok(Some(if m == M::push { V::Unit } else { ok(V::Unit) })); }
                M::push_str | M::write_str => { let t = self.txt_in(a.remove(0))?; b.push_str(&t); return Ok(Some(if m == M::push_str { V::Unit } else { ok(V::Unit) })); }
                M::pop => { let c = b.borrow().chars().next_back(); if let Some(c) = c { let n = b.borrow().len() - c.len_utf8(); b.truncate(n); } return Ok(Some(opt(c.map(V::Char)))); }
                M::clear => { b.set(String::new()); return Ok(Some(V::Unit)); }
                M::len => return Ok(Some(us(b.borrow().len()))),
                M::insert => { let (V::Int(i, _), V::Char(c)) = (&a[0], &a[1]) else { return un("insert") }; b.borrow_mut().insert(*i as usize, *c); return Ok(Some(V::Unit)); }
                M::remove => { let V::Int(i, _) = a[0] else { return un("remove") }; return Ok(Some(V::Char(b.borrow_mut().remove(i as usize)))); }
                M::drain => { let V::Range(r) = self.d(a[0].clone()) else { return un("drain") }; let n = b.borrow().len(); let (x, y) = self.bounds(&r, n)?; let l: Vec<V> = b.borrow_mut().drain(x..y).map(V::Char).collect(); return Ok(Some(it(It::Own(l.into())))); }
                // `text[2..].make_ascii_lowercase()` comes with the range.
                M::make_ascii_uppercase | M::make_ascii_lowercase => { let n = b.borrow().len(); let (x, y) = match a.pop().map(|r| self.d(r)) { Some(V::Range(r)) => self.bounds(&r, n)?, None => (0, n), _ => return un("this range") }; let mut s = b.borrow_mut(); let Some(t) = s.get_mut(x..y) else { return un("a part of a text that starts within a character") }; if m == M::make_ascii_uppercase { t.make_ascii_uppercase() } else { t.make_ascii_lowercase() } return Ok(Some(V::Unit)); }
                M::truncate => { let V::Int(i, _) = a[0] else { return un("truncate") }; b.truncate(i as usize); return Ok(Some(V::Unit)); }
                M::extend => { let x = a.remove(0); let mut i = self.to_it(x, false)?; while let Some(x) = self.next(&mut i)? { match self.d(x) { V::Char(c) => b.push_str(c.encode_utf8(&mut [0; 4])), x => b.push_str(&self.txt(&x)?) } } return Ok(Some(V::Unit)); }
                _ => {}
            }
        }
        for v in a.iter_mut() { if v.is_ptr() { *v = self.d(v.clone()); } if let V::Ext(_) = v { if let Some(s) = crate::rt::str_arg(v) { *v = V::Str(s); } } }
        let s = str_of(r).unwrap();
        // Parts of it are where it is.
        let sstr = |t: &str| V::Str(s.sub(t));
        let strs = |v: Vec<&str>| it(It::Own(v.into_iter().map(sstr).collect()));
        Ok(Some(match m {
            M::len => us(s.len()), M::is_empty => V::Bool(s.is_empty()), M::as_str => V::Str(s), M::into_owned => string(&*s), M::into_iter => return Ok(None),
            M::chars => it(It::Chars(s, 0)), M::bytes | M::as_bytes => {
                // Where they are, one at a time.
                let l = s.bytes_v();
                if m == M::bytes { it(self.to_it(l, false)?) } else { l }
            }
            M::char_indices => it(It::Indices(s, 0)),
            M::trim => sstr(s.trim()), M::trim_start => sstr(s.trim_start()), M::trim_end => sstr(s.trim_end()),
            M::trim_matches | M::trim_start_matches | M::trim_end_matches => {
                let (mut i, mut j) = (0, s.len());
                if let Some(q) = str_of(&a[0]) { if !q.is_empty() { if m != M::trim_end_matches { while s[i..j].starts_with(&*q) { i += q.len(); } } if m != M::trim_start_matches { while s[i..j].ends_with(&*q) { j -= q.len(); } } } }
                else { if m != M::trim_end_matches { while let Some(c) = s[i..j].chars().next() { if self.cpat(&a[0], c)? { i += c.len_utf8() } else { break } } } if m != M::trim_start_matches { while let Some(c) = s[i..j].chars().next_back() { if self.cpat(&a[0], c)? { j -= c.len_utf8() } else { break } } } }
                sstr(&s[i..j])
            }
            M::split if str_of(&a[0]).map_or(false, |q| q.is_empty()) => { let mut v = vec![]; let mut p = 0; for (x, y) in self.matches(&s, &a[0])? { v.push(&s[p..x]); p = y; } v.push(&s[p..]); strs(v) }
            M::split => it(It::Parts(s, Some(0), Cut::At(a.remove(0)))),
            M::splitn => { let V::Int(n, _) = a[0] else { return un("splitn") }; if n == 0 { return Ok(Some(strs(vec![]))); } let ms = self.found(&s, &a[1], (n as usize).max(1) - 1, false)?; let mut v = vec![]; let mut p = 0; for (x, y) in ms { v.push(&s[p..x]); p = y; } v.push(&s[p..]); strs(v) }
            M::split_whitespace => it(It::Parts(s, Some(0), Cut::White)), M::lines => it(It::Parts(s, Some(0), Cut::Lines)),
            M::matches => { let ms = self.matches(&s, &a[0])?; strs(ms.into_iter().map(|(x, y)| &s[x..y]).collect()) } M::match_indices => { let ms = self.matches(&s, &a[0])?; it(It::Own(ms.into_iter().map(|(x, y)| tuple(vec![us(x), sstr(&s[x..y])])).collect())) }
            M::contains => V::Bool(!self.found(&s, &a[0], 1, false)?.is_empty()),
            M::find => opt(self.found(&s, &a[0], 1, false)?.first().map(|x| us(x.0))), M::rfind => opt(self.found(&s, &a[0], 1, true)?.first().map(|x| us(x.0))),
            M::starts_with => V::Bool(match str_of(&a[0]) { Some(q) => s.starts_with(&*q), None => match s.chars().next() { Some(c) => self.cpat(&a[0], c)?, None => false } }),
            M::ends_with => V::Bool(match str_of(&a[0]) { Some(q) => s.ends_with(&*q), None => match s.chars().next_back() { Some(c) => self.cpat(&a[0], c)?, None => false } }),
            M::strip_prefix => match str_of(&a[0]) { Some(q) => opt(s.strip_prefix(&*q).map(sstr)), None => match s.chars().next() { Some(c) if self.cpat(&a[0], c)? => some(sstr(&s[c.len_utf8()..])), _ => none() } },
            M::strip_suffix => match str_of(&a[0]) { Some(q) => opt(s.strip_suffix(&*q).map(sstr)), None => match s.chars().next_back() { Some(c) if self.cpat(&a[0], c)? => some(sstr(&s[..s.len() - c.len_utf8()])), _ => none() } },
            M::split_once => opt(self.found(&s, &a[0], 1, false)?.first().map(|(x, y)| tuple(vec![sstr(&s[..*x]), sstr(&s[*y..])]))), M::rsplit_once => opt(self.found(&s, &a[0], 1, true)?.first().map(|(x, y)| tuple(vec![sstr(&s[..*x]), sstr(&s[*y..])]))),
            M::replace => { let ms = self.matches(&s, &a[0])?; let q = self.txt(&a[1])?; let mut o = String::new(); let mut p = 0; for (x, y) in ms { o += &s[p..x]; o += &q; p = y; } o += &s[p..]; string(o) }
            M::to_uppercase => string(s.to_uppercase()), M::to_lowercase => string(s.to_lowercase()), M::to_ascii_uppercase => string(s.to_ascii_uppercase()), M::to_ascii_lowercase => string(s.to_ascii_lowercase()),
            M::repeat => { let V::Int(n, _) = a[0] else { return un("repeat") }; string(s.repeat(n as usize)) }
            M::eq_ignore_ascii_case => V::Bool(s.eq_ignore_ascii_case(&self.txt(&a[0])?)),
            M::get => { let V::Range(r) = &a[0] else { return un("get") }; opt(self.bounds(r, s.len()).ok().and_then(|(x, y)| s.get(x..y)).map(sstr)) }
            M::parse => {
                let t = h.map(|h| if ty_name(h) == "Result" { generic(h, 0).map(|h| self.wanted(h)).unwrap_or_default() } else { self.wanted(h) }).unwrap_or_default();
                let kind = match t.as_str() { "f64" | "f32" => "ParseFloatError", "bool" => "ParseBoolError", "char" => "ParseCharError", _ => "ParseIntError" };
                let e = |m: String| err(error(m, kind, V::Unit));
                if let Some(t) = T::parse(&t) {
                    if s.is_empty() { return Ok(Some(e("cannot parse integer from empty string".into()))); }
                    match s.parse::<i128>() { Ok(x) if t.fits(x) => ok(V::Int(x as i64, t)), Ok(x) if x > 0 => e("number too large to fit in target type".into()), Ok(_) if t.signed() => e("number too small to fit in target type".into()), _ => e("invalid digit found in string".into()) }
                } else { match t.as_str() {
                    "u128" => match s.parse::<u128>() { Ok(x) => ok(crate::wide::w(crate::wide::Wide::U(x))), Err(x) => e(x.to_string()) },
                    "i128" => match s.parse::<i128>() { Ok(x) => ok(crate::wide::w(crate::wide::Wide::I(x))), Err(x) => e(x.to_string()) },
                    "f32" => match s.parse::<f32>() { Ok(x) => ok(V::F32(x)), Err(x) => e(x.to_string()) },
                    "f64" => match s.parse::<f64>() { Ok(x) => ok(V::F(x)), Err(x) => e(x.to_string()) },
                    "bool" => match s.parse::<bool>() { Ok(x) => ok(V::Bool(x)), Err(x) => e(x.to_string()) }, "char" => match s.parse::<char>() { Ok(x) => ok(V::Char(x)), Err(x) => e(x.to_string()) }, "String" => ok(string(&*s)),
                    _ => match self.p.method(&t, "from_str") { Some(f) => self.call(f, vec![V::Str(s)])?, None => return un(format!("parse::<{t}>()")) },
                } }
            }
            _ => return Ok(None),
        }))
    }
    fn elem(&self, a: &Rc<Arr>, i: usize, mutp: bool) -> V { match a.v.get(i) { None => none(), Some(x) if mutp && !x.is_obj() && !x.is_ptr() => some(V::PIdx(a.clone(), i as u32)), Some(x) => some(x) } }
    fn array(&mut self, v: &Rc<Arr>, m: M, a: &mut Vec<V>, h: Option<&syn::Type>, at: Home) -> R<Option<V>> {
        let len = v.v.len();
        let n = |x: &V| if let V::Int(n, _) = crate::rt::look(x.clone()) { n as usize } else { crate::value::doubt(); 0 };
        let first = a.first().and_then(|x| home(&self.strip(x.clone())));
        if !matches!(m, M::push | M::push_back | M::push_front) { for x in a.iter_mut() { *x = if matches!(m, M::insert | M::resize | M::fill) { self.strip(x.clone()) } else { self.d(x.clone()) }; } }
        Ok(Some(match m {
            M::is_empty => V::Bool(len == 0), M::capacity => us(len),
            M::push | M::push_back => { let x = a.remove(0); if !v.v.push(&x) { v.v.borrow_mut().push(x); } V::Unit } M::push_front => { let x = a.remove(0); if !v.v.insert(0, &x) { v.v.borrow_mut().insert(0, x); } V::Unit }
            M::pop | M::pop_back => { if let Some(x) = v.v.pop() { return Ok(Some(some(x))); } let x = v.v.borrow_mut().pop(); opt(x.map(|x| out(x, at))) } M::pop_front => if len == 0 { none() } else if let Some(x) = v.v.remove(0) { some(x) } else { let x = v.v.borrow_mut().remove(0); some(out(x, at)) },
            M::insert => { let x = a.remove(1); let i = n(&a[0]); if i > len { return pn(format!("insertion index (is {i}) should be <= len (is {len})")); } if !v.v.insert(i, &x) { v.v.borrow_mut().insert(i, x); } V::Unit }
            M::remove => { let i = n(&a[0]); if i >= len { return pn(format!("removal index (is {i}) should be < len (is {len})")); } if let Some(x) = v.v.remove(i) { return Ok(Some(x)); } let x = v.v.borrow_mut().remove(i); out(x, at) }
            M::swap_remove => { let i = self.idx(&a[0], len)?; if v.v.is_view() && v.v.swap(i, len - 1) { if let Some(x) = v.v.pop() { return Ok(Some(x)); } v.v.swap(i, len - 1); } let x = v.v.borrow_mut().swap_remove(i); out(x, at) }
            M::truncate | M::clear => { let n = if m == M::clear { 0 } else { n(&a[0]).min(len) }; if v.v.truncate(n) { return Ok(Some(V::Unit)); } let l = v.v.borrow_mut().split_off(n); for x in l { over(x, at); } V::Unit }
            M::extend | M::extend_from_slice => { let mut i = self.to_it(a.remove(0), false)?; let xs = self.drain(&mut i)?; let mut l = vec![]; for x in xs { let x = self.strip(x); l.push(if m == M::extend_from_slice { self.cloned(&x)? } else { x }); } let done = l.iter().take_while(|x| v.v.push(x)).count(); if done < l.len() { v.v.borrow_mut().extend(l.drain(done..)); } V::Unit }
            M::append => { let V::A(o) = &a[0] else { return un("append") }; let x = std::mem::take(&mut *o.v.borrow_mut()); let from = first; let mut x = x.into_iter().map(|x| out(x, from)).collect(); v.v.borrow_mut().append(&mut x); V::Unit }
            M::deque_remove => { let i = n(&a[0]); if i >= len { none() } else if let Some(x) = v.v.remove(i) { some(x) } else { let x = v.v.borrow_mut().remove(i); some(out(x, at)) } }
            M::front_mut => self.elem(v, 0, true), M::back_mut => self.elem(v, len.wrapping_sub(1), true),
            M::first | M::front => self.elem(v, 0, false), M::last | M::back => self.elem(v, len.wrapping_sub(1), false), M::first_mut => self.elem(v, 0, true), M::last_mut => self.elem(v, len.wrapping_sub(1), true),
            M::get => match &a[0] { V::Range(r) => match self.bounds(r, len) { Ok((x, y)) => some(v.v.slice(x..y, false).unwrap_or_else(|| arr(v.v.some(x..y)))), Err(_) => none() }, i => self.elem(v, n(i), false) },
            // A part of it: where it is in memory, or as compiled code does it.
            M::get_mut => match &a[0] { V::Range(r) => match self.bounds(r, len) { Ok((x, y)) => match v.v.slice(x..y, true) { Some(l) => some(l), None => return Ok(None) }, Err(_) => none() }, i => self.elem(v, n(i), true) },
            M::contains => { for i in 0..len { let Some(x) = v.v.get(i) else { break }; if self.eq(&x, &a[0])? { return Ok(Some(V::Bool(true))); } } V::Bool(false) }
            M::starts_with => { let V::A(o) = &a[0] else { return un("starts_with") }; let (x, y) = (v.v.some(0..len.min(o.v.len())), o.v.borrow().clone()); if x.len() < y.len() { return Ok(Some(V::Bool(false))); } for (x, y) in x.iter().zip(&y) { if !self.eq(x, y)? { return Ok(Some(V::Bool(false))); } } V::Bool(true) }
            M::sort | M::sort_unstable | M::sort_by | M::sort_unstable_by | M::sort_by_key | M::sort_unstable_by_key => {
                // It stays as it is until that is done: whoever compares looks at it, too.
                let mut xs = v.v.borrow().clone();
                let mut e = None;
                if matches!(m, M::sort_by_key | M::sort_unstable_by_key) {
                    let mut ks = vec![]; for x in xs { ks.push((self.call_v(&a[0], vec![x.clone()])?, x)); }
                    ks.sort_by(|x, y| self.cmp(&x.0, &y.0).unwrap_or_else(|x| { e = Some(x); Ordering::Equal })); xs = ks.into_iter().map(|k| k.1).collect();
                } else if a.is_empty() { xs.sort_by(|x, y| self.cmp(x, y).unwrap_or_else(|x| { e = Some(x); Ordering::Equal })); }
                else { xs.sort_by(|x, y| self.call_v(&a[0], vec![x.clone(), y.clone()]).and_then(|o| self.ordering(&o)).unwrap_or_else(|x| { e = Some(x); Ordering::Equal })); }
                if let Some(e) = e { return Err(e); } *v.v.borrow_mut() = xs.into_iter().map(here).collect(); V::Unit
            }
            M::dedup => { let l = v.v.borrow().clone(); let mut stay: Vec<bool> = vec![]; let mut last: Option<&V> = None; for x in &l { let twice = match last { Some(y) => self.eq(x, y)?, None => false }; if !twice { last = Some(x); } stay.push(!twice); } drop(l); sift(v, stay, at); V::Unit } M::reverse => { v.v.borrow_mut().reverse(); V::Unit }
            M::swap => { let (i, j) = (self.idx(&a[0], len)?, self.idx(&a[1], len)?); if !v.v.swap(i, j) { v.v.borrow_mut().swap(i, j); } V::Unit }
            M::join => {
                let xs = v.v.borrow().clone(); let sep = self.d(a[0].clone());
                // Lists of lists: with something, or with a few of those, in between.
                if matches!(xs.first().map(|x| self.d(x.clone())), Some(V::A(_))) || xs.is_empty() && !matches!(sep, V::Str(_) | V::S(_)) {
                    let mid = if let V::A(l) = &sep { l.v.borrow().clone() } else { vec![sep] }; let mut o = vec![];
                    for (i, x) in xs.into_iter().enumerate() { if i > 0 { o.extend(mid.iter().map(V::deep)); } let V::A(l) = self.d(x) else { return un("join") }; o.extend(l.v.borrow().iter().map(V::deep)); }
                    arr(o)
                } else { let sep = self.txt(&sep)?; let p: Vec<Str> = xs.iter().map(|x| self.txt_in(x.clone())).collect::<R<_>>()?; string(p.join(&sep)) }
            }
            M::concat => {
                let xs: Vec<V> = v.v.borrow().iter().map(|x| self.d(x.clone())).collect();
                if matches!(xs.first(), Some(V::A(_))) { let mut o = vec![]; for x in xs { let V::A(l) = x else { return un("concat") }; o.extend(l.v.borrow().iter().map(V::deep)); } arr(o) }
                else if xs.is_empty() { match h.map(|h| self.wanted(h)).as_deref() { Some("String") => string(""), Some("Vec") => arr(vec![]), _ => return un("concat() of nothing") } }
                else { let mut o = String::new(); for x in &xs { o.push_str(&self.txt(x)?); } string(o) }
            }
            M::windows => { let k = n(&a[0]); it(It::Own(v.v.borrow().windows(k).map(|w| arr(w.to_vec())).collect())) } M::chunks => { let k = n(&a[0]); it(It::Own(v.v.borrow().chunks(k).map(|w| arr(w.to_vec())).collect())) }
            // In a lock, say. The other lists do not get this far.
            M::len => us(len),
            // Only arrays have it.
            M::map if a.len() == 1 => { let xs = v.v.borrow().clone(); let mut out = Vec::with_capacity(xs.len()); for x in xs { out.push(self.call_v(&a[0], vec![x])?); } arr(out) }
            M::to_vec => { let V::A(x) = V::A(v.clone()).deep() else { return un("to_vec") }; let xs = x.v.borrow().clone(); arr(xs) }
            M::binary_search => { let ix: Vec<usize> = (0..len).collect(); match ix.binary_search_by(|i| v.v.get(*i).map_or(Ordering::Equal, |x| cmp_v(&x, &a[0]))) { Ok(i) => ok(us(i)), Err(i) => err(us(i)) } }
            M::splice => { let r = self.d(a[0].clone()); let V::Range(r) = &r else { return un("splice") }; let (x, y) = self.bounds(r, len)?; let mut i = self.to_it(a[1].clone(), false)?; let new = self.drain(&mut i)?; let l = v.v.borrow_mut().splice(x..y, new).collect::<Vec<_>>(); it(It::Own(l.into_iter().map(|x| out(x, at)).collect())) }
            M::drain => { let V::Range(r) = &a[0] else { return un("drain") }; let (x, y) = self.bounds(r, len)?; let l = v.v.borrow_mut().drain(x..y).collect::<Vec<_>>(); it(It::Own(l.into_iter().map(|x| out(x, at)).collect())) }
            M::retain => { let xs = v.v.borrow().clone(); let mut stay = vec![]; for x in xs { stay.push(self.test(&a[0], x)?); } sift(v, stay, at); V::Unit }
            M::resize => { let k = n(&a[0]); let x = a[1].clone(); let l = v.v.borrow_mut().split_off(k.min(len)); for x in l { over(x, at); } v.v.borrow_mut().resize_with(k, || x.deep()); V::Unit } M::fill => { for i in 0..len { let x = std::mem::replace(&mut v.v.borrow_mut()[i], a[0].deep()); over(x, at); } V::Unit }
            M::fill_with => { for i in 0..len { let x = self.call_v(&a[0], vec![])?; let x = { let mut l = v.v.borrow_mut(); let Some(o) = l.get_mut(i) else { break }; std::mem::replace(o, x) }; over(x, at); } V::Unit }
            M::resize_with => { let k = n(&a[0]); let l = v.v.borrow_mut().split_off(k.min(len)); for x in l { over(x, at); } for _ in len..k { let x = self.call_v(&a[1], vec![])?; v.v.borrow_mut().push(x); } V::Unit }
            M::iter_mut => it(It::Arr(v.clone(), 0, true)), M::iter | M::into_iter => it(It::Arr(v.clone(), 0, false)),
            _ => { let _ = h; return Ok(None) }
        }))
    }
    fn mapm(&mut self, v: &Rc<MapV>, m: M, a: &mut Vec<V>, at: Home) -> R<Option<V>> {
        for x in a.iter_mut() { *x = if matches!(m, M::insert | M::entry) { self.strip(x.clone()) } else { self.d(x.clone()) }; }
        let ptr = |k: &V, x: &V, mutp: bool| if mutp && !x.is_obj() { V::PMap(Rc::new((v.clone(), k.clone()))) } else { x.clone() };
        let sel = |f: &dyn Fn(&K) -> bool| map(v.m.borrow().keys().filter(|k| f(k)).map(|k| (K(k.0.clone()), V::Unit)).collect(), true);
        Ok(Some(match m {
            M::len => us(v.m.len()), M::is_empty => V::Bool(v.m.is_empty()), M::clear => { v.m.clear(at); V::Unit }
            M::insert => if v.set { V::Bool(v.m.insert(a.remove(0), V::Unit, at).is_none()) } else { let x = a.remove(1); let k = a.remove(0); opt(v.m.insert(k, x, at)) },
            M::get | M::get_mut => { let k = a.remove(0); match v.m.get(&k) { Some(x) => some(if v.set { k } else { ptr(&k, &x, m == M::get_mut) }), None => none() } }
            M::take if v.set => { let k = K(a.remove(0)); let r = v.m.borrow_mut().remove_entry(&k); opt(r.map(|x| crate::value::out_key(x.0.0, at))) }
            M::first | M::last if v.set => opt(v.m.end(m == M::last)),
            M::contains_key | M::contains => V::Bool(v.m.has(&a[0])),
            M::remove => { let r = v.m.remove(&a[0], at); if v.set { V::Bool(r.is_some()) } else { opt(r) } }
            M::keys | M::into_keys => it(It::Own(v.m.borrow().keys().map(|k| k.0.clone()).collect())), M::values | M::into_values => it(It::Own(v.m.borrow().values().cloned().collect())),
            M::values_mut => it(It::Own(v.m.borrow().iter().map(|(k, x)| ptr(&k.0, x, true)).collect())),
            M::entry => data(ENTRY, 0, vec![V::M(v.clone()), a.remove(0)]),
            M::iter | M::into_iter => it(self.to_it(V::M(v.clone()), false)?), M::iter_mut => it(self.to_it(V::M(v.clone()), true)?),
            M::extend => { let mut i = self.to_it(a.remove(0), false)?; while let Some(x) = self.next(&mut i)? { if v.set { let k = self.d(x); v.m.insert(k, V::Unit, at); } else if let V::D(d) = &x { let (k, x) = { let d = d.f.borrow(); (d[0].clone(), d[1].clone()) }; if let Some(old) = v.m.insert(k, x, at) { over(old, at); } } } V::Unit }
            M::is_subset | M::union | M::intersection | M::difference => {
                let V::M(o) = &a[0] else { return un("set operation") }; let o = o.m.borrow();
                match m { M::is_subset => V::Bool(v.m.borrow().keys().all(|k| o.contains_key(k))), M::intersection => { let s = sel(&|k| o.contains_key(k)); it(self.to_it(s, false)?) } M::difference => { let s = sel(&|k| !o.contains_key(k)); it(self.to_it(s, false)?) } _ => { let s = sel(&|_| true); if let V::M(s) = &s { for k in o.keys() { s.m.borrow_mut().insert(K(k.0.clone()), V::Unit); } } it(self.to_it(s, false)?) } }
            }
            _ => return Ok(None),
        }))
    }
    fn optm(&mut self, r: &V, d: &Rc<Data>, m: M, a: &mut Vec<V>, h: Option<&syn::Type>, at: Home) -> R<Option<V>> {
        let o = d.tid == OPTION;
        let good = o == (d.var.get() == 1);
        let x = d.f.borrow().first().cloned().unwrap_or(V::Unit);
        let wrap = |v: V| if o { some(v) } else { ok(v) };
        Ok(Some(match m {
            M::is_some | M::is_ok => V::Bool(good), M::is_none | M::is_err => V::Bool(!good), M::is_some_and | M::is_ok_and => V::Bool(good && self.test(&a[0], x)?), M::is_none_or => V::Bool(!good || self.test(&a[0], x)?), M::is_err_and => V::Bool(!good && self.test(&a[0], x)?),
            M::unwrap => if good { x } else if o { return pn("called `Option::unwrap()` on a `None` value") } else { return pn(format!("called `Result::unwrap()` on an `Err` value: {}", self.debug(&x, false, |d| format!("{d:?}"))?)) },
            M::expect => if good { x } else { let s = self.txt(&a[0])?; return pn(if o { s.to_string() } else { format!("{s}: {}", self.debug(&x, false, |d| format!("{d:?}"))?) }) },
            M::unwrap_err | M::expect_err => if !good { x } else { return pn("called `Result::unwrap_err()` on an `Ok` value") },
            M::unwrap_or => if good { x } else { a.remove(0) }, M::unwrap_or_else => if good { x } else { self.call_v(&a[0], if o { vec![] } else { vec![x] })? },
            M::unwrap_or_default => if good { x } else { match h { Some(h) => self.default(h)?, None => return un("unwrap_or_default() with no known type") } },
            M::map => if good { wrap(self.call_v(&a[0], vec![x])?) } else { r.clone() }, M::map_err => if good { r.clone() } else { err(self.call_v(&a[0], vec![x])?) },
            M::map_or => if good { self.call_v(&a[1], vec![x])? } else { a.remove(0) }, M::map_or_else => if good { self.call_v(&a[1], vec![x])? } else { self.call_v(&a[0], if o { vec![] } else { vec![x] })? },
            M::and_then => if good { self.call_v(&a[0], vec![x])? } else { r.clone() },
            M::or => if good { r.clone() } else { a.remove(0) }, M::or_else => if good { r.clone() } else { self.call_v(&a[0], if o { vec![] } else { vec![x] })? },
            M::ok_or => if good { ok(x) } else { err(a.remove(0)) }, M::ok_or_else => if good { ok(x) } else { err(self.call_v(&a[0], vec![])?) },
            M::ok => if good { some(x) } else { none() }, M::err => if good { none() } else { some(x) },
            M::take if o => { let old = data(OPTION, d.var.get(), lift(d, at)); d.f.borrow_mut().clear(); d.var.set(0); old }
            M::replace | M::insert if o => { let old = data(OPTION, d.var.get(), lift(d, at)); let v = a.remove(0); d.var.set(1); *d.f.borrow_mut() = vec![v.clone()]; if m == M::insert { if v.is_obj() || v.is_ptr() { v } else { V::PField(d.clone(), 0) } } else { old } }
            M::get_or_insert => { if !good { d.var.set(1); *d.f.borrow_mut() = vec![a.remove(0)]; } let v = d.f.borrow()[0].clone(); if v.is_obj() { v } else { V::PField(d.clone(), 0) } }
            M::get_or_insert_with => { if !good { let v = self.call_v(&a[0], vec![])?; d.var.set(1); *d.f.borrow_mut() = vec![v]; } let v = d.f.borrow()[0].clone(); if v.is_obj() { v } else { V::PField(d.clone(), 0) } }
            M::filter if o => if good && self.test(&a[0], x)? { r.clone() } else { none() },
            M::inspect => { if good { self.call_v(&a[0], vec![x])?; } r.clone() } M::inspect_err => { if !good { self.call_v(&a[0], vec![x])?; } r.clone() }
            M::copied | M::cloned => if good { let x = self.strip(x); wrap(self.cloned(&x)?) } else { r.clone() },
            M::iter | M::iter_mut => it(self.to_it(r.clone(), m == M::iter_mut)?),
            M::zip if o => match &a[0] { V::D(e) if good && e.var.get() == 1 => some(tuple(vec![x, e.f.borrow()[0].clone()])), _ => none() }, M::flatten => if good { x } else { r.clone() },
            _ => return Ok(None),
        }))
    }
}
