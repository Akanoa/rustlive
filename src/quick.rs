//! `rustlive hybrid <dir> test` after an edit, without building anything. The tests that are there
//! find out what is different by themselves, and interpret it. Before the first one starts, they
//! say if that does not work, and then everything is built as usual.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use crate::ws::{Unit, Ws};
use crate::{files, stamp, stamp_text};

fn note(ws: &Ws) -> PathBuf { ws.out.join("made.txt") }
/// What the copy was made from, apart from the source that can be edited: another one of these, and it has to be made again.
fn around(ws: &Ws) -> Vec<PathBuf> {
    let mut l = vec![ws.root.join("Cargo.toml"), ws.root.join("Cargo.lock")];
    for u in &ws.units { let d = ws.root.join(&u.at); l.push(d.join("Cargo.toml")); l.push(d.join("build.rs")); for x in ["tests", "examples", "benches"] { files(&d.join(x), &mut l); } }
    for (d, _) in &ws.others { l.push(d.join("Cargo.toml")); l.push(d.join("build.rs")); files(&d.join("src"), &mut l); }
    l.sort(); l.dedup(); l
}
fn told(ws: &Ws, who: &str, base: &str) -> String { let mut s = format!("{who}\n{base}\n"); for f in around(ws) { s += &format!("{}\t{}\n", f.display(), stamp(&f).map_or_else(|| "-".into(), stamp_text)); } s }
/// The copy is about to change.
pub fn forget(ws: &Ws) { let _ = std::fs::remove_file(note(ws)); }
/// It is complete, and `base` is the source that it was made from. `before`: from when nobody had looked at anything yet.
pub fn made(ws: &Ws, before: &str) { let _ = std::fs::write(note(ws), before); }
pub fn now(ws: &Ws, who: &str, base: &str) -> String { told(ws, who, base) }

/// The folder with the source as it was built, and whether that is still the same. Nothing if more has changed than functions
/// that no test is in.
pub fn only_functions(ws: &Ws, who: &str) -> Option<(PathBuf, bool)> {
    let was = std::fs::read_to_string(note(ws)).ok()?;
    let base = was.lines().nth(1)?;
    if was != told(ws, who, base) { return None; }
    let (at, mut same) = (ws.out.join(base), true);
    for u in &ws.units { same &= unit(ws, u, &at)?; }
    Some((at, same))
}
fn unit(ws: &Ws, u: &Unit, base: &Path) -> Option<bool> {
    let (src, old) = (ws.src(u), base.join(&u.at).join("src"));
    let names = |d: &Path| { let mut l = vec![]; files(d, &mut l); l.iter().filter_map(|f| f.strip_prefix(d).ok().map(|f| f.to_path_buf())).collect::<BTreeSet<_>>() };
    let (now, was) = (names(&src), names(&old));
    // A new file is not part of the program yet, and one that is gone still is.
    if now != was { return None; }
    let known = std::fs::read_to_string(base.join(&u.at).join("stamps.txt")).ok()?;
    let known: std::collections::HashMap<&str, &str> = known.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut same = true;
    for f in now {
        if known.get(&*f.to_string_lossy()).is_some_and(|k| stamp(&src.join(&f)).is_some_and(|s| *k == stamp_text(s))) { continue; }
        let (new, was) = (std::fs::read_to_string(src.join(&f)).ok()?, std::fs::read_to_string(old.join(&f)).ok()?);
        if new == was { continue; }
        same = false;
        if compiled(&new)? != compiled(&was)? { return None; }
    }
    Some(same)
}
/// What only a build brings into the tests: themselves, what is only there for them, and what macros make outside of functions.
fn compiled(text: &str) -> Option<String> {
    use syn::visit::{self, Visit};
    use quote::ToTokens;
    struct Of(String);
    fn test(a: &syn::Attribute) -> bool { a.path().segments.last().is_some_and(|s| s.ident.to_string().contains("test")) || (a.path().is_ident("cfg") || a.path().is_ident("cfg_attr")) && crate::prog::idents(a.meta.to_token_stream()).iter().any(|i| i == "test") }
    impl Of { fn put(&mut self, t: impl ToTokens) { self.0 += &t.to_token_stream().to_string(); self.0.push('\n'); } }
    impl<'a> Visit<'a> for Of {
        fn visit_item(&mut self, i: &'a syn::Item) {
            let a = match i { syn::Item::Fn(x) => &x.attrs, syn::Item::Mod(x) => &x.attrs, syn::Item::Impl(x) => &x.attrs, syn::Item::Struct(x) => &x.attrs, syn::Item::Enum(x) => &x.attrs, syn::Item::Const(x) => &x.attrs, syn::Item::Static(x) => &x.attrs, syn::Item::Use(x) => &x.attrs, syn::Item::Trait(x) => &x.attrs, syn::Item::Type(x) => &x.attrs, _ => &vec![] };
            if matches!(i, syn::Item::Macro(_)) || a.iter().any(test) { return self.put(i); }
            // `mod tests` is one, also without the attribute.
            if let syn::Item::Mod(m) = i { if m.ident == "tests" { return self.put(i); } }
            visit::visit_item(self, i);
        }
        fn visit_impl_item(&mut self, i: &'a syn::ImplItem) { let a = match i { syn::ImplItem::Fn(x) => &x.attrs, syn::ImplItem::Const(x) => &x.attrs, _ => &vec![] }; if matches!(i, syn::ImplItem::Macro(_)) || a.iter().any(test) { return self.put(i); } visit::visit_impl_item(self, i); }
        // What is in a function is for the interpreter.
        fn visit_block(&mut self, _: &'a syn::Block) {}
    }
    let f = syn::parse_file(text).ok()?; let mut o = Of(String::new());
    for a in f.attrs.iter().filter(|a| test(a)) { o.put(a); }
    o.visit_file(&f); Some(o.0)
}

#[cfg(test)]
mod tests {
    use super::compiled;
    #[test] fn only_what_a_build_brings() {
        let a = compiled("fn f() -> u8 { 1 }\nimpl X { fn g(&self) { h(1) } }\n#[cfg(test)]\nmod t { #[test] fn x() { assert_eq!(super::f(), 1) } }").unwrap();
        assert_eq!(compiled("// more\nfn f() -> u8 { let x = 2; x }\nfn new() {}\nimpl X { fn g(&self) { h(2) } }\n#[cfg(test)]\nmod t { /* the same */ #[test] fn x() { assert_eq!(super::f(), 1) } }").unwrap(), a);
        for b in ["fn f() -> u8 { 1 }\n#[cfg(test)]\nmod t { #[test] fn x() { assert_eq!(super::f(), 2) } }", "#[tokio::test] async fn y() {}", "cases!(a, b);", "impl X { #[cfg(test)] fn only(&self) {} }", "mod a { mod tests { fn z() {} } }"] { assert_ne!(compiled(b).unwrap(), a, "{b}"); assert!(!compiled(b).unwrap().is_empty(), "{b}"); }
        assert!(compiled("fn f( {").is_none());
    }
}
