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
fn seen(f: &Path) -> String { stamp(f).map_or_else(|| "-".into(), stamp_text) }
fn inside(f: &Path) -> String { std::fs::read(f).map_or_else(|_| "-".into(), |t| format!("{:x}", crate::ws::hash(&t))) }
/// Only one at a time may write here. Until the file is dropped, or whoever has it ends.
pub fn turn(ws: &Ws) -> Result<std::fs::File, String> { let f = lock(ws, "turn")?; if f.try_lock().is_err() { eprintln!("[rustlive] waiting for another one that builds here"); f.lock().map_err(|e| e.to_string())?; } Ok(f) }
fn lock(ws: &Ws, name: &str) -> Result<std::fs::File, String> { std::fs::create_dir_all(&ws.out).and_then(|_| std::fs::File::create(ws.out.join(name))).map_err(|e| format!("{}: {e}", ws.out.display())) }
/// Held by the one that builds after plain cargo has run the tests. `None`: there is one.
pub fn later(ws: &Ws) -> Option<std::fs::File> { let f = lock(ws, "later").ok()?; f.try_lock().ok()?; Some(f) }
/// The copy is about to change.
pub fn forget(ws: &Ws) { let _ = std::fs::remove_file(note(ws)); }
/// It is complete, and `base` is the source that it was made from. `before`: from when nobody had looked at anything yet.
pub fn made(ws: &Ws, before: &str) { let _ = std::fs::write(note(ws), before); }
pub fn now(ws: &Ws, who: &str, base: &str) -> String { let mut s = format!("{who}\n{base}\n"); for f in around(ws) { s += &format!("{}\t{}\t{}\n", f.display(), seen(&f), inside(&f)); } s }

/// The folder with the source as it was built, and whether that is still the same. An error if more has changed than functions
/// that no test is in: what.
pub fn only_functions(ws: &Ws, who: &str) -> Result<(PathBuf, bool), String> {
    let was = std::fs::read_to_string(note(ws)).unwrap_or_default();
    let Some(base) = was.lines().nth(1) else { return Err("there is no build yet".into()) };
    if was.lines().next() != Some(who) { return Err("rustlive or rustc is another one".into()); }
    let short = |f: &Path| f.strip_prefix(&ws.root).unwrap_or(f).display().to_string();
    let mut old: std::collections::BTreeMap<&str, (&str, &str)> = was.lines().skip(2).filter_map(|l| { let mut l = l.split('\t'); Some((l.next()?, (l.next()?, l.next()?))) }).collect();
    for f in around(ws) {
        // Only touched is the same.
        match old.remove(&*f.to_string_lossy()) { Some((at, text)) if seen(&f) == at || inside(&f) == text => {} _ => return Err(format!("{} changed", short(&f))) }
    }
    if let Some(f) = old.keys().next() { return Err(format!("{} is gone", short(Path::new(f)))); }
    let (at, mut same) = (ws.out.join(base), true);
    for u in &ws.units { same &= unit(ws, u, &at)?; }
    Ok((at, same))
}
fn unit(ws: &Ws, u: &Unit, base: &Path) -> Result<bool, String> {
    let (src, old) = (ws.src(u), base.join(&u.at).join("src"));
    let names = |d: &Path| { let mut l = vec![]; files(d, &mut l); l.iter().filter_map(|f| f.strip_prefix(d).ok().map(|f| f.to_path_buf())).collect::<BTreeSet<_>>() };
    let (now, was) = (names(&src), names(&old));
    // A new file is not part of the program yet, and one that is gone still is.
    if let Some(f) = now.symmetric_difference(&was).next() { return Err(format!("{} is {}", f.display(), if now.contains(f) { "new" } else { "gone" })); }
    let known = std::fs::read_to_string(base.join(&u.at).join("stamps.txt")).unwrap_or_default();
    let known: std::collections::HashMap<&str, &str> = known.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut same = true;
    let macros = std::cell::OnceCell::new(); let macros = || macros.get_or_init(|| (ws.macros(u, &|u| ws.src(u)), ws.macros(u, &|u| base.join(&u.at).join("src"))));
    // Another macro is another text for everybody who uses it.
    let touched = |f: &PathBuf| !known.get(&*f.to_string_lossy()).is_some_and(|k| stamp(&src.join(f)).is_some_and(|s| *k == stamp_text(s)));
    let any = |f: &Path| [&src, &old].iter().any(|d| std::fs::read_to_string(d.join(f)).is_ok_and(|t| t.contains("macro_rules!")));
    let theirs = ws.units.iter().filter(|k| u.kin.contains(&k.name)).any(|k| crate::macros::Macros::exports(&ws.src(k)) != std::fs::read_to_string(base.join("kin").join(format!("{}.macros", k.name))).unwrap_or_default());
    let all = (theirs || now.iter().any(|f| touched(f) && any(f))) && { let (a, b) = macros(); a.says() != b.says() };
    let left = if all { let l: Vec<(String, String)> = now.iter().map(|f| (f.to_string_lossy().replace('\\', "/"), std::fs::read_to_string(old.join(f)).unwrap_or_default())).collect(); let (_, b) = macros(); b.left(l.iter().map(|(f, t)| (f.clone(), t.as_str()))) } else { Default::default() };
    if all { let (a, b) = macros(); let (a, b) = (a.says(), b.says()); if let Some(x) = a.iter().filter(|x| !b.contains(x)).chain(b.iter().filter(|x| !a.contains(x))).find(|x| left.contains(x.1)) { return Err(format!("the macro {} changed", x.1)); } }
    for f in now {
        if !all && known.get(&*f.to_string_lossy()).is_some_and(|k| stamp(&src.join(&f)).is_some_and(|s| *k == stamp_text(s))) { continue; }
        let (new, was) = (std::fs::read_to_string(src.join(&f)).unwrap_or_default(), std::fs::read_to_string(old.join(&f)).unwrap_or_default());
        if new == was { continue; }
        let new = macros().0.write_out(&f.to_string_lossy().replace('\\', "/"), &new).map_or(new, |x| x.0);
        if new == was { continue; }
        same = false;
        match (compiled(&new, &left, all), compiled(&was, &left, all)) { (Some(a), Some(b)) if a == b => {} (None, _) => return Err(format!("{} has a syntax error", f.display())), _ => return Err(format!("tests or macros in {} changed", f.display())) }
    }
    Ok(same)
}
/// What only a build brings into the tests: themselves, what is only there for them, and what macros make outside of functions.
/// `left`: macros of the project that are still used as one. The others are written out where they are used.
pub(crate) fn compiled(text: &str, left: &std::collections::HashSet<String>, all: bool) -> Option<String> {
    use syn::visit::{self, Visit};
    use quote::ToTokens;
    struct Of<'l>(String, &'l std::collections::HashSet<String>, bool);
    fn test(a: &syn::Attribute) -> bool { a.path().segments.last().is_some_and(|s| s.ident.to_string().contains("test")) || (a.path().is_ident("cfg") || a.path().is_ident("cfg_attr")) && crate::prog::idents(a.meta.to_token_stream()).iter().any(|i| i == "test") }
    impl Of<'_> { fn put(&mut self, t: impl ToTokens) { self.0 += &t.to_token_stream().to_string(); self.0.push('\n'); } }
    impl<'a> Visit<'a> for Of<'_> {
        fn visit_item(&mut self, i: &'a syn::Item) {
            if let syn::Item::Macro(m) = i { if let (true, Some(n)) = (self.2, &m.ident) { if m.mac.path.is_ident("macro_rules") && !self.1.contains(&n.to_string()) { return; } } }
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
    let f = syn::parse_file(text).ok()?; let mut o = Of(String::new(), left, all);
    for a in f.attrs.iter().filter(|a| test(a)) { o.put(a); }
    o.visit_file(&f); Some(o.0)
}

#[cfg(test)]
mod tests {
    fn compiled(t: &str) -> Option<String> { super::compiled(t, &Default::default(), false) }
    #[test] fn only_what_a_build_brings() {
        let a = compiled("fn f() -> u8 { 1 }\nimpl X { fn g(&self) { h(1) } }\n#[cfg(test)]\nmod t { #[test] fn x() { assert_eq!(super::f(), 1) } }").unwrap();
        assert_eq!(compiled("// more\nfn f() -> u8 { let x = 2; x }\nfn new() {}\nimpl X { fn g(&self) { h(2) } }\n#[cfg(test)]\nmod t { /* the same */ #[test] fn x() { assert_eq!(super::f(), 1) } }").unwrap(), a);
        for b in ["fn f() -> u8 { 1 }\n#[cfg(test)]\nmod t { #[test] fn x() { assert_eq!(super::f(), 2) } }", "#[tokio::test] async fn y() {}", "cases!(a, b);", "impl X { #[cfg(test)] fn only(&self) {} }", "mod a { mod tests { fn z() {} } }"] { assert_ne!(compiled(b).unwrap(), a, "{b}"); assert!(!compiled(b).unwrap().is_empty(), "{b}"); }
        assert!(compiled("fn f( {").is_none());
    }
}
