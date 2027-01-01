fn bi(i: It) -> Box<It> { Box::new(i) }
impl In {
    pub fn to_it(&mut self, v: V, mutp: bool) -> R<It> {
        Ok(match v {
            V::It(i) => match Rc::try_unwrap(i) { Ok(c) => c.into_inner(), Err(i) => It::Dyn(V::It(i)) },
            V::A(a) => It::Arr(a, 0, mutp),
            V::Range(r) => {
                let (a, b) = (self.d(r.0.clone()), self.d(r.1.clone()));
                match (&a, &b) {
                    (V::Int(a, t), V::Int(b, u)) => It::Range(*a, *b + r.2 as i64, if *t == T::Lit { *u } else { *t }),
                    (V::Int(a, t), V::Unit) => It::Range(*a, i64::MAX, *t),
                    (V::W(x), y) | (y, V::W(x)) => { let (Some(a), Some(b)) = (x.with(&a), if let V::Unit = y { x.with(&crate::wide::limit(x.name(), "MAX").unwrap_or(V::Unit)) } else { x.with(&b) }) else { return un("iterating this range") }; let Some(b) = (if r.2 { b.next() } else { Some(b) }) else { return un("a range up to the last number there is") }; It::Wide(a, b, false) }
                    (V::Char(a), V::Char(b)) => It::Own((*a..=*b).filter(|c| r.2 || c != b).map(V::Char).collect()),
                    _ => return un("iterating this range"),
                }
            }
            V::M(m) => {
                let keys: Vec<V> = m.m.borrow().keys().map(|k| k.0.clone()).collect();
                It::Own(if m.set { keys.into() } else {
                    let vals: Vec<V> = m.m.borrow().values().cloned().collect();
                    keys.into_iter().zip(vals).map(|(k, v)| { let v = if mutp && !v.is_obj() { V::PMap(Rc::new((m.clone(), k.clone()))) } else { v }; tuple(vec![k, v]) }).collect()
                })
            }
            V::D(ref d) if d.tid == OPTION || d.tid == RESULT => It::Own(if (d.tid == OPTION) == (d.var.get() == 1) { d.f.borrow().iter().map(|x| if mutp && !x.is_obj() && !x.is_ptr() { V::PField(d.clone(), 0) } else { x.clone() }).collect() } else { VecDeque::new() }),
            V::Ext(ref x) if x.opens() && x.vt.key.is_empty() => { let v = self.d(v); return self.to_it(v, mutp); }
            V::Ext(ref x) if !x.vt.key.is_empty() && self.p.method(x.vt.name(), "next").is_some() => It::Dyn(v),
            V::Ext(ref x) if !x.vt.key.is_empty() && self.p.method(x.vt.name(), "into_iter").is_some() => { let f = self.p.method(x.vt.name(), "into_iter").unwrap(); let v = self.call(f, vec![v.clone()])?; return self.to_it(v, mutp); }
            // `&*x`, where `x` has a `Deref` of its own.
            V::Ext(ref x) if !x.vt.key.is_empty() && x.open().is_some_and(|o| matches!(&o, V::D(d) if self.deref_fn(d.tid).is_some())) => { let Some(V::D(d)) = x.open() else { unreachable!() }; let g = if mutp { self.deref_mut_fn(d.tid) } else { None }.or(self.deref_fn(d.tid)).unwrap(); let t = self.call(g, vec![v.clone()])?; return self.to_it(t, mutp); }
            // The same for a type of another crate of ours.
            V::Ext(ref x) if !x.vt.key.is_empty() && x.vt.deref.is_some() && x.open().is_some_and(|o| matches!(&o, V::D(_)) && self.elsewhere(&o, &v, "next").is_some()) => { let t = x.derefs(false).unwrap(); return self.to_it(t, mutp); }
            V::Ext(_) => { let h = self.host.clone(); match h.method(self, &v, "into_iter", &mut vec![], None) { Some(r) => { let r = r?; if let V::Ext(_) = &r { It::Dyn(r) } else { return self.to_it(r, mutp); } } None => It::Dyn(v) } }
            V::D(ref d) => { let n = self.p.types[d.tid as usize].key.clone(); if self.p.method(&n, "next").is_none() { if let Some(f) = self.p.method(&n, "into_iter") { let v = self.call(f, vec![v.clone()])?; return self.to_it(v, mutp); } if let Some(f) = self.deref_fn(d.tid) { let v = self.call(f, vec![v.clone()])?; return self.to_it(v, mutp); } } It::Dyn(v) }
            _ => return un("iterating this value"),
        })
    }
    fn rev(&mut self, i: It) -> R<It> {
        Ok(match i { It::Range(a, b, t) => It::RevRange(a, b, t), It::RevRange(a, b, t) => It::Range(a, b, t), It::Wide(a, b, r) => It::Wide(a, b, !r), mut i => { let mut v = self.drain(&mut i)?; v.reverse(); It::Own(v.into()) } })
    }
    pub fn drain(&mut self, i: &mut It) -> R<Vec<V>> { let mut v = vec![]; while let Some(x) = self.next(i)? { v.push(x); } Ok(v) }
    fn test(&mut self, f: &V, x: V) -> R<bool> { match self.call_v(f, vec![x])? { V::Bool(b) => Ok(b), v => match self.d(v) { V::Bool(b) => Ok(b), _ => un("predicate") } } }

    pub fn next(&mut self, i: &mut It) -> R<Option<V>> {
        Ok(match i {
            It::Range(a, b, t) => if a < b { *a += 1; Some(V::Int(*a - 1, *t)) } else { None },
            It::RevRange(a, b, t) => if a < b { *b -= 1; Some(V::Int(*b, *t)) } else { None }, It::Wide(a, b, back) => a.step(b, *back),
            It::Arr(a, k, m) => { if let Some(x) = a.v.get(*k) { *k += 1; Some(if *m && !x.is_obj() && !x.is_ptr() { V::PIdx(a.clone(), *k as u32 - 1) } else { x }) } else { None } }
            It::Own(q) => q.pop_front(),
            It::Chars(s, k) => match s[*k..].chars().next() { Some(c) => { *k += c.len_utf8(); Some(V::Char(c)) } None => None },
            It::Indices(s, k) => match s[*k..].chars().next() { Some(c) => { *k += c.len_utf8(); Some(tuple(vec![V::Int((*k - c.len_utf8()) as i64, T::Usize), V::Char(c)])) } None => None },
            It::Parts(s, at, cut) => {
                let Some(p) = *at else { return Ok(None) }; let rest = &s[p..];
                let (from, to, next) = match cut {
                    Cut::Lines => { if rest.is_empty() { *at = None; return Ok(None); } match rest.find('\n') { Some(n) => (0, if rest[..n].ends_with('\r') { n - 1 } else { n }, Some(n + 1)), None => (0, rest.len(), None) } }
                    Cut::White => { let t = rest.trim_start(); if t.is_empty() { *at = None; return Ok(None); } let from = rest.len() - t.len(); let n = t.find(char::is_whitespace).unwrap_or(t.len()); (from, from + n, Some(from + n)) }
                    Cut::At(q) => { let q = q.clone(); match self.found(rest, &q, 1, false)?.first() { Some((x, y)) => (0, *x, Some(*y)), None => (0, rest.len(), None) } }
                };
                *at = next.map(|n| p + n); Some(V::Str(s.sub(&s[p + from..p + to])))
            }
            It::Map(i, f) => match self.next(i)? { Some(x) => Some(self.call_v(f, vec![x])?), None => None },
            It::Filter(i, f) => loop { match self.next(i)? { Some(x) => if self.test(f, x.clone())? { break Some(x); }, None => break None } },
            It::FilterMap(i, f) => loop { match self.next(i)? { Some(x) => if let V::D(d) = self.call_v(f, vec![x])? { if d.var.get() == (d.tid == OPTION) as u32 { break Some(d.f.borrow()[0].clone()); } }, None => break None } },
            It::FlatMap(i, f, cur) => loop {
                if let Some(c) = cur { if let Some(x) = self.next(c)? { break Some(x); } *cur = None; }
                match self.next(i)? { Some(x) => { let (v, all) = match f { Some(V::Bool(m)) => (x, *m), Some(f) => (self.call_v(f, vec![x])?, false), None => (x, false) }; *cur = Some(bi(self.to_it(v, all)?)); } None => break None }
            },
            It::Enumerate(i, n) => match self.next(i)? { Some(x) => { *n += 1; Some(tuple(vec![V::Int(*n - 1, T::Usize), x])) } None => None },
            It::Zip(a, b) => match self.next(a)? { Some(x) => self.next(b)?.map(|y| tuple(vec![x, y])), None => None },
            It::Take(i, n) => if *n == 0 { None } else { *n -= 1; self.next(i)? },
            It::Skip(i, n) => { while *n > 0 { *n -= 1; if self.next(i)?.is_none() { return Ok(None); } } self.next(i)? }
            It::Chain(a, b, second) => { if !*second { if let Some(x) = self.next(a)? { return Ok(Some(x)); } *second = true; } self.next(b)? }
            It::TakeWhile(i, f, done) => if *done { None } else { match self.next(i)? { Some(x) => if self.test(f, x.clone())? { Some(x) } else { *done = true; None }, None => None } },
            It::SkipWhile(i, f, started) => loop { match self.next(i)? { Some(x) => { if *started || !self.test(f, x.clone())? { *started = true; break Some(x); } } None => break None } },
            It::MapWhile(i, f, done) => if *done { None } else { match self.next(i)? { Some(x) => { let r = self.call_v(f, vec![x])?; match self.d(r) { V::D(d) if d.var.get() == 1 => { let x = d.f.borrow()[0].clone(); Some(x) } _ => { *done = true; None } } } None => None } },
            It::Inspect(i, f) => match self.next(i)? { Some(x) => { self.call_v(f, vec![x.clone()])?; Some(x) } None => None },
            It::Cycle(whole, i) => match self.next(i)? { Some(x) => Some(x), None => { **i = whole.dup(); self.next(i)? } },
            It::StepBy(i, n, first) => { if *first { *first = false; } else { for _ in 1..*n { if self.next(i)?.is_none() { return Ok(None); } } } self.next(i)? }
            It::Peek(i, p) => match p.take() { Some(x) => x, None => self.next(i)? },
            It::Cloned(i) => match self.next(i)? { Some(x) => { let x = self.strip(x); Some(self.cloned(&x)?) } None => None },
            It::RepeatWith(f) => Some(self.call_v(f, vec![])?),
            It::Repeat(v) => { let v = v.clone(); Some(self.cloned(&v)?) }
            It::FromFn(f) => { let r = self.call_v(f, vec![])?; let V::D(d) = self.d(r) else { return un("what this closure gives") }; if d.var.get() == 1 { Some(d.f.borrow()[0].clone()) } else { None } }
            It::After(x, f) => match x.take() { Some(v) => { let r = self.call_v(f, vec![v.clone()])?; let V::D(d) = self.d(r) else { return un("what this closure gives") }; *x = if d.var.get() == 1 { Some(d.f.borrow()[0].clone()) } else { None }; Some(v) } None => None },
            It::Dyn(v) => match v {
                V::It(rc) => { let rc = rc.clone(); let mut inner = std::mem::replace(&mut *rc.borrow_mut(), It::Own(VecDeque::new())); let r = self.next(&mut inner); *rc.borrow_mut() = inner; r? }
                V::Ext(x) if x.vt.key.is_empty() || self.p.method(x.vt.name(), "next").is_none() => { let v = v.clone(); let h = self.host.clone(); match h.method(self, &v, "next", &mut vec![], None) { Some(r) => match r? { V::D(d) if d.var.get() == 1 => { let x = d.f.borrow()[0].clone(); Some(x) } _ => None }, None => return un(format!("iterating {}", self.type_name(&v))) } }
                v => { let v = v.clone(); let r = self.user(&v, "next", vec![v.clone()])?; match self.d(r) { V::D(d) if d.var.get() == 1 => { let x = d.f.borrow()[0].clone(); Some(x) } _ => None } }
            },
        })
    }

    /// How many are left, of one that knows.
    pub fn left(i: &It) -> Option<usize> {
        Some(match i {
            It::Range(a, b, _) | It::RevRange(a, b, _) => (b - a).max(0) as usize, It::Wide(a, b, _) => a.left(*b), It::Own(q) => q.len(), It::Arr(a, k, _) => a.v.len().saturating_sub(*k),
            It::Map(i, _) | It::Inspect(i, _) | It::Enumerate(i, _) | It::Cloned(i) => Self::left(i)?, It::Zip(a, b) => Self::left(a)?.min(Self::left(b)?),
            It::Take(i, n) => Self::left(i)?.min(*n), It::Skip(i, n) => Self::left(i)?.saturating_sub(*n), It::Peek(i, p) => Self::left(i)? + matches!(p, Some(Some(_))) as usize,
            It::StepBy(i, n, first) => { let l = Self::left(i)?; if *first { l.div_ceil(*n) } else { l / n } } It::Dyn(V::It(i)) => Self::left(&i.borrow())?, _ => return None,
        })
    }
    /// How many it may still give: at least, and at most.
    pub fn hint(i: &It) -> (usize, Option<usize>) {
        if let Some(n) = Self::left(i) { return (n, Some(n)); }
        match i {
            It::Filter(i, _) | It::FilterMap(i, _) | It::SkipWhile(i, ..) => (0, Self::hint(i).1), It::TakeWhile(_, _, true) | It::MapWhile(_, _, true) => (0, Some(0)), It::TakeWhile(i, ..) | It::MapWhile(i, ..) => (0, Self::hint(i).1),
            It::Map(i, _) | It::Inspect(i, _) | It::Enumerate(i, _) | It::Cloned(i) => Self::hint(i), It::Dyn(V::It(i)) => Self::hint(&i.borrow()),
            It::Chars(s, k) | It::Indices(s, k) => { let n = s.len().saturating_sub(*k); (n.div_ceil(4), Some(n)) }
            It::Chain(a, b, _) => { let (a, b) = (Self::hint(a), Self::hint(b)); (a.0.saturating_add(b.0), a.1.zip(b.1).and_then(|(a, b)| a.checked_add(b))) }
            It::Zip(a, b) => { let (a, b) = (Self::hint(a), Self::hint(b)); (a.0.min(b.0), match (a.1, b.1) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }) }
            It::Take(i, n) => { let h = Self::hint(i); (h.0.min(*n), Some(h.1.map_or(*n, |h| h.min(*n)))) } It::Skip(i, n) => { let h = Self::hint(i); (h.0.saturating_sub(*n), h.1.map(|h| h.saturating_sub(*n))) }
            It::RepeatWith(_) | It::Repeat(_) => (usize::MAX, None),
            _ => (0, None),
        }
    }
    /// The last one that is left. A closure is only asked about what comes out of it.
    pub fn from_end(&mut self, i: &mut It) -> R<Option<V>> {
        fn whose(i: &It) -> &'static str { match i { It::Dyn(V::Ext(x)) => x.vt.rust(), It::Enumerate(i, _) | It::Take(i, _) | It::Skip(i, _) | It::StepBy(i, ..) | It::Peek(i, _) => whose(i), It::Dyn(V::It(_)) => "a borrowed one", _ => "this iterator" } }
        fn asks(i: &It) -> bool { match i { It::Range(..) | It::RevRange(..) | It::Wide(..) | It::Arr(..) | It::Own(_) | It::Chars(..) | It::Indices(..) => false, It::Parts(_, _, c) => matches!(c, Cut::At(V::Clo(_) | V::FnP(_))), It::Enumerate(i, _) | It::Take(i, _) | It::Skip(i, _) | It::StepBy(i, ..) | It::Peek(i, _) | It::Cloned(i) => asks(i), It::Zip(a, b) | It::Chain(a, b, _) => asks(a) || asks(b),
            It::Dyn(V::It(i)) => i.try_borrow().map_or(true, |i| asks(&i)),
            // One of `std` that goes over something that is there.
            It::Dyn(V::Ext(x)) => !["core::slice::iter::", "alloc::vec::into_iter::", "alloc::collections::", "core::str::iter::"].iter().any(|s| x.vt.rust().starts_with(s)), _ => true } }
        Ok(match i {
            It::Range(a, b, t) => if a < b { *b -= 1; Some(V::Int(*b, *t)) } else { None },
            It::RevRange(a, b, t) => if a < b { *a += 1; Some(V::Int(*a - 1, *t)) } else { None }, It::Wide(a, b, back) => a.step(b, !*back),
            It::Own(q) => q.pop_back(),
            It::Map(i, f) => match self.from_end(i)? { Some(x) => Some(self.call_v(f, vec![x])?), None => None },
            It::Filter(i, f) => loop { match self.from_end(i)? { Some(x) => if self.test(f, x.clone())? { break Some(x); }, None => break None } },
            It::FilterMap(i, f) => loop { match self.from_end(i)? { Some(x) => if let V::D(d) = self.call_v(f, vec![x])? { if d.var.get() == (d.tid == OPTION) as u32 { break Some(d.f.borrow()[0].clone()); } }, None => break None } },
            It::Inspect(i, f) => match self.from_end(i)? { Some(x) => { self.call_v(f, vec![x.clone()])?; Some(x) } None => None },
            It::Cloned(i) => match self.from_end(i)? { Some(x) => { let x = self.strip(x); Some(self.cloned(&x)?) } None => None },
            It::Chain(a, b, _) => match self.from_end(b)? { Some(x) => Some(x), None => self.from_end(a)? },
            It::Dyn(V::It(rc)) => { let rc = rc.clone(); let mut inner = std::mem::replace(&mut *rc.borrow_mut(), It::Own(VecDeque::new())); let r = self.from_end(&mut inner); *rc.borrow_mut() = inner; r? }
            i if !asks(i) => { let mut l: VecDeque<V> = self.drain(i)?.into(); let x = l.pop_back(); *i = It::Own(l); x }
            i => return un(format!("the last one of {}", whose(i))),
        })
    }

    /// Adaptors and consumers. `Ok(None)` means "not an iterator method".
    fn iter_method(&mut self, i: It, m: M, a: &mut Vec<V>, h: Option<&syn::Type>) -> R<Option<V>> {
        let mut i = i;
        let n = |v: &V| if let V::Int(n, _) = crate::rt::look(v.clone()) { n as usize } else { crate::value::doubt(); 0 };
        let mut f = || a.remove(0);
        Ok(Some(match m {
            M::iter | M::into_iter | M::iter_mut | M::fuse => it(i),
            M::map => it(It::Map(bi(i), f())), M::filter => it(It::Filter(bi(i), f())), M::filter_map => it(It::FilterMap(bi(i), f())),
            M::flat_map => { let g = f(); it(It::FlatMap(bi(i), Some(g), None)) }
            M::eq | M::ne | M::cmp => { let o = f(); let mut o = self.to_it(o, false)?; let (a, b) = (self.drain(&mut i)?, self.drain(&mut o)?); if m == M::cmp { ord(self.cmp_all(&a, &b)?) } else { V::Bool(self.eq_all(&a, &b)? == (m == M::eq)) } }
            M::flatten => it(It::FlatMap(bi(i), None, None)), M::flatten_mut => it(It::FlatMap(bi(i), Some(V::Bool(true)), None)),
            M::enumerate => it(It::Enumerate(bi(i), 0)), M::rev => it(self.rev(i)?),
            M::zip => { let o = f(); let o = self.to_it(o, false)?; it(It::Zip(bi(i), bi(o))) }
            M::chain => { let o = f(); let o = self.to_it(o, false)?; it(It::Chain(bi(i), bi(o), false)) }
            M::take => it(It::Take(bi(i), n(&f()))), M::skip => it(It::Skip(bi(i), n(&f()))), M::step_by => it(It::StepBy(bi(i), n(&f()), true)),
            M::take_while => it(It::TakeWhile(bi(i), f(), false)), M::skip_while => it(It::SkipWhile(bi(i), f(), false)),
            M::peekable => it(It::Peek(bi(i), None)), M::cloned | M::copied => it(It::Cloned(bi(i))),
            M::count => us(self.drain(&mut i)?.len()),
            M::last => opt(self.drain(&mut i)?.pop()),
            M::len => match Self::left(&i) { Some(n) => us(n), None => return un("how many this iterator gives") },
            // Of one that sits in a variable: see `method_in`.
            M::next_back | M::nth_back => return un("the last one of this"),
            M::nth => { let k = n(&f()); for _ in 0..k { if self.next(&mut i)?.is_none() { return Ok(Some(none())); } } opt(self.next(&mut i)?) }
            M::sum | M::product => {
                let t = h.map(|h| self.wanted(h)).unwrap_or_default();
                let op = if m == M::sum { Op::Add } else { Op::Mul };
                let one = (m == M::product) as i64;
                let mut acc = if t.starts_with('f') { if t == "f32" { V::F32(one as f32) } else { V::F(one as f64) } } else { let mut v = V::Int(one, T::parse(&t).unwrap_or(T::Lit)); crate::wide::typed(&mut v, &t); v };
                // Into an `Option` or a `Result`: up to the first one that has nothing to add.
                let (mut wrap, mut first) = (match t.as_str() { "Option" => Some(some as fn(V) -> V), "Result" => Some(ok as fn(V) -> V), _ => None }, true);
                while let Some(x) = self.next(&mut i)? { let mut x = self.d(x);
                    if let (V::D(d), true) = (&x, first || wrap.is_some()) { if d.tid == OPTION || d.tid == RESULT { if d.var.get() == (d.tid == RESULT) as u32 { return Ok(Some(x)); } wrap = Some(if d.tid == OPTION { some } else { ok }); let y = d.f.borrow()[0].clone(); x = self.d(y); } }
                    first = false; acc = match (&acc, &x) { (V::Int(k, T::Lit), V::F32(y)) => { let k = *k as f32; self.bin(op, V::F32(k), V::F32(*y))? } (V::Int(k, T::Lit), V::F(y)) => { let k = *k as f64; self.bin(op, V::F(k), V::F(*y))? } _ => self.bin(op, acc, x)? }; }
                match wrap { Some(w) => w(acc), None => acc }
            }
            M::fold => { let mut acc = f(); let g = f(); while let Some(x) = self.next(&mut i)? { acc = self.call_v(&g, vec![acc, x])?; } acc }
            M::map_while => it(It::MapWhile(bi(i), f(), false)), M::inspect => it(It::Inspect(bi(i), f())),
            M::cycle => { let whole = i.dup(); it(It::Cycle(bi(whole), bi(i))) }
            M::reduce => { let g = f(); let Some(mut acc) = self.next(&mut i)? else { return Ok(Some(none())) }; while let Some(x) = self.next(&mut i)? { acc = self.call_v(&g, vec![acc, x])?; } some(acc) }
            M::rfold => { let mut acc = f(); let g = f(); let mut i = self.rev(i)?; while let Some(x) = self.next(&mut i)? { acc = self.call_v(&g, vec![acc, x])?; } acc }
            M::rfind => { let g = f(); let mut i = self.rev(i)?; while let Some(x) = self.next(&mut i)? { if self.test(&g, x.clone())? { return Ok(Some(some(x))); } } none() }
            M::rposition => { let g = f(); let l = self.drain(&mut i)?; for (k, x) in l.into_iter().enumerate().rev() { if self.test(&g, x)? { return Ok(Some(some(us(k)))); } } none() }
            M::try_fold | M::try_for_each => {
                let mut acc = if m == M::try_fold { f() } else { V::Unit }; let g = f();
                // With nothing to go over, only its type says what a good end looks like.
                let mut good = h.map(|h| self.wanted(h)).and_then(|t| match t.as_str() { "Option" => Some(some as fn(V) -> V), "Result" => Some(ok), _ => None });
                while let Some(x) = self.next(&mut i)? {
                    let r = self.call_v(&g, if m == M::try_fold { vec![acc, x] } else { vec![x] })?;
                    let V::D(d) = self.d(r.clone()) else { return un("what this closure gives") };
                    match (d.tid, d.var.get()) { (RESULT, 0) => good = Some(ok), (OPTION, 1) => good = Some(some), (RESULT | OPTION, _) => return Ok(Some(r)), _ => return un("what this closure gives") }
                    acc = d.f.borrow()[0].clone();
                }
                match good { Some(w) => w(acc), None => return un("an end without knowing what to give") }
            }
            M::any => { let g = f(); while let Some(x) = self.next(&mut i)? { if self.test(&g, x)? { return Ok(Some(V::Bool(true))); } } V::Bool(false) }
            M::all => { let g = f(); while let Some(x) = self.next(&mut i)? { if !self.test(&g, x)? { return Ok(Some(V::Bool(false))); } } V::Bool(true) }
            M::find => { let g = f(); while let Some(x) = self.next(&mut i)? { if self.test(&g, x.clone())? { return Ok(Some(some(x))); } } none() }
            M::find_map => { let g = f(); opt(self.next(&mut It::FilterMap(bi(i), g))?) }
            M::position => { let g = f(); let mut k = 0; while let Some(x) = self.next(&mut i)? { if self.test(&g, x)? { return Ok(Some(some(us(k)))); } k += 1; } none() }
            M::for_each => { let g = f(); while let Some(x) = self.next(&mut i)? { self.call_v(&g, vec![x])?; } V::Unit }
            M::min | M::max | M::min_by | M::max_by | M::min_by_key | M::max_by_key => {
                let g = if a.is_empty() { V::Unit } else { a.remove(0) };
                let want_max = matches!(m, M::max | M::max_by | M::max_by_key);
                let mut best: Option<(V, V)> = None;
                while let Some(x) = self.next(&mut i)? {
                    // What comes out may be a `&mut` to a number, so that stays as it is.
                    let k = if matches!(m, M::min_by_key | M::max_by_key) { self.call_v(&g, vec![x.clone()])? } else { self.strip(x.clone()) };
                    best = Some(match best { None => (k, x), Some((bk, bx)) => {
                        let o = if matches!(m, M::min_by | M::max_by) { let v = self.call_v(&g, vec![bk.clone(), k.clone()])?; self.ordering(&v)? } else { self.cmp(&bk, &k)? };
                        if if want_max { o.is_gt() } else { o.is_le() } { (bk, bx) } else { (k, x) }
                    } });
                }
                opt(best.map(|b| b.1))
            }
            M::partition => { let g = f(); let (mut x, mut y) = (vec![], vec![]); while let Some(v) = self.next(&mut i)? { if self.test(&g, v.clone())? { x.push(v) } else { y.push(v) } } tuple(vec![arr(x), arr(y)]) }
            M::unzip => { let (mut x, mut y) = (vec![], vec![]); while let Some(p) = self.next(&mut i)? { let V::D(d) = self.d(p) else { return un("unzip") }; let d = d.f.borrow(); if d.len() != 2 { return un("unzip"); } x.push(d[0].clone()); y.push(d[1].clone()); } tuple(vec![arr(x), arr(y)]) }
            M::collect => self.collect(i, h)?,
            _ => return Ok(None),
        }))
    }
    fn collect(&mut self, mut i: It, h: Option<&syn::Type>) -> R {
        let t = h.map(|h| self.wanted(h)).unwrap_or_default();
        Ok(match t.as_str() {
            "String" => { let mut s = String::new(); while let Some(x) = self.next(&mut i)? { match self.d(x) { V::Char(c) => s.push(c), x => match crate::rt::str_arg(&x) { Some(t) => s.push_str(&t), None => return un("collect into String") } } } string(s) }
            "Box" | "Rc" | "Arc" | "Cow" if h.and_then(|h| generic(h, 0)).map_or(false, |t| ty_name(t) == "str") => { let s: syn::Type = syn::parse_quote!(String); let V::S(s) = self.collect(i, Some(&s))? else { return un("collect") }; let s = sstr(&s.borrow()); s }
            "PathBuf" => { let mut p = std::path::PathBuf::new(); while let Some(x) = self.next(&mut i)? { let x = self.d(x); match str_of(&x) { Some(s) => p.push(&*s), None => match &x { V::Ext(e) if e.is_a(crate::value::id_of::<std::path::PathBuf>()) => p.push(unsafe { &*e.find::<std::path::PathBuf>().unwrap() }), _ => return un("collect into PathBuf") } } } crate::rt::Of::own(p) }
            "()" => { self.drain(&mut i)?; V::Unit }
            "HashMap" | "BTreeMap" => { let mut m = BTreeMap::new(); while let Some(x) = self.next(&mut i)? { let V::D(d) = self.d(x) else { return un("collect into a map") }; let d = d.f.borrow(); if d.len() != 2 { return un("collect into a map"); } m.insert(K(d[0].clone()), d[1].clone()); } map(m, false) }
            "HashSet" | "BTreeSet" => { let mut m = BTreeMap::new(); while let Some(x) = self.next(&mut i)? { m.insert(K(self.d(x)), V::Unit); } map(m, true) }
            "Result" | "Option" => {
                let mut v = vec![];
                while let Some(x) = self.next(&mut i)? { let x = self.d(x); let V::D(d) = &x else { return un("collect") }; if (d.tid == RESULT) == (d.var.get() == 0) { v.push(d.f.borrow()[0].clone()); } else { return Ok(x); } }
                let inner = self.collect(It::Own(v.into()), h.and_then(|h| generic(h, 0)))?;
                if t == "Result" { ok(inner) } else { some(inner) }
            }
            _ => {
                // The app's own `FromIterator`.
                if let Some(f) = self.p.resolve_ty("", &t).and_then(|x| self.p.method(&self.p.types[x as usize].key, "from_iter")) { return self.call(f, vec![it(i)]); }
                if !matches!(t.as_str(), "" | "_" | "Vec" | "VecDeque" | "Box" | "Rc" | "Arc" | "Cow") && !self.p.aliases.contains_key(&t) { let g = self.host.clone(); if let Some(r) = g.call(self, &format!("collect::{}", crate::prog::norm(h.unwrap())), &mut vec![it(i)], None) { return r; } return un(format!("collect into {t}")); }
                arr(self.drain(&mut i)?)
            }
        })
    }
}
