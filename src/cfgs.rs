//! `#[cfg(..)]`, `#[cfg_attr(..)]` and `cfg!(..)`: what this build leaves out is gone right after
//! parsing, wherever it is written, as with rustc. Nothing after this has to think of it.
use quote::ToTokens;
use std::collections::HashSet;
use syn::{punctuated::Punctuated, visit_mut::{self, VisitMut}, *};

/// What rustc was told, one per line: `unix`, `feature = "color"`. Without that, only what every
/// build for this machine has in common is known.
#[derive(Clone, Default)]
pub struct Cfgs { on: Option<HashSet<String>>, test: Option<bool> }
fn one(m: &Meta) -> String { m.to_token_stream().to_string() }
impl Cfgs {
    pub fn read(text: &str, test: Option<bool>) -> Cfgs { Cfgs { on: Some(text.lines().filter_map(|l| parse_str::<Meta>(l.trim()).ok()).map(|m| one(&m)).collect()).filter(|s: &HashSet<String>| !s.is_empty()), test } }
    /// Is it so in this build? `None`: we cannot tell.
    pub fn is(&self, m: &Meta) -> Option<bool> {
        let list = |l: &MetaList| l.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated).map(|l| l.iter().map(|m| self.is(m)).collect::<Vec<_>>()).unwrap_or(vec![None]);
        match m {
            Meta::List(l) if l.path.is_ident("not") => list(l).first().copied().flatten().map(|b| !b),
            Meta::List(l) if l.path.is_ident("any") => { let l = list(l); if l.contains(&Some(true)) { Some(true) } else if l.contains(&None) { None } else { Some(false) } }
            Meta::List(l) if l.path.is_ident("all") => { let l = list(l); if l.contains(&Some(false)) { Some(false) } else if l.contains(&None) { None } else { Some(true) } }
            Meta::List(_) => None,
            Meta::Path(p) if p.is_ident("test") => self.test,
            Meta::Path(p) if p.is_ident("true") => Some(true),
            Meta::Path(p) if p.is_ident("false") => Some(false),
            m if self.on.is_some() => self.on.as_ref().map(|s| s.contains(&one(m))),
            Meta::Path(p) if p.is_ident("unix") => Some(cfg!(unix)),
            Meta::Path(p) if p.is_ident("windows") => Some(cfg!(windows)),
            Meta::NameValue(n) => { let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &n.value else { return None }; if n.path.is_ident("target_os") { Some(s.value() == std::env::consts::OS) } else if n.path.is_ident("target_arch") { Some(s.value() == std::env::consts::ARCH) } else { None } }
            _ => None,
        }
    }
    /// `Some(false)`: this is not part of the build. `None`: nobody knows.
    fn stays(&self, a: &[Attribute]) -> Option<bool> { let mut r = Some(true); for a in a.iter().filter(|a| a.path().is_ident("cfg")) { match a.parse_args::<Meta>().ok().and_then(|m| self.is(&m)) { Some(true) => {} Some(false) => return Some(false), None => r = None } } r }
    pub fn off(&self, a: &[Attribute]) -> bool { self.stays(a) == Some(false) }
    /// `strict`: a function with something in it that may or may not be there cannot be interpreted.
    pub fn prune(&self, f: &mut File, strict: bool) { Pruner { c: self, strict, deep: 0, open: false }.visit_file_mut(f); }
}

macro_rules! attrs { ($e:expr, $t:ident; $($v:ident)*) => { match $e { $($t::$v(x) => &x.attrs[..],)* _ => &[] } } }
fn of_expr(e: &Expr) -> &[Attribute] { attrs!(e, Expr; Array Assign Async Await Binary Block Break Call Cast Closure Const Continue Field ForLoop Group If Index Infer Let Lit Loop Macro Match MethodCall Paren Path Range RawAddr Reference Repeat Return Struct Try TryBlock Tuple Unary Unsafe While Yield) }
fn of_item(e: &Item) -> &[Attribute] { attrs!(e, Item; Const Enum ExternCrate Fn ForeignMod Impl Macro Mod Static Struct Trait TraitAlias Type Union Use) }
fn of_stmt(s: &Stmt) -> &[Attribute] { match s { Stmt::Local(l) => &l.attrs, Stmt::Item(i) => of_item(i), Stmt::Expr(e, _) => of_expr(e), Stmt::Macro(m) => &m.attrs } }

struct Pruner<'a> { c: &'a Cfgs, strict: bool, deep: usize, open: bool }
impl Pruner<'_> {
    fn keep(&mut self, a: &[Attribute]) -> bool { if a.is_empty() { return true; } let s = self.c.stays(a); if s.is_none() && self.deep > 0 { self.open = true; } s != Some(false) }
    fn list<T, P: Default>(&mut self, l: &mut Punctuated<T, P>, of: impl Fn(&T) -> &[Attribute]) { if l.iter().any(|x| !of(x).is_empty()) { *l = std::mem::take(l).into_iter().filter(|x| self.keep(of(x))).collect(); } }
    fn vec<T>(&mut self, l: &mut Vec<T>, of: impl Fn(&T) -> &[Attribute]) { if l.iter().any(|x| !of(x).is_empty()) { l.retain(|x| self.keep(of(x))); } }
}
impl VisitMut for Pruner<'_> {
    fn visit_attributes_mut(&mut self, l: &mut Vec<Attribute>) {
        while let Some(i) = l.iter().position(|a| a.path().is_ident("cfg_attr")) {
            let Ok(m) = l[i].parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else { l.remove(i); continue };
            let mut m = m.into_iter(); let on = m.next().and_then(|c| self.c.is(&c));
            let more: Vec<Attribute> = if on == Some(true) { m.map(|m| parse_quote!(#[#m])).collect() } else { vec![] };
            l.splice(i..i + 1, more);
        }
    }
    fn visit_file_mut(&mut self, f: &mut File) { self.vec(&mut f.items, of_item); visit_mut::visit_file_mut(self, f); }
    fn visit_item_mod_mut(&mut self, m: &mut ItemMod) { if let Some((_, l)) = &mut m.content { self.vec(l, of_item); } visit_mut::visit_item_mod_mut(self, m); }
    fn visit_item_impl_mut(&mut self, m: &mut ItemImpl) { self.vec(&mut m.items, |i| match i { ImplItem::Fn(x) => &x.attrs, ImplItem::Const(x) => &x.attrs, ImplItem::Type(x) => &x.attrs, ImplItem::Macro(x) => &x.attrs, _ => &[] }); visit_mut::visit_item_impl_mut(self, m); }
    fn visit_item_trait_mut(&mut self, m: &mut ItemTrait) { self.vec(&mut m.items, |i| match i { TraitItem::Fn(x) => &x.attrs, TraitItem::Const(x) => &x.attrs, TraitItem::Type(x) => &x.attrs, TraitItem::Macro(x) => &x.attrs, _ => &[] }); visit_mut::visit_item_trait_mut(self, m); }
    fn visit_item_enum_mut(&mut self, m: &mut ItemEnum) { self.list(&mut m.variants, |v| &v.attrs); visit_mut::visit_item_enum_mut(self, m); }
    fn visit_fields_named_mut(&mut self, m: &mut FieldsNamed) { self.list(&mut m.named, |v| &v.attrs); visit_mut::visit_fields_named_mut(self, m); }
    fn visit_fields_unnamed_mut(&mut self, m: &mut FieldsUnnamed) { self.list(&mut m.unnamed, |v| &v.attrs); visit_mut::visit_fields_unnamed_mut(self, m); }
    fn visit_generics_mut(&mut self, m: &mut Generics) { self.list(&mut m.params, |p| match p { GenericParam::Lifetime(x) => &x.attrs, GenericParam::Type(x) => &x.attrs, GenericParam::Const(x) => &x.attrs }); visit_mut::visit_generics_mut(self, m); }
    fn visit_signature_mut(&mut self, m: &mut Signature) { self.list(&mut m.inputs, |a| match a { FnArg::Receiver(x) => &x.attrs, FnArg::Typed(x) => &x.attrs }); visit_mut::visit_signature_mut(self, m); }
    fn visit_block_mut(&mut self, b: &mut Block) {
        self.deep += 1; self.vec(&mut b.stmts, of_stmt); visit_mut::visit_block_mut(self, b); self.deep -= 1;
        if self.deep == 0 && std::mem::take(&mut self.open) && self.strict { b.stmts.insert(0, parse_quote!(cfg!(unknown());)); }
    }
    fn visit_expr_match_mut(&mut self, m: &mut ExprMatch) { self.vec(&mut m.arms, |a| &a.attrs); visit_mut::visit_expr_match_mut(self, m); }
    fn visit_expr_array_mut(&mut self, m: &mut ExprArray) { self.list(&mut m.elems, of_expr); visit_mut::visit_expr_array_mut(self, m); }
    fn visit_expr_tuple_mut(&mut self, m: &mut ExprTuple) { self.list(&mut m.elems, of_expr); visit_mut::visit_expr_tuple_mut(self, m); }
    fn visit_expr_call_mut(&mut self, m: &mut ExprCall) { self.list(&mut m.args, of_expr); visit_mut::visit_expr_call_mut(self, m); }
    fn visit_expr_method_call_mut(&mut self, m: &mut ExprMethodCall) { self.list(&mut m.args, of_expr); visit_mut::visit_expr_method_call_mut(self, m); }
    fn visit_expr_struct_mut(&mut self, m: &mut ExprStruct) { self.list(&mut m.fields, |f| &f.attrs); visit_mut::visit_expr_struct_mut(self, m); }
    fn visit_pat_struct_mut(&mut self, m: &mut PatStruct) { self.list(&mut m.fields, |f| &f.attrs); visit_mut::visit_pat_struct_mut(self, m); }
}

#[test]
fn what_this_build_leaves_out() {
    let c = Cfgs::read("unix\nfeature=\"a\"\n", Some(false));
    let mut f: File = parse_str(r#"
        #[cfg(feature = "b")] fn f() -> u32 { 1 }
        #[cfg_attr(feature = "a", derive(Debug), derive(Clone))] #[cfg_attr(test, derive(PartialEq))] struct S { #[cfg(windows)] a: u32, b: u32 }
        const L: &[u32] = &[#[cfg(feature = "a")] 1, #[cfg(not(feature = "a"))] 2];
        fn g(#[cfg(windows)] x: u32) -> u32 { #[cfg(all(unix, not(test)))] { match 1 { #[cfg(windows)] 1 => 2, _ => 3 } } #[cfg(windows)] { 4 } }
    "#).unwrap();
    c.prune(&mut f, true);
    let want: File = parse_str(r#"
        #[derive(Debug)] #[derive(Clone)] struct S { b: u32 }
        const L: &[u32] = &[#[cfg(feature = "a")] 1];
        fn g() -> u32 { #[cfg(all(unix, not(test)))] { match 1 { _ => 3 } } }
    "#).unwrap();
    assert_eq!(f.to_token_stream().to_string().replace(" ,", ""), want.to_token_stream().to_string().replace(" ,", ""));
    let c = Cfgs::default(); let mut f: File = parse_str(r#"fn g() { h(#[cfg(feature = "x")] 1) }"#).unwrap(); c.prune(&mut f, true);
    assert_eq!(f.to_token_stream().to_string(), "fn g () { cfg ! (unknown ()) ; h (# [cfg (feature = \"x\")] 1) }");
}
