//! What compiled code needs for every type: out of a value, into a value, and back into
//! its place after an edit.
//!
//! All of it is written as methods of the type itself, for one reason. rustc puts the machine
//! code of a method next to what else belongs to its `Self`, and that of a function `f::<T>`
//! next to the function: all types in one place, which is made again as a whole as soon as one
//! of them changes.
use crate::rt::*;
use crate::value::*;

pub trait Of: Sized {
    /// Hand a value to the interpreter: a plain one as it is, the rest by address.
    fn own(x: Self) -> V { match Self::PLAIN { Some(p) => (p.to)(x), None => Ext::own(x, Self::VT) } }
    fn own_as(x: Self, next: fn() -> &'static Vt) -> V { Ext::own(x, pointing(Self::VT, next)) }
    fn shared(x: &Self) -> V { match Self::PLAIN { Some(p) => (p.by)(x), None => copy_of(x as *const Self as *const (), Self::VT) } }
    fn lend(x: &Self, shared: bool) -> V { match Self::PLAIN { Some(p) => if id_of::<Self>() == id_of::<String>() { string_at(unsafe { &*(x as *const Self as *const String) }, shared) } else { (p.by)(x) }, None => Ext::lend(x as *const Self as *const (), Self::VT, shared) } }
    fn lent(x: &Self, shared: bool) -> V { Ext::lend(x as *const Self as *const (), Self::VT, shared) }
    /// And back.
    fn take(v: V) -> Option<Self> { Self::taken(v, Self::HOW) }
    fn copied(v: V) -> Option<Self> {
        if let Some(g) = copy_as(&v, Self::PLAIN.is_some(), id_of::<Self>()) { let x = unsafe { g.get() }; if x.is_some() || !may_take() { return x; } if let V::Ext(x) = &v { if x.whole_or_kept() { return x.take::<Self>(); } } return None; }
        if let Some(p) = Self::PLAIN { return (p.from)(look(v)); }
        let Some(m) = Self::MINE else { return miss::<Self, Self>(&v) };
        let r = (m.copy)(v.clone()); if r.is_none() { note_miss(&v, std::any::type_name::<Self>()); } r
    }
    fn arg(v: V, mutable: bool) -> Option<Arg<Self>> {
        if let Some(p) = Self::ptr_to(&v) { return Some(Arg::Ptr(p, v, mutable)); }
        // Ours is one, too.
        if let (V::S(s), true) = (&v, id_of::<Self>() == id_of::<String>()) { return Some(Arg::Ptr(s.place() as *mut Self, v, mutable)); }
        if let Some(a) = Self::PLAIN { return match (a.from)(look(v.clone())) { Some(x) => Some(Arg::Own(Some(x), v, Back::By(a.to))), None => None }; }
        match (Self::MINE?.build)(v.clone()) { Some(x) => Some(Arg::Own(Some(x), v, Back::Open(Self::VT))), None => None }
    }
    fn fits(v: &V, by_ref: bool) -> bool { fits_as(v, id_of::<Self>(), match Self::PLAIN { Some(a) => Some(a.ok), None => None }, match Self::MINE { Some(b) => Some((b.me, b.key)), None => None }, by_ref) }
    /// All of it at once, if it already is one.
    fn whole(v: &V) -> Option<Self> { if let V::Ext(x) = v { if is_lent() { unsafe { x.clone_as(id_of::<Self>()).get() } } else { x.take::<Self>() } } else { None } }
    fn is_whole(v: &V) -> bool { matches!(v, V::Ext(x) if x.is::<Self>()) }
    fn ptr_to(v: &V) -> Option<*mut Self> { if let V::Ext(x) = v { x.find::<Self>() } else { None } }
    /// A slice of elements that already lie next to each other in memory.
    fn row(v: &V) -> Option<&'static [Self]> where Self: 'static { <Self as Of>::row_at(v).map(|(p, n)| unsafe { std::slice::from_raw_parts(p, n) }) }
    fn row_at(v: &V) -> Option<(*const Self, usize)> {
        // Maybe behind a pointer to it.
        let v = look(v.clone());
        let V::A(a) = &v else { return None };
        if a.v.is_view() { return a.v.ends(id_of::<Self>()).map(|(p, n)| (p as *const Self, n)); }
        let a = a.v.borrow();
        let V::Ext(f) = a.first()? else { return None };
        let (p, n) = (f.addr() as *const Self, std::mem::size_of::<Self>());
        if n == 0 || !a.iter().enumerate().all(|(i, v)| matches!(v, V::Ext(e) if e.at(unsafe { p.add(i) } as *const (), id_of::<Self>()))) { return None; }
        f.sync();
        // Writing back may have moved it.
        Some((f.addr() as *const Self, a.len()))
    }
    /// An `[X; n]`, whatever the `n`.
    fn array_at(v: &V) -> Option<*mut [Self]> {
        let V::Ext(x) = v else { return None }; let size = std::mem::size_of::<Self>();
        let (name, me) = (x.vt.rust(), std::any::type_name::<Self>());
        if size == 0 || x.vt.size % size != 0 || x.vt.align != std::mem::align_of::<Self>() { return None; }
        let n: usize = name.strip_prefix('[')?.strip_prefix(me)?.strip_prefix("; ")?.strip_suffix(']')?.parse().ok()?;
        if n == 0 || n * size != x.vt.size { return None; }
        Some(std::ptr::slice_from_raw_parts_mut(x.find_as(x.vt.id)? as *mut Self, n))
    }
    /// The same to be changed right there, and what has to look again afterwards.
    fn row_mut(v: &V) -> Option<(*mut [Self], V)> {
        let l = look(v.clone()); let V::A(a) = &l else { return None };
        if let Some(x) = a.v.place() { if x.shared { return None; } let (p, n) = a.v.ends(id_of::<Self>())?; return Some((std::ptr::slice_from_raw_parts_mut(p as *mut Self, n), V::Ext(x))); }
        let top = { let a = a.v.borrow(); let V::Ext(f) = a.first()? else { return None }; let top = f.top()?; if !a.iter().all(|x| matches!(x, V::Ext(e) if e.top().map_or(false, |t| std::rc::Rc::ptr_eq(&t, &top)))) { return None; } top };
        let (p, n) = <Self as Of>::row_at(&l)?;
        Some((std::ptr::slice_from_raw_parts_mut(p as *mut Self, n), V::Ext(top)))
    }
    /// For containers and maps: the value itself, or something we can build it from.
    fn or_whole(v: V, f: impl FnOnce(V) -> Option<Self>) -> Option<Self> { if <Self as Of>::is_whole(&v) { return Of::whole(&v); } f(v) }
    fn opt_from(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Option<Self>> { if <Option<Self> as Of>::is_whole(&v) { return Of::whole(&v); } if is_var(&v, OPTION, 0).is_some() { return Some(None); } f(is_var(&v, OPTION, 1)?).map(Some) }
    fn res_from<Y>(v: V, f: impl Fn(V) -> Option<Self>, g: impl Fn(V) -> Option<Y>) -> Option<Result<Self, Y>> { if <Result<Self, Y> as Of>::is_whole(&v) { return Of::whole(&v); } match is_var(&v, RESULT, 0) { Some(x) => f(x).map(Ok), None => g(is_var(&v, RESULT, 1)?).map(Err) } }
    fn vec_from(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { if <Vec<Self> as Of>::is_whole(&v) { return Of::whole(&v); } Of::all(list_of(v)?, f) }
    fn all(l: Vec<V>, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { let mut out = Vec::with_capacity(l.len()); for v in l { match f(v) { Some(x) => out.push(x), None => return None } } Some(out) }
    /// A reference that compiled code may keep.
    fn slice_from(v: V, from: impl Fn(V) -> Option<Self>) -> Option<&'static [Self]> where Self: 'static {
        if !stays_there(&v) { return Of::vec_from(v, from).map(|x| &*x.leak()); }
        if let Some(p) = <&'static [Self] as Of>::ptr_to(&v) { return Some(unsafe { *p }); }
        if let Some(p) = <Vec<Self> as Of>::ptr_to(&v) { if let V::Ext(e) = &v { e.keep(); } return Some(unsafe { &*p }); }
        // All of them are in the same piece of memory, which has to stay.
        if let Some(r) = <Self as Of>::row(&v) { keep_list(&look(v.clone())); return Some(r); }
        Of::vec_from(v, from).map(|x| &*x.leak())
    }
    fn pairs<B>(v: V, f: impl Fn(V) -> Option<Self>, g: impl Fn(V) -> Option<B>) -> Option<Vec<(Self, B)>> { let l = map_of(&v)?; let mut out = Vec::with_capacity(l.len()); for (k, v) in l { match (f(k), g(v)) { (Some(k), Some(v)) => out.push((k, v)), _ => return None } } Some(out) }
    fn singles(v: V, f: impl Fn(V) -> Option<Self>) -> Option<Vec<Self>> { if let V::A(a) = &look(v.clone()) { let l = a.v.borrow().clone(); return Of::all(l, f); } Of::all(map_of(&v)?.into_iter().map(|x| x.0).collect(), f) }
    fn path_from(v: V) -> Option<Self> where Self: From<String> { if let V::Ext(_) = &v { return Of::whole(&v).or_else(|| miss::<Self, Self>(&v)); } str_of(&v).map(|s| Self::from(s.to_string())) }
    /// `&Path` and `&OsStr`: the interpreter may still have it as text.
    fn path_arg(v: V) -> Option<Arg<Self>> where Self: From<String> {
        if let Some(p) = <Self as Of>::ptr_to(&v) { return Some(Arg::Ptr(p, v, false)); }
        let s = str_of(&v)?;
        Some(Arg::Own(Some(Self::from(s.to_string())), v, Back::No))
    }
    /// A function pointer that compiled code can call.
    fn fn_from(v: V, ty: &str) -> Option<Self> {
        let v = match v { V::FnP(i) => { let k = current().fns.get(i as usize)?.key.clone(); (reg().ptrs.iter().find(|p| p.0 == k && p.1 == ty)?.2)() } v => v };
        Of::whole(&v).or_else(|| miss::<Self, Self>(&v))
    }
    /// `&T` where `&dyn Trait` is needed.
    fn dyn_from(name: &str, v: V, whole: impl Fn(V) -> Option<Self>) -> Option<Self> {
        if !dyn_ok(name, &v) { return whole(v); }
        let g = reg();
        let d = g.dyns.iter().filter(|d| d.0 == name).find_map(|d| whole((d.1)(v.clone())?)).or_else(|| g.unbox.iter().filter(|b| b.0 == name && (b.1)(&v)).find_map(|b| whole((b.2)(v.clone())?))); d
    }
    /// It is borrowed if it lives elsewhere.
    fn cow_from(v: V, from: impl Fn(V) -> Option<Self>) -> Option<std::borrow::Cow<'static, Self>> where Self: Clone + 'static {
        if <std::borrow::Cow<'static, Self> as Of>::is_whole(&v) { return Of::whole(&v); }
        if let V::Ext(e) = &v { if !e.whole() { if let Some(p) = <Self as Of>::ptr_to(&v) { e.keep(); return Some(std::borrow::Cow::Borrowed(unsafe { &*p })); } } }
        from(v).map(std::borrow::Cow::Owned)
    }
    /// `Box<dyn Trait>`, by its name, also out of a value of ours that has the trait.
    fn box_from(name: &str, v: V) -> Option<Self> {
        if <Self as Of>::is_whole(&v) { return Of::whole(&v); }
        let g = reg();
        let r = g.boxes.iter().filter(|d| d.0 == name).find_map(|d| Of::whole(&(d.1)(v.clone())?)); r
    }
    /// For `&Vec<T>`, `&mut Option<T>` and the like.
    fn arg_as(v: V, mutable: bool, from: impl Fn(V) -> Option<Self>, to: fn(Self) -> V) -> Option<Arg<Self>> {
        if let Some(p) = <Self as Of>::ptr_to(&v) { return Some(Arg::Ptr(p, v, mutable)); }
        match from(v.clone()).or_else(|| if intact(&v) { taking(|| from(v.clone())) } else { None }) { Some(x) => { let back = if mutable || !intact(&v) { Back::By(to) } else { Back::No }; Some(Arg::Own(Some(x), v, back)) } None => { note_miss(&v, std::any::type_name::<Self>()); None } }
    }
    /// For `&[T]`.
    fn list_arg(v: V, mutable: bool, from: impl Fn(V) -> Option<Self>, to: fn(Vec<Self>) -> V) -> Option<List<Self>> {
        if let Some(p) = <&'static [Self] as Of>::ptr_to(&v) { return Some(List::Ref(unsafe { *p }, v)); }
        if let Some(p) = <Vec<Self> as Of>::ptr_to(&v) { return Some(List::Vec(Arg::Ptr(p, v, mutable))); }
        if let Some(p) = <&'static mut [Self] as Of>::ptr_to(&v) { return Some(List::Part(unsafe { &mut **p as *mut [Self] }, Touch(if mutable { Some(v) } else { None }))); }
        if let Some(p) = <Box<[Self]> as Of>::ptr_to(&v) { return Some(List::Part(unsafe { &mut **p as *mut [Self] }, Touch(if mutable { Some(v) } else { None }))); }
        if let Some(p) = <Self as Of>::array_at(&v) { return Some(List::Part(p, Touch(if mutable { Some(v) } else { None }))); }
        if !mutable { if let Some(r) = <Self as Of>::row(&v) { return Some(List::Ref(r, v)); } }
        else if let Some((r, top)) = <Self as Of>::row_mut(&v) { return Some(List::Part(r, Touch(Some(top)))); }
        // What was moved into it for the call comes back afterwards, also from behind a `&`.
        match Of::vec_from(v.clone(), &from).or_else(|| if mutable && intact(&v) { taking(|| Of::vec_from(v.clone(), &from)) } else { None }) { Some(x) => { let back = if mutable || !intact(&v) { Back::By(to) } else { Back::No }; Some(List::Vec(Arg::Own(Some(x), v, back))) } None if !mutable && intact(&v) => { missed(); Scattered::new(v).map(List::Lent) } None => { note_miss(&v, std::any::type_name::<[Self]>()); None } }
    }
    /// One of ours that is lent for longer than a call gets a place for that.
    fn kept(a: Arg<Self>) -> Arg<Self> {
        if id_of::<Self>() != id_of::<String>() || !matches!(&a, Arg::Ptr(_, V::S(_), _)) { return a; }
        let a = std::mem::ManuallyDrop::new(a); let r = std::mem::ManuallyDrop::new(kept_text(unsafe { std::ptr::read(&*a as *const Arg<Self> as *const Arg<String>) }));
        unsafe { std::ptr::read(&*r as *const Arg<String> as *const Arg<Self>) }
    }
    /// An argument the result may borrow from. What was built for this call is kept as long as the
    /// result is, see `housed`.
    fn hold(a: Arg<Self>, mutable: bool) -> Option<(*mut Self, Touch)> {
        let mut a = if mutable { Of::kept(a) } else { a };
        match &mut a {
            Arg::Ptr(p, v, m) => { *m = false; Some((*p, Touch(match v { _ if mutable => Some(v.clone()), V::S(_) => Some(arr(vec![v.clone()])), _ => None }))) }
            // Nobody would see what changes in it.
            Arg::Own(..) if mutable => None,
            Arg::Own(x, v, _) if intact(v) => { let e = Ext::own(x.take()?, Self::VT); let V::Ext(o) = &e else { return None }; o.made.set(true); let p = o.addr() as *mut Self; Some((p, Touch(Some(arr(vec![e]))))) }
            _ => Some((Of::left(a), Touch(None))),
        }
    }
    /// The same for a `&mut` that the result may keep. What was built for this call stays where it is,
    /// and the value that it was built from shows what is in there from now on.
    fn house(a: Arg<Self>) -> Option<(*mut Self, Touch)> {
        let a = Of::kept(a); if let Arg::Ptr(..) = &a { return Of::hold(a, true); }
        #[cfg(feature = "live")] { return housed_in(a); }
        #[cfg(not(feature = "live"))] None
    }
    fn hold_list(a: List<Self>, mutable: bool) -> Option<(*mut [Self], Touch)> {
        match a { List::Part(p, t) => Some((p, t)), List::Ref(r, _) if !mutable => Some((r as *const [Self] as *mut [Self], Touch(None))), List::Vec(a) => Of::hold(a, mutable).map(|(p, t)| (unsafe { (*p).as_mut_slice() as *mut [Self] }, t)), _ => None }
    }
    /// And if nobody knows for how long.
    fn stay_list(a: List<Self>) -> Option<*mut [Self]> {
        match a { List::Vec(a) => Some(unsafe { (*<Vec<Self> as Of>::stays(a)).as_mut_slice() as *mut [Self] }), a => { if let List::Ref(_, v) = &a { stays_there(v); } Of::hold_list(a, false).map(|x| x.0) } }
    }
    /// The same for a list.
    fn house_list(a: List<Self>) -> Option<(*mut [Self], Touch)> {
        match a { List::Vec(a) => <Vec<Self> as Of>::house(a).map(|(p, t)| (unsafe { (*p).as_mut_slice() as *mut [Self] }, t)), a => Of::hold_list(a, true) }
    }
    /// The same as an address.
    fn stays(a: Arg<Self>) -> *mut Self { let a = Of::kept(a); if let Arg::Ptr(p, v, _) = &a { if let V::Ext(e) = v { e.keep(); } return *p; } Of::left(a) }
    /// `&T` out of an argument, for good.
    fn stay(a: Arg<Self>) -> &'static mut Self where Self: 'static { let a = Of::kept(a); if let Arg::Ptr(p, v, _) = &a { if let V::Ext(e) = v { e.keep(); } return unsafe { &mut **p }; } unsafe { &mut *Of::left(a) } }
    /// It stays there for good, and what was moved into it is seen in there from now on.
    #[allow(unused_variables)]
    fn left(mut a: Arg<Self>) -> *mut Self {
        // Not the value that it was made from: that may be a lock.
        let (p, v) = match &mut a { Arg::Ptr(p, _, m) => { *m = false; return *p; } Arg::Own(x, v, _) => (Box::into_raw(Box::new(x.take().unwrap())), v.clone()) };
        #[cfg(feature = "live")]
        if !intact(&v) { let n = crate::any::Shape::see(unsafe { &*p }, false); let n = if let V::Ext(x) = &n { x.open().unwrap_or(n) } else { n }; if std::mem::discriminant(&n) == std::mem::discriminant(&v) { graft(&v, n); } }
        p
    }
    /// `&mut T`: what is written there has to be seen by whoever has it, so a copy would not do.
    fn stay_there(a: Arg<Self>) -> Option<&'static mut Self> where Self: 'static { let a = Of::kept(a); if let Arg::Ptr(..) = &a { Some(Of::stay(a)) } else { None } }
    unsafe fn unbox(p: *mut ()) { drop(Box::from_raw(p as *mut Self)) }
    /// Out of a value: the thing itself, or made from it.
    fn taken(v: V, how: How) -> Option<Self> {
        match whole_as(&v, how.plain, id_of::<Self>()) { Some(g) => return unsafe { g.get() }, None => {} }
        let x = match how.from { Some(f) => unsafe { std::mem::transmute::<*const (), fn(V) -> Option<Self>>(f)(if how.plain { look(v.clone()) } else { v.clone() }) }, None => None };
        if x.is_none() { note_miss(&v, std::any::type_name::<Self>()); }
        x
    }
    /// `*p = v`, for a whole `Self` that we have.
    unsafe fn replace(p: *mut (), v: V, how: How) -> bool {
        // A type we look into without its help is only replaced as a whole, and somebody may still point into the old one.
        let _ = how;
        let Some(x) = <Self as Of>::whole(&v) else { return false };
        let p = &mut *(p as *mut Self); let gone = vacant(p); Of::set(p, x, gone, true); true
    }
    /// The old value is dropped, unlike that of a type we look into without its help.
    unsafe fn replace_field(p: *mut (), v: V, how: How) -> bool { let Some(x) = <Self as Of>::taken(v, how) else { return false }; let p = &mut *(p as *mut Self); let gone = vacant(p); Of::set(p, x, gone, false); true }
    /// `*p = n`. The old value is dropped only if nothing can still point into it.
    fn set(p: &mut Self, n: Self, gone: bool, keep: bool) { if gone { unsafe { std::ptr::write(p, n) } } else { let old = std::mem::replace(p, n); if keep { std::mem::forget(old) } } }
    /// A field, or an element: `v` is what the interpreter now has in it.
    fn put(p: &mut Self, v: &V, see: impl Fn(&Self) -> V, from: impl Fn(V) -> Option<Self>) -> Option<bool> {
        let was = match before(p as *const Self as *const (), std::mem::size_of::<Self>(), v) { Before::Done(r) => return r, w => w };
        let fresh = matches!(was, Before::Vacant);
        let keep = if fresh { false } else { match after(see(p), v) { Err(r) => return r, Ok(k) => k } };
        let n = from(v.clone())?;
        Of::set(p, n, fresh, keep);
        Some(true)
    }
    /// The whole value was replaced, by another variant for instance.
    fn renew(p: &mut Self, v: &V, from: impl Fn(V) -> Option<Self>) -> Option<bool> { let gone = vacant(p); let n = from(v.clone())?; Of::set(p, n, gone, true); Some(true) }
    fn put_opt(p: &mut Option<Self>, v: &V, see: impl Fn(&Self) -> V, from: impl Fn(V) -> Option<Self>) -> Option<bool> {
        if is_var(v, OPTION, 0).is_some() { return match p { None => Some(false), Some(x) => { let (gone, now) = (vacant(x), see(x)); let deep = crate::value::hollow(&now) || inside(&now); Of::set(p, None, gone, deep); Some(true) } }; }
        let x = is_var(v, OPTION, 1)?;
        match p { Some(p) => Of::put(p, &x, see, from), None => { *p = Some(from(x)?); Some(true) } }
    }
    fn put_res<Y>(p: &mut Result<Self, Y>, v: &V, see: impl Fn(&Self) -> V, from: impl Fn(V) -> Option<Self>, see2: impl Fn(&Y) -> V, from2: impl Fn(V) -> Option<Y>) -> Option<bool> {
        match (&mut *p, is_var(v, RESULT, 0), is_var(v, RESULT, 1)) {
            (Ok(p), Some(x), _) => Of::put(p, &x, see, from),
            (Err(p), _, Some(x)) => Of::put(p, &x, see2, from2),
            _ => Of::renew(p, v, |v| Of::res_from(v, &from, &from2)),
        }
    }
    /// Only the lifetime changes, as in `erase`; for a value passed by itself.
    unsafe fn recast<B>(x: Self) -> B { let x = std::mem::ManuallyDrop::new(x); assert!(std::mem::size_of::<Self>() == std::mem::size_of::<B>()); std::ptr::read(&*x as *const Self as *const B) }
}
impl<X> Of for X {}
fn kept_text(a: Arg<String>) -> Arg<String> {
    let Arg::Ptr(_, V::S(s), _) = &a else { return a };
    // In memory it has one already.
    if s.is_lent() { return a; }
    let v = V::S(s.clone()); let x = s.borrow().clone(); Arg::Own(Some(x), v, Back::By(Conv::to_v))
}
/// Somebody has a reference to what is in it.
pub fn keep_list(v: &V) { if let V::A(a) = v { if let Some(x) = a.v.place() { x.keep(); } else if let Some(V::Ext(e)) = a.v.first() { e.keep(); } } }
#[cfg(feature = "live")]
fn housed_in<X: Of>(mut a: Arg<X>) -> Option<(*mut X, Touch)> {
    let Arg::Own(x, v, _) = &mut a else { return None };
    let v = look(v.clone());
    // For a `S` that is a `&mut Names`: only the reference was made for this, and what it points to is where it was.
    if let (V::Ext(_), true) = (&v, std::any::type_name::<X>().starts_with("&mut ")) { return Some((Box::into_raw(Box::new(x.take()?)), Touch(Some(v)))); }
    // A `S` that is a `&str`, or a `&Names`: the same, and it is looked at afterwards.
    if std::any::type_name::<X>().starts_with('&') && !matches!(v, V::A(_)) && std::mem::size_of::<X>() <= 16 { let p = Box::into_raw(Box::new(x.take()?)); crate::value::watch(p as *const (), std::mem::size_of::<X>()); return Some((p, Touch(None))); }
    // The address of a function: nothing changes in there, and nobody has to see it.
    if let V::FnP(_) = v { return Some((Box::into_raw(Box::new(x.take()?)), Touch(None))); }
    if !matches!(v, V::D(_) | V::A(_) | V::M(_) | V::S(_)) { return None; }
    let e = Ext::own(x.take()?, X::VT);
    let V::Ext(o) = &e else { return None };
    let p = o.addr() as *mut X;
    let e = if o.opens() { e.clone() } else { o.within(|| crate::any::Shape::see(unsafe { &*p }, false)) };
    let V::Ext(n) = &e else { return None };
    let seen = n.open()?;
    if std::mem::discriminant(&seen) != std::mem::discriminant(&v) { return None; }
    graft(&v, seen); n.shows(v);
    Some((p, Touch(Some(e))))
}
