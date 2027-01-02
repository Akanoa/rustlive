//! What rustc said about the code as it was built, for every place in it, and how much of
//! that still holds after an edit. What stayed the same needs no guessing: we know which
//! function is meant and what it gives. For what is new, the types may follow from the rest.
//! If they do not, only rustc can tell, and whoever runs it can wait for that.
use crate::eval::M;
use crate::prog::{generic, norm, ty_name, FnE, Prog};
use quote::ToTokens;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use syn::*;

type At = (usize, usize);
/// One call, or an operator that is one.
#[derive(Debug, PartialEq)]
pub struct Site { pub kind: char, pub path: String, pub params: Vec<String>, pub ret: String, pub end: At, /** Of a generic function of ours: which compiled version. `!`: none. */ pub which: Option<Rc<str>> }
/// `ab12/cd34`: the compiled version of a function, and what gives an interpreted one its wrappers. Either may be missing.
pub fn version(w: &str) -> &str { let v = w.split('/').next().unwrap(); if v == "!" { "" } else { v } }
pub fn frame(w: &str) -> Option<&str> { w.split_once('/').map(|x| x.1).filter(|f| !f.is_empty()) }
impl Site {
    /// Rustc said which compiled version that is, so it can be called whatever we made ourselves of what it
    /// gets. `own`: this function was called by compiled code, and its wrappers for the `T` at hand are here.
    /// Is there none of these type parameters in it?
    pub fn plain(&self, open: &[String]) -> bool { !self.params.iter().chain([&self.ret, &self.path]).any(|p| p.contains("impl ") && !std::ptr::eq(p, &self.path) || p.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| open.iter().any(|o| o == w))) }
    /// The wrapper of a call in a generic function, where only its `T` says which one that is: `T::default()`.
    /// `~`: whoever does not have it can go by its name.
    pub fn exact(&self) -> Option<&Rc<str>> { self.which.as_ref().filter(|_| self.kind == '?') }
    pub fn only(&self) -> bool { self.exact().map_or(false, |w| w.starts_with('=')) }
    pub fn told(&self, own: bool) -> bool { self.which.as_ref().map_or(false, |w| !version(w).is_empty()) && (own || self.kind == 'f') }
    /// One of its arguments is a closure, or an iterator that the interpreter makes itself: no compiled version takes its `args.skip(1)`.
    /// `fns`: the `F`s of this function that are one of ours.
    fn gets(&self, fns: &[String]) -> bool { self.params.iter().any(|p| p.contains("{closure@") || behind_text(p).starts_with("std::iter::") || !fns.is_empty() && p.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| fns.iter().any(|f| f == w))) }
    /// If it runs interpreted from here, it has the wrappers for its own types.
    pub fn framed(&self, own: bool) -> bool { self.which.as_ref().map_or(false, |w| frame(w).is_some()) && (own || self.kind == 'f') }
}
/// `health.now -= 1`, where `health` is a `Mut<Health>`: its `deref_mut` wants to know. rustc says
/// where it calls that, but not for which part of what is written there. `hit`: the last type that this was asked for.
pub struct Step { pub of: String, hit: std::cell::Cell<(Option<std::any::TypeId>, bool)> }
impl Step {
    fn of(s: &Site) -> Option<Rc<Step>> { if s.kind == 'f' || last(&s.path) != "deref_mut" { return None; } let (t, tr) = halves(&s.path)?; (tr.ends_with("DerefMut>::deref_mut") && !std(t)).then(|| Rc::new(Step { of: if t.contains("::") { short(t) } else { format!("::{t}") }, hit: Default::default() })) }
    /// In a function where these are open: any type will do for them.
    fn here(&self, open: &[String]) -> Option<Rc<Step>> {
        if let Some(t) = self.of.strip_prefix("::") { return open.iter().any(|o| o == t).then(|| Rc::new(Step { of: "_".into(), hit: Default::default() })); }
        let (mut of, mut word) = (String::new(), String::new());
        for c in self.of.chars().chain(['\0']) { if c.is_alphanumeric() || c == '_' { word.push(c); } else { of.push_str(if open.iter().any(|o| *o == word) { "_" } else { &word }); word.clear(); if c != '\0' { of.push(c); } } }
        Some(Rc::new(Step { of, hit: Default::default() }))
    }
    /// Is that a part of this type?
    pub fn in_(&self, t: &str) -> bool { let n = self.of.split('<').next().unwrap(); n == "_" || short(t).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == n) }
    pub fn is(&self, id: std::any::TypeId, name: &str) -> bool { let (of, is) = self.hit.get(); if of == Some(id) { return is; } let is = like(&self.of, &short(name)); self.hit.set((Some(id), is)); is }
}
/// `_` stands for any type.
fn like(want: &str, have: &str) -> bool {
    let Some((a, b)) = want.split_once('_').filter(|(a, _)| !a.ends_with(char::is_alphanumeric)) else { return want == have };
    if b.starts_with(|c: char| c.is_alphanumeric() || c == '_') { return want == have; }
    let Some(r) = have.strip_prefix(a) else { return false }; let mut d = 0;
    let e = r.char_indices().find(|(_, c)| { match c { '<' | '(' | '[' => d += 1, '>' | ')' | ']' if d > 0 => { d -= 1; return false; } _ => {} } d == 0 && matches!(c, '>' | ')' | ']' | ',' | ';') }).map_or(r.len(), |x| x.0);
    e > 0 && like(b, &r[e..])
}
/// A type with only the last name of each path, and no lifetimes.
fn short(t: &str) -> String {
    let (mut out, mut word) = (String::new(), String::new()); let mut c = t.chars().peekable();
    while let Some(x) = c.next() { match x {
        '\'' => { while c.peek().map_or(false, |c| c.is_alphanumeric() || *c == '_') { c.next(); } while c.peek().map_or(false, |c| matches!(c, ',' | ' ')) { c.next(); } }
        ':' if c.peek() == Some(&':') => { c.next(); word.clear(); }
        x if x.is_alphanumeric() || x == '_' => word.push(x),
        x => { out.push_str(&word); word.clear(); if x != ' ' { out.push(x); } }
    } }
    out.push_str(&word); out.replace("<>", "")
}
#[derive(Default)]
pub struct Facts { /** What only fits into 128 bits, and of which kind it is here. */ pub bigs: HashMap<String, Option<Type>>, /** Calculations with 128 bits. */ pub wides: HashMap<(At, At), Type>, /** What is moved, where one could think that it is copied. */ pub moves: HashSet<(At, At)>, /** What only compiled code can turn into a `dyn Trait`. */ pub lost: Vec<String>, /** The same for what the caller has given: called from here, that may be a closure of ours. */ pub theirs: Vec<String>, /** And what cannot be made with one of ours in it. */ pub closed: Vec<String>, calls: HashMap<At, Vec<Rc<Site>>>, /** Where rustc goes through the `DerefMut` of somebody else's type. */ steps: HashMap<(At, At), Vec<Rc<Step>>>, vars: Vec<(String, At, String)> }
/// For a whole crate. Written when it is built, see `Gen::sites`.
pub struct Book { text: String, at: HashMap<String, (usize, usize)>, uses: OnceCell<HashMap<(String, String), Vec<Rc<Site>>>>, facts: std::cell::RefCell<HashMap<String, Rc<Facts>>>, room: OnceCell<Vec<String>> }

/// The last name of a path as rustc prints it.
/// `std::collections::btree_map::Keys<'_, String, u8>`, as rustc writes it, or as it is in the source.
pub fn of_a_map(t: &str) -> bool {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect(); let t = t.split('<').next().unwrap_or(""); let mut l = t.rsplit("::");
    let (n, m) = (l.next().unwrap_or(""), l.next().unwrap_or("")); matches!(m, "btree_map" | "hash_map" | "btree_set" | "hash_set") && matches!(n, "Iter" | "IterMut" | "IntoIter" | "Keys" | "Values" | "ValuesMut" | "IntoKeys" | "IntoValues" | "Range" | "RangeMut")
}
/// The name at the end of a path. `add#2` is the second `add`, and `fmt@Debug` that of a trait.
pub fn last(path: &str) -> &str {
    // One of ours: `value::Kind::from@value::Value`.
    let path = path.find('@').filter(|i| !path[..*i].contains(['<', '{'])).map_or(path, |i| &path[..i]); let l = last_in(path); l.split(['#', '@']).next().unwrap()
}
fn last_in(path: &str) -> &str {
    let mut e = path.len(); let mut deep = 0;
    // The arrow in `impl Fn(&str) -> bool` closes nothing.
    if path.ends_with('>') { for (i, c) in path.char_indices().rev() { match c { '>' if path[..i].ends_with(['-', '=']) => {} '>' => deep += 1, '<' => { deep -= 1; if deep == 0 { e = i; break; } } _ => {} } } }
    let p = path[..e].trim_end_matches("::"); p.rsplit("::").next().unwrap_or(p)
}
fn site(l: &str) -> Option<(At, Site)> {
    let mut p = l.split('\t'); let mut n = || p.next()?.parse::<usize>().ok();
    let (at, end) = ((n()?, n()?), (n()?, n()?));
    Some((at, Site { end, kind: p.next()?.chars().next()?, path: p.next()?.into(), params: { let l = p.next()?; if l.is_empty() { vec![] } else { l.split(" ; ").map(String::from).collect() } }, ret: p.next()?.into(), which: p.next().map(Rc::from) }))
}
impl Book {
    pub fn read(f: &std::path::Path) -> Option<Book> { Some(Self::of(std::fs::read_to_string(f).ok()?)) }
    /// Somebody in this module asks how much room there is in a `Vec` or a `String`. Ours have none that one could ask for.
    pub fn asks_room(&self, module: &str) -> bool {
        self.room.get_or_init(|| { let (mut l, mut at) = (vec![], ""); if self.text.contains("::capacity\t") { for x in self.text.lines() { if let Some(k) = x.strip_prefix('#') { at = k; } else if x.split('\t').any(|p| p.ends_with("::capacity") && of_std(p)) { l.push(at.to_string()); } } } l })
            .iter().any(|k| k.strip_prefix(module).map_or(false, |k| k.starts_with("::")))
    }
    pub fn of(text: String) -> Book {
        let mut at = HashMap::new(); let (mut i, mut open): (usize, Option<(String, usize)>) = (0, None);
        for l in text.split_inclusive('\n') { if let Some((a, b)) = l.strip_prefix("=\t").and_then(|l| l.trim_end().split_once('\t')) { ALSO.write().unwrap_or_else(|e| e.into_inner()).insert((a.into(), b.into())); } if let Some(k) = l.strip_prefix('#') { if let Some((k, s)) = open.take() { at.insert(k, (s, i)); } open = Some((k.trim_end().into(), i + l.len())); } i += l.len(); }
        if let Some((k, s)) = open { at.insert(k, (s, i)); }
        Book { text, at, uses: OnceCell::new(), facts: Default::default(), room: OnceCell::new() }
    }
    /// Did rustc see this one?
    pub fn has(&self, key: &str) -> bool { self.at.contains_key(key) }
    pub fn facts(&self, key: &str) -> Rc<Facts> {
        if let Some(f) = self.facts.borrow().get(key) { return f.clone(); }
        let mut f = Facts::default();
        if let Some((a, b)) = self.at.get(key) { for l in self.text[*a..*b].lines() {
            if let Some((at, s)) = l.strip_prefix("c\t").and_then(site) { if let Some(t) = Step::of(&s) { f.steps.entry((at, s.end)).or_default().push(t); } f.calls.entry(at).or_default().push(Rc::new(s)); }
            if let Some((l, t)) = l.strip_prefix("n\t").and_then(|l| l.rsplit_once('\t')) { let mut p = l.split('\t').map(|n| n.parse().unwrap_or(0)); let mut n = || p.next().unwrap_or(0); if let Ok(t) = syn::parse_str(t) { f.wides.insert(((n(), n()), (n(), n())), t); } }
            if let Some((n, t)) = l.strip_prefix("m\t").and_then(|l| l.split_once('\t')) { let t = syn::parse_str::<Type>(t).ok(); f.bigs.entry(n.into()).and_modify(|o| if *o != t { *o = None; }).or_insert(t); }
            if let Some(l) = l.strip_prefix("b\t") { let mut p = l.split('\t').map(|n| n.parse().unwrap_or(0)); let mut n = || p.next().unwrap_or(0); f.moves.insert(((n(), n()), (n(), n()))); }
            if let Some(l) = l.strip_prefix("d\t") { f.lost.push(l.into()); }
            if let Some(l) = l.strip_prefix("o\t") { f.theirs.push(l.into()); }
            if let Some(l) = l.strip_prefix("k\t") { f.closed.push(l.into()); }
            if let Some(l) = l.strip_prefix("v\t") { let mut p = l.splitn(4, '\t'); if let (Some(l), Some(c), Some(n), Some(t)) = (p.next(), p.next(), p.next(), p.next()) { f.vars.push((n.into(), (l.parse().unwrap_or(0), c.parse().unwrap_or(0)), t.into())); } }
        } }
        f.vars.sort_by_key(|v| v.1);
        let f = Rc::new(f); self.facts.borrow_mut().insert(key.into(), f.clone()); f
    }
    /// Every call in the crate of a method on this type: rustc saw it somewhere.
    fn uses(&self, name: &str, of: &str) -> &[Rc<Site>] {
        let m = self.uses.get_or_init(|| {
            let mut m: HashMap<(String, String), Vec<Rc<Site>>> = HashMap::new();
            for l in self.text.lines() { if let Some((_, s)) = l.strip_prefix("c\t").and_then(site) { let k = (last(&s.path).to_string(), s.params.first().map_or(String::new(), |t| bare(t))); let l = m.entry(k).or_default(); if !l.iter().any(|o| o.path == s.path && o.ret == s.ret && o.params == s.params) { l.push(Rc::new(s)); } } }
            m
        });
        m.get(&(name.to_string(), of.to_string())).map_or(&[], |l| l)
    }
    /// What a function of ours gives back.
    fn gives(&self, key: &str) -> Option<Type> { let f = self.facts(key); let mut l = f.vars.iter().filter(|v| v.0.is_empty()); match (l.next(), l.next()) { (Some(t), None) => parse(&t.2), _ => None } }
}
/// How both rustc and our wrappers would write the types of the arguments.
pub fn flat(s: &str) -> String {
    let mut t = String::with_capacity(s.len()); let mut i = 0; let b = s.as_bytes();
    while i < b.len() {
        match b[i] {
            b' ' | b'\n' => i += 1,
            b'\'' => { i += 1; while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1; } }
            b'{' => { let mut d = 0; while i < b.len() { match b[i] { b'{' => d += 1, b'}' => d -= 1, _ => {} } i += 1; if d == 0 { break; } } t.push_str("Dyn"); }
            b':' if b[i..].starts_with(b"::") => { if t.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '>') && !t.ends_with("mut") && !t.ends_with("dyn") { t.push_str("::"); } i += 2; }
            c if c.is_ascii_alphanumeric() || c == b'_' => { let a = i; while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1; } let w = &s[a..i]; if w == "crate" { while i < b.len() && (b[i] == b' ' || b[i] == b':') { i += 1; } } else { t.push_str(w); } }
            _ => { let c = s[i..].chars().next().unwrap(); t.push(c); i += c.len_utf8(); }
        }
    }
    // `AtomicU32` is another name for this.
    while let Some(i) = t.find("atomic::Atomic<") { let b = i + 14; let Some(e) = t[b..].find('>') else { break }; let of = t[b + 1..b + e].to_string(); t.replace_range(b..b + e + 1, &if let Some(p) = of.strip_prefix("*mut") { format!("Ptr<{p}>") } else { format!("{}{}", of[..1].to_uppercase(), &of[1..]) }); }
    t.replace("rustlive::rt::Dyn", "Dyn").replace("<,", "<").replace(",>", ">").replace("<>", "").replace(",,", ",")
}
/// A type that comes out, together with what goes in: which wrapper rustc meant.
/// `plain`: without a `T` in it, so the wrappers for the `T` at hand are for something else.
pub fn plain(h: Option<&Type>) -> bool { matches!(h, Some(Type::BareFn(f)) if f.unsafety.is_some() && f.abi.is_some()) }
pub fn exact(params: &[String], out: Option<Type>, plain: bool) -> Type { let l = LitStr::new(&flat(&params.join(",")), proc_macro2::Span::call_site()); let mut t: TypeBareFn = parse_quote!(extern #l fn() -> _); /* Not every type can stand there as it is written: `dyn A + B`. */ if let (Some(o), ReturnType::Type(_, t)) = (out, &mut t.output) { **t = o; } if plain { t.unsafety = Some(Default::default()); } Type::BareFn(t) }
/// `pub use Colour as Color`: rustc says the one, and the wrapper has the other.
static ALSO: std::sync::RwLock<std::collections::BTreeSet<(String, String)>> = std::sync::RwLock::new(std::collections::BTreeSet::new());
fn also(a: &Ident, b: &Ident) -> bool { let l = ALSO.read().unwrap_or_else(|e| e.into_inner()); !l.is_empty() && { let k = (a.to_string(), b.to_string()); l.contains(&k) || l.contains(&(k.1, k.0)) } }
/// What was asked once about types.
#[derive(Default)]
pub struct Said { could: HashMap<(String, String), bool>, flat: HashMap<(usize, usize), Rc<str>> }
thread_local!(static SAID: std::cell::RefCell<Said> = std::cell::RefCell::default());
impl Said {
    pub fn first() { SAID.with(|_| {}); }
    /// For the next thread, which nobody shares it with.
    pub fn leave() -> Said { let mut s = SAID.try_with(|s| std::mem::take(&mut *s.borrow_mut())).unwrap_or_default(); s.flat.retain(|_, s| Rc::strong_count(s) == 1); s }
    pub fn enter(self) { SAID.with(|s| *s.borrow_mut() = self); }
}
/// Can a wrapper that takes these be the one that rustc means? It says so by the types, unless
/// one of them has a name that only the function around it knows, or none at all.
pub fn could(want: &str, have: &str) -> bool {
    if want == have { return true; }
    let k = (want.to_string(), have.to_string());
    if let Some(b) = SAID.with(|l| l.borrow().could.get(&k).copied()) { return b; }
    fn open(t: &Type) -> bool { match t { Type::Infer(_) | Type::ImplTrait(_) | Type::TraitObject(_) | Type::Verbatim(_) | Type::BareFn(_) => true, Type::Path(p) => p.qself.is_some() || p.path.segments.len() == 1 && { let i = p.path.segments[0].ident.to_string(); i.ends_with("__") || i == "Dyn" || i == "Self" || i.starts_with("Impl") || i.len() < 3 && i.starts_with(|c: char| c.is_uppercase()) || i.chars().all(|c| c.is_uppercase() || c == '_') }, _ => false } }
    // `args(list.iter().map(|x| ..))`: nobody can write that type down, so the wrapper is the one for any iterator.
    fn nameless(t: &Type) -> bool { matches!(t, Type::Path(p) if p.path.segments.len() > 2 && p.path.segments[1].ident == "iter") && crate::prog::idents(quote::quote!(#t)).iter().any(|i| i == "Dyn") }
    fn same(a: &Type, b: &Type) -> bool {
        // One for a `dyn Helper` is of no use for a `dyn Decorator`.
        let named = |t: &Type| if let Type::TraitObject(o) = t { o.bounds.iter().find_map(|b| if let TypeParamBound::Trait(t) = b { t.path.segments.last().map(|s| s.ident.to_string()) } else { None }) } else { None };
        if let (Some(a), Some(b)) = (named(a), named(b)) { if a != b { return false; } }
        if open(a) || open(b) || nameless(a) { return true; }
        match (a, b) {
            (Type::Paren(a), b) => same(&a.elem, b), (a, Type::Paren(b)) => same(a, &b.elem),
            (Type::Reference(a), Type::Reference(b)) => a.mutability.is_some() == b.mutability.is_some() && same(&a.elem, &b.elem),
            (Type::Slice(a), Type::Slice(b)) => same(&a.elem, &b.elem), (Type::Array(a), Type::Array(b)) => same(&a.elem, &b.elem),
            (Type::Tuple(a), Type::Tuple(b)) => a.elems.len() == b.elems.len() && a.elems.iter().zip(&b.elems).all(|(a, b)| same(a, b)),
            // `once(c)` that comes from us is one of these, in whatever takes an iterator: see `goes_over`.
            (Type::Path(a), Type::Path(b)) if b.path.segments.len() > 2 && b.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).eq(["IntoIter", "vec"]) && a.path.segments.len() > 2 && matches!(&*a.path.segments[1].ident.to_string(), "iter" | "slice" | "str" | "array") => true,
            (Type::Path(a), Type::Path(b)) => {
                let (a, b) = (a.path.segments.last().unwrap(), b.path.segments.last().unwrap());
                let args = |s: &PathSegment| -> Vec<Type> { match &s.arguments { PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] } };
                (a.ident == b.ident || also(&a.ident, &b.ident)) && args(a).iter().zip(&args(b)).all(|(a, b)| same(a, b))
            }
            (Type::Ptr(_), Type::Ptr(_)) => true,
            _ => false,
        }
    }
    let read = |s: &str| parse_str::<TypeTuple>(&format!("({s},)")).ok();
    // Written without its spaces, `&mut X` would not be one.
    let read = |s: &str| read(&s.replace("&mut", "&mut ").replace("dyn", "dyn "));
    let r = match (read(want), read(have)) { (Some(a), Some(b)) => a.elems.len() == b.elems.len() && a.elems.iter().zip(&b.elems).all(|(a, b)| same(a, b)), _ => true };
    SAID.with(|l| l.borrow_mut().could.insert(k, r)); r
}
/// The types that a wrapper takes, as `flat` writes them.
pub fn flat_args(s: &'static str) -> Rc<str> { SAID.with(|l| l.borrow_mut().flat.entry((s.as_ptr() as usize, s.len())).or_insert_with(|| flat(s).into()).clone()) }
/// An iterator of `std` that compiled code cannot get from us: we have only made our own. For the
/// others see `goes!` in `any.rs`.
pub fn only_ours(t: &Type) -> bool {
    let Type::Path(p) = t else { return false }; let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
    if s.len() < 3 || s[0] != "std" { return false; }
    let of = || generic(t, 0).map_or(false, only_ours);
    match (s[1].as_str(), s.last().unwrap().as_str()) {
        ("iter", "Peekable" | "Enumerate" | "Skip" | "Take" | "Cloned" | "Copied") => of(),
        ("iter", "Zip" | "Chain") => of() || generic(t, 1).map_or(false, only_ours),
        ("iter", "Rev") => generic(t, 0).map_or(true, |t| ty_name(t) != "Range"),
        ("iter", "Empty" | "Once") | ("vec", "IntoIter") | ("slice", "Iter") | ("str", "Chars" | "CharIndices") => false,
        ("iter", n) => !matches!(n, "Sum" | "Product"),
        ("collections", n) => matches!(n, "Iter" | "IterMut" | "IntoIter" | "Keys" | "Values" | "ValuesMut" | "IntoKeys" | "IntoValues" | "Drain" | "Range" | "Union" | "Intersection" | "Difference" | "SymmetricDifference"),
        ("vec", "Drain" | "Splice") | ("slice", "IterMut") | ("option" | "result", "Iter" | "IterMut" | "IntoIter") => true,
        ("slice" | "str", n) => ["Windows", "Chunks", "RChunks", "Split", "RSplit", "Lines", "Bytes", "Matches", "MatchIndices"].iter().any(|x| n.starts_with(x)),
        _ => false,
    }
}
/// `&'a mut ..`
pub fn lends(t: &str) -> bool { let Some(r) = t.trim().strip_prefix('&') else { return false }; let r = if r.starts_with('\'') { r.split_once(' ').map_or(r, |x| x.1) } else { r }; r.trim_start().starts_with("mut ") }
/// The name of a type behind its `&`, if it has one: `Vec` for `&'a mut std::vec::Vec<u8>`.
pub fn head(t: &str) -> Option<&str> {
    let mut t = t.trim(); while let Some(r) = t.strip_prefix('&') { let r = if r.starts_with('\'') { r.split_once(' ')?.1 } else { r }; t = r.trim_start(); t = t.strip_prefix("mut ").unwrap_or(t); }
    let e = t.find('<').unwrap_or(t.len()); let n = t[..e].trim_end_matches("::").rsplit("::").next()?;
    (t[..e].contains("::") && !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_')).then_some(n)
}
/// Both parts of it again. `None` for the type if nobody knows.
pub fn parts(h: Option<&Type>) -> (Option<String>, Option<&Type>) { match h { Some(Type::BareFn(f)) if f.inputs.is_empty() => match (&f.abi, &f.output) { (Some(Abi { name: Some(n), .. }), ReturnType::Type(_, t)) => (Some(n.value()), if let Type::Infer(_) = **t { None } else { Some(t) }), _ => (None, h) }, _ => (None, h) } }
pub fn out_of(h: Option<&Type>) -> Option<&Type> { match h { Some(Type::BareFn(f)) if f.inputs.is_empty() && f.abi.as_ref().map_or(false, |a| a.name.is_some()) => match &f.output { ReturnType::Type(_, t) if !matches!(**t, Type::Infer(_)) => Some(t), _ => None }, _ => h } }
pub fn parse(t: &str) -> Option<Type> { if t.contains("{closure") { return None; } parse_str(t).ok() }
/// A type without its lifetimes and the `&` in front.
fn bare(t: &str) -> String { parse(t).map_or_else(|| t.to_string(), |t| name_of(&t)) }
fn behind(t: &Type) -> &Type { match t { Type::Reference(r) => behind(&r.elem), Type::Paren(p) => behind(&p.elem), Type::Group(p) => behind(&p.elem), t => t } }
/// With the path that it has outside of `std`.
fn name_of(t: &Type) -> String {
    match behind(t) {
        Type::Path(p) if p.qself.is_none() => {
            let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
            let l = p.path.segments.last().unwrap();
            let a: Vec<String> = match &l.arguments { PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(name_of(t)) } else { None }).collect(), _ => vec![] };
            let n = if matches!(s[0].as_str(), "std" | "core" | "alloc" | "crate") && s.len() > 1 { if s[0] == "crate" { s[1..].join("::") } else { s.last().unwrap().clone() } } else { s.join("::") };
            if a.is_empty() { n } else { format!("{n}<{}>", a.join(",")) }
        }
        t => norm(t),
    }
}

// ---- the code ----

/// A place in the source where something is called.
struct Node { /** A method, by its name, or a path, or an operator. */ kind: char, name: String, at: At, end: At, text: String, uses: HashSet<String>, expr: Option<Expr> }
/// Its text, in which one number is like any other.
fn plainly(t: impl ToTokens) -> (String, HashSet<String>) {
    use proc_macro2::TokenTree::*;
    fn go(t: proc_macro2::TokenStream, s: &mut String, u: &mut HashSet<String>) { for t in t { match t {
        Group(g) => { s.push_str(match g.delimiter() { proc_macro2::Delimiter::Parenthesis => "(", proc_macro2::Delimiter::Brace => "{", _ => "[" }); go(g.stream(), s, u); s.push(')'); }
        Ident(i) => { let i = i.to_string(); s.push_str(&i); s.push(' '); u.insert(i); }
        Punct(p) => s.push(p.as_char()),
        Literal(l) => { let l = l.to_string(); if l.starts_with(|c: char| c.is_ascii_digit()) { s.push('0'); s.extend(l.chars().skip_while(|c| !c.is_ascii_alphabetic())); } else { let c = l.chars().find(|c| *c == '"' || *c == '\'').unwrap_or('"'); s.extend(l.chars().take_while(|x| *x != c)); s.push(c); if c == '"' { for w in l.split('{').skip(1) { let w: String = w.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if !w.is_empty() { u.insert(w); } } } } }
    } } }
    let (mut s, mut u) = (String::new(), HashSet::new()); go(t.to_token_stream(), &mut s, &mut u); (s, u)
}
/// A function of `std` for one of its own types, which nothing in the source can stand in for:
/// `std::f64::<impl f64>::acos`, `<std::vec::Vec<u8> as std::clone::Clone>::clone`.
pub fn of_std(path: &str) -> bool {
    let Some((t, tr)) = halves(path) else { return !path.starts_with('<') && std(path) };
    std(tr) && (std(t) || t.starts_with(['[', '(']) || matches!(t, "str" | "bool" | "char" | "f32" | "f64") || crate::value::int(t))
}
fn std(path: &str) -> bool { ["std::", "core::", "alloc::"].iter().any(|s| path.starts_with(s)) }
/// Where this function goes through the `DerefMut` of somebody else's type.
fn steps_of(f: &FnE, facts: &Facts) -> HashMap<(At, At), Vec<Rc<Step>>> {
    if facts.steps.is_empty() { return HashMap::new(); }
    let open: Vec<String> = crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect();
    facts.steps.iter().filter_map(|(k, l)| { let l: Vec<_> = l.iter().filter_map(|s| s.here(&open)).collect(); (!l.is_empty()).then_some((*k, l)) }).collect()
}
/// An expression that can have a `deref_mut` in it which is not written there. `on`: what it is called on.
struct Place { at: At, end: At, text: String, uses: HashSet<String>, changes: bool, /** A variable as a whole. */ given: bool, on: Expr }
fn places(b: &Block) -> Vec<Place> {
    struct R(Vec<Place>, bool);
    impl R {
        fn one(&mut self, e: &Expr, on: &Expr, changes: bool) { let (text, uses) = plainly(e); self.0.push(Place { at: start(e), end: finish(e), text, uses, changes, given: std::ptr::eq(e, on) && matches!(e, Expr::Path(_)), on: on.clone() }); }
        /// What something is done with: a variable there is seen together with that.
        fn base(&mut self, changes: bool, e: &Expr) { if !matches!(e, Expr::Path(_)) { self.as_(changes, e); } }
        /// Goes into it as something that changes, or as something that does not.
        fn as_(&mut self, changes: bool, e: &Expr) { let was = std::mem::replace(&mut self.1, changes); visit::Visit::visit_expr(self, e); self.1 = was; }
    }
    impl<'a> visit::Visit<'a> for R {
        fn visit_expr(&mut self, e: &'a Expr) {
            let c = self.1;
            match e {
                Expr::Field(f) => { self.one(e, &f.base, c); self.base(c, &f.base); }
                Expr::Unary(ExprUnary { op: UnOp::Deref(_), expr, .. }) => { self.one(e, expr, c); self.base(c, expr); }
                Expr::Index(i) => { self.one(&i.expr, &i.expr, c); self.base(c, &i.expr); self.as_(false, &i.index); }
                Expr::Reference(r) => { let c = r.mutability.is_some(); self.one(e, &r.expr, c); self.base(c, &r.expr); }
                Expr::Assign(a) => { self.as_(true, &a.left); self.as_(false, &a.right); }
                Expr::Binary(b) if sign(&b.op).map_or(false, |s| s.ends_with("_assign")) || b.op.to_token_stream().to_string().ends_with("=") && !matches!(b.op, BinOp::Eq(_) | BinOp::Le(_) | BinOp::Ge(_) | BinOp::Ne(_)) => { self.as_(true, &b.left); self.as_(false, &b.right); }
                Expr::MethodCall(m) => { let c = crate::eval::changes(&m.method.to_string()); self.one(e, &m.receiver, c); self.base(c, &m.receiver); for a in &m.args { self.as_(false, a); } }
                Expr::Call(k) => { self.base(false, &k.func); for a in &k.args { self.as_(false, a); } }
                Expr::Paren(p) => self.as_(c, &p.expr),
                // As an argument it may become a `&mut Health`.
                Expr::Path(_) => self.one(e, e, false),
                e => { let was = std::mem::replace(&mut self.1, false); visit::visit_expr(self, e); self.1 = was; }
            }
        }
        fn visit_macro(&mut self, m: &'a Macro) { for e in &inside(m) { self.as_(false, e); } }
        fn visit_item(&mut self, _: &'a Item) {}
    }
    let mut r = R(vec![], false); visit::Visit::visit_block(&mut r, b); r.0
}
pub fn behind_text(t: &str) -> &str { let mut t = t; while let Some(r) = t.strip_prefix('&') { let r = if r.starts_with('\'') { r.split_once(' ').map_or(r, |x| x.1) } else { r }; t = r.strip_prefix("mut ").unwrap_or(r); } t }
/// `T`, without its `&`, and `Trait>::name` of `<T as Trait>::name`.
fn halves(path: &str) -> Option<(&str, &str)> {
    let mut r = path.strip_prefix('<')?; loop { if let Some(x) = r.strip_prefix('&') { r = x.trim_start(); if r.starts_with('\'') { r = r.split_once(' ').map_or(r, |x| x.1); } r = r.strip_prefix("mut ").unwrap_or(r); } else { break; } }
    let mut d = 0; let mut prev = ' '; let Some(k) = r.char_indices().find(|(k, c)| { match c { '<' | '(' | '[' | '{' => d += 1, '>' if matches!(prev, '-' | '=') => {} '>' | ')' | ']' | '}' => d -= 1, _ => {} } prev = *c; d == 0 && r[*k..].starts_with(" as ") }) else { return None };
    Some((&r[..k.0], &r[k.0 + 4..]))
}
/// rustc knows who is called here, and nobody has made a wrapper for it. That is fine for what the
/// interpreter does itself, and for a function of ours, which it can run. For everything else: what it is.
/// `has`: there is a wrapper under this name after all, for the `T` at hand, or for these very types.
pub fn beyond(p: &Prog, s: &Site, has: &dyn Fn(&str) -> bool) -> Option<String> {
    let name = last(&s.path);
    if s.kind != '?' || name == "from_residual" || has(name) { return None; }
    let ours = |t: &str| t.split(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | ':')).any(|w| p.tnames.get(w).map_or(false, |i| p.types[*i as usize].src.is_some()));
    let good = match halves(&s.path) {
        // `Layer::<Sink>::new`: its wrapper is called `Layer::new`.
        // `builder.spawn(..)`: nothing in here is like a `Builder`, and nobody could write down a wrapper for the closure.
        None if std(&s.path) => !(crate::eval::M::of(name) == crate::eval::M::Other && !crate::eval::pens(name) && s.params.first().map_or(false, |t| { let t = bare(t); s.path.split("::<").next().unwrap().rsplit_once("::").map_or(false, |x| x.0.rsplit("::").next() == t.split('<').next()) })),
        None => p.fnames.contains_key(&s.path) || { let mut t = s.path.clone(); while let Some(i) = t.find("::<") { let mut d = 0; let Some(e) = t[i + 2..].char_indices().find(|(k, c)| { match c { '<' => d += 1, '>' if t[i + 2..i + 2 + k].ends_with(['-', '=']) => {} '>' => d -= 1, _ => {} } d == 0 }).map(|e| i + 3 + e.0) else { break }; t.replace_range(i..e, ""); } let mut l = t.rsplit("::"); match (l.next(), l.next()) { (Some(b), Some(a)) => has(&format!("{a}::{b}")), _ => false } },
        // A list has no idea of an index that somebody else came up with.
        Some(_) if matches!(name, "index" | "index_mut") => !s.params.get(1).map_or(false, |t| ours(t)),
        Some((_, tr)) if std(tr) => true,
        // Only the value knows whose it is, and this one does not say.
        Some((t, _)) if t.starts_with("dyn ") || t.starts_with("fn(") || t.starts_with("for<") => false,
        Some((_, tr)) => { let e = tr.find(['<', '>']).unwrap_or(tr.len()); p.trait_fns.get(name).map_or(false, |l| l.iter().any(|k| *k == tr[..e])) }
    };
    if good { None } else { let of = halves(&s.path).map_or(s.path.as_str(), |h| h.0); Some(format!("`{name}` of `{}`", of.chars().take(80).collect::<String>())) }
}
pub fn start(t: impl ToTokens) -> At { t.to_token_stream().into_iter().next().map_or((0, 0), |t| { let s = t.span().start(); (s.line, s.column + 1) }) }
pub fn finish(t: impl ToTokens) -> At { t.to_token_stream().into_iter().last().map_or((0, 0), |t| { let s = t.span().end(); (s.line, s.column + 1) }) }
/// Where rustc sees the `[..]` of `a[..]`.
pub fn brackets(i: &ExprIndex) -> (At, At) { let (a, b) = (i.bracket_token.span.open().start(), i.bracket_token.span.close().end()); ((a.line, a.column + 1), (b.line, b.column + 1)) }
/// The function behind an operator.
fn sign(o: &BinOp) -> Option<&'static str> {
    use BinOp::*;
    Some(match o { Add(_) => "add", Sub(_) => "sub", Mul(_) => "mul", Div(_) => "div", Rem(_) => "rem", BitAnd(_) => "bitand", BitOr(_) => "bitor", BitXor(_) => "bitxor", Shl(_) => "shl", Shr(_) => "shr", Eq(_) => "eq", Ne(_) => "ne", Lt(_) => "lt", Le(_) => "le", Gt(_) => "gt", Ge(_) => "ge",
        AddAssign(_) => "add_assign", SubAssign(_) => "sub_assign", MulAssign(_) => "mul_assign", DivAssign(_) => "div_assign", RemAssign(_) => "rem_assign", BitAndAssign(_) => "bitand_assign", BitOrAssign(_) => "bitor_assign", BitXorAssign(_) => "bitxor_assign", ShlAssign(_) => "shl_assign", ShrAssign(_) => "shr_assign", _ => return None })
}
/// The expressions in a macro, if that is what is in it.
pub fn inside(m: &Macro) -> Vec<Expr> {
    use syn::parse::{Parse, ParseStream};
    struct L(Vec<Expr>);
    impl Parse for L { fn parse(i: ParseStream) -> Result<Self> { let mut l = vec![]; while !i.is_empty() { if i.peek(Ident) && i.peek2(Token![=]) && !i.peek2(Token![==]) { i.parse::<Ident>()?; i.parse::<Token![=]>()?; } l.push(i.parse()?); if i.is_empty() { break; } if i.parse::<Token![,]>().is_err() { i.parse::<Token![;]>()?; } } Ok(L(l)) } }
    struct Is(Vec<Expr>);
    impl Parse for Is { fn parse(i: ParseStream) -> Result<Self> { let e = i.parse()?; i.parse::<Token![,]>()?; Pat::parse_multi_with_leading_vert(i)?; let g = if i.peek(Token![if]) { i.parse::<Token![if]>()?; Some(i.parse()?) } else { None }; let _ = i.parse::<Option<Token![,]>>(); Ok(Is([Some(e), g].into_iter().flatten().collect())) } }
    if m.path.is_ident("matches") { return m.parse_body::<Is>().map_or(vec![], |l| l.0); }
    m.parse_body::<L>().map_or(vec![], |l| l.0)
}
/// A variable of the function: where it comes from.
struct Decl { name: String, at: At, /** To rustc, a `mut x` starts with the `mut`. */ begin: At, /** Where it ends, if that is not the end of the block. */ to: At, /** What it is made from. */ text: String, uses: HashSet<String>, from: From_ }
#[derive(Clone)]
enum From_ { /** `let x = ..` */ Init(Expr), /** `let x: T` */ Type(Type), /** What a method hands to a closure: the receiver, the method, and which parameter. */ Closure(Expr, String, usize), /** One of what is gone over. */ Each(Expr), /** A part of this value. */ Part(Expr, Pat), /** A part of what this is. */ Of(Box<From_>, Pat) }
#[derive(Default)]
struct Code { nodes: Vec<Node>, decls: Vec<Decl> }
fn read(b: &Block) -> Code {
    struct R(Code, At);
    impl R {
        fn node(&mut self, kind: char, name: String, at: At, end: At, e: Expr) { let (text, uses) = plainly(&e); self.0.nodes.push(Node { kind, name, at, end, text, uses, expr: Some(e) }); }
        /// `add_to(self.digits_mut(), b)`: what it gives may go through a `deref_mut` first.
        fn coerced(&mut self, a: &punctuated::Punctuated<Expr, Token![,]>) { for e in a { if let Expr::MethodCall(_) | Expr::Call(_) = e { self.node('c', "deref".into(), start(e), finish(e), e.clone()); } } }
        fn pat(&mut self, p: &Pat, from: From_, (b, u): (String, HashSet<String>)) {
            let (a, mut uses) = plainly(p); uses.extend(u);
            struct N(Vec<(String, At, At)>); impl<'a> visit::Visit<'a> for N { fn visit_pat_ident(&mut self, i: &'a PatIdent) { let s = i.ident.span().start(); self.0.push((i.ident.to_string(), (s.line, s.column + 1), start(i))); visit::visit_pat_ident(self, i); } }
            let mut n = N(vec![]); visit::Visit::visit_pat(&mut n, p);
            // Its own name is not something it is made from.
            for (x, ..) in &n.0 { if !plainly_has(&b, x) { uses.remove(x); } }
            for (name, at, begin) in n.0 { let from = match (&from, p) { (_, Pat::Type(t)) => From_::Type((*t.ty).clone()), (f @ (From_::Init(_) | From_::Closure(..) | From_::Each(_)), Pat::Ident(_)) => f.clone(), (From_::Init(e), _) => From_::Part(e.clone(), p.clone()), (f, _) => From_::Of(Box::new((*f).clone()), p.clone()) }; self.0.decls.push(Decl { name, at, begin, to: self.1, text: format!("{a}={b}"), uses: uses.clone(), from }); }
        }
    }
    fn plainly_has(s: &str, w: &str) -> bool { s.split(|c: char| !c.is_alphanumeric() && c != '_').any(|x| x == w) }
    impl<'a> visit::Visit<'a> for R {
        fn visit_expr_method_call(&mut self, m: &'a ExprMethodCall) {
            let s = m.method.span().start(); self.node('m', m.method.to_string(), (s.line, s.column + 1), (0, 0), Expr::MethodCall(m.clone()));
            if matches!(m.method.to_string().as_str(), "as_ref" | "borrow") { self.node('d', "deref".into(), start(m), finish(m), Expr::MethodCall(m.clone())); }
            for a in &m.args { if let Expr::Closure(c) = a { let was = std::mem::replace(&mut self.1, finish(c)); for (i, p) in c.inputs.iter().enumerate() { let (r, u) = plainly(&m.receiver); self.pat(p, From_::Closure((*m.receiver).clone(), m.method.to_string(), i), (format!("{r}.{} {i}", m.method), u)); } self.1 = was; } }
            self.coerced(&m.args); visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_call(&mut self, c: &'a ExprCall) {
            if let Expr::Path(p) = &*c.func { self.node('p', p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"), start(p), (0, 0), Expr::Call(c.clone())); }
            for a in &c.args { if let Expr::Closure(k) = a { let was = std::mem::replace(&mut self.1, finish(k)); for (i, p) in k.inputs.iter().enumerate() { self.pat(p, From_::Closure((*c.func).clone(), String::new(), i), plainly(&c.func)); } self.1 = was; } }
            self.coerced(&c.args); visit::visit_expr_call(self, c);
        }
        fn visit_expr_binary(&mut self, b: &'a ExprBinary) { if let Some(o) = sign(&b.op) { self.node('o', o.into(), start(b), finish(b), Expr::Binary(b.clone())); } visit::visit_expr_binary(self, b); }
        fn visit_expr_index(&mut self, i: &'a ExprIndex) { let (a, b) = brackets(i); self.node('o', "index".into(), a, b, Expr::Index(i.clone())); visit::visit_expr_index(self, i); }
        // Rust calls the `deref` of a type of yours for `*x`, and for `&x` where a `&str` is wanted.
        fn visit_expr_unary(&mut self, u: &'a ExprUnary) { let (k, n) = match u.op { UnOp::Deref(_) => ('d', "deref"), UnOp::Not(_) => ('o', "not"), _ => ('o', "neg") }; self.node(k, n.into(), start(u), finish(u), Expr::Unary(u.clone())); visit::visit_expr_unary(self, u); }
        fn visit_expr_reference(&mut self, r: &'a ExprReference) { self.node('d', "deref".into(), start(r), finish(r), Expr::Reference(r.clone())); visit::visit_expr_reference(self, r); }
        fn visit_expr_path(&mut self, p: &'a ExprPath) { if p.path.get_ident().is_some() { self.node('d', "deref".into(), start(p), finish(p), Expr::Path(p.clone())); }
            // `Default::default` in `l.resize_with(3, Default::default)`. What is called was here just before.
            else if !self.0.nodes.iter().rev().any(|n| n.kind == 'p' && n.at == start(p)) { self.node('v', p.path.segments.last().unwrap().ident.to_string(), start(p), (0, 0), Expr::Path(p.clone())); }
            visit::visit_expr_path(self, p); }
        fn visit_expr_field(&mut self, f: &'a ExprField) { self.node('.', f.member.to_token_stream().to_string(), start(f), finish(f), Expr::Field(f.clone())); visit::visit_expr_field(self, f); }
        fn visit_expr_try(&mut self, t: &'a ExprTry) { let s = t.question_token.spans[0].start(); self.node('?', "?".into(), (s.line, s.column + 1), (s.line, s.column + 2), Expr::Try(t.clone())); visit::visit_expr_try(self, t); }
        fn visit_expr_await(&mut self, t: &'a ExprAwait) { self.node('a', "await".into(), start(t), finish(t), Expr::Await(t.clone())); visit::visit_expr_await(self, t); }
        fn visit_expr_for_loop(&mut self, l: &'a ExprForLoop) { self.node('e', "for".into(), start(&l.expr), finish(&l.expr), (*l.expr).clone()); let was = std::mem::replace(&mut self.1, finish(&l.body)); self.pat(&l.pat, From_::Each((*l.expr).clone()), plainly(&l.expr)); self.1 = was; visit::visit_expr_for_loop(self, l); }
        fn visit_local(&mut self, l: &'a Local) { if let Some(i) = &l.init { self.pat(&l.pat, From_::Init((*i.expr).clone()), plainly(&i.expr)); } else if let Pat::Type(t) = &l.pat { self.pat(&l.pat, From_::Type((*t.ty).clone()), plainly(&t.ty)); } visit::visit_local(self, l); }
        fn visit_expr_let(&mut self, l: &'a ExprLet) { self.pat(&l.pat, From_::Part((*l.expr).clone(), (*l.pat).clone()), plainly(&l.expr)); visit::visit_expr_let(self, l); }
        fn visit_expr_match(&mut self, m: &'a ExprMatch) { for a in &m.arms { let was = std::mem::replace(&mut self.1, finish(&a.body)); self.pat(&a.pat, From_::Part((*m.expr).clone(), a.pat.clone()), plainly(&m.expr)); self.1 = was; } visit::visit_expr_match(self, m); }
        fn visit_macro(&mut self, m: &'a Macro) {
            if let (Some(n), [e]) = (m.path.segments.last().map(|s| s.ident.to_string()).filter(|n| matches!(n.as_str(), "anyhow" | "bail")), &inside(m)[..]) { if !matches!(e, Expr::Lit(_)) { let s = m.path.segments[0].ident.span().start(); self.node('!', n, (s.line, s.column + 1), (0, 0), e.clone()); } }
            for e in &inside(m) { visit::Visit::visit_expr(self, e); } }
        // A function in here has facts of its own.
        fn visit_item(&mut self, _: &'a Item) {}
    }
    let mut r = R(Code::default(), (usize::MAX, 0)); visit::Visit::visit_block(&mut r, b); r.0
}

// ---- after an edit ----

/// What we know about a function as it is now.
#[derive(Default)]
pub struct Known { /** See `Facts`. */ pub bigs: HashMap<String, Option<Type>>, /** Variables with numbers in a list, a tuple or so: `let l = vec![1, 2];`. */ pub shapes: HashMap<At, Type>, /** Calculations with 128 bits, where the numbers in them do not say so: `1 << 100`. */ pub wides: HashMap<(At, At), Type>, /** Fields and the like that have a `&mut`, or something with one in it: to use them makes no copy. */ pub moves: HashSet<(At, At)>, /** Variables that are a reference, or may be one: nobody makes a copy of what is behind it. */ pub refs: HashSet<At>, /** Variables that are written like a constant: `let (A, B) = pair`. */ pub caps: Vec<String>, /** What rustc said about these places, by where they are now. */ pub calls: HashMap<(At, At), Rc<Site>>, /** What only rustc can tell. */ pub unsure: Vec<String>, /** Variables that are a number, by where they are made: which kind. */ pub nums: HashMap<At, Type>, /** Those that have a value of their own, which is no number: what they get out of a pattern may have to be a copy. */ pub own: HashSet<At>, /** Those that are a `&mut` to a plain value. */ pub muts: HashSet<At>, /** Each `*x` that only follows a reference or a `Box`, though `x` may have a `Deref` of its own. */ pub plain: HashSet<(At, At)>, /** See `Step`. */ pub steps: HashMap<(At, At), Vec<Rc<Step>>>, /** The same, but nobody would notice that the interpreter does something else. */ pub silent: Option<String> }

pub fn known(p: &Prog, f: &FnE) -> Known {
    let Some(book) = p.book.clone() else { return Known::default() };
    let facts = book.facts(&f.key); let caps = facts.vars.iter().map(|v| &v.0).filter(|n| n.starts_with(|c: char| c.is_uppercase())).cloned().collect();
    // As it was built: every place is where it was.
    if f.built.as_ref().map_or(true, |b| *b.1 == *f.body) {
        let new = read(&f.body); let mut k = Known { caps, moves: facts.moves.clone(), wides: facts.wides.clone(), bigs: facts.bigs.clone(), ..Known::default() };
        for n in &new.nodes { if let Some(s) = facts.at(n) { k.calls.insert((n.at, n.end), s); } else if is_star(n) && facts.plain(n) { k.plain.insert((n.at, n.end)); } }
        let open = no_copies(f);
        for v in &facts.vars { if !v.0.is_empty() { if let Some(t) = parse(&v.2) { if lent(&t, &open) || has_mut(&t) { k.refs.insert(v.1); } if !is_num(&t) && has_num(&t) { k.shapes.insert(v.1, t.clone()); } if is_num(&t) { k.nums.insert(v.1, t); } else if is_mut(&t) { k.muts.insert(v.1); } else if is_own(&t) { k.own.insert(v.1); } } } }
        k.steps = steps_of(f, &facts);
        if new.nodes.iter().any(|n| n.kind == '.') { theirs(p, f, &book, &facts, new, &mut k); }
        return k;
    }
    let (was, now) = (read(&f.built.as_ref().unwrap().1), read(&f.body));
    let mut c = Cx { p, f, same: false, book: &book, facts: &facts, was, now, off: HashSet::new(), found: HashMap::new(), types: Default::default(), deep: Default::default() };
    Known { caps, ..c.run() }
}
fn is_star(n: &Node) -> bool { n.kind == 'd' && matches!(n.expr, Some(Expr::Unary(_))) }
/// Type parameters that may be a `&mut X`, as they do not have to be `Copy`.
fn no_copies(f: &FnE) -> Vec<String> { let known = crate::prog::bounds(f); crate::prog::type_params(f).into_iter().filter(|t| !known.iter().any(|(p, b)| p == t && b.iter().any(|b| b == "Copy"))).collect() }
fn lent(t: &Type, open: &[String]) -> bool { match t { Type::Reference(_) => true, Type::Path(p) => p.path.get_ident().map_or(false, |i| open.iter().any(|o| i == o)), _ => false } }
/// What comes out of this `copied`, `cloned` or `clone` is a reference.
pub fn copies_reference(s: &Site, name: &str) -> bool {
    if name == "clone" { return s.path.starts_with("<&") && s.path.ends_with(" as std::clone::Clone>::clone"); }
    if s.path.starts_with("std::option::Option::<") || s.path.starts_with("std::result::Result::<") { return parse(&s.ret).is_some_and(|t| matches!(generic(&t, 0), Some(Type::Reference(_)))); }
    s.path.split_once(&format!("::{name}::<")).is_some_and(|x| x.1.starts_with('&'))
}
/// With a `&mut` in it nothing is `Copy`.
fn has_mut(t: &Type) -> bool {
    struct M(bool); impl<'a> visit::Visit<'a> for M { fn visit_type(&mut self, t: &'a Type) { match t { Type::Reference(r) if r.mutability.is_some() => self.0 = true, Type::BareFn(_) | Type::TraitObject(_) | Type::ImplTrait(_) => {} t => visit::visit_type(self, t) } } }
    let mut m = M(false); visit::Visit::visit_type(&mut m, t); m.0
}
fn is_mut(t: &Type) -> bool {
    let Type::Reference(r) = t else { return false }; if r.mutability.is_none() { return false; }
    // A `Box` is what is in it.
    let mut t = &*r.elem; while ty_name(t) == "Box" { let Some(i) = generic(t, 0) else { break }; t = i; }
    is_num(t) || matches!(t, Type::Reference(r) if matches!(&*r.elem, Type::Path(p) if p.path.is_ident("str"))) || matches!(ty_name(t).as_str(), "bool" | "char")
}
/// Something that may be `Copy`, and has parts that can change.
fn is_own(t: &Type) -> bool { match t { Type::Path(p) => !p.path.get_ident().map_or(false, |i| i == "bool" || i == "char") && !matches!(ty_name(t).as_str(), "String" | "Vec" | "Box" | "Rc" | "Arc" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque"), Type::Tuple(t) => t.elems.iter().any(is_own), Type::Array(_) => true, _ => false } }
fn is_num(t: &Type) -> bool { matches!(t, Type::Path(p) if p.path.get_ident().map_or(false, |i| crate::value::int(&i.to_string()) || matches!(i.to_string().as_str(), "f64" | "f32"))) }
/// A list, a tuple or so with numbers in it.
pub fn has_num(t: &Type) -> bool {
    match t { Type::Array(a) => has_num(&a.elem), Type::Slice(a) => has_num(&a.elem), Type::Reference(r) => has_num(&r.elem), Type::Tuple(t) => t.elems.iter().any(has_num), Type::Path(p) => is_num(t) || p.path.segments.last().map_or(false, |s| matches!(&s.arguments, PathArguments::AngleBracketed(a) if a.args.iter().any(|a| matches!(a, GenericArgument::Type(t) if has_num(t))))), _ => false }
}
/// The fields of types that are not ours.
fn theirs(p: &Prog, f: &FnE, book: &Book, facts: &Facts, now: Code, k: &mut Known) {
    let mut c = Cx { p, f, same: true, book, facts, was: Code::default(), now, off: HashSet::new(), found: HashMap::new(), types: Default::default(), deep: Default::default() };
    c.found = c.now.nodes.iter().filter_map(|n| Some(((n.at, n.kind, n.name.clone()), facts.at(n)?))).collect();
    c.fields(k);
}
/// The same for a whole function: the type as rustc writes it, and the field.
pub fn fields(p: &Prog, f: &FnE, book: &Book) -> Vec<(String, String)> {
    let new = read(&f.body); if !new.nodes.iter().any(|n| n.kind == '.') { return vec![]; }
    let mut k = Known::default(); theirs(p, f, book, &book.facts(&f.key), new, &mut k);
    k.calls.values().filter(|s| s.kind == 'x').map(|s| (s.ret.clone(), s.path.clone())).collect()
}
/// How the wrapper of a field is called.
pub fn field_name(of: &str, name: &str) -> String {
    // `Reverse<&u8>` is another type than `Reverse<u8>`. Whether it is behind a reference itself does not matter.
    let mut t = of.trim(); while let Some(r) = t.strip_prefix('&') { t = r.trim_start(); if t.starts_with('\'') { t = t.split_once(' ').map_or("", |x| x.1.trim_start()); } t = t.strip_prefix("mut ").unwrap_or(t); }
    format!("field {}{} {name}", "&".repeat(t.matches('&').count()), bare(of))
}
/// The types of ours in this one.
fn mentions(p: &Prog, t: &Type) -> Vec<u32> {
    struct M<'a>(&'a Prog, Vec<u32>); impl<'a> visit::Visit<'a> for M<'_> { fn visit_type(&mut self, t: &'a Type) { if let Type::Path(_) = t { if let Some(i) = self.0.said(t).filter(|i| *i > crate::value::ERROR) { self.1.push(i); } } visit::visit_type(self, t); } }
    let mut m = M(p, vec![]); visit::Visit::visit_type(&mut m, t); m.1
}
impl Facts {
    pub fn sites(&self) -> impl Iterator<Item = &Rc<Site>> { self.calls.values().flatten() }
    /// The types of its variables. Without a name: what it gives.
    pub fn types(&self) -> impl Iterator<Item = (&str, &str)> { self.vars.iter().map(|v| (v.0.as_str(), v.2.as_str())) }
    /// Has `key` the wrappers for its types, wherever it is called here? And does it get a closure of this function each time?
    pub fn framed(&self, key: &str, own: bool, fns: &[String]) -> (bool, bool) {
        let mut l = self.calls.values().flatten().filter(|s| matches!(s.kind, 'f' | 'F') && s.path == key).peekable(); if l.peek().is_none() { return (false, true); }
        l.fold((true, true), |r, s| (r.0 && s.framed(own), r.1 && (s.gets(fns) || s.params.iter().any(|p| p.contains("fn(") && p.contains(" {")))))
    }
    /// A closure of ours goes to `key` somewhere here. No compiled version of it can have that.
    pub fn hands(&self, key: &str, fns: &[String]) -> bool { self.calls.values().flatten().any(|s| matches!(s.kind, 'f' | 'F') && s.path == key && s.gets(fns)) }
    /// `self.digits(&mut chars)`, with a `let chars = text.chars()`: that one is ours, and compiled code could not go on with it.
    pub fn lends(&self, key: &str) -> bool { self.calls.values().flatten().any(|s| matches!(s.kind, 'f' | 'F') && s.path == key && self.lends_ours(s)) }
    fn lends_ours(&self, s: &Site) -> bool { s.params.iter().any(|p| { let t = behind_text(p); t.len() < p.len() && p[..p.len() - t.len()].contains("mut ") && ["std::str::", "std::slice::Iter", "std::vec::IntoIter", "std::array::IntoIter", "std::iter::"].iter().any(|s| t.starts_with(s)) && self.vars.iter().any(|v| short(&v.2) == short(t)) }) }
    /// Everything that `key` is called with here is of a type of ours, or one that the interpreter has.
    pub fn only_ours(&self, p: &Prog, key: &str, known: Vec<String>) -> bool {
        fn ours(t: &Type, p: &Prog, known: &[String]) -> bool {
            match t {
                Type::Reference(r) => ours(&r.elem, p, known), Type::Paren(t) => ours(&t.elem, p, known), Type::Slice(s) => ours(&s.elem, p, known), Type::Array(s) => ours(&s.elem, p, known), Type::Tuple(l) => l.elems.iter().all(|t| ours(t, p, known)),
                Type::Path(q) => {
                    let n = ty_name(t); if q.path.get_ident().map_or(false, |i| known.iter().any(|k| i == k)) { return true; }
                    let inner = || if let PathArguments::AngleBracketed(a) = &q.path.segments.last().unwrap().arguments { a.args.iter().all(|a| if let GenericArgument::Type(t) = a { ours(t, p, known) } else { true }) } else { true };
                    (q.path.get_ident().is_some() && (crate::value::int(&n) || matches!(n.as_str(), "str" | "bool" | "char" | "f64" | "f32")) || q.path.segments[0].ident == "std" && matches!(n.as_str(), "String" | "Vec" | "Option" | "Result" | "Box" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque") || p.said(t).map_or(false, |i| i > crate::value::ERROR)) && inner()
                }
                _ => false,
            }
        }
        let mut any = false;
        for s in self.calls.values().flatten().filter(|s| s.path == key) { any = true; if !s.params.iter().all(|t| parse(t).map_or(false, |t| ours(&t, p, &known))) { return false; } }
        any
    }
    /// Generic ones that there is no compiled version of, for these types.
    pub fn bare(&self, own: bool) -> Vec<&str> { let mut l: Vec<&str> = self.calls.values().flatten().filter(|s| s.kind == 'F' && !s.told(own)).map(|s| s.path.as_str()).collect(); l.sort(); l.dedup(); l }
    /// Values of other types with a `T` that are made there: `LinkedList::<T>::new()`.
    pub fn made(&self, of: &[String]) -> Vec<&str> {
        let has = |t: &str| t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| of.iter().any(|g| g == w));
        self.calls.values().flatten().filter(|s| s.kind == 'w' && !s.path.starts_with('<') && has(&s.ret) && !s.params.iter().any(|p| has(p)) && !["std::vec::", "std::collections::HashMap", "std::collections::HashSet", "std::collections::BTree", "std::collections::VecDeque", "std::option::", "std::boxed::"].iter().any(|c| s.path.starts_with(c))).map(|s| s.path.as_str()).collect()
    }
    /// Methods of ours that compiled code has for some type with parameters: what we made of that type may not be one of those.
    pub fn on_made(&self, p: &Prog) -> Vec<(u32, String)> {
        self.calls.values().flatten().filter(|s| s.kind == 'w' && s.path.starts_with('<')).filter_map(|s| { let t = behind(&parse(s.params.first()?)?).clone(); if generic(&t, 0).is_none() { return None; } Some((p.said(&t)?, last(&s.path).to_string())) }).collect()
    }
    /// Functions of ours that get one of these types there, whichever argument it is.
    pub fn given(&self, p: &Prog, of: &[u32], own: bool) -> Vec<&str> {
        let mut l: Vec<&str> = self.calls.values().flatten().filter(|s| s.kind == 'f' && !s.told(own) && s.params.iter().any(|t| parse(t).map_or(false, |t| mentions(p, &t).iter().any(|i| of.contains(i))))).map(|s| s.path.as_str()).collect(); l.sort(); l.dedup(); l
    }
    /// The types with a `T` that functions give back which run interpreted.
    /// `write!` into something behind a `dyn`, which nobody has a wrapper for.
    pub fn writes_dyn(&self) -> bool { self.calls.values().flatten().any(|s| s.path.starts_with("<dyn ") && last(&s.path) == "write_fmt" && s.kind != 'w') }
    pub fn vague(&self, p: &Prog, own: bool) -> Vec<u32> { self.calls.values().flatten().filter(|s| s.kind == 'F' && !s.told(own)).filter_map(|s| parse(&s.ret)).flat_map(|t| mentions(p, &t)).filter(|i| p.open(*i)).collect() }
    /// Maps that the interpreter itself looks into there.
    pub fn trees(&self) -> Vec<Type> { self.calls.values().flatten().filter(|s| s.kind == 'i').flat_map(|s| s.params.first().filter(|p| p.contains("collections::BTree")).into_iter().chain(Some(&s.ret).filter(|r| r.contains("collections::") && s.path.contains("Iterator>::collect::<")))).filter_map(|p| parse(p)).collect() }
    /// Methods of ours of a type with a `T`. If the interpreter has made such a value, it has to run them.
    pub fn on_own(&self, own: bool) -> Vec<&str> { let mut l: Vec<&str> = self.calls.values().flatten().filter(|s| s.kind == 'f' && !s.told(own) && s.params.first().map_or(false, |p| p.contains('<') && !p.contains("std::") && !p.contains('{'))).map(|s| s.path.as_str()).collect(); l.sort(); l.dedup(); l }
    /// Functions of ours that are called there without a word of it: `next` in a loop, `deref`, `eq`.
    pub fn implied(&self) -> Vec<&str> { let mut l: Vec<&str> = self.calls.values().flatten().filter(|s| matches!(s.kind, 'f' | 'F') && matches!(last(&s.path).split('@').next().unwrap(), "next" | "into_iter" | "from_iter" | "deref" | "deref_mut" | "index" | "index_mut" | "eq" | "ne" | "cmp" | "partial_cmp" | "add" | "sub" | "mul" | "div" | "rem" | "neg" | "not" | "add_assign" | "sub_assign" | "mul_assign" | "div_assign")).map(|s| s.path.as_str()).collect(); l.sort(); l.dedup(); l }
    /// rustc has looked at this function, and has put no `deref` there.
    fn plain(&self, n: &Node) -> bool { !(self.calls.is_empty() && self.vars.is_empty()) && !self.calls.get(&n.at).map_or(false, |l| l.iter().any(|s| s.end == n.end && matches!(last(&s.path).split('@').next(), Some("deref" | "deref_mut")))) }
    fn at(&self, n: &Node) -> Option<Rc<Site>> {
        let l = self.calls.get(&n.at)?;
        match n.kind { 'm' | 'p' | 'v' => l.iter().find(|s| last(&s.path) == last(&n.name)), 'o' => l.iter().find(|s| s.end == n.end && { let p = last(&s.path).split(['@', '#']).next().unwrap(); p == n.name || n.name == "index" && p == "index_mut" || n.name == "ne" && p == "eq" }), 'd' | 'c' => l.iter().find(|s| s.end == n.end && s.kind == 'f' && last(&s.path) == if s.ret.starts_with("&mut ") { "deref_mut" } else { "deref" }), '?' => l.iter().find(|s| last(&s.path) == "from_residual"), 'e' => l.iter().find(|s| s.end == n.end && s.kind == 'g' && matches!(last(&s.path), "next" | "into_iter")).or_else(|| l.iter().find(|s| s.end == n.end && last(&s.path) == "into_iter" && s.ret.contains("::IterMut<"))), _ => None }.cloned()
    }
}
struct Cx<'a> {
    /** The code is what rustc saw, so its answers are those for the very same places. */ same: bool,
    p: &'a Prog, f: &'a FnE, book: &'a Book, facts: &'a Facts, was: Code, now: Code,
    /// Variables that are new, or not what they were.
    off: HashSet<String>,
    found: HashMap<(At, char, String), Rc<Site>>,
    types: std::cell::RefCell<HashMap<usize, Option<Type>>>, deep: std::cell::Cell<usize>,
}
impl Cx<'_> {
    fn run(&mut self) -> Known {
        // A variable is what it was if it is still made of the same things.
        let old: HashSet<&str> = self.was.decls.iter().map(|d| d.text.as_str()).collect();
        self.off = self.now.decls.iter().filter(|d| !old.contains(d.text.as_str())).map(|d| d.name.clone()).collect();
        loop { let more: Vec<String> = self.now.decls.iter().filter(|d| !self.off.contains(&d.name) && d.uses.iter().any(|u| self.off.contains(u))).map(|d| d.name.clone()).collect(); if more.is_empty() { break; } self.off.extend(more); }
        // Or if it has the type that it had, whatever it is made of now. Each may tell about others.
        for _ in 0..4 {
            self.found = self.match_up(); self.types.borrow_mut().clear();
            let back: Vec<String> = self.off.iter().filter(|n| {
                let had: HashSet<String> = self.facts.vars.iter().filter(|v| v.0 == **n).map(|v| bare(&v.2)).collect();
                had.len() == 1 && self.now.decls.iter().enumerate().filter(|d| d.1.name == **n).all(|(i, _)| self.decl_type(i).map_or(false, |t| had.contains(&name_of(&t)) || loose(&t) && had.iter().all(|h| fits(&t, h))))
            }).cloned().collect();
            if back.is_empty() { break; }
            for b in back { self.off.remove(&b); }
        }
        let mut k = Known::default();
        for n in &self.now.nodes {
            if let Some(s) = self.site_of(n) { k.calls.insert((n.at, n.end), s.clone()); continue; }
            if is_star(n) && self.plainly(n) { k.plain.insert((n.at, n.end)); }
            if let Some(w) = self.doubt(n) { if !k.unsure.contains(&w) { k.unsure.push(w); } }
        }
        // `for x in list`, where `list` is a `&mut Vec<u8>`.
        for n in self.now.nodes.iter().filter(|n| n.kind == 'e') { if let Some(Type::Reference(TypeReference { mutability: Some(_), .. })) = n.expr.as_ref().and_then(|e| self.type_of(e)) { k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: "into_iter".into(), params: vec![], ret: "std::slice::IterMut<_>".into(), end: n.end, which: None })); } }
        // What does something else for these: `remove` of a `VecDeque` gives an `Option`, and what comes out of a `&mut Vec` is lent as well.
        for n in self.now.nodes.iter().filter(|n| n.kind == 'm' && matches!(&*n.name, "remove" | "into_iter" | "flatten")) {
            let Some(Expr::MethodCall(m)) = &n.expr else { continue }; let Some(t) = self.type_of(&m.receiver) else { continue }; let lent = |t: &Type| matches!(t, Type::Reference(TypeReference { mutability: Some(_), .. }));
            let (path, on, ret) = match &*n.name {
                "remove" if ty_name(&self.leads(&t)) == "VecDeque" => ("std::collections::VecDeque::<_>::remove", "&mut std::collections::VecDeque<_>", "std::option::Option<_>"),
                "into_iter" if lent(&t) && matches!(behind(&t), Type::Slice(_) | Type::Array(_)) | matches!(ty_name(&t).as_str(), "Vec" | "VecDeque") => ("into_iter", "&mut std::vec::Vec<_>", "std::slice::IterMut<_>"),
                "flatten" if self.item(&t).is_some_and(|t| lent(&t)) => ("flatten", "std::slice::IterMut<_>", "_"), _ => continue,
            };
            let mut params = vec![on.to_string()]; if n.name == "remove" { params.push("usize".into()); }
            k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: path.into(), params, ret: ret.into(), end: n.end, which: None }));
        }
        self.fields(&mut k); self.steps(&mut k);
        let open = no_copies(self.f); self.moves(&mut k, &open); self.wides(&mut k); k.bigs = self.facts.bigs.clone();
        for (i, d) in self.now.decls.iter().enumerate() { if let Some(t) = self.decl_type(i) { if lent(&t, &open) || has_mut(&t) { k.refs.insert(d.at); } if !is_num(&t) && has_num(&t) { k.shapes.insert(d.at, t.clone()); } if is_num(&t) { k.nums.insert(d.at, t); } else if is_mut(&t) { k.muts.insert(d.at); } else if is_own(&t) { k.own.insert(d.at); } } }
        k
    }
    /// The same for those with 128 bits.
    fn wides(&self, k: &mut Known) {
        let on = |n: &Node| match &n.expr { Some(e @ (Expr::Binary(_) | Expr::Unary(_))) => Some((start(e), finish(e))), _ => None };
        for n in &self.now.nodes {
            let Some(at) = on(n) else { continue };
            let t = self.was.nodes.iter().filter(|o| o.text == n.text).filter_map(on).find_map(|a| self.facts.wides.get(&a)).cloned();
            let t = t.or_else(|| match &n.expr { Some(Expr::Binary(b)) => [&b.left, &b.right].into_iter().filter_map(|e| self.type_of(e)).find(|t| crate::wide::is(&ty_name(t))), Some(Expr::Unary(u)) => self.type_of(&u.expr).filter(|t| crate::wide::is(&ty_name(t))), _ => None });
            if let Some(t) = t { k.wides.insert(at, t); }
        }
    }
    /// What was moved before still is. For something new its type says so.
    fn moves(&self, k: &mut Known, open: &[String]) {
        let on = |n: &Node| match &n.expr { Some(Expr::Index(i)) => Some((start(i), finish(i))), Some(e @ (Expr::Field(_) | Expr::Path(_) | Expr::Unary(ExprUnary { op: UnOp::Deref(_), .. }))) => Some((start(e), finish(e))), _ => None };
        for n in &self.now.nodes {
            let Some(at) = on(n) else { continue };
            let mut was = self.was.nodes.iter().filter(|o| o.kind == n.kind && o.text == n.text).filter_map(on).peekable();
            let moved = if was.peek().is_some() && !n.uses.iter().any(|u| self.off.contains(u)) { was.any(|a| self.facts.moves.contains(&a)) } else { n.expr.as_ref().and_then(|e| self.type_of(e)).map_or(false, |t| lent(&t, open) || has_mut(&t)) };
            if moved { k.moves.insert(at); }
        }
    }
    /// Where a `deref_mut` was called before, it is now. For something new, only rustc can tell.
    fn steps(&self, k: &mut Known) {
        fn alike(o: &Place, n: &Place) -> bool { o.text == n.text && o.changes == n.changes && o.given == n.given }
        let steps = steps_of(self.f, self.facts); let (was, now) = (places(&self.f.built.as_ref().unwrap().1), places(&self.f.body));
        for (i, n) in now.iter().enumerate() {
            let l: Vec<&Place> = was.iter().filter(|o| alike(o, n)).collect();
            let at = |o: &Place| steps.get(&(o.at, o.end)); let of = |o: &Place| at(o).map_or(vec![], |l| l.iter().map(|s| s.of.as_str()).collect::<Vec<_>>());
            let new = n.uses.iter().any(|u| self.off.contains(u));
            let one = if new || l.is_empty() { None } else if l.windows(2).all(|w| of(w[0]) == of(w[1])) { Some(l[0]) } else if l.len() == now.iter().filter(|o| alike(o, n)).count() { Some(l[now[..i].iter().filter(|o| alike(o, n)).count()]) } else { None };
            if let Some(o) = one { if let Some(s) = at(o) { k.steps.insert((n.at, n.end), s.clone()); } continue; }
            // `grown(health)`: a `&mut Mut<Health>` may become a `&mut Health` there.
            let t = self.type_of(&n.on); if !n.changes && !(n.given && t.as_ref().map_or(true, |t| matches!(t, Type::Reference(TypeReference { mutability: Some(_), .. })))) { continue; }
            // Nobody knows what that is, but there are some of those here.
            let about = || self.facts.vars.iter().find_map(|v| self.notices(&parse(&v.2)?));
            if let Some(t) = match t { Some(t) => self.notices(&t), None => about() } { k.silent.get_or_insert(format!("something new behind the `DerefMut` of `{t}`")); }
        }
    }
    /// Does a change of something in there go through the `DerefMut` of somebody else's type?
    fn notices(&self, t: &Type) -> Option<String> {
        let mut t = behind(t).clone();
        for _ in 0..8 {
            if self.own(&t).is_some() { return None; }
            let n = name_of(&t); let other = matches!(&t, Type::Path(p) if p.path.segments.len() > 1 && p.path.segments[0].ident != "std");
            let s = ["deref", "deref_mut"].iter().flat_map(|d| self.book.uses(d, &n)).next();
            if other && s.is_some() { return Some(n); }
            t = behind(&parse(&s?.ret)?).clone();
        }
        None
    }
    fn fields(&self, k: &mut Known) {
        for n in self.now.nodes.iter().filter(|n| n.kind == '.') {
            let Some(Expr::Field(ExprField { base, member, .. })) = &n.expr else { continue };
            let m = match member { Member::Named(m) => m.to_string(), Member::Unnamed(i) => i.index.to_string() };
            let Some(t) = self.type_of(base) else { continue }; let t = &self.leads(&t);
            // With something of ours in it, like a `Reverse<Point>`, nobody has a wrapper for that.
            let kind = match self.foreign(t) { Some(true) => 'x', Some(false) => 'g', None => continue };
            k.calls.insert((n.at, n.end), Rc::new(Site { kind, path: m, params: vec![], ret: t.to_token_stream().to_string(), end: n.end, which: None }));
        }
    }
    /// Where rustc looks for a field of that: it goes through a `Box`, and whatever else has a `Deref`.
    fn leads(&self, t: &Type) -> Type {
        let mut t = behind(t).clone();
        for _ in 0..8 {
            if self.p.said(&t).is_some() { break; }
            let std = matches!(&t, Type::Path(p) if p.path.segments.len() == 1 || p.path.segments[0].ident == "std");
            let next = if std && matches!(ty_name(&t).as_str(), "Box" | "Rc" | "Arc" | "Cow" | "Ref" | "RefMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" | "ManuallyDrop" | "LazyLock" | "LazyCell") { generic(&t, 0).cloned() }
                else { let n = name_of(&t); ["deref", "deref_mut"].iter().flat_map(|d| self.book.uses(d, &n)).next().and_then(|s| parse(&s.ret)) };
            match next { Some(n) => t = behind(&n).clone(), None => break }
        }
        t
    }
    /// A type of somebody else, with nothing of ours in it that it could lead to.
    fn foreign(&self, t: &Type) -> Option<bool> {
        struct S<'a, 'b>(&'a Cx<'b>, bool); impl<'a> visit::Visit<'a> for S<'_, '_> { fn visit_type(&mut self, t: &'a Type) { if matches!(t, Type::Path(_)) && self.0.p.said(t).is_some() || matches!(t, Type::Infer(_) | Type::ImplTrait(_) | Type::TraitObject(_)) { self.1 = true; } visit::visit_type(self, t); } }
        let Type::Path(p) = t else { return None };
        if self.p.said(t).is_some() { return None; }
        // A macro made it, and nobody here has seen what is in it.
        if let Some(i) = p.path.get_ident().filter(|_| p.qself.is_none()) { return (i != "Self" && i != "str" && i.to_string().starts_with(char::is_uppercase) && i != "_" && !matches!(&*i.to_string(), "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo") && !crate::prog::type_params(self.f).iter().any(|g| i == g.as_str())).then_some(false); }
        if p.qself.is_some() || p.path.segments.len() < 2 || matches!(p.path.segments.last().unwrap().ident.to_string().as_str(), "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo") || crate::prog::type_params(self.f).iter().any(|g| p.path.segments[0].ident == g.as_str()) { return None; }
        let mut s = S(self, false); visit::Visit::visit_type(&mut s, t); Some(!s.1)
    }
    /// `*x` is what `x` points to, and no `deref` of anybody.
    fn plainly(&self, n: &Node) -> bool {
        let mut was = self.was.nodes.iter().filter(|o| o.kind == n.kind && o.text == n.text).peekable();
        if !n.uses.iter().any(|u| self.off.contains(u)) && was.peek().is_some() { return was.all(|o| self.facts.plain(o)); }
        let Some(Expr::Unary(u)) = &n.expr else { return false };
        self.type_of(&u.expr).map_or(false, |t| matches!(t, Type::Reference(_)) || ty_name(&t) == "Box")
    }
    fn site_of(&self, n: &Node) -> Option<&Rc<Site>> { self.found.get(&(n.at, n.kind, n.name.clone())) }
    /// The places that are as they were, and what they are.
    fn match_up(&self) -> HashMap<(At, char, String), Rc<Site>> {
        let mut out = HashMap::new();
        let mut was: HashMap<(char, &str), Vec<&Node>> = HashMap::new();
        for n in &self.was.nodes { was.entry((n.kind, &n.text)).or_default().push(n); }
        let mut seen: HashMap<(char, &str), usize> = HashMap::new(); let mut all: HashMap<(char, &str), usize> = HashMap::new();
        for n in &self.now.nodes { *all.entry((n.kind, &n.text)).or_default() += 1; }
        for n in &self.now.nodes {
            let id = (n.kind, n.text.as_str()); let i = seen.entry(id).or_default(); let at = *i; *i += 1;
            if n.uses.iter().any(|u| self.off.contains(u)) { continue; }
            let Some(l) = was.get(&id) else { continue };
            let s = if l.len() == all[&id] { self.facts.at(l[at]) } else { let s: Vec<_> = l.iter().map(|o| self.facts.at(o)).collect(); if s.windows(2).all(|w| match (&w[0], &w[1]) { (Some(a), Some(b)) => a.path == b.path && a.ret == b.ret && a.kind == b.kind, (None, None) => true, _ => false }) { s[0].clone() } else { None } };
            if let Some(s) = s { out.insert((n.at, n.kind, n.name.clone()), s); }
        }
        out
    }
    /// Is this one certain to work? If not, why.
    fn doubt(&self, n: &Node) -> Option<String> {
        // It was there before, and rustc had nothing to say about it.
        if !n.uses.iter().any(|u| self.off.contains(u)) && self.was.nodes.iter().any(|o| o.kind == n.kind && o.text == n.text) { return None; }
        let e = n.expr.as_ref()?;
        match (n.kind, e) {
            ('m', Expr::MethodCall(m)) => {
                let Some(t) = self.type_of(&m.receiver) else { return Some(format!(".{}() of something new", n.name)) };
                match self.method(&t, &n.name, m.turbofish.is_some()) { Ok(_) if !self.takes(&t, m) => Some(format!(".{}() of {} with something new", n.name, name_of(&t))), Ok(_) => None, Err(w) => Some(w) }
            }
            ('p', Expr::Call(c)) => {
                let Expr::Path(p) = &*c.func else { return None };
                if p.path.get_ident().map_or(false, |i| self.now.decls.iter().any(|d| *i == d.name) || matches!(i.to_string().as_str(), "Some" | "Ok" | "Err")) { return None; }
                self.call(p).err()
            }
            ('o', Expr::Binary(b)) => { let (l, r) = (self.type_of(&b.left), self.type_of(&b.right)); match (l, r) { (Some(l), Some(r)) if self.plain(&l) && self.plain(&r) => None, _ => Some(format!("`{}` with something new", b.op.to_token_stream())) } }
            ('o', Expr::Unary(u)) => match self.type_of(&u.expr) { Some(t) if self.plain(&t) => None, _ => Some(format!("`{}` of something new", u.op.to_token_stream())) },
            ('o', Expr::Index(i)) => match self.type_of(&i.expr) { Some(t) if self.plain(&t) => None, _ => Some("`[..]` of something new".into()) },
            ('.', Expr::Field(f)) => match self.type_of(&f.base) { Some(t) if self.field(&t, &f.member).is_some() => None, _ => Some(format!(".{} of something new", n.name)) },
            ('?', Expr::Try(t)) => {
                let (Some(e), Some(r)) = (self.type_of(&t.expr), self.gives()) else { return Some("`?` on something new".into()) };
                if ty_name(&e) != ty_name(&r) { return Some("`?` on something new".into()); }
                let (Some(a), Some(b)) = (generic(behind(&e), 1), generic(behind(&r), 1)) else { return if ty_name(&e) == "Option" { None } else { Some("`?` on something new".into()) } };
                let (a, b) = (name_of(a), name_of(b));
                if a == b || ["Infallible", "!"].iter().any(|n| self.book.uses("from_residual", &format!("Result<{n},{a}>")).iter().any(|s| parse(&s.ret).map_or(false, |t| generic(&t, 1).map_or(false, |t| name_of(t) == b)))) { None } else { Some(format!("`?` from {a} to {b}")) }
            }
            ('!', e) => match self.type_of(e) { Some(t) if matches!(ty_name(behind(&t)).as_str(), "str" | "String") => None, _ => Some(format!("{}!(..) of something new", n.name)) },
            ('a', _) => Some("`.await` of something new".into()),
            ('e', x) => match self.type_of(x) { Some(t) if self.item(&t).is_some() => None, _ => Some("going over something new".into()) },
            _ => None,
        }
    }
    fn gives(&self) -> Option<Type> { match &self.f.sig.output { ReturnType::Default => None, ReturnType::Type(_, t) => Some(self.full(t)) } }
    /// As rustc would write it.
    fn full(&self, t: &Type) -> Type { self.p.full_names(&self.f.scope, &self.p.unfold(&self.f.scope, t)) }
    fn own(&self, t: &Type) -> Option<u32> { self.p.said(t).filter(|i| *i > crate::value::ERROR && self.p.types[*i as usize].src.is_some()) }
    /// Can the interpreter look into it? What is in a list or an `Option` does not matter to them.
    fn plain(&self, t: &Type) -> bool {
        match behind(t) {
            Type::Path(p) if p.qself.is_none() => { let n = ty_name(t); let std = p.path.segments.len() == 1 || p.path.segments[0].ident == "std"; self.own(t).is_some() || std && (crate::value::int(&n) || matches!(n.as_str(), "str" | "String" | "bool" | "char" | "f32" | "f64" | "Int__" | "Float__" | "Option" | "Result" | "Vec" | "Box" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque" | "Ordering" | "Iterator" | "Range" | "RangeInclusive")) }
            Type::Slice(_) | Type::Array(_) => true, Type::Tuple(_) => true, _ => false,
        }
    }
    /// The type of a field of ours.
    fn field(&self, t: &Type, m: &Member) -> Option<Type> {
        if let (Type::Tuple(t), Member::Unnamed(i)) = (behind(t), m) { return t.elems.iter().nth(i.index as usize).cloned(); }
        let whole = self.leads(t); let t = &self.p.types[self.own(&whole)? as usize];
        let v = t.variants.first()?;
        let i = match m { Member::Named(n) => v.fields.iter().position(|f| *n == **f)?, Member::Unnamed(i) => i.index as usize };
        let Some(Item::Struct(s)) = &t.src else { return None }; let full = |x: &Type| self.p.full_names(&t.module, &self.p.unfold(&t.module, x)); let x = v.ftypes.get(i)?;
        let names: Vec<String> = s.generics.type_params().map(|g| g.ident.to_string()).collect(); if names.is_empty() { return Some(full(x)); }
        // A `T` is what it is in this one.
        let Type::Path(w) = &whole else { return Some(parse_quote!(_)) };
        let given: Vec<Type> = match &w.path.segments.last()?.arguments { syn::PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] };
        if given.len() != names.len() { return Some(parse_quote!(_)); }
        let (mut there, mut back) = (HashMap::new(), HashMap::new());
        for (k, (n, g)) in names.iter().zip(&given).enumerate() { let id = quote::format_ident!("GIVEN{k}__"); there.insert(n.clone(), id.to_token_stream()); back.insert(id.to_string(), g.to_token_stream()); }
        Some(crate::prog::subst(&full(&crate::prog::subst(x, &there)), &back))
    }
    /// What a method gives, if we know who runs it.
    fn method(&self, t: &Type, name: &str, told: bool) -> std::result::Result<Option<Type>, String> {
        let what = || format!(".{name}() of {}", name_of(t));
        if matches!(behind(t), Type::Infer(_)) { return Err(format!(".{name}() of something new")); }
        // Somewhere else in the crate, rustc saw it.
        let l = self.book.uses(name, &name_of(t));
        if l.iter().any(|s| s.kind == 'g') { return Err(what()); }
        let ret = || { let mut r: Vec<&str> = l.iter().map(|s| s.ret.as_str()).collect(); r.dedup(); if let [r] = r[..] { parse(r) } else { None } };
        // What it gives depends on who wants it.
        if matches!(name, "into" | "try_into" | "parse" | "collect" | "sum" | "product" | "unwrap_or_default" | "or_default" | "borrow" | "as_ref" | "as_mut") && !told { return match name { "as_ref" | "as_mut" if matches!(ty_name(t).as_str(), "Option" | "Result") => Ok(points_in(t, name == "as_mut")), "unwrap_or_default" if self.plain(t) && l.iter().any(|s| s.kind != 'g') => Ok(ret()), _ => Err(what()) }; }
        if let Some(i) = self.own(t) { if let Some(f) = self.p.method(&self.p.types[i as usize].key, name) { return Ok(self.book.gives(&self.p.fns[f as usize].key)); } if matches!(name, "clone" | "to_owned") { return Ok(Some(behind(t).clone())); } }
        if l.iter().any(|s| matches!(s.kind, 'w' | 'f' | 'F' | 'i')) { return Ok(std_gives(t, name).or_else(ret)); }
        if self.own(t).is_none() && self.plain(t) && M::of(name) != M::Other { return Ok(std_gives(t, name)); }
        Err(what())
    }
    /// `out.put(7)` was compiled for a number, which is of no use for `out.put(Point { .. })`.
    fn takes(&self, t: &Type, m: &ExprMethodCall) -> bool {
        if self.own(t).is_some() { return true; }
        let name = m.method.to_string(); let l = self.book.uses(&name, &name_of(t));
        // One wrapper for each type that it was used with.
        if l.is_empty() || !l.iter().all(|s| s.kind == 'w' && s.path.ends_with('>')) { return true; }
        let have: Vec<Option<String>> = m.args.iter().map(|a| self.type_of(a).map(|t| flat(&t.to_token_stream().to_string()))).collect();
        l.iter().any(|s| s.params.len() == have.len() + 1 && have.iter().zip(&s.params[1..]).all(|(h, p)| h.as_ref().map_or(p.contains("{closure@"), |h| could(h, &flat(p)))))
    }
    /// The same for `path(..)`.
    fn call(&self, p: &ExprPath) -> std::result::Result<Option<Type>, String> {
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        let name = s.join("::");
        if let Some(f) = self.p.resolve_fn(&self.f.scope, &s) { return Ok(self.book.gives(&self.p.fns[f as usize].key)); }
        // A type of ours with something in it: `Some(..)`, `Shape::Circle(..)`.
        if s.last().unwrap().starts_with(|c: char| c.is_uppercase()) { if let Some(t) = if s.len() > 1 { self.p.type_at(&self.f.scope, &s[..s.len() - 1]) } else { None }.or_else(|| self.p.type_at(&self.f.scope, &s)).or_else(|| self.p.resolve_ty(&self.f.scope, &s[0])) { let k = &self.p.types[t as usize].key; return Ok(parse_str(k).ok()); } }
        if s.len() > 1 { if let Some(t) = self.p.type_at(&self.f.scope, &s[..s.len() - 1]).or_else(|| if s.len() == 2 { if s[0] == "Self" { self.f.self_ty.as_ref().and_then(|k| self.p.ty_id(k)) } else { self.p.resolve_ty(&self.f.scope, &s[0]) } } else { None }) { if let Some(f) = self.p.method(&self.p.types[t as usize].key, s.last().unwrap()) { return Ok(self.book.gives(&self.p.fns[f as usize].key)); } } }
        if let ("String" | "Vec" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque", "new" | "with_capacity" | "from") = (s[0].as_str(), s.last().unwrap().as_str()) { if s.last().unwrap() != "from" || s[0] == "String" { let t = format_ident_(&s[0]); return Ok(parse_str(&t).ok()); } }
        Err(format!("{name}(..)"))
    }
    fn item(&self, t: &Type) -> Option<Type> { gone_over(t) }
    /// What rustc said about this variable, if it is one that it has seen.
    fn fact(&self, d: &Decl) -> Option<Type> {
        let of = |o: &Decl| self.facts.vars.iter().find(|v| v.0 == o.name && (v.1 == o.at || v.1 == o.begin)).map(|v| v.2.as_str());
        if self.same { return of(d).and_then(parse); }
        if self.off.contains(&d.name) { return None; }
        let like = |l: &'_ [Decl]| -> Vec<usize> { l.iter().enumerate().filter(|o| o.1.name == d.name && o.1.text == d.text).map(|o| o.0).collect() };
        let (was, now) = (like(&self.was.decls), like(&self.now.decls));
        // Two that are made in the same way may still be of different types. The second is the second.
        if was.len() == now.len() { if let Some(t) = now.iter().position(|i| self.now.decls[*i].at == d.at).and_then(|k| of(&self.was.decls[was[k]])) { return parse(t); } }
        let mut l: Vec<&str> = if was.is_empty() { self.facts.vars.iter().filter(|v| v.0 == d.name).map(|v| v.2.as_str()).collect() } else { was.iter().filter_map(|i| of(&self.was.decls[*i])).collect() };
        l.sort(); l.dedup(); if let [t] = l[..] { parse(t) } else { None }
    }
    fn decl_type(&self, i: usize) -> Option<Type> {
        if let Some(t) = self.types.borrow().get(&i) { return t.clone(); }
        if self.deep.get() > 40 { return None; }
        self.types.borrow_mut().insert(i, None);
        self.deep.set(self.deep.get() + 1);
        let d = &self.now.decls[i];
        let t = self.fact(d).or_else(|| self.from_type(&d.from, &d.name)).filter(|t| !matches!(t, Type::Infer(_)));
        self.deep.set(self.deep.get() - 1);
        self.types.borrow_mut().insert(i, t.clone()); t
    }
    fn from_type(&self, from: &From_, name: &str) -> Option<Type> {
        match from {
            From_::Type(t) => Some(self.full(t)),
            From_::Init(e) => self.type_of(e),
            From_::Each(e) => self.type_of(e).and_then(|t| self.item(&t)),
            From_::Closure(e, m, k) => self.type_of(e).and_then(|t| {
                let lent = |t: Type| -> Type { parse_quote!(&#t) }; let of = |i: usize| generic(behind(&t), i).cloned();
                match (ty_name(&t).as_str(), m.as_str(), k) {
                    (_, "", _) => None,
                    ("Option" | "Result", "filter" | "inspect", 0) => of(0).map(lent), ("Result", "inspect_err", 0) => of(1).map(lent),
                    ("Option", "map" | "and_then" | "is_some_and" | "map_or" | "map_or_else" | "is_none_or", 0) | ("Result", "map" | "and_then" | "is_ok_and", 0) => of(0),
                    ("Result", "map_err" | "or_else" | "unwrap_or_else" | "is_err_and", 0) => of(1), ("Option" | "Result", ..) => None,
                    (_, "map" | "for_each" | "any" | "all" | "position" | "filter_map" | "flat_map" | "find_map" | "map_while", 0) | (_, "fold", 1) => self.item(&t),
                    (_, "filter" | "find" | "take_while" | "skip_while" | "inspect" | "partition" | "max_by_key" | "min_by_key", 0) | (_, "max_by" | "min_by", _) => self.item(&t).map(lent),
                    // The closure for a map gets two things.
                    ("HashMap" | "BTreeMap", "retain", _) => None,
                    (_, "retain" | "sort_by_key", 0) | (_, "sort_by", _) => self.item(behind(&t)).map(lent),
                    _ => None,
                }
            }),
            From_::Part(e, p) => self.type_of(e).and_then(|t| part(&t, p, name)),
            From_::Of(f, p) => self.from_type(f, name).and_then(|t| part(&t, p, name)),
        }
    }
    /// The type of an expression, if it follows from what rustc said about the rest.
    fn type_of(&self, e: &Expr) -> Option<Type> {
        if self.deep.get() > 40 { return None; }
        self.deep.set(self.deep.get() + 1);
        let r = self.type_in(e);
        self.deep.set(self.deep.get() - 1); r
    }
    fn type_in(&self, e: &Expr) -> Option<Type> {
        match e {
            Expr::Paren(p) => self.type_of(&p.expr), Expr::Group(p) => self.type_of(&p.expr),
            Expr::Reference(r) => { let t = self.type_of(&r.expr)?; Some(if r.mutability.is_some() { parse_quote!(&mut #t) } else { parse_quote!(&#t) }) }
            Expr::Unary(u) => { let t = self.type_of(&u.expr)?; Some(if matches!(u.op, UnOp::Deref(_)) { starred(&t) } else { behind(&t) }.clone()) }
            // Which kind of number this is depends on what is done with it.
            Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) if i.suffix().is_empty() => Some(parse_quote!(Int__)), Expr::Lit(ExprLit { lit: Lit::Float(i), .. }) if i.suffix().is_empty() => Some(parse_quote!(Float__)),
            Expr::Lit(l) => Some(match &l.lit { Lit::Str(_) => parse_quote!(&str), Lit::ByteStr(_) => parse_quote!(&[u8]), Lit::Bool(_) => parse_quote!(bool), Lit::Char(_) => parse_quote!(char), Lit::Byte(_) => parse_quote!(u8), Lit::Int(i) => parse_str(i.suffix()).ok()?, Lit::Float(f) => parse_str(f.suffix()).ok()?, _ => return None }),
            Expr::Cast(c) => Some(self.full(&c.ty)),
            Expr::Path(p) => {
                let i = p.path.get_ident()?; let n = i.to_string(); let at = { let s = i.span().start(); (s.line, s.column + 1) };
                if let Some((k, _)) = self.now.decls.iter().enumerate().filter(|d| d.1.name == n && d.1.at < at && at <= d.1.to).max_by_key(|d| d.1.at) { return self.decl_type(k); }
                // One of its parameters, or of the parts of one.
                if !self.now.decls.iter().any(|d| d.name == n) && self.f.sig.inputs.iter().any(|a| matches!(a, FnArg::Typed(t) if !matches!(&*t.pat, Pat::Ident(_)) && plainly(&t.pat).1.contains(&n))) { let mut l: Vec<&str> = self.facts.vars.iter().filter(|v| v.0 == n).map(|v| v.2.as_str()).collect(); l.dedup(); return if let [t] = l[..] { parse(t) } else { None }; }
                if self.now.decls.iter().any(|d| d.name == n) && self.off.contains(&n) { return None; }
                self.f.sig.inputs.iter().find_map(|a| match a { FnArg::Receiver(_) if n == "self" => self.facts.vars.iter().find(|v| v.0 == "self").and_then(|v| parse(&v.2)).or_else(|| parse_str(self.f.self_ty.as_ref()?).ok()), FnArg::Typed(t) if matches!(&*t.pat, Pat::Ident(p) if p.ident == n) => self.facts.vars.iter().find(|v| v.0 == n).and_then(|v| parse(&v.2)).or_else(|| Some(self.full(&t.ty))), _ => None })
            }
            Expr::Field(f) => self.field(&self.type_of(&f.base)?, &f.member),
            Expr::MethodCall(m) => { let s = m.method.span().start(); if let Some(s) = self.found.get(&((s.line, s.column + 1), 'm', m.method.to_string())) { if let Some(t) = parse(&s.ret) { return Some(t); } } self.method(&self.type_of(&m.receiver)?, &m.method.to_string(), m.turbofish.is_some()).ok()? }
            Expr::Call(c) => {
                let Expr::Path(p) = &*c.func else { return None };
                let name = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
                if let Some(s) = self.found.get(&(start(p), 'p', name.clone())) { if let Some(t) = parse(&s.ret) { return Some(t); } }
                match name.as_str() { "Some" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Option<#t>)) } "Ok" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Result<#t, _>)) } "Err" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Result<_, #t>)) } _ => self.call(p).ok()? }
            }
            Expr::Binary(b) => { let o = sign(&b.op); if matches!(b.op, BinOp::And(_) | BinOp::Or(_)) || matches!(o, Some("eq" | "ne" | "lt" | "le" | "gt" | "ge")) { return Some(parse_quote!(bool)); } let t = self.type_of(&b.left)?; let t = if loose(&t) && !matches!(b.op, BinOp::Shl(_) | BinOp::Shr(_)) { self.type_of(&b.right).filter(|r| fits(&t, &ty_name(r))).unwrap_or(t) } else { t }; if let Some(s) = self.found.get(&(start(b), 'o', o?.into())) { return parse(&s.ret); } if loose(&t) || crate::value::int(&ty_name(&t)) || matches!(ty_name(&t).as_str(), "f64" | "f32" | "String" | "bool") { Some(behind(&t).clone()) } else { None } }
            Expr::Index(i) => { let t = self.type_of(&i.expr)?; if matches!(&*i.index, Expr::Range(_)) { Some(behind(&t).clone()) } else if let Type::Path(_) = behind(&t) { match ty_name(&t).as_str() { "Vec" | "VecDeque" => generic(behind(&t), 0).cloned(), "HashMap" | "BTreeMap" => generic(behind(&t), 1).cloned(), _ => None } } else { self.item(behind(&t)) } }
            Expr::Try(t) => { let t = self.type_of(&t.expr)?; if matches!(ty_name(&t).as_str(), "Result" | "Option") { generic(behind(&t), 0).cloned().filter(|t| !matches!(t, Type::Infer(_))) } else { None } }
            Expr::Block(b) => match b.block.stmts.last()? { Stmt::Expr(e, None) => self.type_of(e), _ => Some(parse_quote!(())) },
            Expr::If(i) => first([match i.then_branch.stmts.last() { Some(Stmt::Expr(e, None)) => Some(e), _ => None }, i.else_branch.as_ref().map(|e| &*e.1)].into_iter().flatten().filter_map(|e| self.type_of(e))),
            Expr::Match(m) => first(m.arms.iter().filter_map(|a| self.type_of(&a.body))),
            Expr::Struct(s) => self.p.type_of(&self.f.scope, &Type::Path(TypePath { qself: None, path: s.path.clone() })).or_else(|| if s.path.is_ident("Self") { self.p.ty_id(self.f.self_ty.as_ref()?) } else { None }).and_then(|t| parse_str(&self.p.types[t as usize].key).ok()),
            Expr::Tuple(t) => { let l: Vec<Type> = t.elems.iter().map(|e| self.type_of(e).unwrap_or(parse_quote!(_))).collect(); Some(parse_quote!((#(#l,)*))) }
            Expr::Array(a) => { let t = a.elems.first().and_then(|e| self.type_of(e)).unwrap_or(parse_quote!(_)); Some(parse_quote!([#t; 0])) }
            Expr::Range(r) => { let t = first([&r.start, &r.end].into_iter().flatten().filter_map(|e| self.type_of(e))).unwrap_or(parse_quote!(_)); Some(parse_quote!(Range<#t>)) }
            Expr::Macro(m) => match m.mac.path.segments.last()?.ident.to_string().as_str() { "format" => Some(parse_quote!(String)), "vec" => { let t = inside(&m.mac).first().and_then(|e| self.type_of(e)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Vec<#t>)) } "matches" | "cfg" => Some(parse_quote!(bool)), "concat" | "stringify" | "include_str" | "env" => Some(parse_quote!(&str)), _ => None },
            _ => None,
        }
    }
}
/// `0` or `0.5`, when nobody has said which kind of number.
fn loose(t: &Type) -> bool { matches!(ty_name(t).as_str(), "Int__" | "Float__") }
/// Can it be this kind?
fn fits(t: &Type, n: &str) -> bool { if ty_name(t) == "Float__" { matches!(n, "f64" | "f32") } else { crate::value::int(n) } }
/// The first one that is certain, or the first.
fn first(l: impl Iterator<Item = Type>) -> Option<Type> { let l: Vec<Type> = l.collect(); l.iter().find(|t| !loose(t)).or(l.first()).cloned() }
fn format_ident_(s: &str) -> String { if s == "String" { s.into() } else if s.ends_with("Map") { format!("{s}<_, _>") } else { format!("{s}<_>") } }
/// What comes out when we go over it. Of something that is only lent, that is a reference into it.
fn gone_over(t: &Type) -> Option<Type> {
    let b = behind(t); let of = |i: usize| generic(b, i).cloned();
    Some(match b {
        Type::Slice(s) => through(t, &s.elem), Type::Array(s) => through(t, &s.elem),
        Type::Path(p) if p.qself.is_none() => match ty_name(t).as_str() {
            "Iter" | "IterMut" | "IntoIter" if of(1).is_some() => { let (k, v) = (of(0)?, of(1)?); match ty_name(t).as_str() { "Iter" => parse_quote!((&#k, &#v)), "IterMut" => parse_quote!((&#k, &mut #v)), _ => parse_quote!((#k, #v)) } }
            "Iter" => { let e = of(0)?; parse_quote!(&#e) } "IterMut" => { let e = of(0)?; parse_quote!(&mut #e) }
            "Vec" | "HashSet" | "BTreeSet" | "VecDeque" | "Option" => of(0).map_or(parse_quote!(_), |e| through(t, &e)),
            "Iterator" | "Range" | "RangeInclusive" | "IntoIter" => of(0).unwrap_or(parse_quote!(_)),
            "HashMap" | "BTreeMap" => { let (k, v) = (of(0)?, of(1)?); match through(t, &v) { Type::Reference(r) => parse_quote!((&#k, #r)), _ => parse_quote!((#k, #v)) } }
            "Chars" => parse_quote!(char), "Lines" | "SplitWhitespace" => parse_quote!(&str),
            _ => return None,
        },
        _ => return None,
    })
}
/// What a part of `of` is, if that is a `t`: behind a `&mut` it is lent as well, and no value of its own.
fn through(of: &Type, t: &Type) -> Type {
    fn change(t: &Type) -> Option<bool> { match t { Type::Reference(r) => Some(r.mutability.is_some() && change(&r.elem) != Some(false)), Type::Paren(p) => change(&p.elem), Type::Group(p) => change(&p.elem), _ => None } }
    match change(of) { None => t.clone(), Some(true) => parse_quote!(&mut #t), Some(false) => parse_quote!(&#t) }
}
/// `*x`
fn starred(t: &Type) -> &Type {
    match t { Type::Reference(r) => &r.elem, Type::Paren(p) => starred(&p.elem), Type::Group(p) => starred(&p.elem), t if matches!(ty_name(t).as_str(), "Box" | "Rc" | "Arc" | "Ref" | "RefMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" | "Cow") => generic(t, 0).unwrap_or(t), t => t }
}
/// The type of a variable in a pattern like `Some(x)` or `(a, b)`.
fn part(t: &Type, p: &Pat, name: &str) -> Option<Type> {
    match p {
        Pat::Ident(i) if i.ident == name => Some(match (&i.by_ref, &i.mutability) { (None, _) => t.clone(), (Some(_), None) => parse_quote!(&#t), (Some(_), Some(_)) => parse_quote!(&mut #t) }),
        Pat::Ident(i) => part(t, &i.subpat.as_ref()?.1, name),
        Pat::Reference(r) => part(starred(t), &r.pat, name), Pat::Paren(p) => part(t, &p.pat, name),
        Pat::Tuple(l) => if let Type::Tuple(ts) = behind(t) { if ts.elems.len() != l.elems.len() { return None; } ts.elems.iter().zip(&l.elems).find_map(|(x, p)| part(&through(t, x), p, name)) } else { None },
        Pat::TupleStruct(s) => { let k = s.path.get_ident()?.to_string(); let i = match (k.as_str(), ty_name(t).as_str()) { ("Some", "Option") | ("Ok", "Result") => 0, ("Err", "Result") => 1, _ => return None }; part(&through(t, generic(behind(t), i)?), s.elems.first()?, name) }
        Pat::Or(o) => o.cases.iter().find_map(|c| part(t, c, name)),
        _ => None,
    }
}
/// `Option<&mut T>` from an `Option<T>`: what is in there is still where it was, and no value of its own.
fn points_in(t: &Type, change: bool) -> Option<Type> {
    let (b, n) = (behind(t), ty_name(t)); let to = |t: &Type| -> Type { if change { parse_quote!(&mut #t) } else { parse_quote!(&#t) } };
    let a = to(generic(b, 0)?); Some(if n == "Option" { parse_quote!(Option<#a>) } else { let z = to(generic(b, 1)?); parse_quote!(Result<#a, #z>) })
}
/// What methods of the standard library give that need nobody to say so.
fn std_gives(t: &Type, name: &str) -> Option<Type> {
    let (n, b) = (ty_name(t), behind(t));
    let (a, z) = (generic(b, 0).cloned(), generic(b, 1).cloned());
    let elem = match b { Type::Slice(s) => Some((*s.elem).clone()), Type::Array(s) => Some((*s.elem).clone()), _ => a.clone() };
    Some(match name {
        "is_some" | "is_none" | "is_ok" | "is_err" | "is_empty" | "contains" | "contains_key" | "starts_with" | "ends_with" | "is_some_and" | "is_none_or" | "is_ok_and" | "is_err_and" | "any" | "all" | "is_alphabetic" | "is_numeric" | "is_alphanumeric" | "is_whitespace" | "is_uppercase" | "is_lowercase" | "is_ascii_digit" | "eq" | "ne" | "exists" => parse_quote!(bool),
        "len" | "count" | "capacity" => parse_quote!(usize),
        "to_string" | "to_lowercase" | "to_uppercase" | "repeat" | "replace" | "replacen" | "to_ascii_lowercase" | "to_ascii_uppercase" if n != "char" => parse_quote!(String),
        "trim" | "trim_start" | "trim_end" | "trim_matches" | "trim_start_matches" | "trim_end_matches" | "as_str" => parse_quote!(&str),
        "strip_prefix" | "strip_suffix" if n == "str" || n == "String" => parse_quote!(Option<&str>),
        "split_once" | "rsplit_once" => parse_quote!(Option<(&str, &str)>),
        "chars" => parse_quote!(Iterator<char>), "char_indices" => parse_quote!(Iterator<(usize, char)>), "bytes" => parse_quote!(Iterator<u8>), "as_bytes" => parse_quote!(&[u8]),
        "split" | "rsplit" | "splitn" | "split_whitespace" | "lines" | "split_terminator" if n == "str" || n == "String" => parse_quote!(Iterator<&str>),
        "find" | "rfind" if n == "str" || n == "String" => parse_quote!(Option<usize>), "position" => parse_quote!(Option<usize>),
        "clone" | "to_owned" | "cloned" | "copied" if n != "Option" && n != "Iterator" && n != "str" => b.clone(),
        "to_owned" | "clone" if n == "str" => if name == "clone" { parse_quote!(&str) } else { parse_quote!(String) },
        "cloned" | "copied" if a.is_some() => { let a = a?; let x = if let Type::Reference(r) = &a { &*r.elem } else { &a }; let h: Ident = parse_str(&n).ok()?; parse_quote!(#h<#x>) }
        "clone" => b.clone(),
        "as_deref" => { let a = a?; let x = match ty_name(&a).as_str() { "String" => parse_quote!(str), "Vec" => { let e = generic(behind(&a), 0)?; parse_quote!([#e]) } _ => return None }; let x: Type = x; if n == "Result" { let z = z?; parse_quote!(Result<&#x, &#z>) } else { parse_quote!(Option<&#x>) } }
        "unwrap" | "expect" | "unwrap_or" | "unwrap_or_else" | "unwrap_or_default" if n == "Option" || n == "Result" => a?,
        "unwrap_err" | "expect_err" => z?,
        "ok" if n == "Result" => { let a = a?; parse_quote!(Option<#a>) } "err" => { let z = z?; parse_quote!(Option<#z>) }
        "ok_or" | "ok_or_else" => { let a = a?; parse_quote!(Result<#a, _>) }
        "map_err" => { let a = a?; parse_quote!(Result<#a, _>) }
        "filter" | "or" | "or_else" | "take" | "rev" | "skip" | "step_by" | "peekable" | "chain" | "inspect" | "skip_while" | "take_while" | "fuse" => b.clone(),
        "iter" => match n.as_str() { "HashMap" | "BTreeMap" => { let (a, z) = (a?, z?); parse_quote!(Iterator<(&#a, &#z)>) } _ => { let e = elem?; parse_quote!(Iterator<&#e>) } },
        "iter_mut" => match n.as_str() { "HashMap" | "BTreeMap" => { let (a, z) = (a?, z?); parse_quote!(Iterator<(&#a, &mut #z)>) } _ => { let e = elem?; parse_quote!(Iterator<&mut #e>) } },
        "into_iter" if matches!(t, Type::Reference(_)) => { let e = gone_over(t)?; parse_quote!(Iterator<#e>) }
        "into_iter" | "drain" => { let e = elem?; if z.is_some() { let z = z?; parse_quote!(Iterator<(#e, #z)>) } else { parse_quote!(Iterator<#e>) } }
        "keys" => { let a = a?; parse_quote!(Iterator<&#a>) } "values" => { let z = z?; parse_quote!(Iterator<&#z>) } "values_mut" => { let z = z?; parse_quote!(Iterator<&mut #z>) }
        "enumerate" => { let a = a?; parse_quote!(Iterator<(usize, #a)>) }
        "first" | "last" if n != "Iterator" => { let e = elem?; parse_quote!(Option<&#e>) } "first_mut" | "last_mut" => { let e = elem?; parse_quote!(Option<&mut #e>) }
        "get" | "get_mut" => { let e = if z.is_some() { z } else { elem }?; if name == "get" { parse_quote!(Option<&#e>) } else { parse_quote!(Option<&mut #e>) } }
        "pop" | "next" | "next_back" | "nth" | "last" | "min" | "max" | "pop_front" | "pop_back" if elem.is_some() => { let e = elem?; parse_quote!(Option<#e>) }
        "min" | "max" | "abs" | "pow" | "saturating_sub" | "saturating_add" | "wrapping_add" | "wrapping_sub" | "clamp" => b.clone(),
        "map" | "filter_map" | "flat_map" | "scan" | "map_while" | "zip" if n != "Option" && n != "Result" => parse_quote!(Iterator<_>),
        "map" | "and_then" | "zip" if n == "Option" => parse_quote!(Option<_>), "map" | "and_then" if n == "Result" => { let z = z?; parse_quote!(Result<_, #z>) }
        "push" | "push_str" | "clear" | "sort" | "dedup" | "retain" | "reverse" | "extend" | "for_each" | "sort_by" | "sort_by_key" | "truncate" => parse_quote!(()),
        "to_vec" => { let e = elem?; parse_quote!(Vec<#e>) }
        "join" | "concat" if elem.as_ref().map_or(false, |e| matches!(ty_name(e).as_str(), "str" | "String")) => parse_quote!(String),
        _ => return None,
    })
}
