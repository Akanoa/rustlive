//! What rustc said about the code as it was built, for every place in it, and how much of
//! that still holds after an edit. What stayed the same needs no guessing: we know which
//! function is meant and what it gives. For what is new, the types may follow from the rest.
//! If they do not, only rustc can tell, and whoever runs it can wait for that.
use crate::eval::M;
use crate::prog::{generic, norm, ty_name, FnE, Prog};
use quote::ToTokens;
use std::cell::{OnceCell, RefCell};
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
/// Is it this one that is meant there? In `let x = *x;` the second is still the one before.
fn in_scope(d: &Decl, n: &str, at: At) -> bool { d.name == n && d.at < at && at <= d.to && !(d.made.0 <= at && at <= d.made.1) }
/// Where that is from which it is made.
fn made_in(f: &From_) -> (At, At) {
    match f { From_::Init(e) | From_::Each(e) | From_::Part(e, _) => (start(e), finish(e)), From_::Of(f, _) => made_in(f), _ => ((usize::MAX, 0), (0, 0)) }
}
struct Decl { name: String, /** See `made_in`. */ made: (At, At), at: At, /** To rustc, a `mut x` starts with the `mut`. */ begin: At, /** Where it ends, if that is not the end of the block. */ to: At, /** What it is made from. */ text: String, uses: HashSet<String>, from: From_ }
#[derive(Clone)]
enum From_ { /** `let x = ..` */ Init(Expr), /** `let x: T` */ Type(Type), /** What a method hands to a closure: the receiver, the method, and which parameter. */ Closure(Expr, String, usize, /** All that is given to it, and which of them this is. */ Rc<(Vec<Expr>, usize)>), /** One of what is gone over. */ Each(Expr), /** A part of this value. */ Part(Expr, Pat), /** A part of what this is. */ Of(Box<From_>, Pat) }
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
            struct N(Vec<(String, At, At)>); impl<'a> visit::Visit<'a> for N { fn visit_pat_ident(&mut self, i: &'a PatIdent) { /* `None` and `MAX` are no variables. */ if i.subpat.is_none() && i.by_ref.is_none() && i.mutability.is_none() && i.ident.to_string().starts_with(|c: char| c.is_uppercase()) { return; } let s = i.ident.span().start(); self.0.push((i.ident.to_string(), (s.line, s.column + 1), start(i))); visit::visit_pat_ident(self, i); } }
            let mut n = N(vec![]); visit::Visit::visit_pat(&mut n, p);
            // Its own name is not something it is made from.
            for (x, ..) in &n.0 { if !plainly_has(&b, x) { uses.remove(x); } }
            for (name, at, begin) in n.0 { let from = match (&from, p) { (From_::Init(_), Pat::Type(t)) if matches!(&*t.pat, Pat::Ident(_)) && crate::prog::idents(t.ty.to_token_stream()).iter().any(|i| i == "_") => from.clone(), (_, Pat::Type(t)) => if let Pat::Ident(_) = &*t.pat { From_::Type((*t.ty).clone()) } else { From_::Of(Box::new(From_::Type((*t.ty).clone())), (*t.pat).clone()) }, (From_::Part(..), _) => from.clone(), (f @ (From_::Init(_) | From_::Closure(..) | From_::Each(_)), Pat::Ident(_)) => f.clone(), (From_::Init(e), _) => From_::Part(e.clone(), p.clone()), (f, _) => From_::Of(Box::new((*f).clone()), p.clone()) }; self.0.decls.push(Decl { name, made: made_in(&from), at, begin, to: self.1, text: format!("{a}={b}"), uses: uses.clone(), from }); }
        }
    }
    fn plainly_has(s: &str, w: &str) -> bool { s.split(|c: char| !c.is_alphanumeric() && c != '_').any(|x| x == w) }
    impl<'a> visit::Visit<'a> for R {
        fn visit_expr_method_call(&mut self, m: &'a ExprMethodCall) {
            let s = m.method.span().start(); self.node('m', m.method.to_string(), (s.line, s.column + 1), (0, 0), Expr::MethodCall(m.clone()));
            if matches!(m.method.to_string().as_str(), "as_ref" | "borrow") { self.node('d', "deref".into(), start(m), finish(m), Expr::MethodCall(m.clone())); }
            let all: Vec<Expr> = m.args.iter().cloned().collect(); for (which, a) in m.args.iter().enumerate() { if let Expr::Closure(c) = a { let all = Rc::new((all.clone(), which)); let was = std::mem::replace(&mut self.1, finish(c)); for (i, p) in c.inputs.iter().enumerate() { let (r, u) = plainly(&m.receiver); self.pat(p, From_::Closure((*m.receiver).clone(), m.method.to_string(), i, all.clone()), (format!("{r}.{} {i}", m.method), u)); } self.1 = was; } }
            self.coerced(&m.args); visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_call(&mut self, c: &'a ExprCall) {
            if let Expr::Path(p) = &*c.func { self.node('p', p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"), start(p), (0, 0), Expr::Call(c.clone())); }
            let all: Vec<Expr> = c.args.iter().cloned().collect(); for (which, a) in c.args.iter().enumerate() { if let Expr::Closure(k) = a { let all = Rc::new((all.clone(), which)); let was = std::mem::replace(&mut self.1, finish(k)); for (i, p) in k.inputs.iter().enumerate() { self.pat(p, From_::Closure((*c.func).clone(), String::new(), i, all.clone()), plainly(&c.func)); } self.1 = was; } }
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
#[derive(Default, Clone)]
pub struct Known { /** Generic functions of ours that something new calls, and with what, as far as that is known. */ pub asks: Vec<(u32, Vec<String>)>, /** See `Facts`. */ pub bigs: HashMap<String, Option<Type>>, /** Variables with numbers in a list, a tuple or so: `let l = vec![1, 2];`. */ pub shapes: HashMap<At, Type>, /** Calculations with 128 bits, where the numbers in them do not say so: `1 << 100`. */ pub wides: HashMap<(At, At), Type>, /** Fields and the like that have a `&mut`, or something with one in it: to use them makes no copy. */ pub moves: HashSet<(At, At)>, /** Variables that are a reference, or may be one: nobody makes a copy of what is behind it. */ pub refs: HashSet<At>, /** Variables that are written like a constant: `let (A, B) = pair`. */ pub caps: Vec<String>, /** What rustc said about these places, by where they are now. */ pub calls: HashMap<(At, At), Rc<Site>>, /** What only rustc can tell. */ pub unsure: Vec<String>, /** Variables that are a number, by where they are made: which kind. */ pub nums: HashMap<At, Type>, /** Those that have a value of their own, which is no number: what they get out of a pattern may have to be a copy. */ pub own: HashSet<At>, /** Those that are a `&mut` to a plain value. */ pub muts: HashSet<At>, /** Each `*x` that only follows a reference or a `Box`, though `x` may have a `Deref` of its own. */ pub plain: HashSet<(At, At)>, /** See `Step`. */ pub steps: HashMap<(At, At), Vec<Rc<Step>>>, /** The same, but nobody would notice that the interpreter does something else. */ pub silent: Option<String> }

pub fn known(p: &Prog, f: &FnE) -> Rc<Known> {
    let id = (f.key.clone(), Rc::as_ptr(&f.body) as usize); if let Some(k) = p.learnt.borrow().get(&id) { return k.clone(); }
    let k = Rc::new(find_out(p, f)); p.learnt.borrow_mut().insert(id, k.clone()); k
}
fn find_out(p: &Prog, f: &FnE) -> Known {
    let Some(book) = p.book.clone() else { return Known::default() };
    let facts = book.facts(&f.key); let caps = facts.vars.iter().map(|v| &v.0).filter(|n| n.starts_with(|c: char| c.is_uppercase())).cloned().collect();
    // A function in a function. rustc has told nothing about it, so it is as new as anything else.
    let inner = f.built.is_none() && !book.has(&f.key);
    // As it was built: every place is where it was.
    if !inner && f.built.as_ref().map_or(true, |b| *b.1 == *f.body) {
        let new = read(&f.body); let mut k = Known { caps, moves: facts.moves.clone(), wides: facts.wides.clone(), bigs: facts.bigs.clone(), ..Known::default() };
        for n in &new.nodes { if let Some(s) = facts.at(n) { k.calls.insert((n.at, n.end), s); } else if is_star(n) && facts.plain(n) { k.plain.insert((n.at, n.end)); } }
        let open = no_copies(f);
        for v in &facts.vars { if !v.0.is_empty() { if let Some(t) = parse(&v.2) { if lent(&t, &open) || has_mut(&t) { k.refs.insert(v.1); } if !is_num(&t) && has_num(&t) { k.shapes.insert(v.1, t.clone()); } if is_num(&t) { k.nums.insert(v.1, t); } else if is_mut(&t) { k.muts.insert(v.1); } else if is_own(&t) { k.own.insert(v.1); } } } }
        k.steps = steps_of(f, &facts);
        if new.nodes.iter().any(|n| n.kind == '.') { theirs(p, f, &book, &facts, new, &mut k); }
        return k;
    }
    let (was, now) = (f.built.as_ref().map(|b| read(&b.1)).unwrap_or_default(), read(&f.body));
    let mut c = Cx { p, f, same: false, book: &book, facts: &facts, was, now, off: HashSet::new(), found: HashMap::new(), types: Default::default(), deep: Default::default(), wanted: Default::default(), told: Default::default(), into: Default::default(), asks: Default::default() };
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
    let mut c = Cx { p, f, same: true, book, facts, was: Code::default(), now, off: HashSet::new(), found: HashMap::new(), types: Default::default(), deep: Default::default(), wanted: Default::default(), told: Default::default(), into: Default::default(), asks: Default::default() };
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
    /** See there. */ asks: RefCell<Vec<(u32, Vec<String>)>>,
    /** What a variable is given away as. */ told: RefCell<HashMap<usize, Type>>, /** `out.push(x)` and `out = x`: what goes into a variable, in that order. */ into: std::cell::OnceCell<Vec<(String, At, String, Vec<Expr>)>>,
    /** See `wants`. */ wanted: RefCell<HashMap<At, Type>>,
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
        self.wants(); let mut k = Known::default(); self.asks.borrow_mut().clear();
        for n in &self.now.nodes {
            if let Some(s) = self.site_of(n) { k.calls.insert((n.at, n.end), s.clone()); continue; }
            if is_star(n) && self.plainly(n) { k.plain.insert((n.at, n.end)); }
            if let Some(w) = self.doubt(n) { let w = if w.contains("something new") { format!("{w}: {}", n.expr.as_ref().map_or_else(String::new, |e| self.what(e, 0))) } else { w }; if !k.unsure.contains(&w) { k.unsure.push(w); } }
        }
        k.asks = self.asks.take();
        // `for x in list`, where `list` is a `&mut Vec<u8>`.
        for n in self.now.nodes.iter().filter(|n| n.kind == 'e') { if let Some(Type::Reference(TypeReference { mutability: Some(_), .. })) = n.expr.as_ref().and_then(|e| self.type_of(e)) { k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: "into_iter".into(), params: vec![], ret: "std::slice::IterMut<_>".into(), end: n.end, which: None })); } }
        // What it is wanted for decides what it does, so that has to be known there as well.
        for n in self.now.nodes.iter().filter(|n| n.kind == 'm' && wanted_for(&n.name)) {
            let Some(Expr::MethodCall(m)) = &n.expr else { continue }; let Some(t) = self.type_of(&m.receiver) else { continue };
            if let (Err(_), Ok(Some(w))) = (self.method(&t, &n.name, m.turbofish.is_some()), self.method_at(&t, m)) { k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: n.name.clone(), params: vec![t.to_token_stream().to_string()], ret: w.to_token_stream().to_string(), end: n.end, which: None })); }
        }
        for n in self.now.nodes.iter().filter(|n| n.kind == 'p') { let Some(Expr::Call(c)) = &n.expr else { continue }; let Expr::Path(p) = &*c.func else { continue }; if k.calls.contains_key(&(n.at, n.end)) || self.call(p, &[]).is_ok() { continue; } let a: Vec<Option<Type>> = c.args.iter().map(|a| self.type_of(a)).collect(); if let Some(x) = self.same_call(c, p, &a) { k.calls.insert((n.at, n.end), x); } }
        for n in self.now.nodes.iter().filter(|n| n.kind == 'p' && n.name.ends_with("Default::default")) { if let Some(w) = self.wanted.borrow().get(&n.at).filter(|w| self.makes_default(w)) { k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: "default".into(), params: vec![], ret: w.to_token_stream().to_string(), end: n.end, which: None })); } }
        // `(**list).clone()` is a new list, and no second `Arc` to the same one.
        for n in self.now.nodes.iter().filter(|n| n.kind == 'm' && matches!(&*n.name, "clone" | "to_owned")) {
            let Some(Expr::MethodCall(m)) = &n.expr else { continue }; let Some(t) = self.type_of(&m.receiver) else { continue }; let t = behind(&t); let Type::Path(p) = t else { continue }; if p.qself.is_some() || p.path.segments.is_empty() { continue; }
            let on = t.to_token_stream().to_string().replace(' ', ""); let on = if on.contains("::") && p.path.segments.len() > 1 { on } else { format!("std::{on}") };
            k.calls.entry((n.at, n.end)).or_insert_with(|| Rc::new(Site { kind: 'i', path: format!("<{on} as std::clone::Clone>::{}", n.name), params: vec![format!("&{on}")], ret: on.clone(), end: n.end, which: None }));
        }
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
        let steps = steps_of(self.f, self.facts); let (was, now) = (self.f.built.as_ref().map(|b| places(&b.1)).unwrap_or_default(), places(&self.f.body));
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
    /// Of which part of it nobody knows the type.
    fn what(&self, e: &Expr, deep: u32) -> String {
        let of = |x: &Expr| if self.type_of(x).is_none_or(|t| matches!(t, Type::Infer(_))) && deep < 20 { Some(self.what(x, deep + 1)) } else { None };
        let say = |x: &dyn ToTokens| { let t = x.to_token_stream().to_string(); if t.chars().count() > 40 { t.chars().take(40).collect::<String>() + ".." } else { t } };
        match e {
            Expr::Paren(p) => self.what(&p.expr, deep), Expr::Group(p) => self.what(&p.expr, deep), Expr::Reference(r) => self.what(&r.expr, deep),
            Expr::Unary(u) => of(&u.expr).unwrap_or_else(|| say(e)), Expr::Cast(c) => of(&c.expr).unwrap_or_else(|| say(e)), Expr::Try(t) => of(&t.expr).unwrap_or_else(|| say(e)),
            Expr::Binary(b) => of(&b.left).or_else(|| of(&b.right)).unwrap_or_else(|| say(e)), Expr::Index(i) => of(&i.expr).unwrap_or_else(|| say(e)),
            Expr::Field(f) => of(&f.base).unwrap_or_else(|| format!("`.{}` of {}", f.member.to_token_stream(), self.type_of(&f.base).map_or_else(String::new, |t| name_of(&t)))),
            Expr::MethodCall(m) => of(&m.receiver).unwrap_or_else(|| format!("what `.{}()` of {} gives", m.method, self.type_of(&m.receiver).map_or_else(String::new, |t| name_of(&t)))),
            Expr::Call(c) => format!("what `{}(..)` gives", say(&c.func)),
            Expr::Path(p) => {
                let s = p.path.segments[0].ident.span().start(); let at = (s.line, s.column + 1); let n = say(p);
                let Some(d) = self.now.decls.iter().filter(|d| in_scope(d, &n, at)).max_by_key(|d| d.at) else { return format!("`{n}`") };
                match &d.from { From_::Type(t) => say(t), From_::Init(x) | From_::Each(x) | From_::Part(x, _) => of(x).unwrap_or_else(|| format!("`{n}` out of {}", self.type_of(x).map_or_else(String::new, |t| name_of(&t)))), From_::Closure(x, m, k, _) => of(x).unwrap_or_else(|| format!("parameter {k} of the closure for `.{m}()` of {}", self.type_of(x).map_or_else(String::new, |t| name_of(&t)))), From_::Of(..) => format!("`{n}`, a part of something") }
            }
            _ => say(e),
        }
    }
    /// Is this one certain to work? If not, why.
    fn doubt(&self, n: &Node) -> Option<String> {
        // It was there before, and rustc had nothing to say about it.
        if !n.uses.iter().any(|u| self.off.contains(u)) && self.was.nodes.iter().any(|o| o.kind == n.kind && o.text == n.text) { return None; }
        let e = n.expr.as_ref()?;
        match (n.kind, e) {
            ('m', Expr::MethodCall(m)) => {
                let Some(t) = self.type_of(&m.receiver) else { return Some(format!(".{}() of something new", n.name)) };
                match self.method_at(&t, m) { Ok(_) if !self.takes(&t, m) => Some(format!(".{}() of {} with something new", n.name, name_of(&t))), Ok(_) => None, Err(w) => Some(w) }
            }
            ('p', Expr::Call(c)) => {
                let Expr::Path(p) = &*c.func else { return None };
                if p.path.get_ident().map_or(false, |i| self.now.decls.iter().any(|d| *i == d.name) || matches!(i.to_string().as_str(), "Some" | "Ok" | "Err")) { return None; }
                let a: Vec<Option<Type>> = c.args.iter().map(|a| self.type_of(a)).collect(); self.called(c, p, &a).err()
            }
            ('o', Expr::Binary(b)) => { let (l, r) = (self.type_of(&b.left), self.type_of(&b.right)); match (l, r) { (Some(l), Some(r)) if self.plain(&l) && self.plain(&r) => None, _ => Some(format!("`{}` with something new", b.op.to_token_stream())) } }
            ('o', Expr::Unary(u)) => match self.type_of(&u.expr) { Some(t) if self.plain(&t) => None, _ => Some(format!("`{}` of something new", u.op.to_token_stream())) },
            ('o', Expr::Index(i)) => match self.type_of(&i.expr) { Some(t) if self.plain(&t) => None, _ => Some("`[..]` of something new".into()) },
            ('.', Expr::Field(f)) => match self.type_of(&f.base) { Some(t) if self.field(&t, &f.member).is_some() => None, _ => Some(format!(".{} of something new", n.name)) },
            ('?', Expr::Try(t)) => {
                let (Some(e), Some(r)) = (self.type_of(&t.expr), self.gives()) else { return Some("`?` on something new".into()) };
                if ty_name(&e) != ty_name(&r) { return Some("`?` on something new".into()); }
                let (Some(a), Some(b)) = (generic(behind(&e), 1), generic(behind(&r), 1)) else { return if ty_name(&e) == "Option" { None } else { Some("`?` on something new".into()) } };
                let ours = self.own(b).is_some_and(|i| self.own(a) == Some(i) || self.comes_from(i, Some(a))) && !matches!(a, Type::Infer(_)); let (a, b) = (name_of(a), name_of(b));
                if a == b || ours || ["Infallible", "!"].iter().any(|n| self.book.uses("from_residual", &format!("Result<{n},{a}>")).iter().any(|s| parse(&s.ret).map_or(false, |t| generic(&t, 1).map_or(false, |t| name_of(t) == b)))) { None } else { Some(format!("`?` from {a} to {b}")) }
            }
            ('!', e) => match self.type_of(e) { Some(t) if matches!(ty_name(behind(&t)).as_str(), "str" | "String") => None, _ => Some(format!("{}!(..) of something new", n.name)) },
            ('a', _) => Some("`.await` of something new".into()),
            ('e', x) => match self.type_of(x) { Some(t) if self.item(&t).is_some() => None, _ => Some("going over something new".into()) },
            _ => None,
        }
    }
    fn gives(&self) -> Option<Type> { match &self.f.sig.output { ReturnType::Default => None, ReturnType::Type(_, t) => Some(self.full(t)) } }
    /// As rustc would write it.
    fn full(&self, t: &Type) -> Type { seen(self.p, &self.f.scope, t) }
    fn own(&self, t: &Type) -> Option<u32> { self.p.said(t).filter(|i| *i > crate::value::ERROR && self.p.types[*i as usize].src.is_some()) }
    /// Can the interpreter look into it? What is in a list or an `Option` does not matter to them.
    fn plain(&self, t: &Type) -> bool {
        match behind(t) {
            Type::Path(p) if p.qself.is_none() => { let n = ty_name(t); let std = p.path.segments.len() == 1 || p.path.segments[0].ident == "std"; self.own(t).is_some() || std && (crate::value::int(&n) || matches!(n.as_str(), "str" | "String" | "bool" | "char" | "f32" | "f64" | "Int__" | "Float__" | "Option" | "Result" | "Vec" | "Box" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque" | "Ordering" | "Iterator" | "Range" | "RangeInclusive" | "Entry")) }
            Type::Slice(_) | Type::Array(_) => true, Type::Tuple(_) => true, _ => false,
        }
    }
    /// The type of a field of ours.
    fn field(&self, t: &Type, m: &Member) -> Option<Type> {
        if let (Type::Tuple(t), Member::Unnamed(i)) = (behind(t), m) { return t.elems.iter().nth(i.index as usize).cloned(); }
        if let ("Range", Member::Named(n), None) = (ty_name(t).as_str(), m, self.own(t)) { if n == "start" || n == "end" { return generic(behind(t), 0).cloned(); } }
        let whole = self.leads(t); let id = self.own(&whole)?; let t = &self.p.types[id as usize]; if !matches!(t.src, Some(Item::Struct(_))) { return None; }
        let v = t.variants.first()?;
        let i = match m { Member::Named(n) => v.fields.iter().position(|f| *n == **f)?, Member::Unnamed(i) => i.index as usize };
        self.inside_of(&whole, id, 0, i)
    }
    /// The type of the `i`th part of the variant `v` of one of ours. A `T` is what it is in this one.
    fn inside_of(&self, whole: &Type, id: u32, v: usize, i: usize) -> Option<Type> {
        let t = &self.p.types[id as usize]; let x = t.variants.get(v)?.ftypes.get(i)?;
        let g = match &t.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => return None };
        let full = |x: &Type| seen(self.p, &t.module, x);
        let names: Vec<String> = g.type_params().map(|g| g.ident.to_string()).collect(); if names.is_empty() { return Some(full(x)); }
        let Type::Path(w) = behind(whole) else { return Some(parse_quote!(_)) };
        let given: Vec<Type> = match &w.path.segments.last()?.arguments { syn::PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] };
        if given.len() != names.len() { return Some(parse_quote!(_)); }
        Some(given_for(x, &names.into_iter().zip(given.into_iter().map(Some)).collect::<Vec<_>>(), &full))
    }
    /// What a function of ours hands to the closure that it is given.
    fn handed(&self, id: u32, on: Option<&Type>, args: &[Option<Type>], which: usize, k: usize) -> Option<Type> {
        fn of<'a>(l: impl Iterator<Item = &'a TypeParamBound>, k: usize) -> Option<Type> { l.filter_map(|b| if let TypeParamBound::Trait(t) = b { t.path.segments.last() } else { None }).find(|s| matches!(s.ident.to_string().as_str(), "Fn" | "FnMut" | "FnOnce")).and_then(|s| if let PathArguments::Parenthesized(a) = &s.arguments { a.inputs.iter().nth(k).cloned() } else { None }) }
        fn at(t: &Type, k: usize, f: &FnE) -> Option<Type> { match t {
            Type::Reference(r) => at(&r.elem, k, f), Type::Paren(r) => at(&r.elem, k, f), Type::ImplTrait(t) => of(t.bounds.iter(), k), Type::TraitObject(t) => of(t.bounds.iter(), k), Type::BareFn(t) => t.inputs.iter().nth(k).map(|a| a.ty.clone()),
            Type::Path(p) if ty_name(t) == "Box" && p.path.get_ident().is_none() => at(generic(t, 0)?, k, f),
            Type::Path(p) => { let n = p.path.get_ident()?; let g = |g: &Generics| g.type_params().find(|t| t.ident == *n).and_then(|t| of(t.bounds.iter(), k)).or_else(|| g.where_clause.as_ref()?.predicates.iter().find_map(|w| if let WherePredicate::Type(w) = w { if matches!(&w.bounded_ty, Type::Path(p) if p.path.is_ident(n)) { of(w.bounds.iter(), k) } else { None } } else { None })); g(&f.sig.generics).or_else(|| g(&f.imp.as_ref()?.2)) }
            _ => None,
        } }
        let f = &self.p.fns[id as usize]; let mut l = f.sig.inputs.iter().filter_map(|a| if let FnArg::Typed(t) = a { Some(&*t.ty) } else { None }); let t = at(l.nth(which)?, k, f)?; self.result_as(id, &t, on, args)
    }
    /// What one of our functions gives: rustc said so, or it is written there. `on`: what it is called on.
    fn result(&self, id: u32, on: Option<&Type>, args: &[Option<Type>]) -> Option<Type> {
        let f = &self.p.fns[id as usize];
        if crate::prog::is_generic(f) { let l: Vec<String> = on.cloned().map(Some).into_iter().chain(args.iter().cloned()).map(|t| t.filter(|t| !vague(t)).map_or_else(|| "?".into(), |t| flat(&t.to_token_stream().to_string()))).collect(); let x = (id, l); if !self.asks.borrow().contains(&x) { self.asks.borrow_mut().push(x); } }
        if let Some(t) = self.book.gives(&f.key) { if crate::prog::type_params(f).is_empty() { return Some(t); } }
        if f.sig.asyncness.is_some() { return None; }
        let ReturnType::Type(_, r) = &f.sig.output else { return Some(parse_quote!(())) };
        // `impl Iterator<Item = X>`
        if let Type::ImplTrait(i) = &**r { return i.bounds.iter().find_map(|b| { let TypeParamBound::Trait(b) = b else { return None }; let l = b.path.segments.last()?; if !matches!(l.ident.to_string().as_str(), "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator") { return None; } let PathArguments::AngleBracketed(a) = &l.arguments else { return None }; a.args.iter().find_map(|a| if let GenericArgument::AssocType(a) = a { Some(a.ty.clone()) } else { None }) }).and_then(|t| { let t = self.result_as(id, &t, on, args)?; Some(parse_quote!(Iterator<#t>)) }); }
        self.result_as(id, r, on, args)
    }
    fn result_as(&self, id: u32, r: &Type, on: Option<&Type>, args: &[Option<Type>]) -> Option<Type> {
        let f = &self.p.fns[id as usize]; let full = |x: &Type| seen(self.p, &f.scope, x);
        let me: Option<Type> = f.imp.as_ref().map(|i| i.0.clone());
        let mut names: Vec<(String, Option<Type>)> = crate::prog::type_params(f).into_iter().map(|n| (n, None)).collect();
        // `T` of the type that it is a method of, and then of what it is given.
        if let (Some(me), Some(on)) = (&me, on) { bind(me, behind(on), &mut names); }
        let given = f.sig.inputs.iter().filter_map(|a| if let FnArg::Typed(t) = a { Some(&*t.ty) } else { None });
        for (p, a) in given.zip(args) { if let Some(a) = a { bind(p, a, &mut names); } }
        let words = crate::prog::idents(r.to_token_stream()); if words.iter().any(|w| names.iter().any(|n| n.0 == *w && n.1.is_none()) || w == "impl") { return None; }
        let r = if words.iter().any(|w| w == "Self") { let t = r.to_token_stream().to_string(); if t.contains("Self ::") { return None; } let me = on.map(|t| behind(t).clone()).filter(|t| f.self_ty.as_ref().is_some_and(|k| self.own(t) == self.p.ty_id(k))).or_else(|| parse_str(f.self_ty.as_ref()?).ok()).or(me)?; names.push(("Self".into(), Some(me))); r } else { r };
        Some(given_for(r, &names, &full))
    }
    /// A `const`, a `static`, a variant without anything in it, or a number that `std` has a name for.
    fn constant(&self, p: &Path) -> Option<Type> {
        let mut s: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect(); let last = s.last()?.clone();
        if s.len() > 1 && s[0] == "Self" { let k = self.f.self_ty.as_ref()?; s.splice(0..1, k.split("::").map(String::from)); }
        let of = |i: u32| { let g = &self.p.globals[i as usize]; let full = |x: &Type| seen(self.p, &g.module, x); let me = g.self_ty.as_ref().and_then(|k| parse_str::<Type>(k).ok()); Some(given_for(&g.ty, &[("Self".to_string(), me)], &full)) };
        let at = s.len() - 1;
        if at > 0 { if let Some(t) = self.p.type_at(&self.f.scope, &s[..at]).or_else(|| self.p.ty_id(&s[..at].join("::"))) { let t = &self.p.types[t as usize]; if let Some(i) = self.p.gnames.get(&format!("{}::{last}", t.key)) { return of(*i); } if t.is_enum && t.variants.iter().any(|v| v.name == last && v.ftypes.is_empty()) { return self.bare(t); } } }
        if let Some(i) = self.p.global_of(&self.f.scope, &s) { return of(i); }
        if let (0, Some((t, v))) = (at, self.brought(&last)) { let t = &self.p.types[t as usize]; if t.variants[v].ftypes.is_empty() { return self.bare(t); } }
        if last == "None" && at == 0 { return Some(parse_quote!(Option<_>)); }
        let full = self.p.spelled(&self.f.scope, &s); let l: Vec<&str> = full.split("::").collect();
        if let [.., t, n] = l[..] {
            if crate::value::int(t) { if matches!(n, "MAX" | "MIN") { return parse_str(t).ok(); } if n == "BITS" { return Some(parse_quote!(u32)); } }
            if matches!(t, "f64" | "f32") && matches!(n, "MAX" | "MIN" | "EPSILON" | "INFINITY" | "NEG_INFINITY" | "NAN" | "MIN_POSITIVE") { return parse_str(t).ok(); }
            if let ["std", t @ ("f64" | "f32"), "consts", _] = l[..] { return parse_str(t).ok(); }
            if l.len() > 1 && !matches!(l[0], "std") { if let Some(t) = self.p.type_at(&self.f.scope, &l[..l.len() - 1].iter().map(|s| s.to_string()).collect::<Vec<_>>()) { let t = &self.p.types[t as usize]; if t.is_enum && t.variants.iter().any(|v| v.name == n && v.ftypes.is_empty()) { return self.bare(t); } } }
        }
        None
    }
    /// The type itself. With parameters, nobody says here what they are.
    fn bare(&self, t: &crate::prog::Ty) -> Option<Type> {
        let k: Type = parse_str(&t.key).ok()?; let n = match &t.src { Some(Item::Struct(s)) => s.generics.type_params().count(), Some(Item::Enum(s)) => s.generics.type_params().count(), _ => 0 }; if n == 0 { return Some(k); }
        let Type::Path(mut p) = k else { return None }; let l = (0..n).map(|_| -> Type { parse_quote!(_) }); p.path.segments.last_mut()?.arguments = PathArguments::AngleBracketed(parse_quote!(<#(#l),*>)); Some(Type::Path(p))
    }
    /// What comes out depends on the closure: `map`, `and_then`, `fold`. Its parameters are known, if what it is called on is.
    fn by_closure(&self, m: &ExprMethodCall, t: &Type) -> Option<Type> {
        let name = m.method.to_string(); let a: Vec<&Expr> = m.args.iter().collect(); let n = ty_name(t); let of = |i: usize| generic(behind(t), i).cloned();
        let none = || -> Type { parse_quote!(_) };
        let body = |e: &Expr| -> Option<Type> { match e {
            Expr::Closure(c) => if let ReturnType::Type(_, t) = &c.output { Some(self.full(t)) } else { self.type_of(&c.body) },
            Expr::Path(p) => {
                let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); let what = match name.as_str() { "map" | "and_then" | "filter_map" | "flat_map" => if matches!(n.as_str(), "Option" | "Result") { of(0) } else { self.item(t) }, _ => None };
                match s.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    ["String", "from"] | ["ToString", "to_string"] | ["str", "to_string" | "to_owned" | "to_lowercase" | "to_uppercase"] | ["String", "new"] => Some(parse_quote!(String)), ["str", "len"] | ["String", "len"] | ["Vec", "len"] => Some(parse_quote!(usize)), ["str", "trim"] => Some(parse_quote!(&str)),
                    ["Some"] => { let t = what?; Some(parse_quote!(Option<#t>)) } ["Ok"] => { let t = what?; Some(parse_quote!(Result<#t, _>)) } ["Box", "new"] => { let t = what?; Some(parse_quote!(Box<#t>)) }
                    _ => { let c: ExprCall = ExprCall { attrs: vec![], func: Box::new(e.clone()), paren_token: Default::default(), args: Default::default() }; self.called(&c, p, &[what]).ok()? }
                }
            }
            _ => None,
        } };
        let it = |t: Option<Type>| -> Option<Type> { let t = t.unwrap_or_else(none); Some(parse_quote!(Iterator<#t>)) };
        match (n.as_str(), name.as_str(), &a[..]) {
            ("Option", "map", [f]) => { let t = body(f).unwrap_or_else(none); Some(parse_quote!(Option<#t>)) }
            ("Result", "map", [f]) => { let (t, z) = (body(f).unwrap_or_else(none), of(1)?); Some(parse_quote!(Result<#t, #z>)) }
            ("Result", "map_err", [f]) => { let (a, z) = (of(0)?, body(f).unwrap_or_else(none)); Some(parse_quote!(Result<#a, #z>)) }
            ("Option" | "Result", "and_then", [f]) => body(f),
            ("Option" | "Result", "map_or", [d, f]) => self.type_of(d).filter(|t| !loose(t) && !matches!(t, Type::Infer(_))).or_else(|| body(f)).or_else(|| self.type_of(d)),
            ("Option" | "Result", "map_or_else", [_, f]) => body(f),
            ("Option", "ok_or", [e]) => { let (a, z) = (of(0)?, self.type_of(e).unwrap_or_else(none)); Some(parse_quote!(Result<#a, #z>)) }
            ("Option", "ok_or_else", [f]) => { let (a, z) = (of(0)?, body(f).unwrap_or_else(none)); Some(parse_quote!(Result<#a, #z>)) }
            ("bool", "then", [f]) => { let t = body(f)?; Some(parse_quote!(Option<#t>)) } ("bool", "then_some", [e]) => { let t = self.type_of(e)?; Some(parse_quote!(Option<#t>)) }
            ("Option", "zip", [o]) => { let (a, z) = (of(0)?, generic(behind(&self.type_of(o)?), 0)?.clone()); Some(parse_quote!(Option<(#a, #z)>)) }
            ("Option" | "Result", ..) => None,
            // Of something that we go over.
            (_, "map", [f]) if self.item(t).is_some() => it(body(f)),
            (_, "filter_map" | "map_while", [f]) if self.item(t).is_some() => it(body(f).and_then(|t| generic(&t, 0).cloned())),
            (_, "flat_map", [f]) if self.item(t).is_some() => it(body(f).and_then(|t| self.item(&t))),
            (_, "flatten", []) if self.item(t).is_some() => it(self.item(&self.item(t)?)),
            (_, "zip", [o]) => { let (a, z) = (self.item(t)?, self.type_of(o).and_then(|t| self.item(&t)).unwrap_or_else(none)); Some(parse_quote!(Iterator<(#a, #z)>)) }
            (_, "fold", [init, f]) => self.type_of(init).filter(|t| !loose(t) && !t.to_token_stream().to_string().contains('_')).or_else(|| body(f)),
            (_, "find", [_]) | (_, "max_by" | "min_by" | "max_by_key" | "min_by_key" | "reduce", [_]) if !matches!(n.as_str(), "str" | "String") => { let t = self.item(t)?; Some(parse_quote!(Option<#t>)) }
            (_, "find_map", [f]) => body(f),
            _ => None,
        }
    }
    /// What a method gives, if we know who runs it.
    fn method(&self, t: &Type, name: &str, told: bool) -> std::result::Result<Option<Type>, String> {
        let what = || format!(".{name}() of {}", name_of(t));
        if matches!(behind(t), Type::Infer(_)) { return Err(format!(".{name}() of something new")); }
        // Somewhere else in the crate, rustc saw it.
        let l = self.book.uses(name, &name_of(t));
        if l.iter().any(|s| s.kind == 'g') { return Err(what()); }
        let ret = || { let mut r: Vec<&str> = l.iter().map(|s| s.ret.as_str()).collect(); r.dedup(); if let [r] = r[..] { parse(r) } else { None } };
        if matches!(name, "write_str" | "write_char") && matches!(ty_name(behind(t)).as_str(), "Formatter" | "String") && self.own(t).is_none() { return Ok(Some(parse_quote!(Result<(), std::fmt::Error>))); }
        // A list of ours has no room to spare.
        if name == "capacity" && self.own(t).is_none() { return Err(what()); }
        // There is always one more of those.
        if name == "clone" && matches!(ty_name(behind(t)).as_str(), "Rc" | "Arc") && self.own(t).is_none() { return Ok(Some(behind(t).clone())); }
        // `cell.borrow()` has nothing to do with the trait of that name.
        if name == "borrow" && ty_name(behind(t)) == "RefCell" && l.iter().any(|s| matches!(s.kind, 'w' | 'i')) { return Ok(ret()); }
        // What is behind a pointer or in a guard: `shared.borrow_mut().push(x)`.
        if let ("Rc" | "Arc" | "Box" | "Cow" | "Ref" | "RefMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard", None, false, Some(t)) = (ty_name(behind(t)).as_str(), self.own(t), matches!(name, "clone" | "to_owned" | "into_owned" | "to_mut" | "as_ref" | "as_mut" | "into" | "to_string" | "eq" | "ne" | "cmp" | "partial_cmp" | "deref" | "deref_mut") || l.iter().any(|s| matches!(s.kind, 'w' | 'f' | 'F' | 'i')), generic(behind(t), 0)) { return self.method(t, name, told); }
        // What it gives depends on who wants it.
        if matches!(name, "into" | "try_into" | "parse" | "collect" | "sum" | "product" | "unwrap_or_default" | "or_default" | "borrow" | "as_ref" | "as_mut") && !told { return match name { "as_ref" | "as_mut" if matches!(ty_name(t).as_str(), "Option" | "Result") => Ok(points_in(t, name == "as_mut")), "unwrap_or_default" if self.plain(t) && l.iter().any(|s| s.kind != 'g') => Ok(ret()), _ => Err(what()) }; }
        if let (Some(i), Some(way)) = (self.own(t), match name { "cmp" => Some("Ord"), "partial_cmp" => Some("PartialOrd"), "eq" | "ne" => Some("PartialEq"), _ => None }) { let a = match &self.p.types[i as usize].src { Some(Item::Struct(s)) => &s.attrs[..], Some(Item::Enum(s)) => &s.attrs[..], _ => &[] }; if a.iter().any(|a| a.path().is_ident("derive") && crate::prog::idents(a.to_token_stream()).iter().any(|i| i == way)) && self.p.method(&self.p.types[i as usize].key, name).is_none() { return Ok(std_gives(t, name)); } }
        if let Some(i) = self.own(t) { if let Some(f) = self.p.method(&self.p.types[i as usize].key, name) { return Ok(self.result(f, Some(t), &[])); } if matches!(name, "clone" | "to_owned") { return Ok(Some(behind(t).clone())); } }
        if l.iter().any(|s| matches!(s.kind, 'w' | 'f' | 'F' | 'i')) { return Ok(std_gives(t, name).or_else(ret)); }
        if self.own(t).is_none() && self.plain(t) && M::of(name) != M::Other { return Ok(std_gives(t, name)); }
        Err(what())
    }
    /// The same, and for `collect()`, `parse()` and the like also by what it is wanted for.
    fn method_at(&self, t: &Type, m: &ExprMethodCall) -> std::result::Result<Option<Type>, String> {
        let name = m.method.to_string();
        // One of ours. What it is called with may say what it gives.
        if let Some(f) = self.own(t).and_then(|i| self.p.method(&self.p.types[i as usize].key, &name)) { if !self.book.uses(&name, &name_of(t)).iter().any(|s| s.kind == 'g') { let args: Vec<Option<Type>> = m.args.iter().map(|a| self.type_of(a)).collect(); return Ok(self.result(f, Some(t), &args)); } }
        let old = self.method(t, &name, m.turbofish.is_some());
        if name == "to_string" && old.is_err() && self.own(t).is_some_and(|i| self.p.fnames.keys().any(|k| k.starts_with(&format!("{}::fmt@Display", self.p.types[i as usize].key)))) { return Ok(Some(parse_quote!(String))); }
        if !(old.is_err() || matches!(old, Ok(None)) && m.turbofish.is_some()) || !wanted_for(&name) { return old; }
        let s = m.method.span().start(); let want = self.wanted.borrow().get(&(s.line, s.column + 1)).cloned().or_else(|| m.turbofish.as_ref().and_then(|t| t.args.first()).and_then(|a| if let GenericArgument::Type(t) = a { Some(self.full(t)) } else { None }).map(|t| if matches!(name.as_str(), "parse") { parse_quote!(Result<#t, _>) } else { t }));
        let num = |t: &Type| { let n = ty_name(t); crate::value::int(&n) || matches!(n.as_str(), "f64" | "f32") };
        match name.as_str() {
            "unwrap_or_default" if matches!(ty_name(t).as_str(), "Option" | "Result") => if let Some(t) = generic(behind(t), 0).filter(|t| self.plain(t) && !matches!(t, Type::Infer(_))) { return Ok(Some(t.clone())); },
            "sum" | "product" => if let Some(w) = want.clone().or_else(|| self.item(t).map(|t| behind(&t).clone())).filter(num) { if self.item(t).is_some_and(|i| num(behind(&i)) && ty_name(behind(&i)) == ty_name(&w)) { return Ok(Some(w)); } },
            "collect" => if let Some(w) = want.filter(|w| collects(w) && self.plain(w)) { if let Some(i) = self.item(t) { return Ok(Some(filled_in(&w, &i))); } },
            "parse" if matches!(ty_name(t).as_str(), "str" | "String") => if let Some(w) = want.filter(|w| ty_name(w) == "Result" && generic(w, 0).is_some_and(|t| num(t) || matches!(ty_name(t).as_str(), "bool" | "char" | "String"))) { let a = generic(&w, 0).cloned(); let n = a.as_ref().map(ty_name).unwrap_or_default(); let z: Type = match n.as_str() { "f64" | "f32" => parse_quote!(std::num::ParseFloatError), "bool" => parse_quote!(std::str::ParseBoolError), "char" => parse_quote!(std::char::ParseCharError), "String" => parse_quote!(std::convert::Infallible), _ => parse_quote!(std::num::ParseIntError) }; return Ok(Some(parse_quote!(Result<#a, #z>))); },
            "into" => if let Some(w) = want { let (a, b) = (ty_name(behind(t)), ty_name(&w)); if b == "String" && matches!(a.as_str(), "str" | "String" | "char") || num(&w) && (num(behind(t)) || matches!(a.as_str(), "bool" | "char")) { return Ok(Some(w)); } if self.own(&w).is_some_and(|i| self.comes_from(i, Some(t))) { return Ok(Some(w)); } },
            _ => {}
        }
        old
    }
    /// What each expression is wanted for, as far as that is written there: `let l: Vec<_> = x.collect();`.
    fn wants(&self) {
        struct W<'a, 'b>(&'b Cx<'a>, HashMap<At, Type>);
        impl W<'_, '_> {
            fn want(&mut self, e: &Expr, t: &Type) {
                if matches!(t, Type::Infer(_)) { return; }
                match e {
                    Expr::Paren(p) => self.want(&p.expr, t), Expr::Group(p) => self.want(&p.expr, t),
                    Expr::Path(p) => if let Some(i) = p.path.get_ident() { let s = i.span().start(); let at = (s.line, s.column + 1); let n = i.to_string(); if let Some((k, _)) = self.0.now.decls.iter().enumerate().filter(|d| in_scope(d.1, &n, at)).max_by_key(|d| d.1.at) { self.0.told.borrow_mut().entry(k).or_insert_with(|| t.clone()); } },
                    Expr::Reference(r) => if let Type::Reference(t) = t { self.want(&r.expr, &t.elem) },
                    Expr::MethodCall(m) => {
                        let s = m.method.span().start(); self.1.entry((s.line, s.column + 1)).or_insert_with(|| t.clone());
                        // `x.parse().map_err(..)`
                        if let Expr::MethodCall(_) = &*m.receiver { let a = generic(t, 0).cloned(); match (m.method.to_string().as_str(), ty_name(t).as_str(), a) { ("map_err" | "or_else" | "or" | "inspect_err", "Result", Some(a)) => self.want(&m.receiver, &parse_quote!(Result<#a, _>)), ("ok", "Option", Some(a)) => self.want(&m.receiver, &parse_quote!(Result<#a, _>)), ("ok_or" | "ok_or_else", "Result", Some(a)) => self.want(&m.receiver, &parse_quote!(Option<#a>)), ("or" | "or_else" | "filter", "Option", Some(_)) => self.want(&m.receiver, t), _ => {} } }
                        // `x.parse().unwrap()`
                        if let (Expr::MethodCall(r), "unwrap" | "expect" | "unwrap_or" | "unwrap_or_default" | "unwrap_or_else") = (&*m.receiver, m.method.to_string().as_str()) { if r.method == "parse" || r.method == "try_into" { self.want(&m.receiver, &parse_quote!(Result<#t, _>)); } }
                    }
                    Expr::Try(x) => { let r = self.0.gives(); self.want(&x.expr, &if r.is_some_and(|r| ty_name(&r) == "Option") { parse_quote!(Option<#t>) } else { parse_quote!(Result<#t, _>) }); }
                    Expr::Block(b) => self.tail(&b.block, t), Expr::Unsafe(b) => self.tail(&b.block, t),
                    Expr::If(i) => { self.tail(&i.then_branch, t); if let Some((_, e)) = &i.else_branch { self.want(e, t); } }
                    Expr::Match(m) => for a in &m.arms { self.want(&a.body, t); },
                    Expr::Call(c) if matches!(&*c.func, Expr::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "default")) => { self.1.entry(start(&*c.func)).or_insert_with(|| t.clone()); }
                    // `Rc::new(x)`, where an `Rc<T>` is wanted.
                    Expr::Call(c) if c.args.len() == 1 && matches!(&*c.func, Expr::Path(p) if p.path.segments.len() > 1 && p.path.segments.last().is_some_and(|s| s.ident == "new") && p.path.segments.iter().rev().nth(1).is_some_and(|s| s.ident == ty_name(t))) => if let ("Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock", false, Some(x)) = (ty_name(t).as_str(), matches!(t, Type::Reference(_)), generic(t, 0).cloned()) { self.1.entry(start(&*c.func)).or_insert_with(|| t.clone()); self.want(&c.args[0], &x); },
                    Expr::Call(c) => if let (Expr::Path(p), [x]) = (&*c.func, &c.args.iter().collect::<Vec<_>>()[..]) { let n = p.path.get_ident().map(|i| i.to_string()).unwrap_or_default(); let i = match (n.as_str(), ty_name(t).as_str()) { ("Some", "Option") | ("Ok", "Result") => 0, ("Err", "Result") => 1, _ => return }; if let Some(t) = generic(t, i).cloned() { self.want(x, &t); } },
                    Expr::Tuple(x) => if let Type::Tuple(t) = t { for (e, t) in x.elems.iter().zip(&t.elems) { self.want(e, t); } },
                    _ => {}
                }
            }
            fn tail(&mut self, b: &Block, t: &Type) { if let Some(Stmt::Expr(e, None)) = b.stmts.last() { self.want(e, t); } }
        }
        impl<'a> visit::Visit<'a> for W<'_, '_> {
            fn visit_local(&mut self, l: &'a Local) { if let (Pat::Type(t), Some(i)) = (&l.pat, &l.init) { let t = self.0.full(&t.ty); self.want(&i.expr, &t); } visit::visit_local(self, l); }
            fn visit_expr_return(&mut self, r: &'a ExprReturn) { if let (Some(e), Some(t)) = (&r.expr, self.0.gives()) { self.want(e, &t); } visit::visit_expr_return(self, r); }
            fn visit_expr_struct(&mut self, s: &'a ExprStruct) { if let Some(t) = self.0.type_of(&Expr::Struct(s.clone())) { for f in &s.fields { if let Some(t) = self.0.field(&t, &f.member) { self.want(&f.expr, &t); } } if let Some(r) = &s.rest { self.want(r, &t); } } visit::visit_expr_struct(self, s); }
            fn visit_expr_call(&mut self, c: &'a ExprCall) {
                if let Expr::Path(p) = &*c.func { let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); if let Some(f) = self.0.p.resolve_fn(&self.0.f.scope, &s).map(|f| &self.0.p.fns[f as usize]).filter(|f| crate::prog::type_params(f).is_empty()) { for (a, e) in f.sig.inputs.iter().filter_map(|a| if let FnArg::Typed(t) = a { Some(&*t.ty) } else { None }).zip(&c.args) { if !matches!(a, Type::ImplTrait(_)) { let t = seen(self.0.p, &f.scope, a); self.want(e, &t); } } } }
                visit::visit_expr_call(self, c);
            }
            // What is given back in there is not what this function gives.
            fn visit_expr_closure(&mut self, _: &'a ExprClosure) {}
            fn visit_item(&mut self, _: &'a Item) {}
        }
        let mut w = W(self, HashMap::new()); if let Some(t) = self.gives() { w.tail(&self.f.body, &t); } visit::Visit::visit_block(&mut w, &self.f.body); let m = w.1;
        *self.wanted.borrow_mut() = m; self.types.borrow_mut().clear();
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
    /// Somewhere in the crate there is the same call, for the same types: `Rc::new(Point { .. })`.
    fn same_call(&self, _: &ExprCall, p: &ExprPath, args: &[Option<Type>]) -> Option<Rc<Site>> {
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); if s.len() < 2 || p.qself.is_some() { return None; } let name = s.last()?; let full = self.p.spelled(&self.f.scope, &s);
        // `Rc`, by way of a `use tools::*`. If it was one of ours, we would know.
        let short = full.split("::").count() == 2 && self.p.resolve_ty(&self.f.scope, &s[s.len() - 2]).map_or(true, |i| self.p.types[i as usize].src.is_none());
        let mut a: Vec<Type> = args.iter().cloned().collect::<Option<_>>()?;
        // `let n: Rc<u8> = Rc::new(1);`
        if let ("new", [x]) = (name.as_str(), &mut a[..]) { if let Some(w) = self.wanted.borrow().get(&start(p)).filter(|w| ty_name(w) == s[s.len() - 2]).and_then(|w| generic(w, 0)) { *x = both(x, w); } }
        if a.is_empty() || a.iter().any(vague) { return None; }
        let l = self.book.uses(name, &name_of(&a[0])); let mut l = l.iter().filter(|x| matches!(x.kind, 'w' | 'i') && { let p = match x.path.strip_prefix('<').and_then(|p| Some((p.split_once(" as ")?.0, p.rsplit_once(">::")?.1))) { /* `<usize as TryFrom<i128>>::try_from` */ Some((t, f)) if !t.contains('<') => format!("{t}::{f}"), _ => short_path(&x.path) }; p == full || short && p.starts_with("std::") && p.ends_with(&format!("::{full}")) } && x.params.len() == a.len() && x.params.iter().zip(&a).all(|(x, a)| parse(x).is_some_and(|x| alike(&x, a))));
        let x = l.next()?; if l.any(|o| o.ret != x.ret || o.path != x.path) { None } else { Some(x.clone()) }
    }
    fn called(&self, c: &ExprCall, p: &ExprPath, args: &[Option<Type>]) -> std::result::Result<Option<Type>, String> {
        // `let add = |a, b| a + b; add(1, 2)`
        if let Some(i) = p.path.get_ident() { let s = i.span().start(); let at = (s.line, s.column + 1); if let Some(d) = self.now.decls.iter().filter(|d| in_scope(d, &i.to_string(), at)).max_by_key(|d| d.at) { return Ok(if let From_::Init(Expr::Closure(c)) = &d.from { self.type_of(&c.body) } else { None }); } }
        let old = self.call(p, args); if !matches!(old, Err(_) | Ok(None)) { return old; }
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); let full = self.p.spelled(&self.f.scope, &s); let l: Vec<&str> = full.split("::").collect();
        let known = |i: usize| args.get(i).and_then(|t| t.clone()).filter(|t| !matches!(t, Type::Infer(_))); let plain = |t: &Type| self.plain(t);
        // Only names of `std`, or those that are always there.
        let (t, f) = match l[..] { [.., t, f] if l[0] == "std" || l.len() == 2 && self.p.resolve_ty(&self.f.scope, t).map_or(true, |i| self.p.types[i as usize].src.is_none()) => (t, f), _ => ("", "") };
        let num = |t: &str| crate::value::int(t) || matches!(t, "f64" | "f32");
        let is_plain = |t: &Type| { let n = ty_name(behind(t)); num(&n) || matches!(n.as_str(), "bool" | "char" | "Int__" | "Float__") };
        match (t, f) {
            ("String", "from") if known(0).is_some_and(|t| matches!(ty_name(behind(&t)).as_str(), "str" | "String" | "char")) => return Ok(Some(parse_quote!(String))),
            // A box is what is in it. What that may be is asked where it is used.
            // `str::len(s)` is `s.len()`.
            ("str" | "String" | "Vec" | "Option" | "Result", f) if !args.is_empty() && inherent(f) && known(0).is_some_and(|a| { let n = ty_name(behind(&a)); n == t || n == "String" && t == "str" }) => if let Some(a) = known(0) { return self.method(&a, f, false); },
            ("Box", "new") => { let t = known(0).unwrap_or_else(|| parse_quote!(_)); return Ok(Some(parse_quote!(Box<#t>))); }
            ("Vec" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque", "new" | "with_capacity") => return Ok(parse_str(t).ok()),
            ("Vec" | "HashSet" | "BTreeSet" | "VecDeque", "from") => if let Some(e) = known(0).and_then(|a| match &a { Type::Array(a) => Some((*a.elem).clone()), a if ty_name(a) == "Vec" && !matches!(a, Type::Reference(_)) => generic(a, 0).cloned(), _ => None }) { let h = quote::format_ident!("{t}"); return Ok(Some(parse_quote!(#h<#e>))); },
            ("HashMap" | "BTreeMap", "from") => if let Some(Type::Array(a)) = known(0) { if let Type::Tuple(e) = &*a.elem { if e.elems.len() == 2 { let h = quote::format_ident!("{t}"); let (k, v) = (&e.elems[0], &e.elems[1]); return Ok(Some(parse_quote!(#h<#k, #v>))); } } },
            ("mem", "take" | "replace") => if let Some(t) = known(0).filter(plain) { let t = behind(&t); return Ok(Some(t.clone())); },
            ("mem", "swap") => if known(0).filter(plain).is_some() && known(1).filter(plain).is_some() { return Ok(Some(parse_quote!(()))); },
            ("cmp", "max" | "min") => if let Some(t) = known(0).filter(|t| !loose(t)).or_else(|| known(1)).filter(plain) { return Ok(Some(t)); },
            (t, "from") if num(t) && known(0).is_some_and(|a| is_plain(&a)) => return Ok(parse_str(t).ok()),
            ("char", "from") if known(0).is_some_and(|a| is_plain(&a)) => return Ok(Some(parse_quote!(char))), ("char", "from_u32" | "from_digit") => return Ok(Some(parse_quote!(Option<char>))),
            ("Display" | "Debug", "fmt") if known(0).is_some_and(|t| self.plain(&t)) => return Ok(Some(parse_quote!(Result<(), std::fmt::Error>))),
            ("Rc" | "Arc", "clone") => if let Some(t) = known(0).filter(|a| ty_name(behind(a)) == t) { return Ok(Some(behind(&t).clone())); },
            ("iter", "once") => if let Some(t) = known(0) { return Ok(Some(parse_quote!(Iterator<#t>))); }, ("iter", "repeat") => if let Some(t) = known(0) { return Ok(Some(parse_quote!(Iterator<#t>))); },
            _ => {}
        }
        // `Money::from(3)`: one of ours, if it is clear which.
        if s.last().is_some_and(|l| l == "default") && s.len() > 1 {
            if s[s.len() - 2] == "Default" { let at = start(p); if let Some(w) = self.wanted.borrow().get(&at).filter(|w| self.makes_default(w)) { return Ok(Some(w.clone())); } }
            else if let Some(i) = if s.len() == 2 && s[0] == "Self" { self.f.self_ty.as_ref().and_then(|k| self.p.ty_id(k)) } else { self.p.type_at(&self.f.scope, &s[..s.len() - 1]) } { if let Some(t) = self.bare(&self.p.types[i as usize]).filter(|t| self.makes_default(t)) { return Ok(Some(t)); } }
            else if let Some(t) = parse_str::<Type>(&l[..l.len() - 1].join("::")).ok().filter(|t| self.makes_default(t)) { return Ok(Some(t)); }
        }
        if let (Some("from"), true) = (s.last().map(String::as_str), s.len() > 1) {
            let on = if s[0] == "Self" { self.f.self_ty.as_ref().and_then(|k| self.p.ty_id(k)) } else { self.p.type_at(&self.f.scope, &s[..s.len() - 1]).or_else(|| self.p.resolve_ty(&self.f.scope, &s[s.len() - 2])) };
            if let Some(i) = on { if self.comes_from(i, known(0).as_ref()) { return Ok(self.bare(&self.p.types[i as usize])); } }
        }
        // rustc saw this very one, for the same type.
        if let Some(x) = self.same_call(c, p, args) { return Ok(parse(&x.ret)); }
        old
    }
    fn call(&self, p: &ExprPath, args: &[Option<Type>]) -> std::result::Result<Option<Type>, String> {
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        let name = s.join("::");
        let end = s.last().map_or("", String::as_str);
        // `Table::new()`: a table of what? There may be compiled ones for several types, and only who uses it knows.
        let told = |t: Option<Type>| if t.as_ref().is_some_and(|t| self.own(t).is_some() && crate::prog::idents(t.to_token_stream()).iter().any(|i| i == "_")) { Err(format!("{name}(..), without a word of which type it is for")) } else { Ok(t) };
        // `usize::try_from(n)`, where there is one of ours for a `Value`, and that of `std` for all else.
        let other = |f: u32| { let x = &self.p.fns[f as usize]; matches!(end, "from" | "try_from") && x.imp.as_ref().is_some_and(|i| i.1.is_some()) && x.self_ty.as_ref().is_some_and(|t| !self.p.has(t)) && !x.sig.inputs.first().is_some_and(|a| if let (FnArg::Typed(t), Some(Some(a))) = (a, args.first()) { alike(&seen(self.p, &x.scope, &t.ty), a) } else { false }) };
        if self.p.resolve_fn(&self.f.scope, &s).is_some_and(other) { return Err(format!("{name}(..)")); }
        if let Some(f) = self.p.resolve_fn(&self.f.scope, &s).filter(|f| !std_first(self.p, *f, &s)) { return told(self.result(f, None, args)); }
        // A type of ours with something in it: `Some(..)`, `Shape::Circle(..)`.
        if let [n] = &s[..] { if let Some((t, v)) = self.brought(n) { return Ok(self.filled(t, v, args)); } }
        if s[0] == "Self" { if let Some(t) = self.f.self_ty.as_ref().and_then(|k| self.p.ty_id(k)) { let x = &self.p.types[t as usize]; if let Some(v) = match &s[1..] { [] if !x.is_enum => Some(0), [n] if x.is_enum => x.variants.iter().position(|v| v.name == *n), _ => None } { return Ok(self.filled(t, v, args)); } } }
        if end.starts_with(|c: char| c.is_uppercase()) { if let Some(t) = if s.len() > 1 { self.p.type_at(&self.f.scope, &s[..s.len() - 1]) } else { None }.or_else(|| self.p.type_at(&self.f.scope, &s)).or_else(|| self.p.resolve_ty(&self.f.scope, &s[0])) { let x = &self.p.types[t as usize]; let v = if x.is_enum { x.variants.iter().position(|v| v.name == *end) } else { Some(0) }; return Ok(match v { Some(v) if x.src.is_some() => self.filled(t, v, args), _ => parse_str(&x.key).ok() }); } }
        if s.len() > 1 { if let Some(t) = self.p.type_at(&self.f.scope, &s[..s.len() - 1]).or_else(|| if s.len() == 2 { if s[0] == "Self" { self.f.self_ty.as_ref().and_then(|k| self.p.ty_id(k)) } else { self.p.resolve_ty(&self.f.scope, &s[0]) } } else { None }) { if let Some(f) = self.p.method(&self.p.types[t as usize].key, end) { if other(f) { return Err(format!("{name}(..)")); } if !std_first(self.p, f, &s) { return told(self.result(f, None, args)); } } } }
        if let ("String" | "Vec" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque", "new" | "with_capacity" | "from") = (s[0].as_str(), end) { if end != "from" || s[0] == "String" { let t = format_ident_(&s[0]); return Ok(parse_str(&t).ok()); } }
        Err(format!("{name}(..)"))
    }
    /// The interpreter knows how to make an empty one.
    fn makes_default(&self, t: &Type) -> bool {
        if let Type::Tuple(t) = t { return t.elems.iter().all(|t| self.makes_default(t)); } if matches!(t, Type::Reference(_)) { return false; }
        if let Some(i) = self.own(t) { let x = &self.p.types[i as usize]; let a = match &x.src { Some(Item::Struct(s)) => &s.attrs, Some(Item::Enum(s)) => &s.attrs, _ => return false }; return self.p.method(&x.key, "default").is_some() || a.iter().any(|a| a.path().is_ident("derive") && crate::prog::idents(a.to_token_stream()).iter().any(|i| i == "Default")); }
        let n = ty_name(t); self.plain(t) && (crate::value::int(&n) || matches!(n.as_str(), "String" | "bool" | "f64" | "f32" | "char" | "Option" | "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"))
    }
    /// Is it clear which `From` of ours makes one out of this?
    fn comes_from(&self, to: u32, t: Option<&Type>) -> bool {
        let n = format!("{}::from@", self.p.types[to as usize].key); let short = |k: &str| { let k = k.split_once('#').map_or(k, |x| x.0); k.rsplit_once("::").map_or(k, |x| x.1).to_string() };
        let l: Vec<String> = self.p.fnames.keys().filter(|k| k.starts_with(&n)).map(|k| short(&k[n.len()..])).collect();
        l.len() == 1 && t.is_none_or(|t| !self.own(t).is_some_and(|i| i == to)) || t.is_some_and(|t| { let a = short(&name_of(t)); l.iter().filter(|k| **k == a).count() == 1 })
    }
    /// The variant that a `use Kind::*` or a `use Kind::Round` brings here.
    fn brought(&self, name: &str) -> Option<(u32, usize)> {
        let at = |m: &str, path: &str| { let i = self.p.type_at(m, &path.split("::").map(String::from).collect::<Vec<_>>())?; let t = &self.p.types[i as usize]; if !t.is_enum || t.src.is_none() { return None; } Some((i, t.variants.iter().position(|v| v.name == name)?)) };
        self.p.around(&self.f.scope).find_map(|m| self.p.uses.get(m).and_then(|u| u.get(name)).and_then(|u| at(m, u.rsplit_once("::")?.0)).or_else(|| self.p.globs.get(m)?.iter().find_map(|g| at(m, g))))
    }
    /// The type of ours that has these in it: `Pair(1, x)`.
    fn filled(&self, t: u32, v: usize, args: &[Option<Type>]) -> Option<Type> {
        let x = &self.p.types[t as usize]; let whole = self.bare(x)?; let g = match &x.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => return Some(whole) };
        let mut names: Vec<(String, Option<Type>)> = g.type_params().map(|g| (g.ident.to_string(), None)).collect(); if names.is_empty() { return Some(whole); }
        for (p, a) in x.variants.get(v)?.ftypes.iter().zip(args) { if let Some(a) = a { bind(p, a, &mut names); } }
        let Type::Path(mut p) = whole else { return None }; let l = names.into_iter().map(|n| n.1.unwrap_or_else(|| parse_quote!(_))); p.path.segments.last_mut()?.arguments = PathArguments::AngleBracketed(parse_quote!(<#(#l),*>)); Some(Type::Path(p))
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
        let t = t.map(|t| if vague(&t) { self.types.borrow_mut().insert(i, Some(t.clone())); self.told_later(i, t) } else { t });
        self.deep.set(self.deep.get() - 1);
        self.types.borrow_mut().insert(i, t.clone()); t
    }
    /// `let mut out = Vec::new();`: of what is said by who gets it, or by what goes into it.
    fn told_later(&self, i: usize, t: Type) -> Type {
        let mut t = t; if let Some(w) = self.told.borrow().get(&i) { t = both(&t, w); } if !vague(&t) { return t; }
        struct L(Vec<(String, At, String, Vec<Expr>)>);
        impl<'a> visit::Visit<'a> for L {
            fn visit_expr_method_call(&mut self, m: &'a ExprMethodCall) {
                visit::visit_expr_method_call(self, m); let mut r = &*m.receiver; let name = m.method.to_string(); let mut args: Vec<Expr> = m.args.iter().cloned().collect();
                // `m.entry(k).or_insert(v)`
                if let (Expr::MethodCall(e), "or_insert" | "or_insert_with") = (r, name.as_str()) { if e.method == "entry" { args.splice(0..0, e.args.iter().cloned()); r = &e.receiver; } }
                // `m.entry(k).or_insert_with(Vec::new).push(x)`
                if let (Expr::MethodCall(o), "push", 1) = (r, name.as_str(), args.len()) { if let (Expr::MethodCall(e), "or_insert" | "or_insert_with", true) = (&*o.receiver, o.method.to_string().as_str(), o.args.first().is_some_and(|a| a.to_token_stream().to_string().replace(' ', "").contains("Vec::new") || a.to_token_stream().to_string().starts_with("vec !"))) { if e.method == "entry" && e.args.len() == 1 { if let Expr::Path(p) = &*e.receiver { if let Some(i) = p.path.get_ident() { let s = i.span().start(); self.0.push((i.to_string(), (s.line, s.column + 1), "push in".into(), vec![e.args[0].clone(), args[0].clone()])); } } } } }
                if let Expr::Path(p) = r { if let Some(i) = p.path.get_ident() { let s = i.span().start(); self.0.push((i.to_string(), (s.line, s.column + 1), name, args)); } }
            }
            fn visit_expr_assign(&mut self, a: &'a ExprAssign) { visit::visit_expr_assign(self, a); if let Expr::Path(p) = &*a.left { if let Some(i) = p.path.get_ident() { let s = i.span().start(); self.0.push((i.to_string(), (s.line, s.column + 1), "=".into(), vec![(*a.right).clone()])); } } }
            fn visit_macro(&mut self, m: &'a Macro) { for e in &inside(m) { visit::Visit::visit_expr(self, e); } }
            fn visit_item(&mut self, _: &'a Item) {}
        }
        let l = self.into.get_or_init(|| { let mut l = L(vec![]); visit::Visit::visit_block(&mut l, &self.f.body); l.0 }); let d = &self.now.decls[i]; let n = ty_name(&t); let h = || quote::format_ident!("{n}");
        for (_, _, how, args) in l.iter().filter(|x| x.0 == d.name && in_scope(d, &x.0, x.1) && self.now.decls.iter().filter(|o| in_scope(o, &x.0, x.1)).all(|o| o.at <= d.at)) {
            let of = |k: usize| args.get(k).and_then(|a| self.type_of(a)).unwrap_or_else(|| parse_quote!(_));
            let w: Type = match (n.as_str(), how.as_str(), args.len()) {
                ("Vec", "push", 1) | ("VecDeque", "push_back" | "push_front", 1) | ("HashSet" | "BTreeSet", "insert", 1) => { let (h, a) = (h(), of(0)); parse_quote!(#h<#a>) }
                ("Vec" | "VecDeque", "insert", 2) => { let (h, a) = (h(), of(1)); parse_quote!(#h<#a>) }
                ("HashMap" | "BTreeMap", "insert" | "or_insert", 2) => { let (h, a, z) = (h(), of(0), of(1)); parse_quote!(#h<#a, #z>) }
                ("HashMap" | "BTreeMap", "push in", 2) => { let (h, a, z) = (h(), of(0), of(1)); parse_quote!(#h<#a, Vec<#z>>) }
                ("HashMap" | "BTreeMap", "or_insert_with", 2) => { let (h, a) = (h(), of(0)); let z: Type = match &args[1] { Expr::Closure(c) => self.type_of(&c.body), Expr::Path(p) => match p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::").as_str() { x @ ("Vec::new" | "String::new" | "HashMap::new" | "BTreeMap::new" | "HashSet::new" | "BTreeSet::new" | "VecDeque::new") => parse_str(&format_ident_(x.trim_end_matches("::new"))).ok(), _ => None }, _ => None }.unwrap_or_else(|| parse_quote!(_)); parse_quote!(#h<#a, #z>) }
                ("Vec" | "VecDeque" | "HashSet" | "BTreeSet", "extend", 1) => { let (h, Some(a)) = (h(), self.item(&of(0))) else { continue }; parse_quote!(#h<#a>) }
                ("HashMap" | "BTreeMap", "extend", 1) => { let (h, Some(Type::Tuple(a))) = (h(), self.item(&of(0))) else { continue }; if a.elems.len() != 2 { continue; } let (a, z) = (&a.elems[0], &a.elems[1]); parse_quote!(#h<#a, #z>) }
                (_, "=", 1) | ("Option", "insert" | "replace" | "get_or_insert", 1) => if how == "=" { of(0) } else { let a = of(0); parse_quote!(Option<#a>) },
                _ => continue,
            };
            t = both(&t, &w); if !vague(&t) { break; } self.types.borrow_mut().insert(i, Some(t.clone()));
        }
        t
    }
    fn from_type(&self, from: &From_, name: &str) -> Option<Type> {
        match from {
            From_::Type(t) => Some(self.full(t)),
            From_::Init(e) => self.type_of(e),
            From_::Each(e) => self.type_of(e).and_then(|t| self.item(&t)),
            // One of our functions, which says itself what it hands over: `f: impl Fn(&str) -> bool`.
            From_::Closure(Expr::Path(p), m, k, all) if m.is_empty() => {
                let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); let args: Vec<Option<Type>> = all.0.iter().map(|a| if let Expr::Closure(_) = a { None } else { self.type_of(a) }).collect();
                let f = self.p.resolve_fn(&self.f.scope, &s).or_else(|| if s.len() > 1 { let t = if s.len() == 2 && s[0] == "Self" { self.p.ty_id(self.f.self_ty.as_ref()?) } else { self.p.type_at(&self.f.scope, &s[..s.len() - 1]) }?; self.p.method(&self.p.types[t as usize].key, s.last()?) } else { None })?; self.handed(f, None, &args, all.1, *k)
            }
            From_::Closure(e, m, k, all) => self.type_of(e).and_then(|t| {
                if let Some(f) = self.own(&t).and_then(|i| self.p.method(&self.p.types[i as usize].key, m)) { let args: Vec<Option<Type>> = all.0.iter().map(|a| if let Expr::Closure(_) = a { None } else { self.type_of(a) }).collect(); return self.handed(f, Some(&t), &args, all.1, *k); }
                let lent = |t: Type| -> Type { parse_quote!(&#t) }; let of = |i: usize| generic(behind(&t), i).cloned();
                match (ty_name(&t).as_str(), m.as_str(), k) {
                    (_, "", _) => None,
                    ("Option" | "Result", "filter" | "inspect", 0) => of(0).map(lent), ("Result", "inspect_err", 0) => of(1).map(lent),
                    ("Option", "map" | "and_then" | "is_some_and" | "map_or" | "map_or_else" | "is_none_or", 0) | ("Result", "map" | "and_then" | "is_ok_and", 0) => of(0),
                    ("Result", "map_err" | "or_else" | "unwrap_or_else" | "is_err_and", 0) => of(1), ("Option" | "Result", ..) => None,
                    (_, "map" | "for_each" | "any" | "all" | "position" | "filter_map" | "flat_map" | "find_map" | "map_while", 0) | (_, "fold", 1) => self.item(&t),
                    (_, "filter" | "find" | "take_while" | "skip_while" | "inspect" | "partition" | "max_by_key" | "min_by_key", 0) | (_, "max_by" | "min_by", _) => self.item(&t).map(lent),
                    (_, "fold" | "rfold" | "try_fold", 0) => self.type_of(all.0.first()?), (_, "rfold" | "try_fold", 1) | (_, "try_for_each", 0) | (_, "reduce", _) => self.item(&t),
                    // The closure for a map gets two things.
                    ("HashMap" | "BTreeMap", "retain", 0) => of(0).map(lent), ("HashMap" | "BTreeMap", "retain", 1) => of(1).map(|t| parse_quote!(&mut #t)),
                    ("Entry", "and_modify", 0) => of(1).map(|t| parse_quote!(&mut #t)),
                    (_, "sort_unstable_by_key" | "sort_by_cached_key" | "dedup_by_key" | "binary_search_by" | "binary_search_by_key" | "partition_point", 0) | (_, "sort_unstable_by", _) => self.item(behind(&t)).map(if m == "dedup_by_key" { |t: Type| -> Type { parse_quote!(&mut #t) } } else { lent }),
                    (_, "retain" | "sort_by_key", 0) | (_, "sort_by", _) => self.item(behind(&t)).map(lent),
                    _ => None,
                }
            }),
            From_::Part(e, p) => self.type_of(e).and_then(|t| self.part(&t, p, name)),
            From_::Of(f, p) => self.from_type(f, name).and_then(|t| self.part(&t, p, name)),
        }
    }
    /// The type of a variable in a pattern like `Some(x)` or `(a, b)`.
    fn part(&self, t: &Type, p: &Pat, name: &str) -> Option<Type> {
        let each = |x: &Type, p: &Pat| self.part(&through(t, x), p, name);
        match p {
            Pat::Ident(i) if i.ident == name => Some(match (&i.by_ref, &i.mutability) { (None, _) => t.clone(), (Some(_), None) => parse_quote!(&#t), (Some(_), Some(_)) => parse_quote!(&mut #t) }),
            Pat::Ident(i) => self.part(t, &i.subpat.as_ref()?.1, name),
            Pat::Type(x) => self.part(&self.full(&x.ty), &x.pat, name),
            Pat::Reference(r) => self.part(starred(t), &r.pat, name), Pat::Paren(p) => self.part(t, &p.pat, name),
            Pat::Tuple(l) => { let Type::Tuple(ts) = behind(t) else { return None }; let (ts, l): (Vec<&Type>, Vec<&Pat>) = (ts.elems.iter().collect(), l.elems.iter().collect()); self.in_order(&ts, &l, &each) }
            Pat::TupleStruct(s) => {
                let (k, n) = (s.path.segments.last()?.ident.to_string(), ty_name(t)); let l: Vec<&Pat> = s.elems.iter().collect();
                if let Some(i) = match (k.as_str(), n.as_str()) { ("Some", "Option") | ("Ok", "Result") => Some(0), ("Err", "Result") => Some(1), _ => None } { return each(generic(behind(t), i)?, l.first()?); }
                let (id, v) = self.variant(t, &k)?; let ts: Vec<Type> = (0..self.p.types[id as usize].variants[v].ftypes.len()).map(|i| self.inside_of(t, id, v, i)).collect::<Option<_>>()?; self.in_order(&ts.iter().collect::<Vec<_>>(), &l, &each)
            }
            Pat::Struct(s) => { let (id, v) = self.variant(t, &s.path.segments.last()?.ident.to_string())?; let names = &self.p.types[id as usize].variants[v].fields; s.fields.iter().find_map(|f| { let i = match &f.member { Member::Named(n) => names.iter().position(|x| *n == **x)?, Member::Unnamed(i) => i.index as usize }; each(&self.inside_of(t, id, v, i)?, &f.pat) }) }
            Pat::Slice(l) => { let e = match behind(t) { Type::Slice(s) => (*s.elem).clone(), Type::Array(s) => (*s.elem).clone(), _ => return None }; let all: Type = parse_quote!([#e]); l.elems.iter().find_map(|p| match p { Pat::Ident(i) if matches!(i.subpat.as_ref().map(|s| &*s.1), Some(Pat::Rest(_))) => if i.ident == name { Some(through(t, &all)) } else { None }, p => each(&e, p) }) }
            Pat::Or(o) => o.cases.iter().find_map(|c| self.part(t, c, name)),
            _ => None,
        }
    }
    /// The parts of a tuple, where `..` stands for as many as it takes.
    fn in_order(&self, ts: &[&Type], l: &[&Pat], each: &dyn Fn(&Type, &Pat) -> Option<Type>) -> Option<Type> {
        let Some(k) = l.iter().position(|p| matches!(p, Pat::Rest(_))) else { return if ts.len() == l.len() { ts.iter().zip(l).find_map(|(t, p)| each(t, p)) } else { None } };
        let end = l.len() - k - 1; if k + end > ts.len() { return None; }
        ts.iter().zip(&l[..k]).chain(ts[ts.len() - end..].iter().zip(&l[k + 1..])).find_map(|(t, p)| each(t, p))
    }
    /// Which variant of one of ours, and of which type. A struct has only one.
    fn variant(&self, t: &Type, name: &str) -> Option<(u32, usize)> { let id = self.own(t)?; let x = &self.p.types[id as usize]; if x.is_enum { Some((id, x.variants.iter().position(|v| v.name == name)?)) } else { Some((id, 0)) } }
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
                let Some(i) = p.path.get_ident() else { return self.constant(&p.path) }; let n = i.to_string(); let at = { let s = i.span().start(); (s.line, s.column + 1) };
                if let Some((k, _)) = self.now.decls.iter().enumerate().filter(|d| in_scope(d.1, &n, at)).max_by_key(|d| d.1.at) { return self.decl_type(k); }
                // One of its parameters, or of the parts of one.
                if !self.now.decls.iter().any(|d| d.name == n) && self.f.sig.inputs.iter().any(|a| matches!(a, FnArg::Typed(t) if !matches!(&*t.pat, Pat::Ident(_)) && plainly(&t.pat).1.contains(&n))) { let mut l: Vec<&str> = self.facts.vars.iter().filter(|v| v.0 == n).map(|v| v.2.as_str()).collect(); l.dedup(); return if let [t] = l[..] { parse(t) } else { None }; }
                if self.now.decls.iter().any(|d| d.name == n) && self.off.contains(&n) { return self.f.sig.inputs.iter().find_map(|a| match a { FnArg::Typed(t) if matches!(&*t.pat, Pat::Ident(p) if p.ident == n && p.by_ref.is_none()) && !matches!(&*t.ty, Type::ImplTrait(_)) => Some(self.full(&t.ty)), _ => None }); }
                self.f.sig.inputs.iter().find_map(|a| match a { FnArg::Receiver(_) if n == "self" => self.facts.vars.iter().find(|v| v.0 == "self").and_then(|v| parse(&v.2)).or_else(|| parse_str(self.f.self_ty.as_ref()?).ok()), FnArg::Typed(t) if matches!(&*t.pat, Pat::Ident(p) if p.ident == n) => self.facts.vars.iter().find(|v| v.0 == n).and_then(|v| parse(&v.2)).or_else(|| Some(self.full(&t.ty))), _ => None }).or_else(|| self.constant(&p.path))
            }
            Expr::Field(f) => self.field(&self.type_of(&f.base)?, &f.member),
            Expr::MethodCall(m) => { let s = m.method.span().start(); if let Some(s) = self.found.get(&((s.line, s.column + 1), 'm', m.method.to_string())) { if let Some(t) = parse(&s.ret) { return Some(t); } } let t = self.type_of(&m.receiver)?; if let Some(t) = self.by_closure(m, &t) { return Some(t); } self.method_at(&t, m).ok()? }
            Expr::Call(c) => {
                let Expr::Path(p) = &*c.func else { return None };
                let name = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
                if let Some(s) = self.found.get(&(start(p), 'p', name.clone())) { if let Some(t) = parse(&s.ret) { return Some(t); } }
                match name.as_str() { "Some" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Option<#t>)) } "Ok" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Result<#t, _>)) } "Err" => { let t = c.args.first().and_then(|a| self.type_of(a)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Result<_, #t>)) } _ => { let a: Vec<Option<Type>> = c.args.iter().map(|a| self.type_of(a)).collect(); self.called(c, p, &a).ok()? } }
            }
            Expr::Binary(b) => { let o = sign(&b.op); if o.is_some_and(|s| s.ends_with("_assign")) { return Some(parse_quote!(())); } if matches!(b.op, BinOp::And(_) | BinOp::Or(_)) || matches!(o, Some("eq" | "ne" | "lt" | "le" | "gt" | "ge")) { return Some(parse_quote!(bool)); } let t = self.type_of(&b.left)?; let t = if loose(&t) && !matches!(b.op, BinOp::Shl(_) | BinOp::Shr(_)) { self.type_of(&b.right).filter(|r| fits(&t, &ty_name(r))).unwrap_or(t) } else { t }; if let Some(s) = self.found.get(&(start(b), 'o', o?.into())) { return parse(&s.ret); } if loose(&t) || crate::value::int(&ty_name(&t)) || matches!(ty_name(&t).as_str(), "f64" | "f32" | "String" | "bool") { Some(behind(&t).clone()) } else { None } }
            Expr::Index(i) => { let t = self.type_of(&i.expr)?; let by = self.type_of(&i.index); if matches!(&*i.index, Expr::Range(_)) || by.as_ref().is_some_and(|t| ty_name(t).starts_with("Range")) { return Some(behind(&t).clone()); } by?; if let Type::Path(_) = behind(&t) { match ty_name(&t).as_str() { "Vec" | "VecDeque" => generic(behind(&t), 0).cloned(), "HashMap" | "BTreeMap" => generic(behind(&t), 1).cloned(), _ => None } } else { self.item(behind(&t)) } }
            Expr::Try(t) => { let t = self.type_of(&t.expr)?; if matches!(ty_name(&t).as_str(), "Result" | "Option") { generic(behind(&t), 0).cloned().filter(|t| !matches!(t, Type::Infer(_))) } else { None } }
            Expr::Assign(_) | Expr::While(_) | Expr::ForLoop(_) => Some(parse_quote!(())), Expr::Let(_) => Some(parse_quote!(bool)),
            Expr::Unsafe(b) => match b.block.stmts.last()? { Stmt::Expr(e, None) => self.type_of(e), _ => Some(parse_quote!(())) },
            Expr::Block(b) => match b.block.stmts.last()? { Stmt::Expr(e, None) => self.type_of(e), _ => Some(parse_quote!(())) },
            Expr::If(i) => first([match i.then_branch.stmts.last() { Some(Stmt::Expr(e, None)) => Some(e), _ => None }, i.else_branch.as_ref().map(|e| &*e.1)].into_iter().flatten().filter_map(|e| self.type_of(e))),
            Expr::Match(m) => first(m.arms.iter().filter_map(|a| self.type_of(&a.body))),
            Expr::Struct(s) => self.p.type_of(&self.f.scope, &Type::Path(TypePath { qself: None, path: s.path.clone() })).or_else(|| if s.path.is_ident("Self") { self.p.ty_id(self.f.self_ty.as_ref()?) } else { None }).or_else(|| { let s: Vec<String> = s.path.segments.iter().map(|s| s.ident.to_string()).collect(); if let [n] = &s[..] { return self.brought(n).map(|x| x.0); } if s.len() == 2 && s[0] == "Self" { self.p.ty_id(self.f.self_ty.as_ref()?) } else { self.p.type_at(&self.f.scope, &s[..s.len() - 1]) }.filter(|i| self.p.types[*i as usize].is_enum) }).and_then(|t| self.bare(&self.p.types[t as usize])),
            Expr::Tuple(t) => { let l: Vec<Type> = t.elems.iter().map(|e| self.type_of(e).unwrap_or(parse_quote!(_))).collect(); Some(parse_quote!((#(#l,)*))) }
            Expr::Array(a) => { let t = a.elems.first().and_then(|e| self.type_of(e)).unwrap_or(parse_quote!(_)); Some(parse_quote!([#t; 0])) }
            Expr::Repeat(r) => { let t = self.type_of(&r.expr).unwrap_or(parse_quote!(_)); Some(parse_quote!([#t; 0])) }
            Expr::Range(r) => { let t = first([&r.start, &r.end].into_iter().flatten().filter_map(|e| self.type_of(e))).unwrap_or(parse_quote!(_)); Some(parse_quote!(Range<#t>)) }
            Expr::Macro(m) => match m.mac.path.segments.last()?.ident.to_string().as_str() { "format" => Some(parse_quote!(String)), "write" | "writeln" if inside(&m.mac).first().and_then(|e| self.type_of(e)).is_some_and(|t| matches!(ty_name(behind(&t)).as_str(), "Formatter" | "String")) => Some(parse_quote!(Result<(), std::fmt::Error>)), "vec" => { let t = inside(&m.mac).first().and_then(|e| self.type_of(e)).unwrap_or(parse_quote!(_)); Some(parse_quote!(Vec<#t>)) } "matches" | "cfg" => Some(parse_quote!(bool)), "println" | "eprintln" | "print" | "eprint" | "assert" | "assert_eq" | "assert_ne" | "debug_assert" | "debug_assert_eq" => Some(parse_quote!(())), "concat" | "stringify" | "include_str" | "env" => Some(parse_quote!(&str)), _ => None },
            _ => None,
        }
    }
}
/// The same type, whether it is a `Vec` or a `std::vec::Vec`.
pub fn alike(a: &Type, b: &Type) -> bool {
    match (a, b) {
        (Type::Paren(a), b) => alike(&a.elem, b), (a, Type::Paren(b)) => alike(a, &b.elem), (Type::Group(a), b) => alike(&a.elem, b), (a, Type::Group(b)) => alike(a, &b.elem),
        (Type::Reference(a), Type::Reference(b)) => a.mutability.is_some() == b.mutability.is_some() && alike(&a.elem, &b.elem), (Type::Slice(a), Type::Slice(b)) => alike(&a.elem, &b.elem),
        (Type::Tuple(a), Type::Tuple(b)) => a.elems.len() == b.elems.len() && a.elems.iter().zip(&b.elems).all(|(a, b)| alike(a, b)),
        (Type::Path(p), Type::Path(q)) if p.qself.is_none() && q.qself.is_none() => {
            let name = |p: &TypePath| { let l: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect(); match &l[..] { [a, .., z] if matches!(a.as_str(), "std" | "core" | "alloc") => z.clone(), l => l.join("::").trim_start_matches("crate::").to_string() } }; if name(p) != name(q) { return false; }
            let of = |p: &TypePath| -> Vec<Type> { match p.path.segments.last().map(|s| &s.arguments) { Some(PathArguments::AngleBracketed(a)) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] } };
            let (a, b) = (of(p), of(q)); a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| alike(a, b))
        }
        (Type::Path(_) | Type::Reference(_) | Type::Tuple(_) | Type::Slice(_), _) | (_, Type::Path(_) | Type::Reference(_) | Type::Tuple(_) | Type::Slice(_)) => false,
        (a, b) => flat(&a.to_token_stream().to_string()) == flat(&b.to_token_stream().to_string()),
    }
}
/// All of these, where `args` is a list as the wrappers have it.
pub fn alike_all(l: &[String], args: &str) -> bool { let Ok(Type::Tuple(t)) = parse_str::<Type>(&format!("({args},)")) else { return false }; t.elems.len() == l.len() && t.elems.iter().zip(l).all(|(a, b)| parse(b).is_some_and(|b| alike(a, &b))) }
/// Something in there is still open.
fn vague(t: &Type) -> bool { crate::prog::idents(t.to_token_stream()).iter().any(|i| matches!(i.as_str(), "_" | "Int__" | "Float__")) || matches!(behind(t), Type::Path(p) if matches!(ty_name(t).as_str(), "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "Option") && p.path.segments.last().is_some_and(|s| s.arguments.is_empty())) }
/// What the one leaves open is as in the other, if they are of the same kind.
fn both(a: &Type, b: &Type) -> Type {
    match (a, b) {
        (Type::Infer(_), b) => b.clone(), (a, b) if loose(a) && fits(a, &ty_name(b)) => b.clone(),
        (Type::Reference(x), Type::Reference(y)) => { let mut x = x.clone(); *x.elem = both(&x.elem, &y.elem); Type::Reference(x) }
        (Type::Tuple(x), Type::Tuple(y)) if x.elems.len() == y.elems.len() => { let mut x = x.clone(); for (x, y) in x.elems.iter_mut().zip(&y.elems) { *x = both(x, y); } Type::Tuple(x) }
        (Type::Array(x), Type::Array(y)) => { let mut x = x.clone(); *x.elem = both(&x.elem, &y.elem); Type::Array(x) }
        (Type::Path(x), Type::Path(y)) if ty_name(a) == ty_name(b) => {
            let mut x = x.clone(); let (Some(l), Some(r)) = (x.path.segments.last_mut(), y.path.segments.last()) else { return a.clone() };
            match (&mut l.arguments, &r.arguments) { (PathArguments::None, r) => l.arguments = r.clone(), (PathArguments::AngleBracketed(l), PathArguments::AngleBracketed(r)) => { let r: Vec<&Type> = r.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t) } else { None }).collect(); for (x, y) in l.args.iter_mut().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t) } else { None }).zip(r) { *x = both(x, y); } } _ => {} }
            Type::Path(x)
        }
        _ => a.clone(),
    }
}
/// `0` or `0.5`, when nobody has said which kind of number.
fn loose(t: &Type) -> bool { matches!(ty_name(t).as_str(), "Int__" | "Float__") }
/// Can it be this kind?
fn fits(t: &Type, n: &str) -> bool { if ty_name(t) == "Float__" { matches!(n, "f64" | "f32") } else { crate::value::int(n) } }
/// The first one that is certain, or the first.
fn first(l: impl Iterator<Item = Type>) -> Option<Type> { let l: Vec<Type> = l.collect(); l.iter().find(|t| !loose(t)).or(l.first()).cloned() }
fn format_ident_(s: &str) -> String { if s == "String" { s.into() } else if s.ends_with("Map") { format!("{s}<_, _>") } else { format!("{s}<_>") } }
/// A type as rustc would write it, whatever it is called there: `type L = Vec<u8>` is a `Vec<u8>`, in a tuple as well.
fn seen(p: &Prog, module: &str, t: &Type) -> Type {
    fn all(p: &Prog, module: &str, t: &Type, deep: u32) -> Type {
        let mut t = p.unfold(module, t); if deep > 8 { return t; }
        // `fmt::Result` and `io::Result<T>` leave out what goes wrong.
        if let Type::Path(l) = &t { if l.qself.is_none() && l.path.segments.last().is_some_and(|s| s.ident == "Result") { let s: Vec<String> = l.path.segments.iter().map(|s| s.ident.to_string()).collect(); match p.spelled(module, &s).as_str() { "std::fmt::Result" => return parse_quote!(Result<(), std::fmt::Error>), "std::io::Result" => if let Some(a) = generic(&t, 0) { let a = all(p, module, a, deep + 1); return parse_quote!(Result<#a, std::io::Error>); }, _ => {} } } }
        // `slice::Iter<T>`, after a `use std::slice;`
        if let Type::Path(l) = &mut t { if l.qself.is_none() && l.path.leading_colon.is_none() && p.type_at(module, &l.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>()).is_none_or(|i| p.types[i as usize].src.is_none() && !p.types[i as usize].kin) {
            let s: Vec<String> = l.path.segments.iter().map(|s| s.ident.to_string()).collect(); let full = p.spelled(module, &s);
            if s[0] != "std" && full.starts_with("std::") && s.last().is_some_and(|l| full.ends_with(l.as_str())) { if let Ok(mut q) = parse_str::<Path>(&full) { if let (Some(a), Some(b)) = (q.segments.last_mut(), l.path.segments.last()) { a.arguments = b.arguments.clone(); } l.path = q; } }
        } }
        match &mut t {
            Type::Reference(r) => *r.elem = all(p, module, &r.elem, deep + 1), Type::Slice(r) => *r.elem = all(p, module, &r.elem, deep + 1), Type::Array(r) => *r.elem = all(p, module, &r.elem, deep + 1), Type::Paren(r) => *r.elem = all(p, module, &r.elem, deep + 1),
            Type::Tuple(l) => for x in l.elems.iter_mut() { *x = all(p, module, x, deep + 1); },
            Type::Path(l) => if let Some(PathArguments::AngleBracketed(a)) = l.path.segments.last_mut().map(|s| &mut s.arguments) { for a in a.args.iter_mut() { if let GenericArgument::Type(x) = a { *x = all(p, module, x, deep + 1); } } },
            _ => {}
        }
        t
    }
    p.full_named(module, &all(p, module, t, 0), true)
}
/// `Vec<_>`, made of these, is a `Vec` of them.
fn filled_in(w: &Type, item: &Type) -> Type {
    let of = |t: &Type, k: usize| -> Type { match t { Type::Tuple(t) => t.elems.iter().nth(k).cloned(), t => generic(t, k).cloned() }.unwrap_or_else(|| parse_quote!(_)) };
    let mut w = w.clone(); let n = ty_name(&w);
    let Type::Path(p) = &mut w else { return w }; let Some(PathArguments::AngleBracketed(a)) = p.path.segments.last_mut().map(|s| &mut s.arguments) else { return w };
    for (k, a) in a.args.iter_mut().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t) } else { None }).enumerate() {
        match (n.as_str(), k) { ("Option" | "Result", 0) => *a = filled_in(a, &of(item, 0)), ("Result", 1) if matches!(a, Type::Infer(_)) => *a = of(item, 1), ("HashMap" | "BTreeMap", k) if matches!(a, Type::Infer(_)) => *a = of(item, k), ("Vec" | "VecDeque" | "HashSet" | "BTreeSet", 0) if matches!(a, Type::Infer(_)) => *a = item.clone(), _ => {} }
    }
    w
}
/// `str::len(s)` is that of `std`, also where a trait of ours has a `len` for a `str`.
pub fn std_first(p: &Prog, f: u32, s: &[String]) -> bool {
    let [.., t, n] = s else { return false }; let f = &p.fns[f as usize];
    (crate::value::int(t) || matches!(t.as_str(), "str" | "f64" | "f32" | "bool" | "char" | "String" | "Vec" | "Option" | "Result")) && f.imp.as_ref().is_some_and(|i| i.1.is_some()) && f.self_ty.as_ref().is_some_and(|t| !p.has(t)) && inherent(n)
}
/// Methods that are there without any trait.
fn inherent(n: &str) -> bool { M::of(n) != M::Other && !matches!(n, "clone" | "to_owned" | "to_string" | "into" | "eq" | "ne" | "cmp" | "partial_cmp" | "max" | "min" | "clamp" | "borrow" | "borrow_mut" | "as_ref" | "as_mut" | "extend" | "into_iter" | "next" | "write_str" | "write_char" | "collect" | "count" | "sum" | "product" | "enumerate" | "zip" | "fold") }
/// What these give depends on who wants it.
fn wanted_for(name: &str) -> bool { matches!(name, "collect" | "parse" | "into" | "sum" | "product" | "unwrap_or_default") }
/// Something that the interpreter makes out of what it goes over, and all that is in there is known.
fn collects(t: &Type) -> bool { match ty_name(t).as_str() { "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "HashMap" | "BTreeMap" | "String" => true, "Option" | "Result" => generic(t, 0).is_some_and(collects), _ => false } }
/// `std::rc::Rc::new` of `std::rc::Rc::<T>::new`.
fn short_path(p: &str) -> String { let mut out = String::new(); let mut d = 0; for c in p.chars() { match c { '<' => { if d == 0 { while out.ends_with("::") { out.truncate(out.len() - 2); } } d += 1; } '>' => d -= 1, c if d == 0 => out.push(c), _ => {} } } out }
/// `T` is this in `p`, where `p` is an `a`.
fn bind(p: &Type, a: &Type, names: &mut Vec<(String, Option<Type>)>) {
    match (p, a) {
        (Type::Reference(p), Type::Reference(a)) => bind(&p.elem, &a.elem, names), (Type::Paren(p), a) => bind(&p.elem, a, names), (p, Type::Paren(a)) => bind(p, &a.elem, names),
        (Type::Slice(p), a) => if let Some(e) = match behind(a) { Type::Slice(a) => Some(&*a.elem), Type::Array(a) => Some(&*a.elem), t @ Type::Path(_) if ty_name(t) == "Vec" => generic(t, 0), _ => None } { bind(&p.elem, e, names) },
        (Type::Array(p), Type::Array(a)) => bind(&p.elem, &a.elem, names),
        (Type::Tuple(p), Type::Tuple(a)) => for (p, a) in p.elems.iter().zip(&a.elems) { bind(p, a, names); },
        (Type::Path(t), a) => {
            if let Some(i) = t.path.get_ident() { if let Some(n) = names.iter_mut().find(|n| *i == n.0) { if n.1.is_none() && !matches!(a, Type::Infer(_)) && !loose(a) { n.1 = Some(a.clone()); } return; } }
            if let Type::Path(_) = a { if ty_name(p) == ty_name(a) { let mut k = 0; while let (Some(p), Some(a)) = (generic(p, k), generic(a, k)) { bind(p, a, names); k += 1; } } }
        }
        _ => {}
    }
}
/// The type `t`, where a `T` is what we know of it.
fn given_for(t: &Type, names: &[(String, Option<Type>)], full: &dyn Fn(&Type) -> Type) -> Type {
    let (mut there, mut back) = (HashMap::new(), HashMap::new());
    for (k, (n, g)) in names.iter().enumerate() { let Some(g) = g else { continue }; let id = quote::format_ident!("GIVEN{k}__"); there.insert(n.clone(), id.to_token_stream()); back.insert(id.to_string(), g.to_token_stream()); }
    crate::prog::subst(&full(&crate::prog::subst(t, &there)), &back)
}
/// What comes out when we go over it. Of something that is only lent, that is a reference into it.
fn gone_over(t: &Type) -> Option<Type> {
    let b = behind(t); let of = |i: usize| generic(b, i).cloned();
    Some(match b {
        Type::Slice(s) => through(t, &s.elem), Type::Array(s) => through(t, &s.elem),
        // `Filter`, `Chain` and the like may as well be names of ours.
        Type::Path(p) if p.path.segments[0].ident != "std" && matches!(ty_name(t).as_str(), "CharIndices" | "Bytes" | "Chunks" | "ChunksExact" | "Windows" | "RChunks" | "ChunksMut" | "ChunksExactMut" | "Keys" | "Values" | "ValuesMut" | "Drain" | "Rev" | "Skip" | "Take" | "StepBy" | "Peekable" | "Fuse" | "Chain" | "Filter" | "SkipWhile" | "TakeWhile" | "Cycle" | "Inspect" | "Cloned" | "Copied" | "Enumerate" | "Zip") => return None,
        Type::Path(p) if p.qself.is_none() => match ty_name(t).as_str() {
            "Iter" | "IterMut" | "IntoIter" if of(1).is_some() => { let (k, v) = (of(0)?, of(1)?); match ty_name(t).as_str() { "Iter" => parse_quote!((&#k, &#v)), "IterMut" => parse_quote!((&#k, &mut #v)), _ => parse_quote!((#k, #v)) } }
            "Iter" => { let e = of(0)?; parse_quote!(&#e) } "IterMut" => { let e = of(0)?; parse_quote!(&mut #e) }
            "Vec" | "HashSet" | "BTreeSet" | "VecDeque" | "Option" => of(0).map_or(parse_quote!(_), |e| through(t, &e)),
            "Iterator" | "Range" | "RangeInclusive" | "IntoIter" => of(0).unwrap_or(parse_quote!(_)),
            "HashMap" | "BTreeMap" => { let (k, v) = (of(0)?, of(1)?); match through(t, &v) { Type::Reference(r) => parse_quote!((&#k, #r)), _ => parse_quote!((#k, #v)) } }
            "Chars" => parse_quote!(char), "Lines" | "SplitWhitespace" => parse_quote!(&str), "CharIndices" => parse_quote!((usize, char)), "Bytes" => parse_quote!(u8),
            "Chunks" | "ChunksExact" | "Windows" | "RChunks" => { let e = of(0)?; parse_quote!(&[#e]) } "ChunksMut" | "ChunksExactMut" => { let e = of(0)?; parse_quote!(&mut [#e]) }
            "Keys" => { let k = of(0)?; parse_quote!(&#k) } "Values" => { let v = of(1)?; parse_quote!(&#v) } "ValuesMut" => { let v = of(1)?; parse_quote!(&mut #v) } "Drain" if of(1).is_none() => of(0)?,
            // What goes through another one.
            "Rev" | "Skip" | "Take" | "StepBy" | "Peekable" | "Fuse" | "Chain" | "Filter" | "SkipWhile" | "TakeWhile" | "Cycle" | "Inspect" => gone_over(&of(0)?)?, "Cloned" | "Copied" => behind(&gone_over(&of(0)?)?).clone(),
            "Enumerate" => { let e = gone_over(&of(0)?)?; parse_quote!((usize, #e)) } "Zip" => { let (a, z) = (gone_over(&of(0)?)?, gone_over(&of(1)?)?); parse_quote!((#a, #z)) }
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
/// `Option<&mut T>` from an `Option<T>`: what is in there is still where it was, and no value of its own.
fn points_in(t: &Type, change: bool) -> Option<Type> {
    let (b, n) = (behind(t), ty_name(t)); let to = |t: &Type| -> Type { if change { parse_quote!(&mut #t) } else { parse_quote!(&#t) } };
    let a = to(generic(b, 0)?); Some(if n == "Option" { parse_quote!(Option<#a>) } else { let z = to(generic(b, 1)?); parse_quote!(Result<#a, #z>) })
}
/// What methods of the standard library give that need nobody to say so.
fn std_gives(t: &Type, name: &str) -> Option<Type> {
    // `std::slice::Iter<T>` goes over `&T`.
    if let Type::Path(p) = behind(t) { let n = ty_name(t); if p.path.segments.len() > 2 && p.path.segments[0].ident == "std" && matches!(p.path.segments[1].ident.to_string().as_str(), "slice" | "iter" | "vec" | "str" | "collections") && n != "Vec" && !matches!(n.as_str(), "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "VecDeque" | "Entry" | "BinaryHeap" | "LinkedList") { if let Some(i) = gone_over(&behind(t).clone()) { return std_gives(&parse_quote!(Iterator<#i>), name); } } }
    let (n, b) = (ty_name(t), behind(t));
    let (a, z) = (generic(b, 0).cloned(), generic(b, 1).cloned());
    let elem = match b { Type::Slice(s) => Some((*s.elem).clone()), Type::Array(s) => Some((*s.elem).clone()), _ => a.clone() };
    Some(match name {
        "is_some" | "is_none" | "is_ok" | "is_err" | "is_empty" | "contains" | "contains_key" | "starts_with" | "ends_with" | "is_some_and" | "is_none_or" | "is_ok_and" | "is_err_and" | "any" | "all" | "is_alphabetic" | "is_numeric" | "is_alphanumeric" | "is_whitespace" | "is_uppercase" | "is_lowercase" | "is_ascii_digit" | "eq" | "ne" | "exists" => parse_quote!(bool),
        "len" | "count" => parse_quote!(usize),
        "to_string" => parse_quote!(String), "to_ascii_lowercase" | "to_ascii_uppercase" if n == "char" || n == "u8" => b.clone(), "to_lowercase" | "to_uppercase" if n == "char" => parse_quote!(Iterator<char>),
        "to_lowercase" | "to_uppercase" | "repeat" | "replace" | "replacen" | "to_ascii_lowercase" | "to_ascii_uppercase" if n == "str" || n == "String" => parse_quote!(String),
        "replace" | "take" | "insert" if n == "Option" => { let a = a?; if name == "insert" { parse_quote!(&mut #a) } else { parse_quote!(Option<#a>) } }
        // What is at a key, or a new one there.
        "entry" => { let (a, z) = (a?, z?); parse_quote!(Entry<#a, #z>) } "and_modify" if n == "Entry" => b.clone(), "or_insert" | "or_insert_with" if n == "Entry" => { let z = z?; parse_quote!(&mut #z) }
        "get_or_insert" | "get_or_insert_with" if n == "Option" => { let a = a?; parse_quote!(&mut #a) }
        "insert" | "remove" if matches!(n.as_str(), "HashMap" | "BTreeMap") => { let z = z?; parse_quote!(Option<#z>) } "insert" | "remove" if matches!(n.as_str(), "HashSet" | "BTreeSet") => parse_quote!(bool),
        "insert" if matches!(n.as_str(), "Vec" | "VecDeque" | "String") => parse_quote!(()), "remove" | "swap_remove" if n == "Vec" => a?, "remove" if n == "VecDeque" => { let a = a?; parse_quote!(Option<#a>) } "remove" if n == "String" => parse_quote!(char), "pop" if n == "String" => parse_quote!(Option<char>), "drain" if n == "String" => parse_quote!(Iterator<char>),
        "swap" | "append" | "extend_from_slice" | "resize" | "resize_with" | "fill" | "fill_with" | "sort_unstable" | "sort_unstable_by" | "sort_unstable_by_key" | "push_back" | "push_front" | "make_ascii_uppercase" | "make_ascii_lowercase" if n != "Cell" && n != "RefCell" => parse_quote!(()),
        "front" | "back" => { let a = a?; parse_quote!(Option<&#a>) } "front_mut" | "back_mut" => { let a = a?; parse_quote!(Option<&mut #a>) }
        "windows" | "chunks" => { let e = elem?; parse_quote!(Iterator<&[#e]>) } "as_slice" => { let e = elem?; parse_quote!(&[#e]) }
        "into_keys" => { let a = a?; parse_quote!(Iterator<#a>) } "into_values" => { let z = z?; parse_quote!(Iterator<#z>) }
        "union" | "intersection" | "difference" => { let a = a?; parse_quote!(Iterator<&#a>) }
        "matches" if n == "str" || n == "String" => parse_quote!(Iterator<&str>), "match_indices" => parse_quote!(Iterator<(usize, &str)>),
        "cmp" | "total_cmp" => parse_quote!(std::cmp::Ordering), "partial_cmp" => parse_quote!(Option<std::cmp::Ordering>), "then" | "then_with" if n == "Ordering" => b.clone(),
        "count_ones" | "leading_zeros" | "trailing_zeros" => parse_quote!(u32), "to_digit" => parse_quote!(Option<u32>), "len_utf8" => parse_quote!(usize),
        "checked_add" | "checked_sub" | "checked_mul" | "checked_div" => parse_quote!(Option<#b>),
        "wrapping_mul" | "wrapping_neg" | "saturating_mul" | "rem_euclid" | "div_euclid" | "signum" | "rotate_left" | "rotate_right" | "sqrt" | "powi" | "powf" | "floor" | "ceil" | "round" | "trunc" | "fract" | "sin" | "cos" | "tan" | "atan2" | "exp" | "ln" | "log10" | "log2" | "to_radians" | "hypot" | "mul_add" if crate::value::int(&n) || matches!(n.as_str(), "f64" | "f32" | "Int__" | "Float__") => b.clone(),
        "abs_diff" if n.starts_with('u') => b.clone(), "abs_diff" if n.starts_with('i') => parse_str(&format!("u{}", &n[1..])).ok()?,
        "is_digit" | "is_ascii_alphabetic" | "is_ascii_alphanumeric" | "is_ascii_whitespace" | "is_ascii_uppercase" | "is_ascii_lowercase" | "is_ascii_punctuation" | "is_power_of_two" | "is_nan" | "is_finite" | "is_subset" | "eq_ignore_ascii_case" | "is_eq" | "is_lt" | "is_gt" | "is_le" | "is_ge" => parse_quote!(bool),
        "cycle" | "xor" => b.clone(), "nth_back" => { let a = a?; parse_quote!(Option<#a>) } "rposition" => parse_quote!(Option<usize>), "peek" => { let a = a?; parse_quote!(Option<&#a>) } "next_if" => { let a = a?; parse_quote!(Option<#a>) }
        "max_by" | "min_by" | "max_by_key" | "min_by_key" | "reduce" => { let a = a?; parse_quote!(Option<#a>) }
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
