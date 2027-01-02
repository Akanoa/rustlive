//! `blank EVERY FROM FILE..`: every EVERYth function gets `{ unimplemented!() }`, on as many lines as it had, and is printed.
//! For `projects/new.py`.
use syn::{spanned::Spanned, visit::Visit};
struct V { l: Vec<(String, (usize, usize), (usize, usize))>, test: usize }
fn cfg_test(a: &[syn::Attribute]) -> bool { a.iter().any(|a| { let s = quote::quote!(#a).to_string(); s.contains("test") }) }
impl V { fn one(&mut self, a: &[syn::Attribute], s: &syn::Signature, b: &syn::Block) {
    if self.test > 0 || cfg_test(a) || s.constness.is_some() || s.ident == "main" || b.stmts.is_empty() { return; }
    let r = &s.output; let r = quote::quote!(#r).to_string(); if r.contains("impl ") { return; }
    let p = b.span(); let (x, y) = (p.start(), p.end()); self.l.push((s.ident.to_string(), (x.line, x.column), (y.line, y.column)));
} }
impl<'a> Visit<'a> for V {
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) { let t = cfg_test(&m.attrs); self.test += t as usize; syn::visit::visit_item_mod(self, m); self.test -= t as usize; }
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) { self.one(&f.attrs, &f.sig, &f.block); }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) { self.one(&f.attrs, &f.sig, &f.block); }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) { if let Some(b) = &f.default { self.one(&f.attrs, &f.sig, b); } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (every, from): (usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap()); let mut n = 0;
    for f in &a[3..] {
        let Ok(t) = std::fs::read_to_string(f) else { continue }; let Ok(x) = syn::parse_file(&t) else { continue };
        let mut v = V { l: vec![], test: cfg_test(&x.attrs) as usize }; v.visit_file(&x);
        let lines: Vec<&str> = t.split('\n').collect(); let at = |p: (usize, usize)| lines[..p.0 - 1].iter().map(|l| l.len() + 1).sum::<usize>() + lines[p.0 - 1].char_indices().nth(p.1).map_or(lines[p.0 - 1].len(), |c| c.0);
        let mut out = t.clone(); let mut done = vec![];
        for (name, x, y) in &v.l { n += 1; if n % every != from { continue; } done.push((at(*x), at(*y), name, y.0 - x.0)); }
        for (x, y, name, k) in done.iter().rev() { out.replace_range(*x..*y, &format!("{{ unimplemented!() {}}}", "\n".repeat(*k))); println!("{f}\t{name}"); }
        if !done.is_empty() { std::fs::write(f, out).unwrap(); }
    }
}
