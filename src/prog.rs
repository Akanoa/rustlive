//! The program held in memory: functions, types, constants. `load` merges a
//! re-parsed file into it and reports which functions really changed.
use crate::lower::Code;
use crate::value::V;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use syn::*;

pub struct Variant { pub name: String, pub fields: Vec<String>, pub ftypes: Vec<Type>, pub tuple: bool }
pub struct Ty {
    pub name: String,
    /// Module-qualified name: several modules may define a `FormData`.
    pub key: String,
    pub variants: Vec<Variant>,
    pub is_enum: bool,
    pub copy: bool,
    pub default_var: usize,
    pub traits: Vec<String>,
    /// What is derived, as bits: see `ways`.
    pub derived: u8,
    /// From another crate that can be edited. Its functions are not in this program.
    pub kin: bool,
    pub src: Option<Item>,
    /// What `as i32` gives for each variant, if we can tell.
    pub discs: Option<Vec<i64>>,
    pub module: String,
    pub file: Rc<std::path::PathBuf>,
}
pub struct FnE {
    /// For a default method: its trait, and the type parameters of that.
    pub of_trait: Option<Rc<(String, Generics)>>,
    pub key: String,
    pub sig: Signature,
    pub body: Rc<Block>,
    pub self_ty: Option<String>,
    pub module: String,
    /// Where names in its body are looked up: a function can have items of its own.
    pub scope: String,
    pub is_test: bool,
    /// Where it comes from: `impl Trait for Type`, and the types that are defined there.
    pub imp: Option<Rc<(Type, Option<Path>, Generics, Vec<(String, Type)>)>>,
    pub file: Rc<std::path::PathBuf>,
    /// The compiled version, used until this function is edited.
    pub native: std::cell::Cell<Option<crate::eval::Native>>,
    pub live: std::cell::Cell<bool>,
    /// Edited, and too much for the interpreter: `native` is the new version, compiled.
    pub over: std::cell::Cell<bool>,
    /// As it was when the compiled version was built.
    pub built: Option<(Signature, Rc<Block>)>,
    pub code: RefCell<Option<Rc<Code>>>,
}
pub struct Global { /** With its module. */ pub key: String, /** A `static` that can change, or that only compiled code can make: there is one of it, in the app. */ pub fixed: bool, built: Expr, pub expr: Expr, pub ty: Type, pub module: String, pub self_ty: Option<String>, pub val: RefCell<Option<V>>, /** How it is made, and how many places that needs. */ pub code: RefCell<Option<Rc<(crate::lower::N, usize)>>> }
impl Global {
    /// Nobody can tell whether there is one of it or a new one for each use.
    pub fn same(&self) -> bool { never_changes(&self.ty) || matches!(&self.ty, Type::Reference(r) if r.mutability.is_none()) }
    /// It has a `Cell` or the like in it, so somebody who only looks can change it.
    pub fn inner(&self) -> bool { let e = &self.expr; idents(quote::quote!(#e)).iter().any(|i| ["Cell", "Atomic", "Mutex", "RwLock", "Once"].iter().any(|n| i.contains(n))) }
    pub fn forget(&self) { *self.val.borrow_mut() = None; *self.code.borrow_mut() = None; }
}

/// Numbers and text, and lists of them.
fn never_changes(t: &Type) -> bool { match t { Type::Reference(r) => r.mutability.is_none() && never_changes(&r.elem), Type::Array(a) => never_changes(&a.elem), Type::Slice(a) => never_changes(&a.elem), Type::Tuple(t) => t.elems.iter().all(never_changes), Type::Paren(p) => never_changes(&p.elem), Type::Path(p) => p.path.get_ident().map_or(false, |i| crate::value::int(&i.to_string()) || matches!(i.to_string().as_str(), "str" | "bool" | "char" | "f32" | "f64")), _ => false } }
/// A `static` that holds something the program changes: a counter, a list behind a lock. A second
/// one, in a function that was compiled alone, would start from the beginning again. What is only
/// made once, like a `Regex`, may be made twice.
pub fn has_state(ty: &Type) -> bool { idents(quote::quote!(#ty)).iter().any(|i| !matches!(i.as_str(), "static" | "std" | "core" | "alloc" | "sync" | "cell" | "collections" | "string" | "vec" | "path" | "once_cell" | "regex" | "OnceLock" | "LazyLock" | "OnceCell" | "Lazy" | "Regex" | "RegexSet" | "String" | "str" | "Vec" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "Option" | "Box" | "PathBuf" | "Path" | "bool" | "char" | "f32" | "f64") && !crate::value::int(i)) }
/// Has it a `static` like that, somewhere inside?
pub fn keeps_state(b: &Block) -> bool {
    struct S(bool);
    impl<'a> visit::Visit<'a> for S {
        fn visit_item_static(&mut self, i: &'a ItemStatic) { self.0 |= !matches!(i.mutability, StaticMutability::None) || has_state(&i.ty); }
        fn visit_macro(&mut self, m: &'a Macro) { self.0 |= idents(quote::quote!(#m)).iter().any(|i| matches!(i.as_str(), "thread_local" | "lazy_static")) || m.tokens.to_string().contains("static "); }
    }
    let mut s = S(false); visit::Visit::visit_block(&mut s, b); s.0
}
/// All names in it, but not those of lifetimes.
pub fn idents(t: proc_macro2::TokenStream) -> Vec<String> {
    fn go(t: proc_macro2::TokenStream, out: &mut Vec<String>) { let mut tick = false; for t in t { let was = tick; tick = matches!(&t, proc_macro2::TokenTree::Punct(p) if p.as_char() == '\''); match t { proc_macro2::TokenTree::Ident(i) if !was => out.push(i.to_string()), proc_macro2::TokenTree::Group(g) => go(g.stream(), out), _ => {} } } }
    let mut out = vec![]; go(t, &mut out); out
}
pub fn is_generic(f: &FnE) -> bool {
    let of = |g: &Generics| g.params.iter().any(|p| !matches!(p, GenericParam::Lifetime(_)));
    f.of_trait.is_some() || of(&f.sig.generics) || f.imp.as_ref().map_or(false, |i| of(&i.2)) || f.sig.inputs.iter().any(|a| match a { FnArg::Typed(t) => match &*t.ty { Type::ImplTrait(_) => true, Type::Reference(r) => matches!(&*r.elem, Type::ImplTrait(_)), _ => false }, _ => false })
}
/// `T` of the function and of its `impl`.
/// Could `a`, as it is in the source, be `b`, as rustc writes it? What is in `open` can be anything.
pub fn alike(a: &Type, b: &Type, open: &[String]) -> bool {
    match (a, b) {
        (Type::Paren(a), b) => alike(&a.elem, b, open), (Type::Group(a), b) => alike(&a.elem, b, open), (a, Type::Paren(b)) => alike(a, &b.elem, open),
        (Type::Path(p), _) if p.path.get_ident().map_or(false, |i| open.iter().any(|o| i == o.as_str())) => true,
        (Type::Reference(a), Type::Reference(b)) => a.mutability.is_some() == b.mutability.is_some() && alike(&a.elem, &b.elem, open),
        (Type::Slice(a), Type::Slice(b)) => alike(&a.elem, &b.elem, open), (Type::Array(a), Type::Array(b)) => alike(&a.elem, &b.elem, open),
        (Type::Tuple(a), Type::Tuple(b)) => a.elems.len() == b.elems.len() && a.elems.iter().zip(&b.elems).all(|(a, b)| alike(a, b, open)),
        (Type::Path(x), Type::Path(y)) => {
            if x.qself.is_some() || y.qself.is_some() { return true; }
            let (x, y) = (x.path.segments.last().unwrap(), y.path.segments.last().unwrap());
            let args = |s: &PathSegment| -> Vec<Type> { match &s.arguments { PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] } };
            // Rust leaves out what is the default, like the hasher of a map.
            x.ident == "Self" || x.ident == y.ident && args(x).iter().zip(&args(y)).all(|(a, b)| alike(a, b, open))
        }
        (Type::Path(_), _) | (_, Type::Path(_)) | (Type::Reference(_), _) | (_, Type::Reference(_)) => false,
        (Type::Tuple(_) | Type::Array(_) | Type::Slice(_) | Type::Ptr(_) | Type::BareFn(_), Type::Tuple(_) | Type::Array(_) | Type::Slice(_) | Type::Ptr(_) | Type::BareFn(_)) => std::mem::discriminant(a) == std::mem::discriminant(b),
        _ => true,
    }
}
/// Traits like `Add<Rhs = Self>`.
fn by_itself(t: &str) -> bool { let t = t.strip_suffix("Assign").unwrap_or(t); matches!(t, "Add" | "Sub" | "Mul" | "Div" | "Rem" | "BitAnd" | "BitOr" | "BitXor" | "Shl" | "Shr" | "PartialEq" | "PartialOrd") }
pub fn type_params(f: &FnE) -> Vec<String> {
    let of = |g: &Generics| g.params.iter().filter_map(|p| match p { GenericParam::Type(t) => Some(t.ident.to_string()), GenericParam::Const(c) => Some(c.ident.to_string()), _ => None }).collect::<Vec<_>>();
    // In the order in which `local_fn` has them.
    let mut l: Vec<String> = f.imp.iter().flat_map(|i| of(&i.2)).chain(of(&f.sig.generics)).collect();
    // A default method does not know what `Self` is.
    if let Some(t) = &f.of_trait { l = ["Self".to_string()].into_iter().chain(of(&t.1)).chain(l).collect(); }
    l
}
/// The traits that its type parameters have to have, by their last names.
pub fn bounds(f: &FnE) -> Vec<(String, Vec<String>)> {
    let names = |b: &punctuated::Punctuated<TypeParamBound, Token![+]>| b.iter().filter_map(|b| if let TypeParamBound::Trait(t) = b { t.path.segments.last().map(|s| s.ident.to_string()) } else { None }).collect::<Vec<_>>();
    let mut out: Vec<(String, Vec<String>)> = vec![];
    for g in f.imp.iter().map(|i| &i.2).chain([&f.sig.generics]) {
        out.extend(g.type_params().map(|t| (t.ident.to_string(), names(&t.bounds))));
        for w in g.where_clause.iter().flat_map(|w| &w.predicates) { if let WherePredicate::Type(w) = w { if let Type::Path(p) = &w.bounded_ty { if let Some(i) = p.path.get_ident() { out.push((i.to_string(), names(&w.bounds))); } } } }
    }
    out.extend(impl_params(f).into_iter().map(|(t, n)| (n, names(&t.bounds)))); out
}
/// Those that may have no size.
pub fn no_size(f: &FnE) -> Vec<String> {
    let maybe = |b: &punctuated::Punctuated<TypeParamBound, Token![+]>| b.iter().any(|b| matches!(b, TypeParamBound::Trait(t) if matches!(t.modifier, TraitBoundModifier::Maybe(_))));
    let mut out = vec![];
    for g in f.imp.iter().map(|i| &i.2).chain(f.of_trait.iter().map(|t| &t.1)).chain([&f.sig.generics]) {
        out.extend(g.type_params().filter(|t| maybe(&t.bounds)).map(|t| t.ident.to_string()));
        for w in g.where_clause.iter().flat_map(|w| &w.predicates) { if let WherePredicate::Type(w) = w { if let Type::Path(p) = &w.bounded_ty { if let Some(i) = p.path.get_ident().filter(|_| maybe(&w.bounds)) { out.push(i.to_string()); } } } }
    }
    out.extend(impl_params(f).into_iter().filter(|(t, _)| maybe(&t.bounds)).map(|(_, n)| n)); out
}
/// Is there a `T: ?Sized` in it?
pub fn unsized_params(f: &FnE) -> bool {
    let maybe = |b: &TypeParamBound| matches!(b, TypeParamBound::Trait(t) if matches!(t.modifier, TraitBoundModifier::Maybe(_)));
    let any = |g: &Generics| g.type_params().any(|t| t.bounds.iter().any(maybe)) || g.where_clause.iter().flat_map(|w| &w.predicates).any(|p| matches!(p, WherePredicate::Type(t) if t.bounds.iter().any(maybe)));
    any(&f.sig.generics) || f.imp.as_ref().map_or(false, |i| any(&i.2))
}
/// `out: &mut impl Write` is a type parameter without a name: the text of each, and a name for it.
/// Two with the same text cannot be told apart.
pub fn impl_params(f: &FnE) -> Vec<(TypeImplTrait, String)> {
    struct S(Vec<TypeImplTrait>);
    impl<'a> visit::Visit<'a> for S { fn visit_type_impl_trait(&mut self, t: &'a TypeImplTrait) { self.0.push(t.clone()); } }
    let mut s = S(vec![]); for a in &f.sig.inputs { if let FnArg::Typed(a) = a { visit::Visit::visit_type(&mut s, &a.ty); } }
    let text = |t: &TypeImplTrait| quote::quote!(#t).to_string();
    let l = s.0; l.iter().enumerate().filter(|(i, t)| l.iter().enumerate().all(|(k, o)| k == *i || text(o) != text(t))).map(|(i, t)| (t.clone(), format!("Impl{i}"))).collect()
}
/// `Json(user): Json<User>` takes its parameter apart right away. This puts it together
/// again, if nothing got lost: `State(_)` cannot be undone.
pub fn whole_again(p: &Pat) -> Option<proc_macro2::TokenStream> {
    let all = |l: &syn::punctuated::Punctuated<Pat, Token![,]>| l.iter().map(whole_again).collect::<Option<Vec<_>>>();
    Some(match p {
        Pat::Ident(i) if i.by_ref.is_none() && i.subpat.is_none() => { let i = &i.ident; quote::quote!(#i) }
        Pat::Paren(p) => whole_again(&p.pat)?,
        Pat::Path(p) => quote::quote!(#p),
        Pat::Tuple(t) => { let l = all(&t.elems)?; quote::quote!((#(#l,)*)) }
        Pat::TupleStruct(t) => { let (l, p) = (all(&t.elems)?, &t.path); quote::quote!(#p(#(#l),*)) }
        Pat::Struct(t) if t.rest.is_none() => { let p = &t.path; let l = t.fields.iter().map(|f| { let (m, v) = (&f.member, whole_again(&f.pat)?); Some(quote::quote!(#m: #v)) }).collect::<Option<Vec<_>>>()?; quote::quote!(#p { #(#l),* }) }
        _ => return None,
    })
}
/// Tells versions of a function apart. `more`: of what comes along with it.
pub fn finger(sig: &Signature, body: &Block, more: u64) -> u64 { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); (quote::quote!(#sig #body).to_string(), more).hash(&mut h); h.finish() }
/// The items of a module inside of this file, `a::b` or nothing for the file's own.
pub fn items_of(text: &str, inner: &str) -> Option<Vec<Item>> {
    let mut l = syn::parse_file(text).ok()?.items;
    for m in inner.split("::").filter(|m| !m.is_empty()) { l = l.into_iter().find_map(|i| match i { Item::Mod(x) if x.ident == m => x.content.map(|c| c.1), _ => None })?; }
    Some(l)
}
/// What was added to this module since the build. The app does not have it, so a
/// function that is compiled again takes it along. And a number for this version of it.
pub fn added(built: &str, now: &str, inner: &str) -> (Vec<Item>, u64) {
    let title = |i: &Item| match i { Item::Fn(x) => Some(format!("fn {}", x.sig.ident)), Item::Struct(x) => Some(format!("type {}", x.ident)), Item::Enum(x) => Some(format!("type {}", x.ident)), Item::Type(x) => Some(format!("type {}", x.ident)), Item::Trait(x) => Some(format!("type {}", x.ident)), Item::Const(x) => Some(format!("const {}", x.ident)), Item::Static(x) => Some(format!("const {}", x.ident)), Item::Macro(x) => x.ident.as_ref().map(|i| format!("macro {i}")), _ => None };
    let known: std::collections::HashSet<String> = items_of(built, inner).unwrap_or_default().iter().filter_map(title).collect();
    let items = items_of(now, inner).unwrap_or_default();
    let new: std::collections::HashSet<String> = items.iter().filter_map(title).filter(|t| !known.contains(t)).collect();
    let l: Vec<Item> = items.into_iter().filter(|i| match i { Item::Impl(x) => new.contains(&format!("type {}", ty_name(&x.self_ty))), i => title(i).map_or(false, |t| new.contains(&t)) }).collect();
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for i in &l { quote::quote!(#i).to_string().hash(&mut h); }
    let n = if l.is_empty() { 0 } else { h.finish() };
    (l, n)
}
/// A type without its comments, which are attributes too.
fn bare(i: &Item) -> Item {
    let mut i = i.clone();
    let quiet = |a: &mut Vec<Attribute>| a.retain(|a| !a.path().is_ident("doc"));
    match &mut i {
        Item::Struct(x) => { quiet(&mut x.attrs); for f in &mut x.fields { quiet(&mut f.attrs); } }
        Item::Enum(x) => { quiet(&mut x.attrs); for v in &mut x.variants { quiet(&mut v.attrs); for f in &mut v.fields { quiet(&mut f.attrs); } } }
        Item::Type(x) => quiet(&mut x.attrs),
        _ => {}
    }
    i
}
/// The types in a file, by name.
pub fn shapes(text: &str) -> Option<HashMap<String, Item>> {
    fn go(m: &str, l: Vec<Item>, out: &mut HashMap<String, Item>) {
        for i in l {
            let n = match &i { Item::Struct(x) => x.ident.to_string(), Item::Enum(x) => x.ident.to_string(), Item::Type(x) => x.ident.to_string(), Item::Mod(x) => { if let Some((_, l)) = &x.content { go(&format!("{m}{}::", x.ident), l.clone(), out); } continue; } _ => continue };
            // Two of a name are for different systems.
            let mut n = format!("{m}{n}"); while out.contains_key(&n) { n += "'"; }
            out.insert(n, bare(&i));
        }
    }
    let mut out = HashMap::new();
    go("", parse_file(crate::without_tests(text)).ok()?.items, &mut out);
    Some(out)
}
/// What the programs of other crates have to know about this one: its types and what
/// they are called. Much shorter than the source.
pub fn outline(src: &std::path::Path, cfgs: &crate::cfgs::Cfgs) -> String {
    fn go(m: &str, l: Vec<Item>, out: &mut String) {
        use quote::ToTokens;
        let quiet = |a: &mut Vec<Attribute>| a.retain(|a| a.path().is_ident("derive") || a.path().is_ident("default"));
        let (mut s, mut more) = (String::new(), vec![]);
        for mut i in l {
            match &mut i {
                Item::Struct(x) => { quiet(&mut x.attrs); for f in &mut x.fields { quiet(&mut f.attrs); } }
                Item::Enum(x) => { quiet(&mut x.attrs); for v in &mut x.variants { quiet(&mut v.attrs); for f in &mut v.fields { quiet(&mut f.attrs); } } }
                Item::Type(x) => quiet(&mut x.attrs),
                Item::Use(x) => quiet(&mut x.attrs),
                Item::Impl(x) if x.trait_.is_some() => { quiet(&mut x.attrs); x.items.clear(); }
                Item::Mod(x) if x.content.is_some() => { if !test_mod(&x.attrs) { more.push((if m == "lib" { x.ident.to_string() } else { format!("{m}::{}", x.ident) }, x.content.take().unwrap().1)); } continue; }
                _ => continue,
            }
            s += &i.to_token_stream().to_string(); s.push('\n');
        }
        out.push_str(&format!("//@ {m}\n{s}"));
        for (m, l) in more { go(&m, l, out); }
    }
    let (mut l, mut out) = (vec![], String::new());
    crate::files(src, &mut l);
    for f in l {
        let m = crate::module(src, &f);
        if m == "main" || m.starts_with("bin::") { continue; }
        if let Ok(mut x) = parse_file(crate::without_tests(&std::fs::read_to_string(&f).unwrap_or_default())) { cfgs.prune(&mut x, false); go(&m, x.items, &mut out); }
    }
    out
}
#[derive(Default)]
pub struct Prog {
    pub cfgs: crate::cfgs::Cfgs,
    /// What is known about a function, until something changes.
    pub learnt: RefCell<HashMap<(String, usize), Rc<crate::sure::Known>>>,
    pub types: Vec<Ty>,
    /// Some type here has a `DerefMut` of its own.
    pub guards: bool,
    pub tnames: HashMap<String, u32>,
    pub fns: Vec<FnE>,
    pub fnames: HashMap<String, u32>,
    pub fsimple: HashMap<String, Vec<u32>>,
    pub tsimple: HashMap<String, Vec<u32>>,
    pub tryfroms: HashMap<String, Vec<(String, u32)>>,
    /// Paths compiled code provides, e.g. `HttpResponse::Ok`.
    pub provided: std::collections::HashSet<String>,
    pub file: Rc<std::path::PathBuf>,
    of_trait: Option<Rc<(String, Generics)>>,
    /// Where the traits are, by name: there can be several with the same one.
    trait_mods: HashMap<String, Vec<String>>,
    /// What else a type has to be to have a trait of ours.
    supers: HashMap<String, Vec<String>>,
    /// Which traits have a method of this name.
    pub trait_fns: HashMap<String, Vec<String>>,
    /// The traits that a type has: the module of the `impl`, and how the trait is written there.
    impls: HashMap<u32, Vec<(String, String)>>,
    imp: Option<Rc<(Type, Option<Path>, Generics, Vec<(String, Type)>)>>,
    /// See `had_here`.
    here: std::cell::RefCell<HashMap<String, bool>>,
    /// Types whose definition changed since the build.
    pub stale: Vec<String>,
    /// The types that compiled code knows, as they were when it was built.
    pub known: HashMap<String, Item>,
    /// What rustc said about the crate when it was built.
    pub book: Option<Rc<crate::sure::Book>>,
    pub dirs: HashMap<String, std::path::PathBuf>,
    pub froms: HashMap<String, Vec<(String, u32)>>,
    pub globals: Vec<Global>,
    pub gnames: HashMap<String, u32>,
    gsimple: HashMap<String, Vec<u32>>,
    pub aliases: HashMap<String, Type>,
    /// `use` declarations: module, then local name to full path.
    pub uses: HashMap<String, HashMap<String, String>>,
    /// `use Kind::*`: module to paths.
    pub globs: HashMap<String, Vec<String>>,
    /// Modules that this build leaves out, like `#[cfg(windows)] mod windows;`.
    pub dead: std::collections::HashSet<String>,
    /// Real modules, as opposed to function bodies.
    pub mods: std::collections::HashSet<String>,
    /// Which names of others were written out, see `spell_out`.
    spelled: RefCell<HashMap<String, bool>>,
    fars: RefCell<HashMap<Vec<String>, Option<String>>>,
    from_as: HashMap<String, String>,
    /// Methods defined by several `impl`s of a type, say for different traits.
    pub multi: HashMap<String, u32>,
    pub alias_items: HashMap<String, ItemType>,
    /// The same by full name: another module may use that name for something else.
    alias_keys: HashMap<String, (String, ItemType)>,
    /// Modules that only exist in test builds.
    pub test_mods: std::collections::HashSet<String>,
    pub changed: Vec<String>,
    pub relower: bool,
    /// By type, as bits.
    pub ways: Vec<u8>,
    /// Modules of other crates that can be edited: `mdbook_core::config`.
    kin: std::collections::HashSet<String>,
    /// The types in them. Generated code does not know which types of a crate it uses are
    /// special, so everything it has a name for is called what it would be without this.
    kin_names: HashMap<String, u32>,
    /// What this crate's `impl`s for such a type are called: `render::Config`.
    kin_impls: HashMap<u32, Vec<String>>,
}

pub fn ty_name(t: &Type) -> String {
    match t {
        Type::Path(p) => p.path.segments.last().unwrap().ident.to_string(),
        Type::Reference(r) => ty_name(&r.elem),
        Type::Paren(p) => ty_name(&p.elem),
        Type::Group(p) => ty_name(&p.elem),
        Type::Slice(_) | Type::Array(_) => "Vec".into(),
        Type::Tuple(_) => "()".into(),
        Type::TraitObject(_) | Type::ImplTrait(_) => "dyn".into(),
        _ => "?".into(),
    }
}
fn path_of(t: &Type) -> Vec<String> { if let Type::Path(p) = t { p.path.segments.iter().map(|s| s.ident.to_string()).collect() } else { vec![ty_name(t)] } }
/// Type parameters replaced by what they stand for.
pub fn subst(t: &Type, with: &HashMap<String, proc_macro2::TokenStream>) -> Type { if with.is_empty() { t.clone() } else { syn::parse2(renamed(quote::ToTokens::to_token_stream(t), with)).unwrap_or_else(|_| t.clone()) } }
pub fn renamed(t: proc_macro2::TokenStream, with: &HashMap<String, proc_macro2::TokenStream>) -> proc_macro2::TokenStream {
    use proc_macro2::{TokenStream, TokenTree};
    fn put(t: TokenStream, with: &HashMap<String, TokenStream>) -> TokenStream {
        let (mut out, mut l) = (TokenStream::new(), t.into_iter().peekable());
        // `'a`, and the `Item` of `T::Item` and of `Iterator<Item = T>`, may be called the same as a type parameter.
        let (mut tick, mut dots) = (false, 0);
        while let Some(t) = l.next() {
            let named = !tick && dots < 2 && !matches!(l.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '=');
            let c = if let TokenTree::Punct(p) = &t { p.as_char() } else { ' ' };
            tick = c == '\''; dots = if c == ':' { dots + 1 } else { 0 };
            match t {
                TokenTree::Ident(i) if named && with.contains_key(&i.to_string()) => out.extend(with[&i.to_string()].clone()),
                TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), put(g.stream(), with)); n.set_span(g.span()); out.extend([TokenTree::Group(n)]) }
                t => out.extend([t]),
            }
        }
        out
    }
    put(t, with)
}
/// What is in a `thread_local! { static N: Cell<u8> = const { Cell::new(1) }; }`: each of them is a `LocalKey`, and there is one of it.
fn of_threads(m: &Macro) -> Vec<(Ident, Type, Expr)> {
    m.parse_body_with(|i: syn::parse::ParseStream| { let mut l = vec![];
        while !i.is_empty() {
            i.call(Attribute::parse_outer)?; i.parse::<Visibility>()?; i.parse::<Token![static]>()?; let n: Ident = i.parse()?; i.parse::<Token![:]>()?; let t: Type = i.parse()?; i.parse::<Token![=]>()?; let e: Expr = i.parse()?; i.parse::<Option<Token![;]>>()?;
            l.push((n, parse_quote!(::std::thread::LocalKey<#t>), e));
        }
        Ok(l) }).unwrap_or_default()
}
fn title_of(i: &Item) -> Option<String> { Some(match i { Item::Fn(x) => x.sig.ident.to_string(), Item::Const(x) => x.ident.to_string(), Item::Static(x) => x.ident.to_string(), Item::Struct(x) => x.ident.to_string(), Item::Enum(x) => x.ident.to_string(), _ => return None }) }
pub fn generic(t: &Type, i: usize) -> Option<&Type> {
    match t {
        Type::Path(p) => match &p.path.segments.last()?.arguments {
            PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t) } else { None }).nth(i),
            _ => None,
        },
        Type::Reference(r) => generic(&r.elem, i),
        Type::Slice(s) if i == 0 => Some(&s.elem),
        Type::Array(s) if i == 0 => Some(&s.elem),
        _ => None,
    }
}
pub fn derives(attrs: &[Attribute], what: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident("derive") && {
        let mut hit = false;
        let _ = a.parse_nested_meta(|m| { let n: Vec<String> = m.path.segments.iter().map(|s| s.ident.to_string()).collect(); if n.last().map_or(false, |l| l == what) || n.join("::") == what { hit = true; } Ok(()) });
        hit
    })
}
/// What a type does in its own way: comparing, ordering, printing, cloning, going away.
/// The interpreter does what a `derive` would, unless told.
pub const EQ: u8 = 1; pub const ORD: u8 = 2; pub const DEBUG: u8 = 4; pub const CLONE: u8 = 8; pub const DROP: u8 = 16;
/// It has no order, or one that we do not see.
pub const NO_ORD: u8 = 32;
/// `#[derive(Ord)]`, whatever its `partial_cmp` is.
pub const FULL_ORD: u8 = 64;
fn derived(a: &[Attribute]) -> u8 { [("PartialEq", EQ), ("PartialOrd", ORD), ("Debug", DEBUG), ("Clone", CLONE), ("Ord", FULL_ORD)].iter().filter(|x| derives(a, x.0)).map(|x| x.1).sum() }
fn has_attr(attrs: &[Attribute], what: &str) -> bool { attrs.iter().any(|a| a.path().is_ident(what)) }

fn imports(t: &UseTree, at: String, out: &mut HashMap<String, String>) {
    let join = |i: &Ident| if at.is_empty() { i.to_string() } else { format!("{at}::{i}") };
    match t {
        UseTree::Path(p) => imports(&p.tree, join(&p.ident), out),
        UseTree::Name(n) if n.ident == "self" => { if let Some(l) = at.rsplit("::").next() { out.insert(l.into(), at.clone()); } }
        UseTree::Name(n) => { out.insert(n.ident.to_string(), join(&n.ident)); }
        UseTree::Rename(r) => { out.insert(r.rename.to_string(), join(&r.ident)); }
        UseTree::Group(g) => g.items.iter().for_each(|t| imports(t, at.clone(), out)),
        UseTree::Glob(_) => {}
    }
}
/// The same path, seen from inside of a function, which is one level deeper to us.
fn from_within(t: &mut UseTree) {
    match t {
        UseTree::Path(p) if p.ident == "self" => p.ident = Ident::new("super", p.ident.span()),
        UseTree::Path(p) if p.ident == "super" => { let inner = UseTree::Path(p.clone()); *p.tree = inner; }
        UseTree::Group(g) => g.items.iter_mut().for_each(from_within), _ => {}
    }
}
/// `use std::collections::HashMap as Map` gives something that everybody knows another name. Here
/// it gets back its own, at the same place in the source.
fn spell_out(f: &mut File, theirs: &dyn Fn(&[String]) -> bool) {
    use proc_macro2::{Span, TokenStream, TokenTree};
    use syn::visit_mut::{self, VisitMut};
    type Names = HashMap<String, Vec<String>>;
    fn from(u: &ItemUse, out: &mut Names, theirs: &dyn Fn(&[String]) -> bool) {
        let mut l = HashMap::new(); imports(&u.tree, String::new(), &mut l);
        for (n, p) in l { let mut p: Vec<String> = p.split("::").map(String::from).collect(); let std = matches!(p[0].as_str(), "std" | "core" | "alloc"); if n == "_" || p.last() == Some(&n) || p.len() < if std { 3 } else { 2 } || !std && !theirs(&p) || !p.last().unwrap().starts_with(|c: char| c.is_uppercase()) { continue; } if std { p[0] = "std".into(); } out.insert(n, p); }
    }
    struct S<'a>(Vec<Names>, &'a dyn Fn(&[String]) -> bool);
    impl S<'_> {
        fn of(&self, i: &Ident) -> Option<Vec<Ident>> { let l = self.0.last()?; if l.is_empty() { return None; } Some(l.get(&i.to_string())?.iter().map(|x| Ident::new(x, i.span())).collect()) }
        fn tokens(&self, t: TokenStream) -> TokenStream {
            let (mut out, mut free) = (TokenStream::new(), true);
            for t in t {
                let next = !matches!(&t, TokenTree::Punct(p) if matches!(p.as_char(), ':' | '.' | '\'' | '$'));
                match t { TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), self.tokens(g.stream())); n.set_span(g.span()); out.extend([TokenTree::Group(n)]); } TokenTree::Ident(i) => match self.of(&i).filter(|_| free) { Some(l) => for x in l { let s: Span = i.span(); out.extend(quote::quote_spanned!(s=> :: #x)); }, None => out.extend([TokenTree::Ident(i)]) }, t => out.extend([t]) }
                free = next;
            }
            out
        }
    }
    impl VisitMut for S<'_> {
        fn visit_item_mod_mut(&mut self, m: &mut ItemMod) { let mut n = Names::new(); if let Some((_, l)) = &m.content { for i in l { if let Item::Use(u) = i { from(u, &mut n, self.1); } } } self.0.push(n); visit_mut::visit_item_mod_mut(self, m); self.0.pop(); }
        fn visit_block_mut(&mut self, b: &mut Block) { let mut n = self.0.last().unwrap().clone(); let was = n.len(); for s in &b.stmts { if let Stmt::Item(Item::Use(u)) = s { from(u, &mut n, self.1); } } let new = n.len() != was; if new { self.0.push(n); } visit_mut::visit_block_mut(self, b); if new { self.0.pop(); } }
        fn visit_path_mut(&mut self, p: &mut Path) {
            visit_mut::visit_path_mut(self, p);
            if p.leading_colon.is_some() { return; }
            let Some(l) = self.of(&p.segments[0].ident) else { return };
            let s = p.segments[0].ident.span(); let mut n = syn::punctuated::Punctuated::new();
            for x in l { n.push(PathSegment { ident: x, arguments: PathArguments::None }); }
            let mut old = std::mem::take(&mut p.segments).into_iter(); n.last_mut().unwrap().arguments = old.next().unwrap().arguments; n.extend(old);
            p.leading_colon = Some(Token![::](s)); p.segments = n;
        }
        fn visit_macro_mut(&mut self, m: &mut Macro) { visit_mut::visit_macro_mut(self, m); if self.0.last().map_or(false, |l| !l.is_empty()) { m.tokens = self.tokens(std::mem::take(&mut m.tokens)); } }
    }
    let mut n = Names::new(); for i in &f.items { if let Item::Use(u) = i { from(u, &mut n, theirs); } }
    S(vec![n], theirs).visit_file_mut(f);
}
fn globs(t: &UseTree, at: String, out: &mut Vec<String>) {
    match t {
        UseTree::Path(p) => globs(&p.tree, if at.is_empty() { p.ident.to_string() } else { format!("{at}::{}", p.ident) }, out),
        UseTree::Group(g) => g.items.iter().for_each(|t| globs(t, at.clone(), out)),
        UseTree::Glob(_) => if !out.contains(&at) { out.push(at) },
        _ => {}
    }
}
fn test_mod(a: &[Attribute]) -> bool { a.iter().any(|a| a.path().is_ident("cfg") && a.meta.require_list().map_or(false, |l| l.tokens.to_string() == "test")) }
fn discs(e: &ItemEnum) -> Option<Vec<i64>> {
    let mut next = 0;
    e.variants.iter().map(|v| {
        if let Some((_, x)) = &v.discriminant {
            next = match x {
                Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) => i.base10_parse::<i64>().ok()?,
                Expr::Unary(ExprUnary { op: UnOp::Neg(_), expr, .. }) => if let Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) = &**expr { -i.base10_parse::<i64>().ok()? } else { return None },
                _ => return None,
            };
        }
        next += 1;
        Some(next - 1)
    }).collect()
}
/// A type's shape in words, without lifetimes and paths: `Arena<PathBuf>`.
pub fn norm(t: &Type) -> String {
    match t {
        Type::Path(p) => { let l = p.path.segments.last().unwrap(); let a: Vec<String> = match &l.arguments { PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(norm(t)) } else { None }).collect(), _ => vec![] }; if a.is_empty() { l.ident.to_string() } else { format!("{}<{}>", l.ident, a.join(",")) } }
        Type::Reference(r) => norm(&r.elem), Type::Paren(p) => norm(&p.elem), Type::Group(p) => norm(&p.elem),
        Type::TraitObject(o) => format!("dyn {}", o.bounds.iter().filter_map(|b| if let TypeParamBound::Trait(t) = b { Some(t.path.segments.last()?.ident.to_string()) } else { None }).collect::<Vec<_>>().join("+")),
        Type::Slice(s) => format!("[{}]", norm(&s.elem)), // `[u8; 4]` is not `[u8; 8]`.
        Type::Array(s) => { let n = quote::quote!(#s).to_string(); let n = n.rsplit(';').next().unwrap().trim_end_matches(']').trim().to_string(); if n.starts_with(|c: char| c.is_ascii_digit()) { format!("[{};{}]", norm(&s.elem), n.trim_end_matches("usize").trim_end_matches('_')) } else { format!("[{}]", norm(&s.elem)) } }
        Type::Tuple(l) => format!("({})", l.elems.iter().map(norm).collect::<Vec<_>>().join(",")),
        t => ty_name(t),
    }
}
/// Tells a `Box<dyn Error>` from a `Box<dyn Error + Send + Sync>`, however they are written.
pub fn box_key(t: &Type) -> String {
    let mut t = t.clone();
    struct S; impl syn::visit_mut::VisitMut for S { fn visit_type_trait_object_mut(&mut self, t: &mut syn::TypeTraitObject) { let mut l: Vec<TypeParamBound> = t.bounds.iter().filter(|b| matches!(b, TypeParamBound::Trait(_))).cloned().collect(); l.sort_by_key(|b| if let TypeParamBound::Trait(b) = b { let n = b.path.segments.last().unwrap().ident.to_string(); (matches!(n.as_str(), "Send" | "Sync" | "Unpin"), n) } else { Default::default() }); t.bounds = l.into_iter().collect(); } }
    syn::visit_mut::VisitMut::visit_type_mut(&mut S, &mut t); norm(&t)
}
/// What `#[derive(thiserror::Error)]` would generate: `Display`, and `From` for `#[from]`.
fn thiserror(e: &ItemEnum) -> Vec<Item> {
    let me = &e.ident;
    let mut arms: Vec<Arm> = vec![];
    let mut out: Vec<Item> = vec![];
    let mut causes: Vec<Arm> = vec![];
    for v in &e.variants {
        let vn = &v.ident;
        let names: Vec<Ident> = v.fields.iter().enumerate().map(|(i, f)| f.ident.clone().unwrap_or_else(|| quote::format_ident!("_{}", i))).collect();
        let pat: Pat = match &v.fields { Fields::Unit => parse_quote!(#me::#vn), Fields::Named(_) => parse_quote!(#me::#vn { #(#names),* }), Fields::Unnamed(_) => { let p = names.iter().map(|n| -> Pat { parse_quote!(#n) }); parse_quote!(#me::#vn(#(#p),*)) } };
        let Some(a) = v.attrs.iter().find(|a| a.path().is_ident("error")) else { continue };
        let fmt = match a.parse_args::<LitStr>() { Ok(l) => { let mut s = l.value(); for i in 0..names.len() { s = s.replace(&format!("{{{i}"), &format!("{{_{i}")); } s } Err(_) => format!("{{{}}}", names[0]) };
        arms.push(parse_quote!(#pat => write!(f, #fmt),));
        let cause = v.fields.iter().position(|f| f.ident.as_ref().map_or(false, |i| i == "source") || f.attrs.iter().any(|a| a.path().is_ident("from") || a.path().is_ident("source")));
        if a.parse_args::<LitStr>().is_err() { let n = &names[0]; causes.push(parse_quote!(#pat => #n.source(),)); } else if let Some(i) = cause { let n = &names[i]; causes.push(parse_quote!(#pat => Some(#n),)); }
        if let Some(f) = v.fields.iter().find(|f| f.attrs.iter().any(|a| a.path().is_ident("from"))) {
            let t = &f.ty;
            out.push(parse_quote!(impl From<#t> for #me { fn from(e: #t) -> Self { #me::#vn(e) } }));
        }
    }
    out.push(parse_quote!(impl StdError for #me { fn source(&self) -> Option<&dyn StdError> { match self { #(#causes)* _ => None } } }));
    out.push(parse_quote!(impl Display for #me { fn fmt(&self, f: &mut Formatter) -> Result { match self { #(#arms)* } } }));
    out
}

impl Prog {
    pub fn new() -> Prog {
        let mut p = Prog::default();
        let v = |n: &str, k: usize| Variant { name: n.into(), fields: (0..k).map(|i| i.to_string()).collect(), ftypes: vec![], tuple: true };
        for (n, vs, copy) in [
            ("()", vec![v("", 0)], true),
            ("Option", vec![v("None", 0), v("Some", 1)], true),
            ("Result", vec![v("Ok", 1), v("Err", 1)], false),
            ("Ordering", vec![v("Less", 0), v("Equal", 0), v("Greater", 0)], true),
            ("Entry", vec![v("Entry", 2)], false),
            ("Error", vec![v("Error", 3)], false),

        ] {
            p.tnames.insert(n.into(), p.types.len() as u32);
            p.tsimple.insert(n.into(), vec![p.types.len() as u32]);
            p.types.push(Ty { name: n.into(), key: n.into(), variants: vs, is_enum: true, copy, default_var: 0, traits: vec![], derived: 0, kin: false, src: None, discs: None, module: String::new(), file: Rc::default() });
        }
        p
    }

    /// Finds the types, and the modules that are not part of this build. Before the first `load`.
    pub fn scan(&mut self, module: &str, file: &mut File) {
        fn gone(p: &mut Prog, module: &str, l: &[Item]) {
            let name = |m: &ItemMod| if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) };
            let (off, on): (Vec<&ItemMod>, Vec<&ItemMod>) = l.iter().filter_map(|i| if let Item::Mod(m) = i { Some(m) } else { None }).partition(|m| p.cfgs.off(&m.attrs));
            for m in &off { if !on.iter().any(|o| o.ident == m.ident) { p.dead.insert(name(m)); } }
            // `#[cfg(not(feature = "std"))] #[path = "core.rs"] mod imp;`: modules are called like their files here.
            let file = |m: &ItemMod| crate::given_path(&m.attrs).and_then(|f| f.strip_suffix(".rs").filter(|f| !f.contains(['/', '.'])).map(|f| if matches!(module, "lib" | "main") { f.to_string() } else { format!("{module}::{f}") }));
            for f in off.iter().filter_map(|m| file(m)) { if !on.iter().any(|m| file(m).as_ref() == Some(&f)) { p.dead.insert(f); } }
            for m in on { if let Some((_, l)) = &m.content { gone(p, &name(m), l); } }
        }
        gone(self, module, &file.items); self.cfgs.prune(file, true);
        fn go(p: &mut Prog, module: &str, l: &[Item]) { for i in l { if let Item::Mod(m) = i { let n = if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) }; if let Some((_, l)) = &m.content { if !p.is_dead(&n) { p.mods.insert(n.clone()); } go(p, &n, l); } } else if let Item::Use(u) = i { if !p.is_dead(module) { p.import(module, u); } } else if let Item::Struct(ItemStruct { ident, .. }) | Item::Enum(ItemEnum { ident, .. }) = i { if !p.is_dead(module) { p.type_id(module, &ident.to_string()); } } else if let Item::Type(t) = i { p.alias(module, t); } } }
        if !self.is_dead(module) { self.mods.insert(module.into()); }
        go(self, module, &file.items);
    }
    fn import(&mut self, module: &str, u: &ItemUse) { globs(&u.tree, String::new(), self.globs.entry(module.into()).or_default()); let m = self.uses.entry(module.into()).or_default(); imports(&u.tree, String::new(), m); }
    pub fn is_dead(&self, module: &str) -> bool { self.dead.iter().any(|d| module == d || module.strip_prefix(d.as_str()).map_or(false, |r| r.starts_with("::"))) }
    fn spell_out(&self, module: &str, file: &mut File) {
        // `use serde_json::Value as Json`, if `serde_json` is another crate, and we have no `Value`.
        // Once and for all: when the file is read again, more is known, and nothing may have another name then.
        let theirs = |p: &[String]| *self.spelled.borrow_mut().entry(format!("{module} {}", p.join("::"))).or_insert_with(|| !matches!(p[0].as_str(), "crate" | "self" | "super") && !self.mods.iter().any(|m| m.rsplit("::").next() == Some(&p[0])) && !self.uses.get(module).map_or(false, |u| u.contains_key(&p[0])) && !self.tsimple.contains_key(p.last().unwrap()) && !self.trait_mods.contains_key(p.last().unwrap()));
        spell_out(file, &theirs);
    }
    pub fn load(&mut self, module: &str, mut file: File) { if self.is_dead(module) { return; } self.cfgs.prune(&mut file, true); self.spell_out(module, &mut file); self.mods.insert(module.into()); for i in file.items { self.item(module, i); } }
    /// Where a name can come from: function `m`, the functions it is in, and their module. No further,
    /// what is in the module around that one needs a `use`.
    pub fn around<'a>(&self, m: &'a str) -> std::vec::IntoIter<&'a str> {
        let (mut l, mut at) = (vec![], Some(m));
        while let Some(m) = at { l.push(m); if self.mods.contains(m) { return l.into_iter(); } at = m.rfind("::").map(|i| &m[..i]); }
        // Nobody knows that module.
        if !self.kin.contains(m) { l.extend(["lib", "main"]); } l.into_iter()
    }

    fn item(&mut self, module: &str, i: Item) {
        match i {
            Item::Fn(f) => {
                let test = has_attr(&f.attrs, "test");
                let n = f.sig.ident.to_string();
                self.func(module, format!("{module}::{n}"), Some(n), f.sig, *f.block, None, test);
            }
            Item::Struct(ref s) => {
                let var = self.variant(s.ident.to_string(), &s.fields);
                self.ty(module, s.ident.to_string(), vec![var], false, derives(&s.attrs, "Copy"), 0, i.clone());
            }
            Item::Enum(ref e) => {
                let vs = e.variants.iter().map(|v| self.variant(v.ident.to_string(), &v.fields)).collect();
                let d = e.variants.iter().position(|v| has_attr(&v.attrs, "default")).unwrap_or(0);
                self.ty(module, e.ident.to_string(), vs, true, derives(&e.attrs, "Copy"), d, i.clone());
                if derives(&e.attrs, "thiserror::Error") { for i in thiserror(e) { self.item(module, i); } }
            }
            Item::Impl(im) => {
                let me = ty_name(&im.self_ty);
                let blanket = im.generics.type_params().any(|t| t.ident == me.as_str());
                // `impl From<X> for String`: a std type is not ours to qualify.
                let std = matches!(me.as_str(), "String" | "str" | "Vec" | "bool" | "char" | "f64" | "f32" | "HashMap" | "BTreeMap" | "HashSet" | "dyn" | "?" | "()") || crate::value::int(&me);
                // `impl From<X> for ansi_term::Color` is not about our own `Color`.
                let far = self.far(&im.self_ty);
                let id = if let Some(f) = far { self.type_id(module, &f) } else if let Some(i) = self.own_at(module, &im.self_ty) { i } else { self.resolve_own(module, &me).unwrap_or_else(|| self.type_id(if std { "" } else { module }, &me)) };
                let kin = self.kin_of(module, &im.self_ty);
                let me = self.types[id as usize].key.clone();
                if let Some(k) = kin { let l = self.kin_impls.entry(k).or_default(); if !l.contains(&me) { l.push(me.clone()); } }
                let tr = im.trait_.as_ref().map(|t| t.1.segments.last().unwrap().clone());
                let trn = tr.as_ref().map(|t| t.ident.to_string());
                if let Some(t) = &trn {
                    if !self.types[id as usize].traits.contains(t) { self.types[id as usize].traits.push(t.clone()); }
                    let path = im.trait_.as_ref().unwrap().1.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
                    let l = self.impls.entry(id).or_default(); let x = (module.to_string(), path); if !l.contains(&x) { l.push(x); }
                }
                self.imp = Some(Rc::new(((*im.self_ty).clone(), im.trait_.as_ref().map(|t| t.1.clone()), im.generics.clone(), im.items.iter().filter_map(|i| if let ImplItem::Type(t) = i { Some((t.ident.to_string(), t.ty.clone())) } else { None }).collect())));
                for it in im.items {
                    match it {
                        ImplItem::Fn(f) => {
                            let n = f.sig.ident.to_string();
                            match trn.as_deref() {
                                Some(k @ ("From" | "TryFrom")) => {
                                    let from: Type = tr.as_ref().map(|t| generic(&parse_quote!(#t), 0).unwrap().clone()).unwrap();
                                    let kin = self.kin_of(module, &from).map(|i| self.types[i as usize].key.clone());
                                    // As with `far`: the function that was built has this name.
                                    let at = format!("{module} {}", quote::quote!(#from)); let had = self.from_as.get(&at).cloned();
                                    let from = had.or_else(|| self.far(&from)).unwrap_or_else(|| { if let Some(i) = self.own_at(module, &from) { return self.types[i as usize].key.clone(); } let n = ty_name(&from); self.resolve_own(module, &n).map_or(n, |i| self.types[i as usize].key.clone()) });
                                    self.from_as.insert(at, from.clone());
                                    if k == "TryFrom" {
                                        let id = self.func(module, format!("{me}::try_from"), None, f.sig, f.block, Some(me.clone()), false);
                                        let l = self.tryfroms.entry(from).or_default();
                                        if !l.iter().any(|x| x.0 == me) { l.push((me.clone(), id)); }
                                        if let Some(k) = kin { let l = self.tryfroms.entry(k).or_default(); if !l.iter().any(|x| x.0 == me) { l.push((me.clone(), id)); } }
                                        continue;
                                    }
                                    let id = self.func(module, format!("{me}::from@{from}"), None, f.sig, f.block, Some(me.clone()), false);
                                    let l = self.froms.entry(me.clone()).or_default();
                                    if !l.iter().any(|x| x.0 == from) { l.push((from, id)); }
                                    if let Some(k) = kin { if !l.iter().any(|x| x.0 == k) { l.push((k, id)); } }
                                }
                                Some(t @ ("Display" | "Debug")) => { self.func(module, format!("{me}::fmt@{t}"), None, f.sig, f.block, Some(me.clone()), false); }
                                _ => { self.func(module, format!("{me}::{n}"), None, f.sig, f.block, Some(me.clone()), false); }
                            }
                        }
                        // `impl<R: Read> Read for &mut R { const N: usize = R::N; }` does not say what any `R::N` is.
                        ImplItem::Const(_) if blanket => {}
                        ImplItem::Const(c) => self.global(module, format!("{me}::{}", c.ident), c.expr, c.ty, Some(me.clone()), false),
                        _ => {}
                    }
                }
                self.imp = None;
            }
            Item::Trait(t) => {
                let of = Some(Rc::new((t.ident.to_string(), t.generics.clone())));
                self.supers.insert(format!("{module}::{}", t.ident), t.supertraits.iter().filter_map(|b| if let TypeParamBound::Trait(b) = b { b.path.segments.last().map(|s| s.ident.to_string()) } else { None }).collect());
                let l = self.trait_mods.entry(t.ident.to_string()).or_default(); if !l.iter().any(|m| m == module) { l.push(module.into()); }
                for it in t.items {
                    if let TraitItem::Fn(f) = &it { let l = self.trait_fns.entry(f.sig.ident.to_string()).or_default(); let k = format!("{module}::{}", t.ident); if !l.contains(&k) { l.push(k); } }
                    if let TraitItem::Fn(TraitItemFn { sig, default: Some(b), .. }) = it {
                        self.of_trait = of.clone();
                        self.func(module, format!("{module}::{}::{}", t.ident, sig.ident), None, sig, b, None, false);
                        self.of_trait = None;
                    }
                }
            }
            Item::Const(c) => self.global(module, format!("{module}::{}", c.ident), *c.expr, *c.ty, None, false),
            Item::Macro(m) if m.mac.path.segments.last().is_some_and(|s| s.ident == "thread_local") => for (name, ty, expr) in of_threads(&m.mac) { self.global(module, format!("{module}::{name}"), expr, ty, None, true); },
            Item::Static(c) => { let fixed = !matches!(c.mutability, StaticMutability::None) || !never_changes(&c.ty); self.global(module, format!("{module}::{}", c.ident), *c.expr, *c.ty, None, fixed) }
            Item::Type(t) => self.alias(module, &t),
            Item::Use(u) => self.import(module, &u),
            Item::Mod(m) => { if m.attrs.iter().any(|a| a.path().is_ident("cfg") && a.meta.require_list().map_or(false, |l| l.tokens.to_string() == "test")) { self.test_mods.insert(if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) }); } if let Some((_, items)) = m.content { let n = if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) }; self.mods.insert(n.clone()); for i in items { self.item(&n, i); } } }
            _ => {}
        }
    }

    fn variant(&self, name: String, f: &Fields) -> Variant {
        Variant {
            name,
            fields: f.iter().enumerate().map(|(i, f)| f.ident.as_ref().map_or(i.to_string(), |i| i.to_string())).collect(),
            ftypes: f.iter().map(|f| f.ty.clone()).collect(),
            tuple: !matches!(f, Fields::Named(_)),
        }
    }
    /// Is it certain that whatever has this trait has a size?
    pub fn sized(&self, tr: &str) -> bool { self.supers.get(tr).map_or(false, |l| l.iter().any(|s| matches!(s.as_str(), "Sized" | "Clone" | "Copy" | "Default") || { let k = format!("{}::{s}", tr.rsplit_once("::").map_or("", |t| t.0)); k != tr && self.sized(&k) })) }
    pub fn is_test(&self, module: &str) -> bool { module.split("::").any(|m| m == "tests") || self.test_mods.iter().any(|t| module == t || module.strip_prefix(t.as_str()).map_or(false, |r| r.starts_with("::"))) }
    /// `dotenvy::Error` is not about our own `Error`.
    fn far(&self, t: &Type) -> Option<String> {
        let t = if let Type::Reference(r) = t { &*r.elem } else { t };
        let Type::Path(p) = t else { return None };
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        if s.len() < 2 || matches!(s[0].as_str(), "crate" | "self" | "super") || self.mods.iter().any(|m| m.split("::").next() == Some(&s[0])) { return None; }
        if let Some(x) = self.fars.borrow().get(&s) { return x.clone(); }
        let x = self.far_as(&s); self.fars.borrow_mut().insert(s, x.clone()); x
    }
    /// Only matters if we have one of that name, and what it is called stays as it was the first time.
    fn far_as(&self, s: &[String]) -> Option<String> {
        self.tsimple.get(s.last().unwrap()).filter(|l| l.iter().any(|i| self.mods.is_empty() || !self.types[*i as usize].key.contains('.') && self.types[*i as usize].key.contains("::"))).map(|_| s.join("."))
    }
    pub fn type_id(&mut self, module: &str, name: &str) -> u32 {
        let key = if module.is_empty() { name.to_string() } else { format!("{module}::{name}") };
        if let Some(i) = self.tnames.get(&key) { return *i; }
        let id = self.types.len() as u32;
        self.tnames.insert(key.clone(), id);
        self.tsimple.entry(name.into()).or_default().push(id);
        self.types.push(Ty { name: name.into(), key, variants: vec![], is_enum: false, copy: false, default_var: 0, traits: vec![], derived: 0, kin: false, src: None, discs: None, module: String::new(), file: Rc::default() });
        id
    }
    fn alias(&mut self, module: &str, t: &ItemType) {
        let n = t.ident.to_string();
        self.alias_keys.insert(format!("{module}::{n}"), (module.into(), t.clone()));
        self.aliases.insert(n.clone(), (*t.ty).clone());
        self.alias_items.insert(n, t.clone());
    }
    /// The types of another crate, from its `outline`. Only found by path: `Config` alone
    /// never means one of these.
    pub fn kin(&mut self, name: &str, text: &str) {
        let mods: std::collections::HashSet<&str> = text.lines().filter_map(|l| l.strip_prefix("//@ ")).collect();
        let full = |m: &str| if m == "lib" { name.to_string() } else { format!("{name}::{m}") };
        self.kin.extend(mods.iter().map(|m| full(m)));
        for part in text.split("//@ ").skip(1) {
            let (m, items) = part.split_once('\n').unwrap_or((part, ""));
            let Ok(f) = parse_file(items) else { continue };
            let at = full(m);
            // As written there: `crate::x`, `super::x`, or `x` for a module next to it.
            let path = |p: &str| -> String {
                let (mut here, mut p) = (m, p);
                let mut own = false;
                loop {
                    if let Some(r) = p.strip_prefix("crate::") { (here, p, own) = ("lib", r, true); }
                    else if let Some(r) = p.strip_prefix("self::") { (p, own) = (r, true); }
                    else if let Some(r) = p.strip_prefix("super::") { (here, p, own) = (here.rfind("::").map_or("lib", |i| &here[..i]), r, true); }
                    else { break }
                }
                let first = p.split("::").next().unwrap();
                let next = if here == "lib" { first.to_string() } else { format!("{here}::{first}") };
                if own || mods.contains(&*next) { format!("{}::{p}", full(here)) } else { p.to_string() }
            };
            for i in f.items {
                let (n, vs, copy, default_var, discs) = match &i {
                    Item::Struct(s) => (s.ident.to_string(), vec![self.variant(s.ident.to_string(), &s.fields)], derives(&s.attrs, "Copy"), 0, None),
                    Item::Enum(e) => (e.ident.to_string(), e.variants.iter().map(|v| self.variant(v.ident.to_string(), &v.fields)).collect(), derives(&e.attrs, "Copy"), e.variants.iter().position(|v| has_attr(&v.attrs, "default")).unwrap_or(0), discs(e)),
                    Item::Type(t) => { self.alias_keys.insert(format!("{at}::{}", t.ident), (at.clone(), t.clone())); continue; }
                    Item::Use(u) => {
                        let (mut l, mut g) = (HashMap::new(), vec![]);
                        imports(&u.tree, String::new(), &mut l); globs(&u.tree, String::new(), &mut g);
                        self.uses.entry(at.clone()).or_default().extend(l.into_iter().map(|(k, p)| (k, path(&p))));
                        self.globs.entry(at.clone()).or_default().extend(g.iter().map(|p| { let p = path(&format!("{p}::*")); p.trim_end_matches("::*").to_string() }));
                        continue;
                    }
                    _ => continue,
                };
                let key = format!("{at}::{n}");
                self.kin_names.insert(key.clone(), self.types.len() as u32);
                self.types.push(Ty { name: n, key, variants: vs, is_enum: matches!(i, Item::Enum(_)), copy, default_var, traits: vec![], derived: derived(match &i { Item::Struct(x) => &x.attrs, Item::Enum(x) => &x.attrs, _ => &[] }), kin: true, src: None, discs, module: at.clone(), file: Rc::default() });
            }
        }
        // Traits last, when all types are known.
        for part in text.split("//@ ").skip(1) {
            let (m, items) = part.split_once('\n').unwrap_or((part, ""));
            for i in parse_file(items).map(|f| f.items).unwrap_or_default() {
                let Item::Impl(x) = i else { continue };
                let (Some(t), Some(id)) = (x.trait_.as_ref().and_then(|t| t.1.segments.last()).map(|s| s.ident.to_string()), self.named(&full(m), &ty_name(&x.self_ty)).and_then(|x| x.ok())) else { continue };
                if self.types[id as usize].kin && !self.types[id as usize].traits.contains(&t) { self.types[id as usize].traits.push(t); }
            }
        }
    }
    /// What a name means that a `use` brought here. `more`: the first of a path. With `use anyhow::anyhow`,
    /// which is a macro, `anyhow::Error` still starts at the crate.
    pub fn used(&self, m: &str, name: &str, more: bool) -> Option<&String> { self.uses.get(m)?.get(name).filter(|u| !(more && !self.mods.contains(name) && u.split_once("::").map_or(false, |x| x.0 == name && x.1 == name))) }
    /// What the name of something outside is by way of a `use super::*`.
    pub fn by_glob(&self, module: &str, name: &str, deep: u32) -> Option<String> {
        if deep > 4 { return None; }
        self.globs.get(module)?.iter().find_map(|g| {
            let mut at = module.to_string();
            for s in g.split("::") { match s { "crate" => at.clear(), "self" => {} "super" => at = at.rsplit_once("::").map_or(String::new(), |x| x.0.into()), s => { at = if at.is_empty() { s.into() } else { format!("{at}::{s}") }; if !self.mods.contains(&at) { return None; } } } }
            let l: Vec<&str> = self.around(&at).collect(); l.into_iter().find_map(|m| self.used(m, name, false).cloned().or_else(|| if m == module { None } else { self.by_glob(m, name, deep + 1) }))
        })
    }
    /// Does any type have a trait of ours with this method, other than for any `T`? If not, the ones that do are in other crates.
    pub fn had_here(&self, method: &str) -> bool { if let Some(b) = self.here.borrow().get(method) { return *b; } let b = self.is_had(method); self.here.borrow_mut().insert(method.into(), b); b }
    fn is_had(&self, method: &str) -> bool {
        let last = |s: &str| s.rsplit("::").next().unwrap().to_string(); let Some(l) = self.trait_fns.get(method) else { return false }; let l: Vec<String> = l.iter().map(|t| last(t)).collect();
        let open: std::collections::HashSet<String> = self.fns.iter().filter(|f| f.imp.is_some()).flat_map(type_params).collect();
        self.types.iter().any(|t| (t.src.is_some() || !open.contains(&last(&t.key))) && t.traits.iter().any(|x| l.contains(x)))
    }
    pub fn implements(&self, t: u32, name: &str) -> bool { let has = |t: &Ty| t.traits.iter().any(|t| t == name); self.types.get(t as usize).map_or(false, has) || self.kin_impls.get(&t).map_or(false, |l| l.iter().any(|k| self.tnames.get(k).map_or(false, |i| has(&self.types[*i as usize])))) }
    /// Does the type do this in its own way?
    pub fn way(&self, t: u32, what: u8) -> bool { self.ways.get(t as usize).map_or(false, |w| w & what != 0) }
    /// The type at this path, if it is one of another crate that can be edited.
    /// Follows `pub use`.
    pub fn kin_at(&self, module: &str, path: &[String]) -> Option<u32> { self.kin_names.get(&self.kin_path(module, path)?).copied() }
    /// The alias, and the module it is in.
    pub fn kin_alias(&self, module: &str, path: &[String]) -> Option<&(String, ItemType)> { self.alias_keys.get(&self.kin_path(module, path)?).filter(|a| self.kin.contains(&a.0)) }
    fn kin_path(&self, module: &str, path: &[String]) -> Option<String> {
        if self.kin.is_empty() || path.is_empty() { return None; }
        let p = path.join("::");
        for m in self.around(module) {
            if self.tnames.contains_key(&format!("{m}::{p}")) && !self.kin.contains(m) { let i = self.tnames[&format!("{m}::{p}")]; if self.types[i as usize].src.is_some() { return None; } }
            if self.kin.contains(m) { if let Some(k) = self.real(&format!("{m}::{p}")) { return Some(k); } }
            if let Some(u) = self.used(m, &path[0], path.len() > 1) { return self.real(&std::iter::once(u).chain(&path[1..]).cloned().collect::<Vec<_>>().join("::")); }
            if let Some(k) = self.globs.get(m).and_then(|g| g.iter().find_map(|g| self.real(&format!("{g}::{p}")))) { return Some(k); }
        }
        self.real(&p)
    }
    /// A type as written in a module of another crate, for use in this one.
    pub fn outward(&self, module: &str, t: &Type) -> Type {
        struct Q<'a>(&'a Prog, &'a str);
        impl visit_mut::VisitMut for Q<'_> {
            fn visit_type_path_mut(&mut self, t: &mut TypePath) {
                visit_mut::visit_type_path_mut(self, t);
                if t.qself.is_some() || t.path.leading_colon.is_some() { return; }
                let s: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let used = self.0.used(self.1, &s[0], s.len() > 1);
                let full = if let Some(k) = self.0.kin_path(self.1, &s) { k } else if let Some(u) = used { std::iter::once(u).chain(&s[1..]).cloned().collect::<Vec<_>>().join("::") } else if s.len() > 1 { s.join("::") } else { return };
                if let Ok(mut p) = parse_str::<Path>(&format!("::{full}")) { p.segments.last_mut().unwrap().arguments = t.path.segments.last().unwrap().arguments.clone(); t.path = p; }
            }
        }
        let mut t = t.clone();
        visit_mut::VisitMut::visit_type_mut(&mut Q(self, module), &mut t);
        t
    }
    /// For the generator: knows other crates' types, and the names this one has for them.
    pub fn abroad(&self, kin: &[(String, String)]) -> Prog {
        let mut p = Prog { uses: self.uses.clone(), globs: self.globs.clone(), mods: self.mods.clone(), ..Prog::new() };
        for (n, t) in kin { p.kin(n, t); }
        p
    }
    fn kin_of(&self, module: &str, t: &Type) -> Option<u32> {
        let t = if let Type::Reference(r) = t { &*r.elem } else { t };
        if self.kin.is_empty() { return None; }
        let Type::Path(p) = t else { return None };
        self.kin_at(module, &p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>())
    }
    fn real(&self, path: &str) -> Option<String> { if self.kin.is_empty() { None } else { self.real_deep(path, 0) } }
    fn real_deep(&self, path: &str, depth: u32) -> Option<String> {
        if depth > 8 { return None; }
        if self.kin_names.contains_key(path) || self.alias_keys.get(path).map_or(false, |a| self.kin.contains(&a.0)) { return Some(path.into()); }
        // The longest part of it that is a module, and what is next.
        let (m, rest) = path.rmatch_indices("::").map(|(i, _)| (&path[..i], &path[i + 2..])).find(|x| self.kin.contains(x.0))?;
        let (next, after) = rest.split_once("::").map_or((rest, String::new()), |x| (x.0, format!("::{}", x.1)));
        if let Some(u) = self.uses.get(m).and_then(|u| u.get(next)) { return self.real_deep(&format!("{u}{after}"), depth + 1); }
        self.globs.get(m)?.iter().find_map(|g| self.real_deep(&format!("{g}::{rest}"), depth + 1))
    }
    /// A path with what `use` says in front: `fs::write` is `std::fs::write` in one module
    /// and `tools::fs::write` in another.
    pub fn spelled(&self, module: &str, s: &[String]) -> String {
        let p = match self.around(module).find_map(|m| self.used(m, &s[0], s.len() > 1)) { Some(u) => std::iter::once(u).chain(&s[1..]).cloned().collect::<Vec<_>>().join("::"), None => s.join("::") };
        // Without `std` it has another name for the same.
        match p.strip_prefix("alloc::").or_else(|| p.strip_prefix("core::")) { Some(r) => format!("std::{r}"), None => p }
    }
    /// What wrappers for something outside are found by: its name as written, the type or
    /// module in front included, and the whole path. The two are on lines of their own.
    pub fn outside(&self, module: &str, s: &[String]) -> String {
        let (name, full) = (s[s.len().saturating_sub(2)..].join("::"), self.spelled(module, s));
        if name == full { name } else { format!("{name}\n{full}") }
    }
    /// How far out from `module` the type `name` is found.
    pub fn distance(&self, module: &str, name: &str) -> Option<usize> { let l: Vec<&str> = self.around(module).collect(); (0..l.len()).find(|i| self.named_in(&l[*i..=*i], name).is_some()) }
    /// What `name` means in `module`: a type, or an alias and where it was defined.
    fn named(&self, module: &str, name: &str) -> Option<std::result::Result<u32, &(String, ItemType)>> {
        let l: Vec<&str> = self.around(module).collect();
        // A type that we only know because of an `impl` for it says less.
        if self.kin.is_empty() { return self.named_in(&l, name); }
        for m in &l {
            match self.named_in(&[m], name) { Some(Ok(i)) if self.types[i as usize].src.is_none() && !self.types[i as usize].kin => {} Some(x) => return Some(x), None => {} }
            if self.kin.contains(*m) { let k = format!("{m}::{name}"); if let Some(&i) = self.kin_names.get(&k) { return Some(Ok(i)); } if let Some(a) = self.alias_keys.get(&k) { return Some(Err(a)); } }
            let u = self.uses.get(*m).and_then(|u| u.get(name).cloned()).or_else(|| if self.kin.contains(*m) { Some(format!("{m}::{name}")) } else { None });
            if let Some(k) = u.and_then(|u| self.real(&u)) { if let Some(&i) = self.kin_names.get(&k) { return Some(Ok(i)); } if let Some(a) = self.alias_keys.get(&k) { return Some(Err(a)); } }
            if let Some(x) = self.globs.get(*m).and_then(|g| g.iter().find_map(|g| self.real(&format!("{g}::{name}")))) { if let Some(&i) = self.kin_names.get(&x) { return Some(Ok(i)); } if let Some(a) = self.alias_keys.get(&x) { return Some(Err(a)); } }
        }
        self.named_in(&l, name)
    }
    /// `super::super::shapes`, written in `module`, from `crate` on: up to where, and how many parts that was.
    pub fn from_top(&self, module: &str, s: &[String]) -> Option<(String, usize)> {
        let top = |m: &str| matches!(m, "lib" | "main");
        let mut home = module; while !top(home) && !self.mods.contains(home) { home = home.rfind("::").map(|i| &home[..i])?; }
        let mut k = 0;
        while k < s.len() { match s[k].as_str() { "self" if k == 0 => {} "super" => home = if top(home) { return None } else { home.rfind("::").map_or("lib", |i| &home[..i]) }, _ => break } k += 1; }
        Some((if top(home) { "crate".into() } else { format!("crate::{home}") }, k))
    }
    /// The full names that `path` can stand for, written in `module`.
    fn leads(&self, module: &str, path: &str) -> Vec<String> {
        let top = |m: &str| matches!(m, "lib" | "main");
        // The items of a function are not in a module of their own.
        let mut home = module; while !top(home) && !self.mods.contains(home) { match home.rfind("::") { Some(i) => home = &home[..i], None => break } }
        let parts: Vec<&str> = path.split("::").collect();
        let (mut at, mut k) = (Some(module), 0);
        while k < parts.len() {
            match parts[k] {
                "crate" => at = None,
                "super" => { let m = if k == 0 { home } else { at.unwrap_or("lib") }; at = if top(m) { None } else { m.rfind("::").map(|i| &m[..i]) } }
                "self" if k == 0 => at = Some(home),
                _ => break,
            }
            k += 1;
        }
        let rest = parts[k..].join("::");
        let mut out = vec![];
        if let Some(m) = at.filter(|m| !top(m)) { out.push(format!("{m}::{rest}")); if k > 0 { return out; } }
        out.extend([format!("lib::{rest}"), format!("main::{rest}"), rest]);
        out
    }
    /// What `path` is in `module`, also by way of a `pub use` over there.
    fn look<T>(&self, module: &str, path: &str, deep: u32, at: &dyn Fn(&str) -> Option<T>) -> Option<T> {
        for k in self.leads(module, path) {
            if let Some(x) = at(&k) { return Some(x); }
            let Some((m, n)) = k.rsplit_once("::").filter(|_| deep < 4) else { continue };
            if m == module && n == path { continue; }
            if let Some(u) = self.uses.get(m).and_then(|u| u.get(n)) { if let Some(x) = self.look(m, u, deep + 1, at) { return Some(x); } }
            if let Some(l) = self.globs.get(m) { if let Some(x) = l.iter().find_map(|g| self.look(m, &format!("{g}::{n}"), deep + 1, at)) { return Some(x); } }
        }
        None
    }
    /// What a `use` brings in under that name.
    pub fn imported<T>(&self, module: &str, name: &str, at: &dyn Fn(&str) -> Option<T>) -> Option<T> {
        self.around(module).find_map(|m| if let Some(u) = self.uses.get(m).and_then(|u| u.get(name)) { self.look(m, u, 0, at) } else { self.globs.get(m)?.iter().find_map(|g| self.look(m, &format!("{g}::{name}"), 0, at)) })
    }
    fn type_or_alias(&self, k: &str) -> Option<std::result::Result<u32, &(String, ItemType)>> {
        match (self.tnames.get(k), self.alias_keys.get(k)) { (Some(&i), None) => Some(Ok(i)), (Some(&i), Some(_)) if self.types[i as usize].src.is_some() => Some(Ok(i)), (_, Some(a)) => Some(Err(a)), _ => None }
    }
    /// Does a path that starts like this lead out of the crate?
    pub fn outer(&self, module: &str, first: &str) -> bool {
        if matches!(first, "crate" | "self" | "super" | "Self") { return false; }
        if matches!(first, "std" | "core" | "alloc") { return true; }
        if self.around(module).any(|m| self.mods.contains(&format!("{m}::{first}"))) || self.mods.contains(first) { return false; }
        self.around(module).find_map(|m| self.uses.get(m).and_then(|u| u.get(first))).map_or(false, |u| { let h = u.split("::").next().unwrap(); u.contains("::") && !matches!(h, "crate" | "self" | "super") && !self.mods.contains(h) && self.type_at(module, &[h.to_string()]).is_none() })
    }
    /// The same, also for the name of a crate that is just written there: `termcolor::ColorChoice`.
    pub fn other_crate(&self, module: &str, first: &str) -> bool {
        self.outer(module, first) || !matches!(first, "crate" | "self" | "super" | "Self") && !self.mods.contains(first) && self.type_at(module, &[first.to_string()]).is_none() && !self.around(module).any(|m| self.mods.contains(&format!("{m}::{first}")) || self.uses.get(m).map_or(false, |u| u.contains_key(first)))
    }
    /// The type at a path like `shapes::Item`, if it is one of ours.
    pub fn type_at(&self, module: &str, s: &[String]) -> Option<u32> { self.type_at_deep(module, s, 0) }
    fn type_at_deep(&self, module: &str, s: &[String], deep: u32) -> Option<u32> {
        if s.len() < 2 { return self.resolve_deep(module, s.first()?, deep); }
        let path = s.join("::");
        let at = |k: &str| self.type_or_alias(k);
        let first = s[0].as_str();
        let found = if matches!(first, "crate" | "self" | "super") { self.look(module, &path, 0, &at) } else {
            self.around(module).find_map(|m| {
                if let Some(x) = at(&format!("{m}::{path}")) { return Some(Some(x)); }
                if let Some(u) = self.used(m, first, true) { return Some(self.look(m, &format!("{u}::{}", s[1..].join("::")), 0, &at)); }
                self.globs.get(m)?.iter().find_map(|g| self.look(m, &format!("{g}::{path}"), 0, &at)).map(Some)
            }).unwrap_or_else(|| self.look(module, &path, 0, &at))
        };
        match found? { Ok(i) => Some(i), Err((m, a)) => if let (Type::Path(p), true) = (&*a.ty, deep < 8) { self.type_at_deep(m, &p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>(), deep + 1) } else { None } }
    }
    /// The same for a type, whatever is around it.
    pub fn type_of(&self, module: &str, t: &Type) -> Option<u32> {
        match t { Type::Path(p) if p.qself.is_none() => self.type_at(module, &p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>()), Type::Reference(r) => self.type_of(module, &r.elem), Type::Paren(p) => self.type_of(module, &p.elem), Type::Group(p) => self.type_of(module, &p.elem), _ => None }
    }
    /// With the full names of our types, so that it means the same anywhere.
    pub fn full_names(&self, module: &str, t: &Type) -> Type { self.full_named(module, t, false) }
    /// The same. `ours`: an `impl Area for Box<T>` somewhere is no reason to call every `Box` after the module of that.
    pub fn full_named(&self, module: &str, t: &Type, ours: bool) -> Type {
        struct F<'a>(&'a Prog, &'a str, bool);
        impl visit_mut::VisitMut for F<'_> {
            fn visit_type_path_mut(&mut self, t: &mut TypePath) {
                visit_mut::visit_type_path_mut(self, t);
                if t.qself.is_some() { return; }
                let s: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let Some(i) = self.0.type_at(self.1, &s).filter(|i| *i >= 6 && (!self.2 || self.0.types[*i as usize].src.is_some() || self.0.types[*i as usize].kin)) else { return };
                let Ok(mut p) = parse_str::<Path>(&self.0.types[i as usize].key) else { return };
                // An alias has parameters of its own.
                if *s.last().unwrap() != self.0.types[i as usize].name && !t.path.segments.last().unwrap().arguments.is_empty() { return; }
                p.segments.last_mut().unwrap().arguments = t.path.segments.last().unwrap().arguments.clone(); t.path = p;
            }
        }
        let mut t = t.clone(); visit_mut::VisitMut::visit_type_mut(&mut F(self, module, ours), &mut t); t
    }
    fn named_in(&self, levels: &[&str], name: &str) -> Option<std::result::Result<u32, &(String, ItemType)>> {
        let at = |k: &str| self.type_or_alias(k);
        for m in levels.iter().copied() {
            if let Some(x) = at(&format!("{m}::{name}")) { return Some(x); }
            // `use crate::error::Error`, maybe in the parent, for `use super::*`.
            if let Some(u) = self.uses.get(m).and_then(|u| u.get(name)) { if let Some(x) = self.look(m, u, 0, &at) { return Some(x); } continue; }
            if let Some(x) = self.globs.get(m).and_then(|l| l.iter().find_map(|g| self.look(m, &format!("{g}::{name}"), 0, &at))) { return Some(x); }
        }
        None
    }
    /// `use core::time::Duration;`: not the only `Duration` that the crate itself has.
    fn of_std(&self, module: &str, name: &str) -> bool {
        self.around(module).find_map(|m| self.uses.get(m)?.get(name)).map_or(false, |u| u.split_once("::").map_or(false, |(r, _)| matches!(r, "std" | "core" | "alloc") && !self.mods.contains(r) && !self.mods.contains(&format!("lib::{r}"))))
    }
    /// The alias that `name` stands for in `module`, and the module it was written in.
    pub fn alias_of(&self, module: &str, name: &str) -> Option<(&str, &ItemType)> {
        // `crate::Result`, `error::Result`
        if name.contains("::") { return match self.look(module, name, 0, &|k| self.type_or_alias(k))? { Err(a) => Some((&a.0, &a.1)), Ok(_) => None }; }
        match self.named(module, name) {
            Some(Ok(_)) => None,
            Some(Err(a)) => Some((&a.0, &a.1)),
            None if self.tsimple.get(name).map_or(false, |l| l.iter().any(|i| self.types[*i as usize].src.is_some())) => None,
            None if self.of_std(module, name) => None,
            // Of several, nobody can say which one.
            // A `T` that nobody knows is most likely a type parameter.
            None if name.len() < 2 => None,
            None => { let mut l = self.alias_keys.values().filter(|a| a.1.ident == name && !self.kin.contains(&a.0)); match (l.next(), l.next()) { (Some(a), None) => Some((&*a.0, &a.1)), _ => None } }
        }
    }
    /// The type that rustc means, which writes the whole path from the top of the crate.
    pub fn said(&self, t: &Type) -> Option<u32> {
        let mut t = t; loop { match t { Type::Reference(r) => t = &r.elem, Type::Paren(p) => t = &p.elem, Type::Group(p) => t = &p.elem, _ => break } }
        let Type::Path(p) = t else { return None };
        let k = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"); let k = k.trim_start_matches("crate::");
        self.ty_id(k).or_else(|| self.ty_id(&format!("lib::{k}"))).or_else(|| self.ty_id(&format!("main::{k}")))
    }
    /// Has it type parameters?
    pub fn open(&self, id: u32) -> bool { match self.types.get(id as usize).and_then(|t| t.src.as_ref()) { Some(Item::Struct(s)) => s.generics.type_params().next().is_some(), Some(Item::Enum(s)) => s.generics.type_params().next().is_some(), _ => false } }
    pub fn has_field(&self, name: &str) -> bool { self.types.iter().any(|t| t.variants.iter().any(|v| v.fields.iter().any(|f| **f == *name))) }
    /// What an alias stands for: `ValueResult` is a `Result<Value, String>`.
    pub fn unfold(&self, module: &str, t: &Type) -> Type {
        let (mut t, mut m) = (t.clone(), module.to_string());
        for _ in 0..8 {
            let Type::Path(p) = &t else { break };
            if p.qself.is_some() || p.path.leading_colon.is_some() { break; }
            let name = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
            let last = p.path.segments.last().unwrap();
            let given: Vec<&Type> = if let PathArguments::AngleBracketed(a) = &last.arguments { a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t) } else { None }).collect() } else { vec![] };
            let Some((at, a)) = self.alias_of(&m, &name) else { break };
            if given.len() > a.generics.type_params().count() { break; }
            let with = a.generics.type_params().enumerate().filter_map(|(k, g)| Some((g.ident.to_string(), given.get(k).map(|t| quote::ToTokens::to_token_stream(t)).or(g.default.as_ref().map(quote::ToTokens::to_token_stream))?))).collect();
            // `Error` in `type Result<T> = std::result::Result<T, Error>;` is the one that is seen from there.
            let mut ty = (*a.ty).clone();
            if let Type::Path(p) = &mut ty { if let PathArguments::AngleBracketed(l) = &mut p.path.segments.last_mut().unwrap().arguments { for x in &mut l.args { if let GenericArgument::Type(x) = x { if let Some(i) = if let Type::Path(p) = &*x { p.path.get_ident().map(|i| i.to_string()) } else { None } { if !a.generics.type_params().any(|g| g.ident == i) && i != ty_name(&a.ty) && self.alias_of(at, &i).map_or(false, |b| b.0 == at) { *x = self.unfold(at, x); } } } } } }
            let (n, at) = (subst(&ty, &with), at.to_string());
            if n == t { break; }
            (t, m) = (n, at);
        }
        t
    }
    /// A type as seen from `module`: its own first, then the only one with that name.
    pub fn resolve_ty(&self, module: &str, name: &str) -> Option<u32> { self.resolve_deep(module, name, 0) }
    /// The type at a path of more than one part, without what we know about other crates.
    fn own_at(&mut self, module: &str, t: &Type) -> Option<u32> { let t = if let Type::Reference(r) = t { &*r.elem } else { t }; let s = path_of(t); if s.len() < 2 { return None; } let k = std::mem::take(&mut self.kin); let r = self.type_at(module, &s); self.kin = k; r }
    /// The same without what we know about other crates.
    fn resolve_own(&mut self, module: &str, name: &str) -> Option<u32> { let k = std::mem::take(&mut self.kin); let r = self.resolve_ty(module, name); self.kin = k; r }
    /// By full name.
    pub fn ty_id(&self, key: &str) -> Option<u32> { self.tnames.get(key).or_else(|| self.kin_names.get(key)).copied() }
    fn resolve_deep(&self, module: &str, name: &str, depth: u32) -> Option<u32> {
        if let Some(Ok(i)) = self.named(module, name) { return Some(i); }
        if depth < 8 { if let Some((m, a)) = self.alias_of(module, name) { let n = ty_name(&a.ty); if n != name || m != module { return if matches!(&*a.ty, Type::Path(p) if p.path.segments.len() > 1 && !matches!(p.path.segments[0].ident.to_string().as_str(), "crate" | "self" | "super")) { self.type_at_deep(m, &path_of(&a.ty), depth + 1).or_else(|| self.tnames.get(&n).copied().filter(|i| *i < 6)) } else if path_of(&a.ty).len() > 1 { self.type_at_deep(m, &path_of(&a.ty), depth + 1) } else { self.resolve_deep(m, &n, depth + 1) }; } } }
        let of_std = self.of_std(module, name); let theirs = |i: &&u32| !of_std || self.types[**i as usize].src.is_none();
        if let Some(i) = self.tnames.get(name).filter(theirs) { return Some(*i); }
        let l = self.tsimple.get(name)?; if of_std { return l.iter().find(theirs).copied(); }
        // Not one that we know from an `impl` only. And of several, nobody can say which one.
        let mut own = l.iter().filter(|i| self.types[**i as usize].src.is_some());
        match (own.next(), own.next()) { (Some(i), None) => Some(*i), (None, _) => l.first().copied(), _ => None }
    }
    pub fn resolve_fn(&self, module: &str, segs: &[String]) -> Option<u32> { self.resolve_in(module, segs, &self.fnames, &self.fsimple, &|i| &self.fns[i as usize].module) }
    /// The same for a `const` or `static`.
    pub fn global_of(&self, module: &str, segs: &[String]) -> Option<u32> { self.resolve_in(module, segs, &self.gnames, &self.gsimple, &|i| &self.globals[i as usize].module) }
    fn resolve_in<'a>(&'a self, module: &str, segs: &[String], names: &HashMap<String, u32>, simple: &HashMap<String, Vec<u32>>, home: &dyn Fn(u32) -> &'a str) -> Option<u32> {
        let last = segs.last()?;
        // `crate::which(..)` starts at the top, whatever is called `which` here.
        let (mut at, mut k, mut fixed) = (Some(module), 0, false);
        while k + 1 < segs.len() { match segs[k].as_str() { "crate" => at = None, "super" => at = at.and_then(|m| m.rfind("::").map(|i| &m[..i])), "self" => {} _ => break } fixed = true; k += 1; }
        let rest = segs[k..].join("::");
        let see = |m: &str| -> Option<u32> {
            if let Some(i) = names.get(&format!("{m}::{rest}")) { return Some(*i); }
            // `use crate::which::which`, or `use tools as t; t::run()`
            let Some(u) = self.used(m, &segs[k], segs.len() > k + 1) else {
                // `use crate::limits::*`
                return self.globs.get(m)?.iter().find_map(|g| self.look(m, &format!("{g}::{rest}"), 0, &|k| names.get(k).copied()));
            };
            let p = u.trim_start_matches("crate::").trim_start_matches("self::");
            let p = if segs.len() > k + 1 { format!("{p}::{}", segs[k + 1..].join("::")) } else { p.to_string() };
            [p.clone(), format!("{m}::{p}"), format!("lib::{p}"), format!("main::{p}")].iter().find_map(|p| names.get(p)).copied().or_else(|| self.look(m, &if segs.len() > k + 1 { format!("{u}::{}", segs[k + 1..].join("::")) } else { u.clone() }, 0, &|k| names.get(k).copied()))
        };
        let mut l: Vec<&str> = match at { Some(m) if fixed => vec![m], Some(m) => self.around(m).collect(), None => vec!["lib", "main"] };
        if at.is_none() { if let Some(i) = names.get(&rest) { return Some(*i); } }
        if fixed && at.is_some() && at != Some(module) { l.push(at.unwrap()); }
        // `use std::fs;` says what `fs::copy` is, even if there is a `fs::copy` further up.
        if !fixed && matches!(segs[k].as_str(), "std" | "core" | "alloc") { return None; }
        let other = |m: &str| self.uses.get(m).and_then(|u| u.get(&segs[k])).map_or(false, |u| { let first = u.split("::").next().unwrap(); u.contains("::") && !matches!(first, "crate" | "self" | "super") && !self.mods.contains(first) && !self.mods.contains(&format!("{m}::{first}")) });
        for m in l { if let Some(i) = see(m) { return Some(i); } if !fixed && other(m) { return None; } }
        // A name on its own that nothing brings here is no name of ours: a macro made it, say.
        if segs.len() == 1 && !self.around(module).any(|m| self.globs.get(m).map_or(false, |g| !g.is_empty())) { return None; }
        let prev = segs.len().checked_sub(2).map(|i| segs[i].as_str()).filter(|p| !matches!(*p, "self" | "super" | "crate"));
        // Not found where Rust would look, maybe because of a macro or a glob: only if there is just one.
        let l: Vec<u32> = simple.get(last)?.iter().filter(|i| prev.map_or(true, |p| home(**i).split("::").any(|s| s == p))).copied().collect();
        if let [i] = l.as_slice() { Some(*i) } else { None }
    }
    fn ty(&mut self, module: &str, name: String, variants: Vec<Variant>, is_enum: bool, copy: bool, default_var: usize, src: Item) {
        let id = self.type_id(module, &name) as usize;
        if self.types[id].src.as_ref() == Some(&src) { return; }
        if self.types[id].src.is_some() { self.changed.push(format!("type {name}")); if self.known.get(&self.types[id].key).map_or(false, |k| bare(k) != bare(&src)) { self.stale.push(name.clone()); } }
        self.relower = true;
        let traits = std::mem::take(&mut self.types[id].traits);
        let key = self.types[id].key.clone();
        let discs = if let Item::Enum(e) = &src { discs(e) } else { None };
        self.types[id] = Ty { name, key, variants, is_enum, copy, default_var, traits, derived: derived(match &src { Item::Struct(x) => &x.attrs, Item::Enum(x) => &x.attrs, _ => &[] }), kin: false, discs, src: Some(src), module: module.into(), file: self.file.clone() };
    }
    fn func(&mut self, module: &str, key: String, short: Option<String>, sig: Signature, body: Block, self_ty: Option<String>, is_test: bool) -> u32 {
        let (imp, of_trait) = (self.imp.take(), self.of_trait.take());
        // Its own items, in whatever block they are.
        struct Uses(Vec<ItemUse>, Vec<Item>);
        impl<'a> visit::Visit<'a> for Uses { fn visit_item(&mut self, i: &'a Item) { match i { Item::Use(u) => self.0.push(u.clone()), Item::Fn(_) | Item::Const(_) | Item::Static(_) | Item::Struct(_) | Item::Enum(_) | Item::Impl(_) => self.1.push(i.clone()), _ => {} } } }
        let mut u = Uses(vec![], vec![]);
        visit::Visit::visit_block(&mut u, &body);
        let own = !u.0.is_empty() || !u.1.is_empty() || body.stmts.iter().any(|s| matches!(s, Stmt::Item(_)));
        // Two blocks may each have one of the same name. Which is meant depends on the place, and that we do not know.
        let same = |a: &Item, b: &Item| title_of(a).is_some() && title_of(a) == title_of(b) && a != b;
        let items: Vec<Item> = u.1.iter().filter(|i| !u.1.iter().any(|o| same(i, o))).cloned().collect();
        let scope = if own { format!("{module}::{}", key.strip_prefix(&format!("{module}::")).unwrap_or(&key).replace("::", ".")) } else { module.to_string() };
        // In there, `self` and `super` are still about the module that it is in: `use self::Kind::*;`.
        for mut u in u.0 { from_within(&mut u.tree); self.item(&scope, Item::Use(u)); }
        for i in items { self.item(&scope, i); }
        self.imp = imp; self.of_trait = of_trait;
        // The same method from another `impl` of this type is another function.
        let who = |i: &Option<Rc<(Type, Option<Path>, Generics, Vec<(String, Type)>)>>| i.as_ref().map(|i| (i.0.clone(), i.1.clone()));

        let base = key;
        let mut key = base.clone();
        for n in 2.. {
            // `impl Put for String`, once for the `Put` of one module and once for that of another.
            let far = |id: u32| self.imp.as_ref().map_or(false, |i| i.1.is_some()) && self.fns[id as usize].module != module;
            match self.fnames.get(&key) { Some(&id) if far(id) || who(&self.fns[id as usize].imp) != who(&self.imp) => { let m = self.multi.entry(base.clone()).or_insert(1); *m = (*m).max(n); key = format!("{base}#{n}"); } _ => break }
        }
        if let Some(&id) = self.fnames.get(&key) {
            let f = &mut self.fns[id as usize];
            // Structural comparison: moving a function down a line is not a change.
            if *f.body != body || f.sig != sig {
                self.changed.push(key);
                if f.sig != sig { self.relower = true; }
                f.body = Rc::new(body);
                f.sig = sig;
                *f.code.borrow_mut() = None;
                // It has items of its own now, or none any more.
                f.scope = scope;
            }
            return id;
        }
        let id = self.fns.len() as u32;
        self.relower = true;
        self.changed.push(key.clone());
        self.fnames.insert(key.clone(), id);
        if let Some(s) = short { self.fsimple.entry(s).or_default().push(id); }
        self.fns.push(FnE { of_trait: self.of_trait.clone(), key, sig, body: Rc::new(body), self_ty, module: module.into(), scope, is_test, imp: self.imp.clone(), file: self.file.clone(), native: Default::default(), over: Default::default(), live: Default::default(), built: None, code: RefCell::new(None) });
        id
    }
    fn global(&mut self, module: &str, key: String, expr: Expr, ty: Type, self_ty: Option<String>, fixed: bool) {
        let name = key.rsplit("::").next().unwrap().to_string();
        if let Some(&i) = self.gnames.get(&key) {
            let old = &mut self.globals[i as usize];
            if old.expr != expr {
                if fixed && old.built != expr { self.stale.push(format!("static {name}")); }
                self.changed.push(format!("const {name}"));
                old.expr = expr; old.ty = ty; old.fixed = fixed;
                for g in &self.globals { g.forget(); }
            }
        } else {
            self.relower = true;
            let i = self.globals.len() as u32;
            self.gnames.insert(key.clone(), i);
            self.gsimple.entry(name).or_default().push(i);
            self.globals.push(Global { key, fixed, built: expr.clone(), expr, ty, module: module.into(), self_ty, val: RefCell::new(None), code: RefCell::new(None) });
        }
    }
    /// `[Word; 8]` with a `type Word = u64;` is a `[u64; 8]`: which kind of number that is has to be seen.
    pub fn plain(&self, module: &str, t: &Type) -> Type {
        struct P<'a>(&'a Prog, &'a str);
        impl visit_mut::VisitMut for P<'_> {
            fn visit_type_mut(&mut self, t: &mut Type) {
                if let Type::Path(p) = &*t { if p.qself.is_none() && p.path.segments.last().is_some_and(|s| s.arguments.is_empty() && self.0.aliases.contains_key(&s.ident.to_string())) { let to = self.0.unfold(self.1, t); let n = ty_name(&to); if crate::value::int(&n) || matches!(n.as_str(), "f64" | "f32") { *t = to; return; } } }
                visit_mut::visit_type_mut(self, t);
            }
        }
        let mut t = t.clone(); if !self.aliases.is_empty() { visit_mut::VisitMut::visit_type_mut(&mut P(self, module), &mut t); } t
    }
    /// Called after a batch of `load`s. Lowered code is rebuilt lazily, on first call.
    pub fn finish(&mut self) -> Vec<String> {
        self.here.borrow_mut().clear(); self.learnt.borrow_mut().clear();
        if std::mem::take(&mut self.relower) { for f in &self.fns { *f.code.borrow_mut() = None; } for g in &self.globals { *g.code.borrow_mut() = None; } }
        self.guards = self.types.iter().any(|t| t.traits.iter().any(|t| t == "DerefMut"));
        self.ways = self.types.iter().map(|t| {
            if t.src.is_none() && !t.kin { return 0; }
            let has = |n: &str| t.traits.iter().any(|t| t == n);
            // An order that we do not see only matters where one is asked for.
            (t.derived & FULL_ORD) | (if has("PartialEq") || t.derived & EQ == 0 { EQ } else { 0 }) | (if has("PartialOrd") || has("Ord") { ORD } else { 0 }) | (if has("Debug") || t.derived & DEBUG == 0 { DEBUG } else { 0 }) | (if has("Clone") || t.derived & CLONE == 0 { CLONE } else { 0 }) | (if has("Drop") { DROP } else { 0 }) | (if t.derived & ORD == 0 { NO_ORD } else { 0 })
        }).collect();
        crate::value::ways(&self.ways);
        std::mem::take(&mut self.changed)
    }
    /// The `impl` of an operator for this type on the right-hand side.
    pub fn method_arg(&self, ty: &str, name: &str, arg: &str) -> Option<u32> {
        let base = format!("{ty}::{name}");
        (1..=self.multi.get(&base).copied().unwrap_or(1)).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).find(|i| {
            let f = &self.fns[*i as usize];
            let Some(t) = f.imp.as_ref().and_then(|i| i.1.as_ref()).and_then(|p| if let PathArguments::AngleBracketed(a) = &p.segments.last()?.arguments { a.args.iter().find_map(|a| if let GenericArgument::Type(t) = a { Some(t.clone()) } else { None }) } else { None }) else { return arg == ty };
            if let Some(i) = self.type_of(&f.module, &t).filter(|i| self.types[*i as usize].src.is_some()) { return self.types[i as usize].key == arg; }
            let t = ty_name(&t);
            if t == "Self" { return arg == ty; }
            t == arg || matches!((t.as_str(), arg), ("str", "String") | ("String", "str")) || self.resolve_ty(&f.module, &t).map_or(false, |i| self.types[i as usize].key == arg)
        })
    }
    /// The method of an `impl` for every `T` there is, if only one has it.
    pub fn for_all(&self, name: &str) -> Option<u32> {
        let mut l = self.fns.iter().enumerate().filter(|(_, f)| f.key.rsplit("::").next() == Some(name) && f.imp.as_ref().map_or(false, |i| matches!(&i.0, Type::Path(t) if t.path.get_ident().map_or(false, |t| i.2.type_params().any(|p| p.ident == *t)))));
        match (l.next(), l.next()) { (Some((i, _)), None) => Some(i as u32), _ => None }
    }
    /// Our name for a type that compiled code calls `app::env::Env<'_>`. We may be unable to look
    /// into it, but it is still ours, with the methods that it has.
    pub fn ours(&self, rust: &str) -> String {
        let path = rust.split('<').next().unwrap();
        let simple = path.rsplit("::").next().unwrap();
        let Some(l) = self.tsimple.get(simple) else { return simple.into() };
        let same = |k: &str| { let k = k.trim_start_matches("lib::").trim_start_matches("main::"); k == path || path.split_once("::").map_or(false, |p| p.1 == k) };
        l.iter().map(|i| &self.types[*i as usize]).find(|t| t.src.is_some() && same(&t.key)).map_or(simple, |t| &t.key).into()
    }
    pub fn method(&self, ty: &str, name: &str) -> Option<u32> {
        if let Some(i) = self.kin_names.get(ty) {
            let own = self.kin_impls.get(i).and_then(|l| l.iter().find_map(|k| self.method(k, name)));
            return own.or_else(|| self.default_method(*i, name, None));
        }
        // Several `impl`s have it. The type's own one wins over those of traits; which of
        // the traits' is meant depends on types we do not have. `into_iter` for `T` and
        // `&T` do the same here.
        let base = format!("{ty}::{name}");
        if let Some(&n) = self.multi.get(&base).filter(|_| name != "into_iter") {
            let l: Vec<u32> = (1..=n).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).filter(|i| self.fns[*i as usize].imp.as_ref().map_or(false, |i| i.1.is_none())).collect();
            return if let [i] = l.as_slice() { Some(*i) } else { None };
        }
        let own = self.fnames.get(&format!("{ty}::{name}")).copied();
        let of = own.and_then(|i| self.fns[i as usize].imp.as_ref()?.1.as_ref().map(|t| (self.fns[i as usize].module.as_str(), t.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"))));
        // Not one of a trait, or no other trait has one: that is it.
        match (own, of) {
            (Some(i), None) => Some(i),
            (Some(i), Some((m, t))) => { let t = self.trait_key(m, &t); let id = self.tnames.get(ty); if id.is_some_and(|id| self.default_method(*id, name, t.as_deref()).is_some()) { None } else { Some(i) } }
            (None, _) => self.default_method(*self.tnames.get(ty)?, name, None),
        }
    }
    /// A method that comes with one of the type's traits, `but` not with this one. If several
    /// have it, it depends on what is imported.
    fn default_method(&self, id: u32, name: &str, but: Option<&str>) -> Option<u32> {
        let mut l: Vec<u32> = self.impls.get(&id)?.iter().filter_map(|(m, t)| self.trait_key(m, t)).filter(|k| Some(k.as_str()) != but).filter_map(|k| self.fnames.get(&format!("{k}::{name}")).copied()).collect();
        l.sort(); l.dedup();
        if let [i] = l.as_slice() { Some(*i) } else { None }
    }
    /// Several of our traits have a method of this name.
    pub fn shared_name(&self, name: &str) -> bool { self.trait_fns.get(name).map_or(false, |l| l.len() > 1) }
    /// If so: the one that is meant in `module`, because the others cannot be seen from there.
    pub fn meant_trait(&self, module: &str, name: &str) -> Option<String> {
        if !self.shared_name(name) { return None; }
        let mut l = self.trait_fns[name].iter().filter(|k| self.trait_key(module, k.rsplit("::").next().unwrap()).as_ref() == Some(*k));
        match (l.next(), l.next()) { (Some(k), None) => Some(k.clone()), _ => None }
    }
    /// All the functions with this name: the second is `add#2`.
    pub fn every(&self, ty: &str, name: &str) -> Vec<u32> {
        let base = format!("{ty}::{name}");
        (1..=self.multi.get(&base).copied().unwrap_or(1)).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).collect()
    }
    /// `Set::bitor`, next to a `Set::bitor#2` for something else on the right.
    pub fn one_of_several(&self, key: &str) -> bool { key.contains('#') || self.multi.contains_key(key) }
    /// A type of ours, by its whole name. Those of others are here as well, if they have an `impl` of ours.
    pub fn has(&self, ty: &str) -> bool { self.tnames.get(ty).map_or(false, |i| self.types[*i as usize].src.is_some()) }
    /// The method without a trait that belongs to exactly this type: `Exact<Real>` has an `add`
    /// next to that of `Exact<Complex>`.
    pub fn inherent(&self, ty: &str, whole: &Type, name: &str) -> Option<u32> {
        let l: Vec<u32> = self.every(ty, name).into_iter().filter(|i| self.fns[*i as usize].imp.as_ref().map_or(true, |x| x.1.is_none())).collect();
        if l.len() == 1 { return l.first().copied(); }
        let fits = |i: &&u32| { let f = &self.fns[**i as usize]; f.imp.as_ref().map_or(false, |imp| { let open: Vec<String> = imp.2.type_params().map(|p| p.ident.to_string()).collect(); alike(&self.unfold(&f.module, &imp.0), whole, &open) }) };
        let mut l = l.iter().filter(fits);
        match (l.next(), l.next()) { (Some(i), None) => Some(*i), _ => None }
    }
    /// The method of this trait, unless the type has one of its own, without any trait.
    /// Exactly the one of this trait: `<T as Named>::name`, even if `T` has a `name` itself.
    pub fn method_by(&self, ty: &str, trait_: &str, name: &str) -> Option<u32> { let t = PathSegment::from(Ident::new_raw(trait_, proc_macro2::Span::call_site())); self.method_for(ty, None, &t, name) }
    /// The same with what rustc knows about it: the whole type, and `Add<f64>`, which a type
    /// may have next to its `Add<Point>`.
    pub fn method_for(&self, ty: &str, whole: Option<&Type>, trait_: &PathSegment, name: &str) -> Option<u32> {
        // `Value::from@bool`: these have their type in the name.
        let l = if name == "from" && trait_.ident == "From" { let p = format!("{ty}::from@"); self.fnames.iter().filter(|x| x.0.starts_with(&p)).map(|x| *x.1).collect() } else if name == "fmt" && matches!(trait_.ident.to_string().as_str(), "Display" | "Debug") { self.fnames.get(&format!("{ty}::fmt@{}", trait_.ident)).into_iter().copied().collect() } else { self.every(ty, name) };
        let same = |a: &Ident, b: &Ident| a.to_string().trim_start_matches("r#") == b.to_string().trim_start_matches("r#");
        let of: Vec<u32> = l.into_iter().filter(|i| self.fns[*i as usize].imp.as_ref().and_then(|x| x.1.as_ref()).and_then(|t| t.segments.last()).map_or(false, |s| same(&s.ident, &trait_.ident))).collect();
        if of.is_empty() { return self.method(ty, name).filter(|i| self.fns[*i as usize].of_trait.is_some()); }
        let types = |s: &PathSegment| -> Vec<Type> { match &s.arguments { PathArguments::AngleBracketed(a) => a.args.iter().filter_map(|a| if let GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(), _ => vec![] } };
        let fits = |i: &u32| {
            let f = &self.fns[*i as usize]; let Some(imp) = &f.imp else { return false }; let open: Vec<String> = imp.2.type_params().map(|p| p.ident.to_string()).chain(imp.2.const_params().map(|p| p.ident.to_string())).collect();
            let eq = |a: &Type, b: &Type| alike(&self.unfold(&f.module, a), b, &open);
            whole.map_or(true, |w| eq(&imp.0, w)) && { let (a, b) = (types(imp.1.as_ref().unwrap().segments.last().unwrap()), types(trait_)); match (a.first(), b.first()) {
                // `impl BitOr for Set`: the other one is a `Set` as well.
                (None, Some(o)) | (Some(o), None) if by_itself(&trait_.ident.to_string()) => matches!(o, Type::Path(p) if p.path.is_ident("Self")) || whole.map_or(true, |w| if a.is_empty() { eq(&imp.0, o) } else { eq(o, w) }),
                (None, _) | (_, None) => true,
                _ => a.iter().zip(&b).all(|(a, b)| matches!(a, Type::Path(p) if p.path.is_ident("Self")) || eq(a, b)),
            } }
        };
        let mut l = of.iter().filter(|i| fits(i));
        match (l.next(), l.next()) { (Some(i), None) => Some(*i), _ => None }
    }
    pub fn method_of(&self, ty: &str, trait_: &str, name: &str) -> Option<u32> {
        let base = format!("{ty}::{name}");
        let n = self.multi.get(&base).copied().unwrap_or(1);
        let l: Vec<u32> = (1..=n).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).collect();
        let of = |i: &u32| self.fns[*i as usize].imp.as_ref().and_then(|x| x.1.as_ref()).map(|t| t.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"));
        if let Some(i) = l.iter().find(|i| of(i).is_none()) { return Some(*i); }
        if let Some(i) = l.iter().find(|i| self.trait_key(&self.fns[**i as usize].module, &of(i).unwrap()).as_deref() == Some(trait_)) { return Some(*i); }
        let has = self.impls.get(self.tnames.get(ty)?)?.iter().any(|(m, t)| self.trait_key(m, t).as_deref() == Some(trait_));
        self.fnames.get(&format!("{trait_}::{name}")).copied().filter(|_| has)
    }
    /// A trait of ours, if it is one, and has a method of that name.
    pub fn trait_named(&self, key: &str, name: &str) -> Option<String> { self.trait_fns.get(name)?.iter().find_map(|k| k.rsplit_once("::").filter(|t| t.0 == key || *k == key).map(|_| key.to_string())) }
    /// The trait that is written like this in `module`, with the module that it is in.
    pub fn trait_key(&self, module: &str, path: &str) -> Option<String> {
        let (first, rest) = path.split_once("::").map_or((path, ""), |x| x);
        let last = path.rsplit("::").next()?;
        let is = |k: &str| { let (m, n) = k.rsplit_once("::")?; self.trait_mods.get(n)?.iter().any(|x| x == m).then(|| k.to_string()) };
        let seen = |m: &str, p: &str| {
            let k = p.trim_start_matches("crate::").trim_start_matches("self::");
            let up = m.rfind("::").map(|i| &m[..i]);
            if !p.starts_with("crate::") { if let Some(x) = is(&format!("{m}::{k}")) { return Some(x); } }
            [Some(k.to_string()), k.strip_prefix("super::").map(|k| up.map_or(k.to_string(), |u| format!("{u}::{k}"))), k.strip_prefix("super::").map(|k| format!("lib::{k}")), k.strip_prefix("super::").map(|k| format!("main::{k}")), Some(format!("lib::{k}")), Some(format!("main::{k}"))].iter().flatten().find_map(|k| is(k))
        };
        for m in self.around(module) {
            if let Some(x) = is(&format!("{m}::{path}")) { return Some(x); }
            if let Some(u) = self.used(m, first, !rest.is_empty()) {
                let p = if rest.is_empty() { u.clone() } else { format!("{u}::{rest}") };
                // `use std::fmt::Display;` is none of ours.
                return seen(m, &p);
            }
        }
        if path.contains("::") { if let Some(x) = seen(module, path) { return Some(x); } }
        // By way of `use prelude::*`.
        match self.trait_mods.get(last)?.as_slice() { [m] if !path.contains("::") || matches!(first, "crate" | "self" | "super") => Some(format!("{m}::{last}")), _ => None }
    }
}
