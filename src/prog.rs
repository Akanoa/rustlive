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
    src: Option<Item>,
}
pub struct FnE {
    pub key: String,
    pub sig: Signature,
    pub body: Rc<Block>,
    pub self_ty: Option<String>,
    pub module: String,
    pub is_test: bool,
    /// Not interpreted: calls go to the compiled version.
    pub native: bool,
    pub code: RefCell<Option<Rc<Code>>>,
}
pub struct Global { pub expr: Expr, pub ty: Type, pub module: String, pub self_ty: Option<String>, pub val: RefCell<Option<V>> }

#[derive(Default)]
pub struct Prog {
    pub types: Vec<Ty>,
    pub tnames: HashMap<String, u32>,
    pub fns: Vec<FnE>,
    pub fnames: HashMap<String, u32>,
    pub fsimple: HashMap<String, Vec<u32>>,
    pub tsimple: HashMap<String, Vec<u32>>,
    pub tryfroms: HashMap<String, Vec<(String, u32)>>,
    pub native: Vec<(String, String)>,
    pub dirs: HashMap<String, std::path::PathBuf>,
    pub froms: HashMap<String, Vec<(String, u32)>>,
    pub globals: Vec<Global>,
    pub gnames: HashMap<String, u32>,
    pub aliases: HashMap<String, Type>,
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
fn derives(attrs: &[Attribute], what: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident("derive") && {
        let mut hit = false;
        let _ = a.parse_nested_meta(|m| { let n: Vec<String> = m.path.segments.iter().map(|s| s.ident.to_string()).collect(); if n.last().map_or(false, |l| l == what) || n.join("::") == what { hit = true; } Ok(()) });
        hit
    })
}
fn has_attr(attrs: &[Attribute], what: &str) -> bool { attrs.iter().any(|a| a.path().is_ident(what)) }

/// What `#[derive(thiserror::Error)]` would generate: `Display`, and `From` for `#[from]`.
fn thiserror(e: &ItemEnum) -> Vec<Item> {
    let me = &e.ident;
    let mut arms: Vec<Arm> = vec![];
    let mut out: Vec<Item> = vec![];
    for v in &e.variants {
        let vn = &v.ident;
        let names: Vec<Ident> = v.fields.iter().enumerate().map(|(i, f)| f.ident.clone().unwrap_or_else(|| quote::format_ident!("_{}", i))).collect();
        let pat: Pat = match &v.fields { Fields::Unit => parse_quote!(#me::#vn), Fields::Named(_) => parse_quote!(#me::#vn { #(#names),* }), Fields::Unnamed(_) => { let p = names.iter().map(|n| -> Pat { parse_quote!(#n) }); parse_quote!(#me::#vn(#(#p),*)) } };
        let Some(a) = v.attrs.iter().find(|a| a.path().is_ident("error")) else { continue };
        let fmt = match a.parse_args::<LitStr>() { Ok(l) => { let mut s = l.value(); for i in 0..names.len() { s = s.replace(&format!("{{{i}"), &format!("{{_{i}")); } s } Err(_) => format!("{{{}}}", names[0]) };
        arms.push(parse_quote!(#pat => write!(f, #fmt),));
        if let Some(f) = v.fields.iter().find(|f| f.attrs.iter().any(|a| a.path().is_ident("from"))) {
            let t = &f.ty;
            out.push(parse_quote!(impl From<#t> for #me { fn from(e: #t) -> Self { #me::#vn(e) } }));
        }
    }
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
            ("Uuid", vec![v("Uuid", 1)], false),
            ("DateTime", vec![v("DateTime", 1)], false),
        ] {
            p.tnames.insert(n.into(), p.types.len() as u32);
            p.tsimple.insert(n.into(), vec![p.types.len() as u32]);
            p.types.push(Ty { name: n.into(), key: n.into(), variants: vs, is_enum: true, copy, default_var: 0, traits: vec![], src: None });
        }
        p
    }

    pub fn load(&mut self, module: &str, file: File) { for i in file.items { self.item(module, i); } }

    fn item(&mut self, module: &str, i: Item) {
        match i {
            Item::Fn(f) => {
                let test = has_attr(&f.attrs, "test");
                let n = f.sig.ident.to_string();
                let native = self.native.iter().any(|x| x.1 == n && module.split("::").any(|m| m == x.0));
                let id = self.func(module, format!("{module}::{n}"), Some(n), f.sig, *f.block, None, test);
                self.fns[id as usize].native = native;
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
                let id = self.resolve_ty(module, &me).unwrap_or_else(|| self.type_id(if std { "" } else { module }, &me));
                let me = self.types[id as usize].key.clone();
                let tr = im.trait_.as_ref().map(|t| t.1.segments.last().unwrap().clone());
                let trn = tr.as_ref().map(|t| t.ident.to_string());
                if let Some(t) = &trn {
                    if !self.types[id as usize].traits.contains(t) { self.types[id as usize].traits.push(t.clone()); }
                }
                for it in im.items {
                    match it {
                        ImplItem::Fn(f) => {
                            let n = f.sig.ident.to_string();
                            match trn.as_deref() {
                                Some(k @ ("From" | "TryFrom")) => {
                                    let from = tr.as_ref().map(|t| ty_name(generic(&parse_quote!(#t), 0).unwrap())).unwrap();
                                    let from = self.resolve_ty(module, &from).map_or(from, |i| self.types[i as usize].key.clone());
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
            }
            Item::Trait(t) => for it in t.items {
                if let TraitItem::Fn(TraitItemFn { sig, default: Some(b), .. }) = it {
                    self.func(module, format!("{}::{}", t.ident, sig.ident), None, sig, b, None, false);
                }
            },
            Item::Const(c) => self.global(module, c.ident.to_string(), *c.expr, *c.ty, None),
            Item::Static(c) => self.global(module, c.ident.to_string(), *c.expr, *c.ty, None),
            Item::Type(t) => { self.aliases.insert(t.ident.to_string(), *t.ty); }
            Item::Mod(m) => if let Some((_, items)) = m.content { let n = format!("{module}::{}", m.ident); for i in items { self.item(&n, i); } },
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
    pub fn type_id(&mut self, module: &str, name: &str) -> u32 {
        let key = if module.is_empty() { name.to_string() } else { format!("{module}::{name}") };
        if let Some(i) = self.tnames.get(&key) { return *i; }
        let id = self.types.len() as u32;
        self.tnames.insert(key.clone(), id);
        self.tsimple.entry(name.into()).or_default().push(id);
        self.types.push(Ty { name: name.into(), key, variants: vec![], is_enum: false, copy: false, default_var: 0, traits: vec![], src: None });
        id
    }
    /// A type as seen from `module`: its own first, then the only one with that name.
    pub fn resolve_ty(&self, module: &str, name: &str) -> Option<u32> {
        let mut m = module;
        loop {
            if let Some(i) = self.tnames.get(&format!("{m}::{name}")) { return Some(*i); }
            match m.rfind("::") { Some(i) => m = &m[..i], None => break }
        }
        self.tnames.get(name).or_else(|| self.tsimple.get(name).and_then(|v| v.first())).copied()
    }
    pub fn resolve_fn(&self, module: &str, segs: &[String]) -> Option<u32> {
        let last = segs.last()?;
        let mut m = module;
        let prev = segs.len().checked_sub(2).map(|i| segs[i].as_str()).filter(|p| !matches!(*p, "self" | "super" | "crate"));
        if prev.is_none() { loop {
            if let Some(i) = self.fnames.get(&format!("{m}::{last}")) { return Some(*i); }
            match m.rfind("::") { Some(i) => m = &m[..i], None => break }
        } }
        self.fsimple.get(last)?.iter().find(|i| prev.map_or(true, |p| self.fns[**i as usize].module.split("::").any(|s| s == p))).copied()
    }
    fn ty(&mut self, module: &str, name: String, variants: Vec<Variant>, is_enum: bool, copy: bool, default_var: usize, src: Item) {
        let id = self.type_id(module, &name) as usize;
        if self.types[id].src.as_ref() == Some(&src) { return; }
        if self.types[id].src.is_some() { self.changed.push(format!("type {name}")); }
        self.relower = true;
        let traits = std::mem::take(&mut self.types[id].traits);
        let key = self.types[id].key.clone();
        self.types[id] = Ty { name, key, variants, is_enum, copy, default_var, traits, src: Some(src) };
    }
    fn func(&mut self, module: &str, key: String, short: Option<String>, sig: Signature, body: Block, self_ty: Option<String>, is_test: bool) -> u32 {
        for s in &body.stmts {
            if let Stmt::Item(i @ (Item::Fn(_) | Item::Const(_) | Item::Struct(_) | Item::Enum(_))) = s { self.item(module, i.clone()); }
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
        self.fns.push(FnE { key, sig, body: Rc::new(body), self_ty, module: module.into(), is_test, native: false, code: RefCell::new(None) });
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
    pub fn method(&self, ty: &str, name: &str) -> Option<u32> {
        if let Some(i) = self.fnames.get(&format!("{ty}::{name}")) { return Some(*i); }
        let t = self.tnames.get(ty)?;
        self.types[*t as usize].traits.iter().find_map(|tr| self.fnames.get(&format!("{tr}::{name}")).copied())
    }
}
