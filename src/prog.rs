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
    pub src: Option<Item>,
    /// What `as i32` gives for each variant, if we can tell.
    pub discs: Option<Vec<i64>>,
    pub module: String,
    pub file: Rc<std::path::PathBuf>,
}
pub struct FnE {
    pub key: String,
    pub sig: Signature,
    pub body: Rc<Block>,
    pub self_ty: Option<String>,
    pub module: String,
    /// Where names in its body are looked up: a function can have items of its own.
    pub scope: String,
    pub is_test: bool,
    /// Where it comes from: `impl Trait for Type`, and the types that are defined there.
    pub imp: Option<Rc<(Type, Option<Path>, Generics, Vec<String>)>>,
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
pub struct Global { pub expr: Expr, pub ty: Type, pub module: String, pub self_ty: Option<String>, pub val: RefCell<Option<V>> }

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
#[derive(Default)]
pub struct Prog {
    pub types: Vec<Ty>,
    pub tnames: HashMap<String, u32>,
    pub fns: Vec<FnE>,
    pub fnames: HashMap<String, u32>,
    pub fsimple: HashMap<String, Vec<u32>>,
    pub tsimple: HashMap<String, Vec<u32>>,
    pub tryfroms: HashMap<String, Vec<(String, u32)>>,
    /// Paths compiled code provides, e.g. `HttpResponse::Ok`.
    pub provided: std::collections::HashSet<String>,
    pub file: Rc<std::path::PathBuf>,
    imp: Option<Rc<(Type, Option<Path>, Generics, Vec<String>)>>,
    /// Types whose definition changed since the build.
    pub stale: Vec<String>,
    /// The types that compiled code knows, as they were when it was built.
    pub known: HashMap<String, Item>,
    pub dirs: HashMap<String, std::path::PathBuf>,
    pub froms: HashMap<String, Vec<(String, u32)>>,
    pub globals: Vec<Global>,
    pub gnames: HashMap<String, u32>,
    pub aliases: HashMap<String, Type>,
    /// `use` declarations: module, then local name to full path.
    pub uses: HashMap<String, HashMap<String, String>>,
    /// `use Kind::*`: module to paths.
    pub globs: HashMap<String, Vec<String>>,
    /// Modules that this build leaves out, like `#[cfg(windows)] mod windows;`.
    pub dead: std::collections::HashSet<String>,
    /// Real modules, as opposed to function bodies.
    pub mods: std::collections::HashSet<String>,
    /// Methods defined by several `impl`s of a type, say for different traits.
    pub multi: HashMap<String, u32>,
    pub alias_items: HashMap<String, ItemType>,
    /// The same by full name: another module may use that name for something else.
    alias_keys: HashMap<String, (String, ItemType)>,
    /// Modules that only exist in test builds.
    pub test_mods: std::collections::HashSet<String>,
    pub changed: Vec<String>,
    pub relower: bool,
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
fn globs(t: &UseTree, at: String, out: &mut Vec<String>) {
    match t {
        UseTree::Path(p) => globs(&p.tree, if at.is_empty() { p.ident.to_string() } else { format!("{at}::{}", p.ident) }, out),
        UseTree::Group(g) => g.items.iter().for_each(|t| globs(t, at.clone(), out)),
        UseTree::Glob(_) => if !out.contains(&at) { out.push(at) },
        _ => {}
    }
}
/// Is this `cfg` false in a build for this machine? `None`: we cannot tell.
pub fn cfg(m: &Meta) -> Option<bool> {
    let list = |l: &MetaList| l.parse_args_with(punctuated::Punctuated::<Meta, Token![,]>::parse_terminated).map(|l| l.iter().map(cfg).collect::<Vec<_>>()).unwrap_or_default();
    match m {
        Meta::Path(p) if p.is_ident("unix") => Some(cfg!(unix)),
        Meta::Path(p) if p.is_ident("windows") => Some(cfg!(windows)),
        Meta::NameValue(n) if n.path.is_ident("target_os") => if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &n.value { Some(s.value() == std::env::consts::OS) } else { None },
        Meta::NameValue(n) if n.path.is_ident("target_arch") => if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &n.value { Some(s.value() == std::env::consts::ARCH) } else { None },
        Meta::List(l) if l.path.is_ident("not") => list(l).first().copied().flatten().map(|b| !b),
        Meta::List(l) if l.path.is_ident("any") => { let l = list(l); if l.contains(&Some(true)) { Some(true) } else if l.contains(&None) { None } else { Some(false) } }
        Meta::List(l) if l.path.is_ident("all") => { let l = list(l); if l.contains(&Some(false)) { Some(false) } else if l.contains(&None) { None } else { Some(true) } }
        _ => None,
    }
}
fn off(attrs: &[Attribute]) -> bool { attrs.iter().any(|a| a.path().is_ident("cfg") && a.parse_args::<Meta>().map_or(false, |m| cfg(&m) == Some(false))) }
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
        Type::Slice(s) => format!("[{}]", norm(&s.elem)), Type::Array(s) => format!("[{}]", norm(&s.elem)),
        Type::Tuple(l) => format!("({})", l.elems.iter().map(norm).collect::<Vec<_>>().join(",")),
        t => ty_name(t),
    }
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
            p.types.push(Ty { name: n.into(), key: n.into(), variants: vs, is_enum: true, copy, default_var: 0, traits: vec![], src: None, discs: None, module: String::new(), file: Rc::default() });
        }
        p
    }

    /// Finds the types, and the modules that are not part of this build. Before the first `load`.
    pub fn scan(&mut self, module: &str, file: &File) {
        fn go(p: &mut Prog, module: &str, l: &[Item]) { for i in l { if let Item::Mod(m) = i { let n = if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) }; if off(&m.attrs) { p.dead.insert(n); } else if let Some((_, l)) = &m.content { go(p, &n, l); } } else if let Item::Struct(ItemStruct { ident, attrs, .. }) | Item::Enum(ItemEnum { ident, attrs, .. }) = i { if !off(attrs) && !p.is_dead(module) { p.type_id(module, &ident.to_string()); } } else if let Item::Type(t) = i { p.alias(module, t); } } }
        go(self, module, &file.items);
    }
    pub fn is_dead(&self, module: &str) -> bool { self.dead.iter().any(|d| module == d || module.strip_prefix(d.as_str()).map_or(false, |r| r.starts_with("::"))) }
    pub fn load(&mut self, module: &str, file: File) { if self.is_dead(module) { return; } self.mods.insert(module.into()); for i in file.items { self.item(module, i); } }
    /// Module `m` and the ones around it, down to the crate itself.
    pub fn around<'a>(&self, m: &'a str) -> impl Iterator<Item = &'a str> { let mut at = Some(m); let mut end = vec!["main", "lib"]; std::iter::from_fn(move || match at { Some(m) => { at = m.rfind("::").map(|i| &m[..i]); Some(m) } None => end.pop() }) }

    fn item(&mut self, module: &str, i: Item) {
        if off(match &i { Item::Fn(f) => &f.attrs, Item::Struct(f) => &f.attrs, Item::Enum(f) => &f.attrs, Item::Impl(f) => &f.attrs, Item::Mod(f) => &f.attrs, Item::Use(f) => &f.attrs, Item::Const(f) => &f.attrs, Item::Static(f) => &f.attrs, Item::Type(f) => &f.attrs, _ => &[] }) { return; }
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
                // `impl From<X> for String`: a std type is not ours to qualify.
                let std = matches!(me.as_str(), "String" | "str" | "Vec" | "bool" | "char" | "f64" | "f32" | "HashMap" | "BTreeMap" | "HashSet" | "dyn" | "?" | "()") || crate::value::T::parse(&me).is_some();
                // `impl From<X> for ansi_term::Color` is not about our own `Color`.
                let far = self.far(&im.self_ty);
                let id = if let Some(f) = far { self.type_id(module, &f) } else { self.resolve_ty(module, &me).unwrap_or_else(|| self.type_id(if std { "" } else { module }, &me)) };
                let me = self.types[id as usize].key.clone();
                let tr = im.trait_.as_ref().map(|t| t.1.segments.last().unwrap().clone());
                let trn = tr.as_ref().map(|t| t.ident.to_string());
                if let Some(t) = &trn {
                    if !self.types[id as usize].traits.contains(t) { self.types[id as usize].traits.push(t.clone()); }
                }
                self.imp = Some(Rc::new(((*im.self_ty).clone(), im.trait_.as_ref().map(|t| t.1.clone()), im.generics.clone(), im.items.iter().filter_map(|i| if let ImplItem::Type(t) = i { Some(t.ident.to_string()) } else { None }).collect())));
                for it in im.items {
                    match it {
                        ImplItem::Fn(f) if off(&f.attrs) => {}
                        ImplItem::Fn(f) => {
                            let n = f.sig.ident.to_string();
                            match trn.as_deref() {
                                Some(k @ ("From" | "TryFrom")) => {
                                    let from: Type = tr.as_ref().map(|t| generic(&parse_quote!(#t), 0).unwrap().clone()).unwrap();
                                    let from = self.far(&from).unwrap_or_else(|| { let n = ty_name(&from); self.resolve_ty(module, &n).map_or(n, |i| self.types[i as usize].key.clone()) });
                                    if k == "TryFrom" {
                                        let id = self.func(module, format!("{me}::try_from"), None, f.sig, f.block, Some(me.clone()), false);
                                        let l = self.tryfroms.entry(from).or_default();
                                        if !l.iter().any(|x| x.0 == me) { l.push((me.clone(), id)); }
                                        continue;
                                    }
                                    let id = self.func(module, format!("{me}::from@{from}"), None, f.sig, f.block, Some(me.clone()), false);
                                    let l = self.froms.entry(me.clone()).or_default();
                                    if !l.iter().any(|x| x.0 == from) { l.push((from, id)); }
                                }
                                Some(t @ ("Display" | "Debug")) => { self.func(module, format!("{me}::fmt@{t}"), None, f.sig, f.block, Some(me.clone()), false); }
                                _ => { self.func(module, format!("{me}::{n}"), None, f.sig, f.block, Some(me.clone()), false); }
                            }
                        }
                        ImplItem::Const(c) => self.global(module, format!("{me}::{}", c.ident), c.expr, c.ty, Some(me.clone())),
                        _ => {}
                    }
                }
                self.imp = None;
            }
            Item::Trait(t) => for it in t.items {
                if let TraitItem::Fn(TraitItemFn { sig, default: Some(b), .. }) = it {
                    self.func(module, format!("{}::{}", t.ident, sig.ident), None, sig, b, None, false);
                }
            },
            Item::Const(c) => self.global(module, c.ident.to_string(), *c.expr, *c.ty, None),
            Item::Static(c) => self.global(module, c.ident.to_string(), *c.expr, *c.ty, None),
            Item::Type(t) => self.alias(module, &t),
            Item::Use(u) => { globs(&u.tree, String::new(), self.globs.entry(module.into()).or_default()); let m = self.uses.entry(module.into()).or_default(); imports(&u.tree, String::new(), m); }
            Item::Mod(m) => { if m.attrs.iter().any(|a| a.path().is_ident("cfg") && a.meta.require_list().map_or(false, |l| l.tokens.to_string() == "test")) { self.test_mods.insert(if matches!(module, "lib" | "main") { m.ident.to_string() } else { format!("{module}::{}", m.ident) }); } if let Some((_, items)) = m.content { let n = format!("{module}::{}", m.ident); self.mods.insert(n.clone()); for i in items { self.item(&n, i); } } }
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
    pub fn is_test(&self, module: &str) -> bool { module.split("::").any(|m| m == "tests") || self.test_mods.iter().any(|t| module == t || module.strip_prefix(t.as_str()).map_or(false, |r| r.starts_with("::"))) }
    /// `dotenvy::Error` is not about our own `Error`.
    fn far(&self, t: &Type) -> Option<String> {
        let t = if let Type::Reference(r) = t { &*r.elem } else { t };
        let Type::Path(p) = t else { return None };
        let s: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        if s.len() < 2 || matches!(s[0].as_str(), "crate" | "self" | "super") || self.mods.iter().any(|m| m.split("::").next() == Some(&s[0])) { return None; }
        // Only matters if we have one of that name.
        self.tsimple.get(s.last().unwrap()).filter(|l| l.iter().any(|i| self.mods.is_empty() || !self.types[*i as usize].key.contains('.') && self.types[*i as usize].key.contains("::"))).map(|_| s.join("."))
    }
    pub fn type_id(&mut self, module: &str, name: &str) -> u32 {
        let key = if module.is_empty() { name.to_string() } else { format!("{module}::{name}") };
        if let Some(i) = self.tnames.get(&key) { return *i; }
        let id = self.types.len() as u32;
        self.tnames.insert(key.clone(), id);
        self.tsimple.entry(name.into()).or_default().push(id);
        self.types.push(Ty { name: name.into(), key, variants: vec![], is_enum: false, copy: false, default_var: 0, traits: vec![], src: None, discs: None, module: String::new(), file: Rc::default() });
        id
    }
    fn alias(&mut self, module: &str, t: &ItemType) {
        let n = t.ident.to_string();
        self.alias_keys.insert(format!("{module}::{n}"), (module.into(), t.clone()));
        self.aliases.insert(n.clone(), (*t.ty).clone());
        self.alias_items.insert(n, t.clone());
    }
    /// How far out from `module` the type `name` is found.
    pub fn distance(&self, module: &str, name: &str) -> Option<usize> { let l: Vec<&str> = self.around(module).collect(); (0..l.len()).find(|i| self.named_in(&l[*i..=*i], name).is_some()) }
    /// What `name` means in `module`: a type, or an alias and where it was defined.
    fn named(&self, module: &str, name: &str) -> Option<std::result::Result<u32, &(String, ItemType)>> { self.named_in(&self.around(module).collect::<Vec<_>>(), name) }
    fn named_in(&self, levels: &[&str], name: &str) -> Option<std::result::Result<u32, &(String, ItemType)>> {
        let at = |k: &str| match (self.tnames.get(k), self.alias_keys.get(k)) { (Some(&i), None) => Some(Ok(i)), (Some(&i), Some(_)) if self.types[i as usize].src.is_some() => Some(Ok(i)), (_, Some(a)) => Some(Err(a)), _ => None };
        for m in levels.iter().copied() {
            if let Some(x) = at(&format!("{m}::{name}")) { return Some(x); }
            // `use crate::error::Error`, maybe in the parent, for `use super::*`.
            if let Some(u) = self.uses.get(m).and_then(|u| u.get(name)) {
                let k = u.trim_start_matches("crate::").trim_start_matches("self::");
                let up = m.rfind("::").map(|i| &m[..i]);
                let l = [Some(k.to_string()), k.strip_prefix("super::").map(|k| up.map_or(k.to_string(), |u| format!("{u}::{k}"))), Some(format!("{m}::{k}")), Some(format!("lib::{k}")), Some(format!("main::{k}"))];
                if let Some(x) = l.iter().flatten().find_map(|k| at(k)) { return Some(x); }
            }
        }
        None
    }
    /// The alias that `name` stands for in `module`, and the module it was written in.
    pub fn alias_of(&self, module: &str, name: &str) -> Option<(&str, &ItemType)> {
        match self.named(module, name) {
            Some(Ok(_)) => None,
            Some(Err(a)) => Some((&a.0, &a.1)),
            None if self.tsimple.get(name).map_or(false, |l| l.iter().any(|i| self.types[*i as usize].src.is_some())) => None,
            None => self.alias_keys.values().find(|a| a.1.ident == name).map(|a| (&*a.0, &a.1)),
        }
    }
    /// A type as seen from `module`: its own first, then the only one with that name.
    pub fn resolve_ty(&self, module: &str, name: &str) -> Option<u32> { self.resolve_deep(module, name, 0) }
    fn resolve_deep(&self, module: &str, name: &str, depth: u32) -> Option<u32> {
        if let Some(Ok(i)) = self.named(module, name) { return Some(i); }
        if depth < 8 { if let Some((m, a)) = self.alias_of(module, name) { let n = ty_name(&a.ty); if n != name || m != module { return if matches!(&*a.ty, Type::Path(p) if p.path.segments.len() > 1 && !matches!(p.path.segments[0].ident.to_string().as_str(), "crate" | "self" | "super")) { self.tnames.get(&n).copied().filter(|i| *i < 6) } else { self.resolve_deep(m, &n, depth + 1) }; } } }
        self.tnames.get(name).or_else(|| self.tsimple.get(name).and_then(|v| v.first())).copied()
    }
    pub fn resolve_fn(&self, module: &str, segs: &[String]) -> Option<u32> {
        let last = segs.last()?;
        // `crate::which(..)` starts at the top, whatever is called `which` here.
        let (mut at, mut k, mut fixed) = (Some(module), 0, false);
        while k + 1 < segs.len() { match segs[k].as_str() { "crate" => at = None, "super" => at = at.and_then(|m| m.rfind("::").map(|i| &m[..i])), "self" => {} _ => break } fixed = true; k += 1; }
        let rest = segs[k..].join("::");
        let see = |m: &str| -> Option<u32> {
            if let Some(i) = self.fnames.get(&format!("{m}::{rest}")) { return Some(*i); }
            // `use crate::which::which`, or `use tools as t; t::run()`
            let u = self.uses.get(m)?.get(&segs[k])?;
            let p = u.trim_start_matches("crate::").trim_start_matches("self::");
            let p = if segs.len() > k + 1 { format!("{p}::{}", segs[k + 1..].join("::")) } else { p.to_string() };
            [p.clone(), format!("{m}::{p}"), format!("lib::{p}"), format!("main::{p}")].iter().find_map(|p| self.fnames.get(p)).copied()
        };
        let mut l: Vec<&str> = match at { Some(m) if fixed => vec![m], Some(m) => self.around(m).collect(), None => vec!["lib", "main"] };
        if at.is_none() { if let Some(i) = self.fnames.get(&rest) { return Some(*i); } }
        if fixed && at.is_some() && at != Some(module) { l.push(at.unwrap()); }
        // `use std::fs;` says what `fs::copy` is, even if there is a `fs::copy` further up.
        if !fixed && matches!(segs[k].as_str(), "std" | "core" | "alloc") { return None; }
        let other = |m: &str| self.uses.get(m).and_then(|u| u.get(&segs[k])).map_or(false, |u| { let first = u.split("::").next().unwrap(); u.contains("::") && !matches!(first, "crate" | "self" | "super") && !self.mods.contains(first) && !self.mods.contains(&format!("{m}::{first}")) });
        for m in l { if let Some(i) = see(m) { return Some(i); } if !fixed && other(m) { return None; } }
        let prev = segs.len().checked_sub(2).map(|i| segs[i].as_str()).filter(|p| !matches!(*p, "self" | "super" | "crate"));
        // Not found where Rust would look, maybe because of a macro or a glob: only if there is just one.
        let l: Vec<u32> = self.fsimple.get(last)?.iter().filter(|i| prev.map_or(true, |p| self.fns[**i as usize].module.split("::").any(|s| s == p))).copied().collect();
        if let [i] = l.as_slice() { Some(*i) } else { None }
    }
    fn ty(&mut self, module: &str, name: String, variants: Vec<Variant>, is_enum: bool, copy: bool, default_var: usize, src: Item) {
        let id = self.type_id(module, &name) as usize;
        if self.types[id].src.as_ref() == Some(&src) { return; }
        if self.types[id].src.is_some() { self.changed.push(format!("type {name}")); if self.known.get(&self.types[id].key).map_or(false, |k| *k != src) { self.stale.push(name.clone()); } }
        self.relower = true;
        let traits = std::mem::take(&mut self.types[id].traits);
        let key = self.types[id].key.clone();
        let discs = if let Item::Enum(e) = &src { discs(e) } else { None };
        self.types[id] = Ty { name, key, variants, is_enum, copy, default_var, traits, discs, src: Some(src), module: module.into(), file: self.file.clone() };
    }
    fn func(&mut self, module: &str, key: String, short: Option<String>, sig: Signature, body: Block, self_ty: Option<String>, is_test: bool) -> u32 {
        let imp = self.imp.take();
        struct Uses(Vec<ItemUse>);
        impl<'a> visit::Visit<'a> for Uses { fn visit_item_use(&mut self, u: &'a ItemUse) { self.0.push(u.clone()); } fn visit_item_fn(&mut self, _: &'a ItemFn) {} }
        let mut u = Uses(vec![]);
        visit::Visit::visit_block(&mut u, &body);
        let own = !u.0.is_empty() || body.stmts.iter().any(|s| matches!(s, Stmt::Item(_)));
        let scope = if own { format!("{module}::{}", key.strip_prefix(&format!("{module}::")).unwrap_or(&key).replace("::", ".")) } else { module.to_string() };
        for u in u.0 { self.item(&scope, Item::Use(u)); }
        for s in &body.stmts {
            if let Stmt::Item(i @ (Item::Fn(_) | Item::Const(_) | Item::Struct(_) | Item::Enum(_) | Item::Impl(_))) = s { self.item(&scope, i.clone()); }
        }
        self.imp = imp;
        // The same method from another `impl` of this type is another function.
        let who = |i: &Option<Rc<(Type, Option<Path>, Generics, Vec<String>)>>| i.as_ref().map(|i| (i.0.clone(), i.1.clone()));
        let base = key;
        let mut key = base.clone();
        for n in 2.. {
            match self.fnames.get(&key) { Some(&id) if who(&self.fns[id as usize].imp) != who(&self.imp) => { let m = self.multi.entry(base.clone()).or_insert(1); *m = (*m).max(n); key = format!("{base}#{n}"); } _ => break }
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
            }
            return id;
        }
        let id = self.fns.len() as u32;
        self.relower = true;
        self.changed.push(key.clone());
        self.fnames.insert(key.clone(), id);
        if let Some(s) = short { self.fsimple.entry(s).or_default().push(id); }
        self.fns.push(FnE { key, sig, body: Rc::new(body), self_ty, module: module.into(), scope, is_test, imp: self.imp.clone(), file: self.file.clone(), native: Default::default(), over: Default::default(), live: Default::default(), built: None, code: RefCell::new(None) });
        id
    }
    fn global(&mut self, module: &str, name: String, expr: Expr, ty: Type, self_ty: Option<String>) {
        let g = Global { expr, ty, module: module.into(), self_ty, val: RefCell::new(None) };
        if let Some(&i) = self.gnames.get(&name) {
            if self.globals[i as usize].expr != g.expr {
                self.changed.push(format!("const {name}"));
                self.globals[i as usize] = g;
                for g in &self.globals { *g.val.borrow_mut() = None; }
            }
        } else {
            self.relower = true;
            self.gnames.insert(name, self.globals.len() as u32);
            self.globals.push(g);
        }
    }
    /// Called after a batch of `load`s. Lowered code is rebuilt lazily, on first call.
    pub fn finish(&mut self) -> Vec<String> {
        if std::mem::take(&mut self.relower) { for f in &self.fns { *f.code.borrow_mut() = None; } }
        std::mem::take(&mut self.changed)
    }
    /// The `impl` of an operator for this type on the right-hand side.
    pub fn method_arg(&self, ty: &str, name: &str, arg: &str) -> Option<u32> {
        let base = format!("{ty}::{name}");
        (1..=self.multi.get(&base).copied().unwrap_or(1)).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).find(|i| {
            let f = &self.fns[*i as usize];
            let Some(t) = f.imp.as_ref().and_then(|i| i.1.as_ref()).and_then(|p| if let PathArguments::AngleBracketed(a) = &p.segments.last()?.arguments { a.args.iter().find_map(|a| if let GenericArgument::Type(t) = a { Some(ty_name(t)) } else { None }) } else { None }) else { return arg == ty };
            if t == "Self" { return arg == ty; }
            t == arg || matches!((t.as_str(), arg), ("str", "String") | ("String", "str")) || self.resolve_ty(&f.module, &t).map_or(false, |i| self.types[i as usize].key == arg)
        })
    }
    pub fn method(&self, ty: &str, name: &str) -> Option<u32> {
        // Several `impl`s have it. The type's own one wins over those of traits; which of
        // the traits' is meant depends on types we do not have. `into_iter` for `T` and
        // `&T` do the same here.
        let base = format!("{ty}::{name}");
        if let Some(&n) = self.multi.get(&base).filter(|_| name != "into_iter") {
            let l: Vec<u32> = (1..=n).filter_map(|n| self.fnames.get(&if n == 1 { base.clone() } else { format!("{base}#{n}") }).copied()).filter(|i| self.fns[*i as usize].imp.as_ref().map_or(false, |i| i.1.is_none())).collect();
            return if let [i] = l.as_slice() { Some(*i) } else { None };
        }
        if let Some(i) = self.fnames.get(&format!("{ty}::{name}")) { return Some(*i); }
        let t = self.tnames.get(ty)?;
        self.types[*t as usize].traits.iter().find_map(|tr| self.fnames.get(&format!("{tr}::{name}")).copied())
    }
}
