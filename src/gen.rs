//! Generates the hybrid build of a crate, in `target/rustlive/app`:
//!  1. `cargo check` a copy of the crate and have rustc dump the type of every
//!     expression and call;
//!  2. write one typed wrapper per distinct call into compiled code, conversions
//!     for the app's own types, and an "edited?" check at each function's entry;
//!  3. let rustc check the result, dropping wrappers it rejects.
//! The crate's own sources are never touched.
use crate::eval::M;
use crate::prog::{ty_name, FnE, Prog};
use crate::{files, module, parse, BROKEN};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::{Lifetime, TypePath, TypeReference};
use syn::{Fields, FnArg, GenericParam, Item, ReturnType, Signature, Type, Visibility};

pub struct Summary { pub fns: usize, pub entry: usize, pub types: usize, pub calls: usize, pub consts: usize, pub dropped: usize }
type Res<X> = Result<X, String>;
fn io<X>(r: std::io::Result<X>, what: &Path) -> Res<X> { r.map_err(|e| format!("{}: {e}", what.display())) }

// ---- reading rustc's dump ----

#[derive(Clone, Debug)]
struct Call { file: String, line: usize, col: usize, params: Vec<String>, ret: String, path: String }
#[derive(Clone, Debug)]
struct Named { ty: String, out: String }
#[derive(Clone, Debug)]
struct Konst { file: String, line: usize, col: usize, ty: String, path: String }

/// Splits at `sep` outside any brackets. `->` is not a closing bracket.
fn split(s: &str, sep: char) -> Vec<String> {
    let (mut d, mut out, mut cur, mut prev) = (0i32, vec![], String::new(), ' ');
    for c in s.chars() {
        match c { '<' | '(' | '[' | '{' => d += 1, '>' if prev == '-' || prev == '=' => {} '>' | ')' | ']' | '}' => d -= 1, _ => {} }
        if c == sep && d == 0 { out.push(cur.trim().to_string()); cur.clear(); } else { cur.push(c); }
        prev = c;
    }
    if !cur.trim().is_empty() { out.push(cur.trim().to_string()); }
    out
}
/// Index just past the bracket that closes the one at `i`.
fn close(s: &str, i: usize) -> Option<usize> {
    let (mut d, mut prev) = (0i32, ' ');
    for (k, c) in s[i..].char_indices() {
        match c { '<' | '(' | '[' | '{' => d += 1, '>' if prev == '-' || prev == '=' => {} '>' | ')' | ']' | '}' => { d -= 1; if d == 0 { return Some(i + k + c.len_utf8()); } } _ => {} }
        prev = c;
    }
    None
}
fn span(s: &str) -> Option<(String, usize, usize)> { let mut p = s.split(':'); Some((p.next()?.to_string(), p.next()?.trim().parse().ok()?, p.next()?.trim().parse().ok()?)) }

/// Closure position to parameter types and result.
type Closures = HashMap<String, (Vec<String>, String)>;
fn read_dump(dir: &Path) -> Res<(Vec<Call>, Vec<Konst>, Vec<Named>, Closures)> {
    let (mut calls, mut consts, mut futs, mut clos) = (vec![], vec![], vec![], HashMap::new());
    let mut l: Vec<PathBuf> = io(std::fs::read_dir(dir), dir)?.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".mir")).collect();
    l.sort();
    for f in l {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let (mut locals, mut last, mut at): (HashMap<&str, &str>, &str, Option<(String, usize, usize)>) = (HashMap::new(), "", None);
        for line in text.lines() {
            let t = line.trim_start();
            if line.starts_with("fn ") { if let Some(i) = line.find("(_1: ") { if let Some(e) = close(line, i) {
                let l: Vec<String> = split(&line[i + 1..e - 1], ',').into_iter().filter_map(|p| p.split_once(": ").map(|x| x.1.to_string())).collect();
                if let Some(c) = l[0].find("{closure@").map(|k| l[0][k..].to_string()) { clos.insert(c, (l[1..].to_vec(), line[e..].trim().trim_start_matches("->").trim().trim_end_matches('{').trim().to_string())); }
            } } }
            if let Some(r) = t.strip_prefix("// + span: ") { at = span(r); continue; }
            if let Some(r) = t.strip_prefix("// + const_: Const { ty: ") {
                let Some((file, line, col)) = at.clone().filter(|a| a.0.starts_with("src/") || r.contains("::write_fmt}")) else { continue };
                let r = r.strip_prefix("for<").and_then(|x| x.split_once("> ").map(|x| x.1)).unwrap_or(r);
                if let Some(sig) = r.strip_prefix("fn(") {
                    let Some(e) = close(&format!("({sig}"), 0) else { continue };
                    let (params, rest) = (&sig[..e - 2], &sig[e - 1..]);
                    let Some(b) = rest.rfind("}, val: ") else { continue };
                    // `-> RET {PATH}`: the path is the last braces group.
                    let body = &rest[..b + 1];
                    let mut k = 0; let mut found = None;
                    while let Some(i) = body[k..].find('{') { let i = k + i; match close(body, i) { Some(e) if e == body.len() => { found = Some(i); break; } Some(e) => k = e, None => break } }
                    let Some(i) = found else { continue };
                    let path = body[i + 1..body.len() - 1].to_string();
                    let mut ret = body[..i].trim().strip_prefix("->").unwrap_or("()").trim().to_string();
                    // The destination's type has associated types resolved.
                    if let Some((d, c)) = last.split_once(" = ") { if c.starts_with(&format!("{path}(")) { if let Some(t) = locals.get(d) { ret = t.to_string(); } } }
                    if let Some(t) = path.strip_prefix('<').and_then(|p| p.strip_suffix(" as std::future::Future>::poll")) { if let Some(o) = ret.strip_prefix("std::task::Poll<").and_then(|r| r.strip_suffix('>')) { if !t.contains('{') && !t.contains("impl ") && !t.contains("Box<dyn ") { futs.push(Named { ty: t.into(), out: o.into() }); } } }
                    calls.push(Call { file, line, col, params: split(params, ','), ret, path });
                } else if let Some((ty, v)) = r.split_once(", val: Unevaluated(") {
                    if let Some(p) = split(v, ',').first() { consts.push(Konst { file, line, col, ty: ty.into(), path: p.clone() }); }
                }
                continue;
            }
            if let Some(r) = t.strip_prefix("let mut ").or(t.strip_prefix("let ")) { if let Some((n, r)) = r.split_once(": ") { if let Some(i) = r.rfind("; ") { locals.insert(n, r[..i].trim_end_matches(';')); } } continue; }
            if t.starts_with('_') {
                last = t;
                // A unit struct used as a value: `_3 = rand::distributions::Alphanumeric;`
                if let Some((d, r)) = t.split_once(" = ") { if let Some((v, c)) = r.split_once(';') { if v.contains("::") && v.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':') {
                    if let (Some(ty), Some((_, s))) = (locals.get(d), c.split_once(" at ")) { if let Some((file, line, col)) = span(s).filter(|s| s.0.starts_with("src/")) { if *ty == v || v.rsplit_once("::").map_or(false, |x| last_seg(x.0) == last_seg(ty)) { consts.push(Konst { file, line, col, ty: ty.to_string(), path: v.into() }); } } }
                } } }
            }
        }
    }
    Ok((calls, consts, futs, clos))
}

// ---- types ----

struct Names<'a> { top: HashSet<String>, generics: HashSet<String>, alias: &'a HashMap<(String, String), String> }

/// Turns a type as rustc prints it into one we can write down. What has no name
/// (closures, query rows, type parameters) becomes `Dyn`.
fn clean(s: &str, n: &Names<'_>, callee: bool) -> Option<String> {
    let mut s = s.replace("'{erased}", "'static");
    while let Some(i) = s.find("for<'") { let e = close(&s, i + 3)?; s.replace_range(i..e, ""); }
    // `some::module::<impl Type>::f` is how rustc prints an impl far from its type.
    while let Some(i) = s.find("::<impl ") {
        let e = close(&s, i + 2)?;
        let inner = s[i + 8..e - 1].to_string();
        let b = s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>();
        s.replace_range(i - b..e, &match inner.split_once(" for ") { Some((t, me)) => format!("<{me} as {t}>"), None => format!("<{inner}>") });
    }
    while let Some(i) = s.find('{') {
        let mut e = close(&s, i)?;
        let b = s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>();
        if b == 0 && s[..i].ends_with(' ') { s.replace_range(i..e, ""); continue; } // the name of a function type
        while s[e..].starts_with("::") { let r = &s[e + 2..]; if r.starts_with('{') { e = close(&s, e + 2)?; } else { e += 2 + r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').map(|c| c.len_utf8()).sum::<usize>(); } }
        s.replace_range(i - b..e, if callee && s[i..].starts_with("{closure@") { "_" } else { "rustlive::rt::Dyn" });
    }
    while let Some(i) = s.find("impl ") {
        if i > 0 && s[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') { return None; }
        let (mut d, mut e, mut prev) = (0i32, s.len(), ' ');
        for (k, c) in s[i..].char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if prev == '-' => {} '>' | ')' | ']' => { d -= 1; if d < 0 { e = i + k; break; } } ',' if d == 0 => { e = i + k; break; } _ => {} } prev = c; }
        s.replace_range(i..e, "rustlive::rt::Dyn");
    }
    let t: TokenStream = s.parse().ok()?;
    let mut out = String::new();
    write_path(t, n, &mut out, callee);
    Some(out)
}
fn write_path(t: TokenStream, n: &Names<'_>, out: &mut String, callee: bool) {
    let mut colons = 0;
    let mut it = t.into_iter().peekable();
    while let Some(t) = it.next() {
        match t {
            TokenTree::Ident(i) => {
                let s = i.to_string();
                if colons < 2 && !out.ends_with('\'') {
                    let path = matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':');
                    if n.generics.contains(&s) && !path { out.push_str(" ::rustlive::rt::Dyn"); colons = 0; continue; }
                    if s == "rustlive" { out.push_str(" ::rustlive"); colons = 0; continue; }
                    let next = path.then(|| { let mut l = it.clone(); l.next(); l.next(); if let Some(TokenTree::Ident(i)) = l.next() { Some(i.to_string()) } else { None } }).flatten();
                    if let Some(a) = next.and_then(|x| n.alias.get(&(s.clone(), x))) { let _ = write!(out, " ::{s}::{a}"); it.next(); it.next(); it.next(); colons = 0; continue; }
                    if n.top.contains(&s) { out.push_str(" crate::"); } else if path && !matches!(s.as_str(), "crate" | "self" | "super") { out.push_str(" ::"); }
                }
                if out.ends_with(|c: char| c.is_alphanumeric() || c == '_') { out.push(' '); }
                if out.ends_with('\'') { out.push_str(if callee { "_" } else { "static" }); } else { out.push_str(&s); }
                colons = 0;
            }
            TokenTree::Punct(p) => { if p.as_char() == ':' { colons += 1 } else { colons = 0 } if out.ends_with('\'') { out.push('_'); } out.push(p.as_char()); }
            TokenTree::Literal(l) => { let _ = write!(out, " {l}"); colons = 0; }
            TokenTree::Group(g) => { let (a, b) = match g.delimiter() { Delimiter::Parenthesis => ("(", ")"), Delimiter::Bracket => ("[", "]"), _ => ("{", "}") }; out.push_str(a); write_path(g.stream(), n, out, callee); out.push_str(b); colons = 0; }
        }
    }
}
/// Turbofish may not name lifetimes that the call decides.
fn no_lifetimes(s: &str) -> String {
    let mut s = s.to_string();
    let mut k = 0;
    while let Some(i) = s.get(k..).and_then(|r| r.find("::<")) {
        let i = k + i + 2;
        let Some(e) = close(&s, i) else { break };
        let l: Vec<String> = split(&s[i + 1..e - 1], ',').into_iter().filter(|a| !a.starts_with('\'')).collect();
        s.replace_range(i - 2..e, &if l.is_empty() { String::new() } else { format!("::<{}>", l.join(", ")) });
        k = i.min(s.len());
    }
    s
}
/// Length of the `<...>` that ends `s`.
fn last_generics(s: &str) -> usize { let mut d = 0; let mut n = 0; for c in s.chars().rev() { n += c.len_utf8(); if c == '>' { d += 1 } else if c == '<' { d -= 1; if d == 0 { return n; } } } 0 }
fn last_seg(s: &str) -> &str { let mut e = s.len(); if s.ends_with('>') { let mut d = 0; for (i, c) in s.char_indices().rev() { if c == '>' { d += 1 } else if c == '<' { d -= 1; if d == 0 { e = i; break; } } } } s[..e].trim_end_matches(':').rsplit("::").next().unwrap().trim() }

fn args(t: &Type) -> Vec<Type> {
    if let Type::Path(p) = t { if let syn::PathArguments::AngleBracketed(a) = &p.path.segments.last().unwrap().arguments { return a.args.iter().filter_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(); } }
    vec![]
}
fn txt(t: &impl ToTokens) -> String { t.to_token_stream().to_string() }
fn elided(t: &impl ToTokens) -> String {
    fn go(t: TokenStream) -> TokenStream { let mut out = TokenStream::new(); let mut it = t.into_iter(); while let Some(t) = it.next() { match t { TokenTree::Punct(p) if p.as_char() == '\'' => { it.next(); out.extend(quote::quote!('_)); } TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream())))]), t => out.extend([t]) } } out }
    go(t.to_token_stream()).to_string()
}
/// `&T` becomes `&'static T`, everywhere in the type.
fn forever(t: &Type) -> String {
    fn go(t: TokenStream) -> TokenStream { let mut out = TokenStream::new(); let mut it = t.into_iter().peekable(); while let Some(t) = it.next() { let amp = matches!(&t, TokenTree::Punct(p) if p.as_char() == '&'); match t { TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream())))]), t => out.extend([t]) } if amp && !matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '\'') { out.extend(quote::quote!('static)); } } out }
    syn::parse2::<Type>(go(t.to_token_stream())).map_or_else(|_| fixed(t), |t| fixed(&t))
}
/// A borrowed value kept past the call has no owner here, so say `'static` and
/// rely on the wrapper being used only while the original lives.
fn fixed(t: &Type) -> String {
    fn go(t: TokenStream) -> TokenStream { let mut out = vec![]; let mut it = t.into_iter(); while let Some(t) = it.next() { match t { TokenTree::Punct(p) if p.as_char() == '\'' => { it.next(); out.extend(quote::quote!('static)); } TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), go(g.stream())); n.set_span(g.span()); out.push(TokenTree::Group(n)); } t => out.push(t) } } out.into_iter().collect() }
    go(t.to_token_stream()).to_string()
}
/// `fn(&str) -> String`, comparable between places that write it differently.
fn fn_norm(t: &Type) -> String { let Type::BareFn(f) = t else { return String::new() }; let n = |t: &Type| if matches!(t, Type::Reference(_)) { format!("&{}", crate::prog::norm(t)) } else { crate::prog::norm(t) }; format!("fn({})->{}", f.inputs.iter().map(|a| n(&a.ty)).collect::<Vec<_>>().join(","), if let ReturnType::Type(_, t) = &f.output { n(t) } else { "()".into() }) }
fn formatter(t: &Type) -> bool { matches!(t, Type::Reference(r) if r.mutability.is_some() && ty_name(&r.elem) == "Formatter") }
/// The call, with a real `Formatter` for the argument that needs one.
fn with_formatter<'a>(ts: impl Iterator<Item = &'a Type>, run: String) -> String { match ts.enumerate().find(|t| formatter(t.1)) { Some((i, _)) => format!("rt::formatting(&a{i}, |f| {run})?"), None => run } }
/// `Trait` in `dyn Trait + Send`.
fn dyn_name(t: &Type) -> String { match t { Type::Paren(p) => dyn_name(&p.elem), Type::Group(p) => dyn_name(&p.elem), Type::TraitObject(o) => o.bounds.iter().find_map(|b| if let syn::TypeParamBound::Trait(t) = b { Some(t.path.segments.last().unwrap().ident.to_string()) } else { None }).unwrap_or_default(), _ => String::new() } }
fn dynamic(t: &Type) -> bool { match t { Type::Paren(p) => dynamic(&p.elem), Type::Group(p) => dynamic(&p.elem), t => matches!(t, Type::TraitObject(_)) } }
fn boxed(t: &Type) -> bool { ty_name(t) == "Box" && !args(t).first().map_or(true, |a| matches!(a, Type::TraitObject(_) | Type::Slice(_)) || txt(a) == "str") }

/// Numbers, text and the like: the same type everywhere, nothing to find out.
fn prim(t: &Type) -> bool { matches!(t, Type::Path(p) if p.qself.is_none() && p.path.segments.len() == 1) && (crate::value::T::parse(&ty_name(t)).is_some() || matches!(ty_name(t).as_str(), "String" | "bool" | "char" | "f64" | "f32")) }
/// Expression of type `V` from `e: t`.
fn to_v(t: &Type, e: &str) -> String {
    let a = args(t);
    match t {
        Type::Paren(p) => return to_v(&p.elem, e), Type::Group(p) => return to_v(&p.elem, e),
        Type::Reference(r) if matches!(&*r.elem, Type::Slice(_)) && r.mutability.is_none() => { let Type::Slice(s) = &*r.elem else { unreachable!() }; return format!("arr({e}.iter().map(|x| {}).collect())", see(&s.elem, "x", "true")); }
        Type::Reference(r) if r.mutability.is_some() && !shape(&r.elem) && !boxed(&r.elem) => return format!("::rustlive::lent!({e}, false)"),
        Type::Reference(r) if matches!(ty_name(&r.elem).as_str(), "str" | "Path" | "OsStr") => return ref_v(&r.elem, e),
        Type::Reference(r) => return format!("{{ let x = {e}; {} }}", see(&r.elem, "(&*x)", if r.mutability.is_some() { "false" } else { "true" })),
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ {e}; V::Unit }}"),
        Type::Tuple(p) => return format!("{{ let t = {e}; tuple(vec![{}]) }}", p.elems.iter().enumerate().map(|(i, t)| to_v(t, &format!("t.{i}"))).collect::<Vec<_>>().join(", ")),
        Type::Never(_) => return e.into(),
        _ => {}
    }
    match (ty_name(t).as_str(), a.as_slice()) {
        ("Option", [x]) => format!("match {e} {{ Some(x) => some({}), None => none() }}", to_v(x, "x")),
        ("Result", [x, y]) => format!("match {e} {{ Ok(x) => ok({}), Err(x) => err({}) }}", to_v(x, "x"), to_v(y, "x")),
        ("Vec" | "VecDeque", [x]) => format!("arr({e}.into_iter().map(|x| {}).collect())", to_v(x, "x")),
        ("HashMap" | "BTreeMap", [k, v]) => format!("rt::map_v({e}.into_iter().map(|(k, x)| ({}, {})), false)", to_v(k, "k"), to_v(v, "x")),
        ("HashSet" | "BTreeSet", [k]) => format!("rt::map_v({e}.into_iter().map(|k| ({}, V::Unit)), true)", to_v(k, "k")),
        ("Range", [x]) if prim(x) => format!("{{ let r = {e}; rt::range({}, {}, false) }}", to_v(x, "r.start"), to_v(x, "r.end")),
        ("RangeInclusive", [x]) if prim(x) => format!("{{ let r = {e}; rt::range({}, {}, true) }}", ref_v(x, "r.start()"), ref_v(x, "r.end()")),
        ("Box", [x]) if boxed(t) => to_v(x, &format!("(*{e})")),
        _ if prim(t) => format!("rt::Conv::to_v({e})"),
        // A lock on a map: the map can be looked into.
        ("MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" | "Ref" | "RefMut" | "Rc" | "Arc", [x]) if shape(x) => format!("::rustlive::own_as!({e}, {})", shape_vt(x)),
        _ => format!("::rustlive::own!({e})"),
    }
}
/// The same from `e: &t`.
fn ref_v(t: &Type, e: &str) -> String {
    let a = args(t);
    match t {
        Type::Paren(p) => return ref_v(&p.elem, e), Type::Group(p) => return ref_v(&p.elem, e),
        Type::Reference(r) => return ref_v(&r.elem, &format!("(*{e})")),
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ {e}; V::Unit }}"),
        Type::Tuple(p) => return format!("{{ let t = {e}; tuple(vec![{}]) }}", p.elems.iter().enumerate().map(|(i, t)| ref_v(t, &format!("(&t.{i})"))).collect::<Vec<_>>().join(", ")),
        Type::Slice(s) => return format!("arr({e}.iter().map(|x| {}).collect())", ref_v(&s.elem, "x")),
        Type::Array(s) => return format!("arr({e}.iter().map(|x| {}).collect())", ref_v(&s.elem, "x")),
        _ => {}
    }
    match (ty_name(t).as_str(), a.as_slice()) {
        ("str", _) => format!("sstr({e})"),
        ("Path", _) => format!("::rustlive::own!({e}.to_path_buf())"),
        ("OsStr", _) => format!("::rustlive::own!({e}.to_os_string())"),
        ("Option", [x]) => format!("match {e} {{ Some(x) => some({}), None => none() }}", ref_v(x, "x")),
        ("Result", [x, y]) => format!("match {e} {{ Ok(x) => ok({}), Err(x) => err({}) }}", ref_v(x, "x"), ref_v(y, "x")),
        ("Vec" | "VecDeque", [x]) => format!("arr({e}.iter().map(|x| {}).collect())", ref_v(x, "x")),
        ("HashMap" | "BTreeMap", [k, v]) => format!("rt::map_v({e}.iter().map(|(k, x)| ({}, {})), false)", ref_v(k, "k"), ref_v(v, "x")),
        ("HashSet" | "BTreeSet", [k]) => format!("rt::map_v({e}.iter().map(|k| ({}, V::Unit)), true)", ref_v(k, "k")),
        ("Range", [x]) if prim(x) => format!("{{ let r = {e}; rt::range({}, {}, false) }}", ref_v(x, "(&r.start)"), ref_v(x, "(&r.end)")),
        ("RangeInclusive", [x]) if prim(x) => format!("{{ let r = {e}; rt::range({}, {}, true) }}", ref_v(x, "r.start()"), ref_v(x, "r.end()")),
        ("Box", [x]) if boxed(t) => ref_v(x, &format!("(&**{e})")),
        _ if prim(t) => format!("rt::Conv::ref_v({e})"),
        _ => format!("::rustlive::shared!({e})"),
    }
}
/// Types whose shape we know, whatever is in them.
fn shape(t: &Type) -> bool {
    match t { Type::Tuple(p) => !p.elems.is_empty(), Type::Array(_) => true, Type::Reference(r) => r.mutability.is_none() && matches!(&*r.elem, Type::Slice(_)), _ => matches!((ty_name(t).as_str(), args(t).len()), ("Option" | "Vec" | "VecDeque" | "HashSet" | "BTreeSet", 1) | ("Result" | "HashMap" | "BTreeMap", 2)) }
}
/// Expression of type `V` from `e: &t`, for a value that stays where it is.
/// `sh`: behind a `&`, so never written to.
fn see(t: &Type, e: &str, sh: &str) -> String {
    match t {
        Type::Paren(p) => return see(&p.elem, e, sh), Type::Group(p) => return see(&p.elem, e, sh),
        Type::Reference(r) if txt(&r.elem) == "str" => return format!("sstr(&**{e})"),
        Type::Reference(r) if matches!(ty_name(&r.elem).as_str(), "Path" | "OsStr") => return ref_v(&r.elem, &format!("(*{e})")),
        Type::Reference(r) if dynamic(&r.elem) || matches!(&*r.elem, Type::ImplTrait(_)) || matches!(&*r.elem, Type::Slice(_)) && r.mutability.is_some() => return format!("::rustlive::lend!({e}, {sh})"),
        Type::Reference(r) if !matches!(&*r.elem, Type::Slice(_)) => return see(&r.elem, &format!("(&**{e})"), if r.mutability.is_some() { sh } else { "true" }),
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ let _ = {e}; V::Unit }}"),
        _ => {}
    }
    if shape(t) { return format!("rt::lend_as({e}, {}, {})", shape_vt(t), if matches!(t, Type::Reference(_)) { "true" } else { sh }); }
    if boxed(t) { return see(&args(t)[0], &format!("(&**{e})"), sh); }
    if prim(t) { return format!("rt::Conv::ref_v({e})"); }
    if matches!((ty_name(t).as_str(), args(t).as_slice()), ("Range" | "RangeInclusive", [x]) if prim(x)) { return ref_v(t, e); }
    format!("::rustlive::lend!({e}, {sh})")
}
fn from_or_none(t: &Type) -> String { from_v(t, "v").map_or("|v| { let _ = v; None }".into(), |f| format!("|v| {f}")) }
/// Expression of type `Option<bool>` that makes `p: &mut t` agree with `v: &V`.
fn put_v(t: &Type, p: &str, v: &str) -> String { format!("rt::put({p}, {v}, |x| {}, {})?", see(t, "x", "false"), from_or_none(t)) }
/// How to look into one of the types above.
fn shape_vt(t: &Type) -> String {
    let a = args(t);
    let list = |t: &Type| format!("|x| arr(x.iter().map(|x| {}).collect())", see(t, "x", "false"));
    let (open, store) = match t {
        Type::Tuple(p) => {
            let n = p.elems.len();
            let l = |f: &dyn Fn(usize, &Type) -> String| p.elems.iter().enumerate().map(|(i, t)| f(i, t)).collect::<String>();
            (format!("|x| tuple(vec![{}])", l(&|i, t| see(t, &format!("(&x.{i})"), "false") + ", ")), format!("|x, v| {{ let f = rt::tup_from::<{n}>(v.clone())?; let mut c = false; {} Some(c) }}", l(&|i, t| format!("c |= {}; ", put_v(t, &format!("&mut x.{i}"), &format!("&f[{i}]"))))))
        }
        Type::Array(s) => (list(&s.elem), format!("|x, v| {{ let V::A(a) = v else {{ return None }}; let a = a.v.borrow().clone(); if a.len() != x.len() {{ return None; }} let mut c = false; for (x, v) in x.iter_mut().zip(&a) {{ c |= {}; }} Some(c) }}", put_v(&s.elem, "x", "v"))),
        Type::Reference(r) => { let Type::Slice(s) = &*r.elem else { unreachable!() }; (list(&s.elem), "|_, _| None".into()) }
        _ => {
            let x = &a[0];
            let (sx, fx) = (see(x, "x", "false"), from_or_none(x));
            match ty_name(t).as_str() {
                "Option" => (format!("|x| match x {{ Some(x) => some({sx}), None => none() }}"), format!("|x, v| rt::put_opt(x, v, |x| {sx}, {fx})")),
                "Result" => (format!("|x| match x {{ Ok(x) => ok({sx}), Err(x) => err({}) }}", see(&a[1], "x", "false")), format!("|x, v| rt::put_res(x, v, |x| {sx}, {fx}, |x| {}, {})", see(&a[1], "x", "false"), from_or_none(&a[1]))),
                "Vec" => (list(x), format!("|x, v| rt::put_vec(x, v, |x| {sx}, {fx})")),
                "VecDeque" => (list(x), format!("|x, v| rt::put_deque(x, v, |x| {sx}, {fx})")),
                "HashMap" | "BTreeMap" => (format!("|x| rt::map_v(x.iter().map(|(k, x)| ({}, {})), false)", ref_v(x, "k"), see(&a[1], "x", "false")), format!("|x, v| rt::put_map(x, v, false, |m| m.len(), |m, k| m.get_mut(k).map(|x| x as *mut _), |m, k, v| {{ m.insert(k, v); }}, {fx}, |x| {}, {})", see(&a[1], "x", "false"), from_or_none(&a[1]))),
                _ => (format!("|x| rt::map_v(x.iter().map(|k| ({}, V::Unit)), true)", ref_v(x, "k")), format!("|x, v| rt::put_map(x, v, true, |m| m.len(), |m, k| if m.contains(k) {{ Some(::std::ptr::NonNull::<()>::dangling().as_ptr()) }} else {{ None }}, |m, k, _| {{ m.insert(k); }}, {fx}, |_| V::Unit, |_| Some(()))")),
            }
        }
    };
    format!("::rustlive::shape!({}; {open}, {store})", fixed(t))
}
/// Expression of type `Option<t>` from `v: V`.
fn from_v(t: &Type, v: &str) -> Option<String> {
    let a = args(t);
    match t {
        Type::Paren(p) => return from_v(&p.elem, v), Type::Group(p) => return from_v(&p.elem, v),
        Type::Reference(r) if r.mutability.is_none() && txt(&r.elem) == "str" => return Some(format!("rt::leak(&{v})")),
        // A struct with a borrowed field: whatever it points to is kept for good.
        Type::Reference(r) if r.mutability.is_none() && matches!(ty_name(&r.elem).as_str(), "Path" | "OsStr") => return Some(format!("rt::path_arg::<{}>({v}).map(|a| &***Box::leak(Box::new(a)))", if ty_name(&r.elem) == "Path" { "::std::path::PathBuf" } else { "::std::ffi::OsString" })),
        Type::Reference(r) if r.mutability.is_none() && matches!(&*r.elem, Type::Slice(_)) => { let Type::Slice(s) = &*r.elem else { unreachable!() }; return Some(format!("rt::slice_from({v}, |v| {})", from_v(&s.elem, "v")?)); }
        Type::Reference(r) if matches!(&*r.elem, Type::Path(_) | Type::Tuple(_) | Type::Array(_)) && !boxed(&r.elem) => {
            let m = r.mutability.is_some();
            let a = if shape(&r.elem) { format!("rt::arg_as::<{}>({v}, {m}, |v| {}, |_| V::Unit)", fixed(&r.elem), from_v(&r.elem, "v")?) } else { format!("::rustlive::arg!({}; {v}, {m})", fixed(&r.elem)) };
            return Some(format!("{a}.map(|a| &{}*rt::stay(a))", if m { "mut " } else { "" }));
        }
        Type::BareFn(_) => return Some(format!("rt::fn_from::<{}>({v}, {:?})", txt(t), fn_norm(t))),
        Type::Array(s) => return Some(format!("rt::or_whole({v}, |v| rt::vec_from(v, |v| {}).and_then(|l| l.try_into().ok()))", from_v(&s.elem, "v")?)),
        Type::Reference(r) if r.mutability.is_none() && dynamic(&r.elem) => return Some(format!("rt::dyn_from({:?}, {v}, |v| ::rustlive::take!({}; v))", dyn_name(&r.elem), forever(t))),
        Type::Reference(_) | Type::Never(_) | Type::ImplTrait(_) | Type::TraitObject(_) | Type::Slice(_) => return None,
        Type::Tuple(p) if p.elems.is_empty() => return Some(format!("{{ let _ = {v}; Some(()) }}")),
        Type::Tuple(p) => { let n = p.elems.len(); let mut s = format!("(|| {{ let [{}] = rt::tup_from::<{n}>({v})?; Some((", (0..n).map(|i| format!("a{i}")).collect::<Vec<_>>().join(", ")); for (i, t) in p.elems.iter().enumerate() { let _ = write!(s, "{}?, ", from_v(t, &format!("a{i}"))?); } return Some(s + ")) })()"); }
        _ => {}
    }
    Some(match (ty_name(t).as_str(), a.as_slice()) {
        ("Option", [x]) => format!("rt::opt_from({v}, |v| {})", from_v(x, "v")?),
        ("Result", [x, y]) => format!("rt::res_from({v}, |v| {}, |v| {})", from_v(x, "v")?, from_v(y, "v")?),
        ("Vec", [x]) => format!("rt::vec_from({v}, |v| {})", from_v(x, "v")?),
        ("PathBuf" | "OsString", []) => format!("rt::path_from::<{}>({v})", fixed(t)),
        ("Chars", _) => format!("rt::chars_from({v})"),
        ("Cow", [x]) if txt(x) == "str" => format!("rt::or_whole({v}, |v| rt::str_arg(&v).map(|s| ::std::borrow::Cow::Owned(s.to_string())))"),
        ("VecDeque", [x]) => format!("rt::or_whole({v}, |v| rt::vec_from(v, |v| {}).map(|l| l.into()))", from_v(x, "v")?),
        ("HashMap" | "BTreeMap", [k, x]) => format!("rt::or_whole({v}, |v| rt::pairs(v, |v| {}, |v| {}).map(|l| l.into_iter().collect()))", from_v(k, "v")?, from_v(x, "v")?),
        ("HashSet" | "BTreeSet", [k]) => format!("rt::or_whole({v}, |v| rt::pairs(v, |v| {}, |_| Some(())).map(|l| l.into_iter().map(|x| x.0).collect()))", from_v(k, "v")?),
        ("Box", [x]) if boxed(t) => format!("{}.map(Box::new)", from_v(x, v)?),
        ("Range" | "RangeInclusive", [x]) => format!("rt::or_whole({v}, |v| {{ let V::Range(r) = v else {{ return None }}; let (a, b) = ({}?, {}?); if r.2 != {inc} {{ return None; }} Some(a{dots}b) }})", from_v(x, "r.0.clone()")?, from_v(x, "r.1.clone()")?, inc = ty_name(t) == "RangeInclusive", dots = if ty_name(t) == "Range" { ".." } else { "..=" }),
        // Errors made by an interpreted `anyhow!` start out as plain text.
        ("Error", _) if txt(t).replace(' ', "").ends_with("anyhow::Error") => format!("{{ let v = {v}; if let V::D(d) = &v {{ Some(<{t}>::msg(rt::str_arg(&d.f.borrow()[0])?.to_string())) }} else {{ ::rustlive::take!({t}; v) }} }}", t = fixed(t)),
        _ if prim(t) => format!("rt::plain::<{}>({v})", fixed(t)),
        _ => format!("::rustlive::take!({}; {v})", fixed(t)),
    })
}
/// Does `v: &V` look like a `t`?
fn fits(t: &Type, v: &str, by_ref: bool) -> Option<String> {
    let a = args(t);
    match t {
        Type::Paren(p) => return fits(&p.elem, v, by_ref), Type::Group(p) => return fits(&p.elem, v, by_ref),
        t if formatter(t) => return Some(format!("rt::formatter_ok({v})")),
        Type::Reference(r) if r.mutability.is_none() && dynamic(&r.elem) => return Some(format!("(rt::dyn_ok({:?}, {v}) || ::rustlive::fits!({}; {v}, false))", dyn_name(&r.elem), forever(t))),
        Type::Reference(r) => return fits(&r.elem, v, true),
        Type::Never(_) | Type::ImplTrait(_) | Type::TraitObject(_) => return None,
        Type::Tuple(p) if p.elems.is_empty() => return Some(format!("matches!({v}, V::Unit)")),
        Type::Tuple(p) => { let mut s = format!("rt::tup_ok({v}, &["); for t in &p.elems { let _ = write!(s, "&|v| {}, ", fits(t, "v", by_ref)?); } return Some(s + "])"); }
        Type::Slice(s) => return Some(format!("rt::vec_ok({v}, |v| {})", fits(&s.elem, "v", by_ref)?)),
        _ => {}
    }
    Some(match (ty_name(t).as_str(), a.as_slice()) {
        ("str", _) => format!("rt::str_ok({v})"),
        ("Path", _) => format!("::rustlive::fits!(::std::path::PathBuf; {v}, true)"),
        ("OsStr", _) => format!("::rustlive::fits!(::std::ffi::OsString; {v}, true)"),
        ("Option", [x]) => format!("rt::opt_ok({v}, |v| {})", fits(x, "v", by_ref)?),
        ("Result", [x, y]) => format!("rt::res_ok({v}, |v| {}, |v| {})", fits(x, "v", by_ref)?, fits(y, "v", by_ref)?),
        ("Vec" | "VecDeque", [x]) => format!("rt::vec_ok({v}, |v| {})", fits(x, "v", by_ref)?),
        ("HashMap" | "BTreeMap", [_, _]) | ("HashSet" | "BTreeSet", [_]) => format!("rt::map_ok({v})"),
        ("Range" | "RangeInclusive", [x]) if prim(x) => format!("rt::range_ok({v}, {}, |v| {})", ty_name(t) == "RangeInclusive", fits(x, "v", by_ref)?),
        ("Box", [x]) if boxed(t) => fits(x, v, by_ref)?,
        ("Error", _) if txt(t).replace(' ', "").ends_with("anyhow::Error") => format!("(::rustlive::fits!({}; {v}, {by_ref}) || matches!({v}, V::D(d) if d.tid == ERROR))", fixed(t)),
        _ if prim(t) => format!("rt::plain_ok::<{}>({v})", fixed(t)),
        _ => format!("::rustlive::fits!({}; {v}, {by_ref})", fixed(t)),
    })
}
/// A `&T` argument must leave the original where it is: copy it or refuse.
fn by_ref(s: String) -> String { s.replace("::rustlive::take!", "::rustlive::copied!") }
/// How long an argument that is a reference has to stay valid.
#[derive(Clone, Copy, PartialEq)]
enum For { Call, Result, Ever }
/// Statement that prepares argument `i` from `v: V`, and the expression to pass.
fn arg(t: &Type, i: usize, v: &str, long: For) -> Option<(String, String)> {
    let Type::Reference(r) = t else { return Some((format!("let a{i} = {}?;", from_v(t, v)?), format!("a{i}"))) };
    let e = &*r.elem;
    let mu = r.mutability.is_some();
    let m = if mu { "mut " } else { "" };
    if txt(e) == "str" { return Some(if long != For::Call { (format!("let a{i} = rt::leak(&{v})?;"), format!("a{i}")) } else { (format!("let a{i} = rt::str_arg(&{v})?;"), format!("&*a{i}")) }); }
    let back = |t: &Type| if mu { format!("|x| {}", to_v(t, "x")) } else { "|x| { let _ = x; V::Unit }".into() };
    if let Type::Slice(s) = e {
        let get = format!("let mut a{i} = rt::list_arg({v}, {mu}, |v| {}, {})?;", by_ref(from_v(&s.elem, "v")?), back(&s.elem));
        return Some(if long == For::Call { (get, format!("&{m}a{i}[..]")) } else { (format!("{get} let (a{i}, t{i}) = rt::hold_list(a{i}, {mu})?;"), format!("unsafe {{ &{m}*a{i} }}")) });
    }
    if formatter(t) { return Some((format!("let a{i} = {v};"), "f".into())); }
    if dynamic(e) && !mu { return Some((format!("let a{i} = {}?;", from_v(t, v)?), format!("a{i}"))); }
    let path = match ty_name(e).as_str() { "Path" => Some("::std::path::PathBuf"), "OsStr" => Some("::std::ffi::OsString"), _ => None }.filter(|_| !mu);
    let get = if let Some(own) = path { format!("rt::path_arg::<{own}>({v})?") } else if shape(e) || boxed(e) || matches!(ty_name(e).as_str(), "Range" | "RangeInclusive") { format!("rt::arg_as::<{}>({v}, {mu}, |v| {}, {})?", fixed(e), by_ref(from_v(e, "v")?), back(e)) } else if let Type::Reference(_) | Type::TraitObject(_) | Type::ImplTrait(_) = e { return None } else { format!("::rustlive::arg!({}; {v}, {mu})?", fixed(e)) };
    let get = format!("let mut a{i} = {get};");
    let deref = if path.is_some() { "**" } else { "*" };
    Some(match long {
        For::Call => (get, format!("&{m}*{}a{i}", if path.is_some() { "*" } else { "" })),
        For::Result => (format!("{get} let (a{i}, t{i}) = rt::hold(a{i}, {mu})?;"), format!("unsafe {{ &{m}{deref}a{i} }}")),
        For::Ever => (format!("{get} let a{i} = rt::stay(a{i});"), format!("&{m}{deref}a{i}")),
    })
}
/// Like `to_v`, for a result that may point into the arguments (`own`).
fn tied(t: &Type, e: &str, tie: bool) -> String { if tie { format!("rt::tied(own, {e}, |r| {})", to_v(t, "r")) } else { to_v(t, e) } }
fn ret_borrows(t: &Type) -> bool { let x = txt(t); x.contains(['&', '\'']) && !matches!(t, Type::Reference(r) if txt(&r.elem) == "str") }
/// `Output` of a future type.
fn output(ret: &str) -> Option<String> { let i = ret.find("Future<Output = ")?; if !(ret.starts_with("impl ") || ret.starts_with("std::pin::Pin<std::boxed::Box<dyn ")) { return None; } let e = close(ret, i + 6)?; Some(ret[i + 16..e - 1].into()) }
fn items(ret: &str) -> Option<String> { let i = ret.find("Iterator<Item = ")?; if !ret.starts_with("impl ") { return None; } let e = close(ret, i + 8)?; Some(ret[i + 16..e - 1].into()) }

/// Types the interpreter has its own version of.
fn plain(t: &str, types: &HashSet<String>) -> bool {
        let t = t.trim_start_matches(['&', ' ']);
        let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t };
        let t = t.trim_start_matches("mut ").trim_start_matches(['&', ' ']);
        let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t };
        for c in ["std::option::Option<", "std::result::Result<", "std::vec::Vec<", "std::boxed::Box<", "std::collections::"] { if t.starts_with(c) { let Some(i) = t.find('<') else { return false }; return split(&t[i + 1..t.len() - 1], ',').iter().all(|a| a.starts_with("std::hash") || plain(a, types)); } }
        if t.starts_with('(') && t.len() > 2 { return split(&t[1..t.len() - 1], ',').iter().all(|a| plain(a, types)); }
        crate::value::T::parse(t).is_some() || ["std::string::String", "(", "[", "str", "bool", "char", "f64", "f32", "std::iter::", "std::slice::", "std::str::", "std::ops::Range", "std::vec::IntoIter", "std::cmp::Ordering", "std::fmt::Formatter"].iter().any(|p| t.starts_with(p)) || types.contains(t.split('<').next().unwrap()) || t == "!"
    }
/// The interpreter does these itself.
fn builtin(c: &Call, name: &str, method: bool, types: &HashSet<String>) -> bool {
    if !(c.path.starts_with("std::") || c.path.starts_with("<") && c.path.contains(" as std::") || c.path.starts_with("core::") || c.path.starts_with("alloc::") || c.path.starts_with("<impl ")) { return false; }
    let plain = |t: &str| plain(t, types);
    // The type they give depends on who receives it. Knowing only some of them would be guessing.
    if matches!(name, "into" | "try_into" | "as_ref" | "as_mut" | "borrow" | "parse") { return false; }
    if matches!(name, "from" | "try_from") { let none = HashSet::new(); return self::plain(&c.ret, &none) && c.params.iter().all(|p| self::plain(p, &none)); }
    // An iterator of `std` that sits in one of the app's structs.
    if method && matches!(name, "next" | "next_back" | "as_str" | "nth" | "peek" | "len") && c.params.first().map_or(false, |p| { let t = p.trim_start_matches('&'); let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t }.trim_start_matches("mut "); p.starts_with('&') && ["std::str::", "std::iter::", "std::vec::IntoIter", "std::slice::Iter"].iter().any(|s| t.starts_with(s)) }) { return false; }
    if matches!(name, "to_string" | "clone" | "eq" | "ne" | "fmt" | "to_owned") { return true; }
    if !method && c.params.iter().chain([&c.ret]).all(|p| plain(p)) { return !matches!(c.path.split("::").nth(1), Some("env" | "fs" | "thread" | "time" | "io" | "net")); }
    // Our own `Option`, `Vec`... do not care what is inside.
    let outer = |p: &str| { let t = p.trim_start_matches(['&', ' ']); let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t }; let t = t.trim_start_matches("mut "); ["std::option::Option<", "std::result::Result<", "std::vec::Vec<", "std::collections::Hash", "std::collections::BTree", "std::collections::VecDeque", "std::boxed::Box<"].iter().any(|c| t.starts_with(c)) };
    method && M::of(name) != M::Other && c.params.first().map_or(true, |p| plain(p) || outer(p))
}

// ---- writing ----

struct Gen { p: Prog, /** File, line and wrapper of every call. */ places: std::cell::RefCell<Vec<(PathBuf, usize, String)>>, root: PathBuf, root_src: PathBuf, src: HashMap<PathBuf, String>, calls: Vec<Call>, consts: Vec<Konst>, futs: Vec<Named>, clos: Closures, scopes: HashMap<PathBuf, Vec<(usize, usize, HashSet<String>)>>, /** What to insert to make things visible, by how much of that rustc takes. */ wide: BTreeMap<PathBuf, Vec<Vec<(usize, String)>>>, cache: Option<Vec<Line>>, verbose: bool, report: std::cell::RefCell<BTreeMap<String, String>>, types: HashSet<String>, top: HashSet<String>, alias: HashMap<(String, String), String> }
/// One generated line. rustc's complaints are traced back to it through its id.
struct Line { id: String, code: String, alt: Option<Box<Line>> }

fn ident_at(src: &[&str], line: usize, col: usize) -> Option<(String, bool)> {
    let l = *src.get(line - 1)?;
    let i = l.char_indices().nth(col - 1)?.0;
    let mut out = String::new();
    let mut rest = &l[i..];
    loop {
        let n = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').map(|c| c.len_utf8()).sum::<usize>();
        out.push_str(&rest[..n]); rest = &rest[n..];
        if rest.starts_with("::<") { rest = &rest[close(rest, 2)?..]; if !rest.starts_with("::") { break; } }
        if rest.starts_with("::") && n > 0 { out.push_str("::"); rest = &rest[2..]; } else { break; }
    }
    Some((out, l[..i].trim_end().ends_with('.') || l[..i].trim().is_empty() && line > 1 && src[line - 2].trim_end().ends_with('.')))
}
fn two(p: &str) -> &str { match p.rmatch_indices("::").nth(1) { Some((i, _)) => &p[i + 2..], None => p } }

impl Gen {
    fn new(root: &Path, root_src: PathBuf, (calls, consts, futs, clos): (Vec<Call>, Vec<Konst>, Vec<Named>, Closures)) -> Res<Gen> {
        let mut p = Prog::new();
        let mut l = vec![]; files(root, &mut l);
        // With a library, main.rs is a separate crate that just uses it.
        if root.join("lib.rs").exists() { l.retain(|f| *f != root.join("main.rs") && !f.starts_with(root.join("bin"))); }
        for f in &l { if let Some(t) = parse(f)? { p.scan(&module(root, f), &t); } }
        l.retain(|f| !p.is_dead(&module(root, f)));
        let mut src = HashMap::new();
        let mut top = HashSet::new();
        for f in &l {
            src.insert(f.clone(), std::fs::read_to_string(f).unwrap_or_default());
            p.file = std::rc::Rc::new(f.clone());
            if let Some(t) = parse(f)? {
                if matches!(module(root, f).as_str(), "lib" | "main") { for i in &t.items { match i { Item::Mod(m) => { top.insert(m.ident.to_string()); } Item::Struct(s) => { top.insert(s.ident.to_string()); } Item::Enum(s) => { top.insert(s.ident.to_string()); } Item::Fn(s) => { top.insert(s.sig.ident.to_string()); } Item::Trait(s) => { top.insert(s.ident.to_string()); } _ => {} } } }
                p.load(&module(root, f), t);
            }
        }
        // Types we can take apart: no parameters, and we know where they live.
        let types = p.types.iter().filter(|t| !p.is_test(&t.module) && p.mods.contains(&t.module)).filter(|t| match &t.src { Some(Item::Struct(s)) => only_lifetimes(&s.generics), Some(Item::Enum(s)) => only_lifetimes(&s.generics), _ => false }).map(|t| strip(&t.key)).collect();
        // Where each type parameter is in scope, by line.
        let mut scopes: HashMap<PathBuf, Vec<(usize, usize, HashSet<String>)>> = HashMap::new();
        for x in &p.fns {
            let g: HashSet<String> = x.sig.generics.params.iter().chain(x.imp.iter().flat_map(|i| i.2.params.iter())).filter_map(|g| if let GenericParam::Type(t) = g { Some(t.ident.to_string()) } else { None }).collect();
            if !g.is_empty() { scopes.entry((*x.file).clone()).or_default().push((x.sig.fn_token.span.start().line, x.body.brace_token.span.close().end().line, g)); }
        }
        let (lib, mut wide) = (root.join("lib.rs").exists(), BTreeMap::new());
        for (file, text) in &src { let items = syn::parse_file(text).map_err(|e| e.to_string())?.items; let mut ways = vec![]; for (all, uses) in [(lib, lib), (lib, false), (false, false)] { let mut l = vec![]; widen(&items, *file == root.join("lib.rs"), all, uses, &mut l); ways.push(l); } wide.insert(file.clone(), ways); }
        Ok(Gen { p, places: Default::default(), scopes, wide, cache: None, verbose: false, report: Default::default(), root: root.into(), root_src, src, calls, consts, futs, clos, types, top, alias: HashMap::new() })
    }
    fn generics(&self, file: &str, line: usize) -> HashSet<String> {
        self.scopes.get(&self.root.parent().unwrap().join(file)).into_iter().flatten().filter(|s| s.0 <= line && line <= s.1).flat_map(|s| s.2.iter().cloned()).collect()
    }
    /// Wrappers for every distinct call into other crates.
    fn shims(&self, out: &mut Vec<Line>) -> (usize, usize) {
        let mut seen = BTreeSet::new();
        self.places.borrow_mut().clear();
        let top = self.root.parent().unwrap();
        let lines: HashMap<&str, Vec<&str>> = self.src.iter().filter_map(|(f, t)| Some((f.strip_prefix(top).ok()?.to_str()?, t.lines().collect()))).collect();
        let (mut nc, mut nk) = (0, 0);
        // Constructors that give different types: `Arena::new()`.
        let two_plain = |p: &str| { let mut p = p.to_string(); while let Some(i) = p.find("::<") { let Some(e) = close(&p, i + 2) else { break }; p.replace_range(i..e, ""); } let mut s = p.rsplit("::"); let (a, b) = (s.next().unwrap_or("").to_string(), s.next().unwrap_or("").to_string()); format!("{b}::{a}") };
        let mut statics: HashMap<String, HashSet<&str>> = HashMap::new();
        for c in &self.calls { if c.params.is_empty() { statics.entry(two_plain(&c.path)).or_default().insert(&c.ret); } }
        for c in &self.calls {
            let n = Names { top: self.top.clone(), generics: self.generics(&c.file, c.line), alias: &self.alias };
            let fname = last_seg(&c.path);
            if fname == "write_fmt" {
                // `write!(f, ...)` to something the interpreter does not have itself.
                let l = (|| {
                    let (p, callee) = (syn::parse_str::<Type>(&clean(c.params.first()?, &n, false)?).ok()?, no_lifetimes(&clean(&c.path, &n, true)?));
                    let ret = syn::parse_str::<Type>(&clean(&c.ret, &n, false)?).ok()?;
                    let (s, x) = arg(&p, 0, "a.next()?", For::Call)?;
                    Some(Line { id: format!("write {}", txt(&p)), code: format!("r.method(Shim {{ name: \"write!\", args: \"\", ret: \"\", full: \"\", n: 2, loose: false, fits: |a| {}, call: |a| {{ let mut a = a.into_iter(); {s} let s = rt::str_arg(&a.next()?)?; Some({}) }} }});", fits(&p, "&a[0]", false)?, to_v(&ret, &with_formatter([&p].into_iter(), format!("{callee}({x}, format_args!(\"{{}}\", s))")))), alt: None })
                })();
                if let Some(l) = l { if seen.insert(l.id.clone()) { out.push(l); } }
                continue;
            }
            let Some(src) = lines.get(c.file.as_str()) else { continue };
            if fname == "from_residual" { if let Some(l) = self.attempt(c, &n) { if seen.insert(l.id.clone()) { out.push(l); } } continue; }
            // What only rustc knows the type of, at this very place.
            let ours = |p: &str| matches!(p, "Vec::new" | "String::new" | "HashMap::new" | "BTreeMap::new" | "HashSet::new" | "BTreeSet::new" | "VecDeque::new");
            let default = fname == "unwrap_or_default" || fname == "or_default";
            if default || c.params.is_empty() && !self.is_app(&c.path) && !ours(&two_plain(&c.path)) && statics.get(&two_plain(&c.path)).map_or(false, |r| r.len() > 1) {
                let file = top.join(&c.file);
                let l = self.p.fns.iter().filter(|f| *f.file == file).find_map(|f| crate::lower::site_name(&f.key, &crate::lower::sites(&f.body), (c.line, c.col - 1))).and_then(|name| {
                    let t = syn::parse_str::<Type>(&clean(&c.ret, &n, false)?).ok()?;
                    // `or_default` gives a `&mut` to the new value.
                    let t = match t { Type::Reference(r) if fname == "or_default" => (*r.elem).clone(), t => t };
                    let e = if default { format!("<{} as ::std::default::Default>::default()", fixed(&t)) } else { format!("{}()", clean(&c.path, &n, true)?) };
                    Some(Line { id: format!("const {name}"), code: format!("r.consts.insert({name:?}, || {});", to_v(&t, &e)), alt: None })
                });
                if let Some(l) = l { if seen.insert(l.id.clone()) { nk += 1; out.push(l); } }
            }
            let looped = c.path.ends_with(" as std::iter::Iterator>::next") || c.path.ends_with(" as std::iter::IntoIterator>::into_iter");
            let Some((id, method)) = (if looped { Some((fname.to_string(), true)) } else { ident_at(src, c.line, c.col) }) else { continue };
            if id.rsplit("::").next() != Some(fname) { continue; }
            if self.is_app(&c.path) || builtin(c, fname, method, &self.types) { continue; }
            // `split_paths(..).map(|p| ..)`: we do the `map`, so we need its `next`.
            if let (true, Some(k)) = (c.path.contains(" as std::iter::Iterator>::") && !c.params.is_empty() && !c.params[0].contains('{') && !c.params[0].contains("rustlive"), c.params.iter().rev().find(|p| p.starts_with("{closure@")).and_then(|k| self.clos.get(k))) {
                if let Some(item) = k.0.last() {
                    let item = if matches!(fname, "filter" | "take_while" | "skip_while" | "inspect" | "find" | "max_by_key" | "min_by_key") { let t = item.trim_start_matches('&'); if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t } } else { item };
                    let me = &c.params[0];
                    let next = Call { file: c.file.clone(), line: c.line, col: c.col, params: vec![format!("&mut {me}")], ret: format!("std::option::Option<{item}>"), path: format!("<{me} as std::iter::Iterator>::next") };
                    if !builtin(&next, "next", true, &self.types) { if let Some(l) = self.shim(&next, &n, "next", true) { if seen.insert(l.id.clone()) { nc += 1; out.push(l); } } }
                }
            }
            if let Some(l) = self.shim(c, &n, &id, method) { self.places.borrow_mut().push((top.join(&c.file), c.line, l.id.clone())); if seen.insert(l.id.clone()) { nc += 1; out.push(l); } }
        }
        for f in &self.futs {
            let n = Names { top: self.top.clone(), generics: HashSet::new(), alias: &self.alias };
            let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok());
            let (Some(ty), Some(o)) = (t(&f.ty), t(&f.out)) else { continue };
            let (Some(fit), Some(take)) = (fits(&ty, "&a[0]", false), from_v(&ty, "a.next()?")) else { continue };
            let l = Line { id: format!("await {}", txt(&ty)), code: format!("r.method(Shim {{ name: \"await\", args: \"\", ret: \"\", full: \"\", n: 1, loose: false, fits: |a| {fit}, call: |a| {{ rt::fut(async move {{ let mut a = a.into_iter(); let a0 = {take}?; Some({}) }}) }} }});", to_v(&o, "a0.await")), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        for k in &self.consts {
            let Some(src) = lines.get(k.file.as_str()) else { continue };
            let Some((id, _)) = ident_at(src, k.line, k.col) else { continue };
            // An enum of ours is known to the interpreter, unless a derive macro made it.
            let made = k.path.rsplit_once("::").map_or(false, |x| ["", "lib::", "main::"].iter().all(|r| { let n = format!("{r}{}", x.0); !self.p.mods.contains(&n) && self.p.tnames.get(&n).map_or(true, |i| self.p.types[*i as usize].src.is_none()) }));
            let ours = self.is_app(&k.path) && !made;
            // `Self::Red` means something else in every `impl`.
            let id = match id.strip_prefix("Self::") { Some(n) => { let file = top.join(&k.file); let Some(i) = self.p.fns.iter().find(|f| *f.file == file && f.sig.fn_token.span.start().line <= k.line && k.line <= f.body.brace_token.span.close().end().line).and_then(|f| f.imp.as_ref()) else { continue }; format!("{}::{n}", ty_name(&i.0)) } _ => id };
            if id.rsplit("::").next() != Some(last_seg(&k.path)) || ours { continue; }
            let n = Names { top: self.top.clone(), generics: HashSet::new(), alias: &self.alias };
            let (Some(t), Some(p)) = (clean(&k.ty, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()), clean(&k.path, &n, true)) else { continue };
            let l = Line { id: format!("const {}", two(&id)), code: format!("r.consts.insert({:?}, || {});", two(&id), to_v(&t, &p)), alt: None };
            if seen.insert(l.id.clone()) { nk += 1; out.push(l); }
        }
        (nc, nk)
    }
    fn is_app(&self, p: &str) -> bool { let h = p.split("::").next().unwrap(); self.top.contains(h) && !p.starts_with('<') }
    fn shim(&self, c: &Call, n: &Names, id: &str, method: bool) -> Option<Line> {
        let callee = no_lifetimes(&clean(&c.path, n, true)?);
        let bare = if callee.ends_with('>') { callee[..callee.len() - last_generics(&callee)].trim_end_matches(':') } else { &callee };
        let mut all = vec![(callee.as_str(), false)];
        if bare != callee { all.push((bare, false)); }
        // Iterator adaptors taking a closure: the interpreter has its own, and theirs have no name.
        if c.path.contains(" as std::iter::Iterator>::") && c.params.iter().any(|p| p.starts_with("{closure@")) && M::of(last_seg(&c.path)) != M::Other { return None; }
        if last_seg(&c.path) == "spawn" && c.params.iter().any(|p| p.starts_with("{closure@")) || callee.contains("rt::Dyn as") || callee.contains("rt::Dyn>::into") { return None; }
        if c.path.contains("::<&str>") { all.push((&callee, true)); if bare != callee { all.push((bare, true)); } }
        all.into_iter().rev().fold(None, |alt, (f, keep)| { let mut l = self.shim_as(c, n, id, method, f, keep)?; l.alt = alt.map(Box::new); Some(l) })
    }
    fn shim_as(&self, c: &Call, n: &Names, id: &str, method: bool, callee: &str, keep: bool) -> Option<Line> {
        let params: Vec<Type> = c.params.iter().map(|p| syn::parse_str(&clean(p, n, false)?).ok()).collect::<Option<_>>()?;
        let (out, wait) = match output(&c.ret) { Some(o) => (o, true), None => (c.ret.clone(), false) };
        let call = |e: &[String]| format!("{callee}({})", e.join(", "));
        let it = if wait { None } else { items(&c.ret) };
        let ret: Type = syn::parse_str(&clean(it.as_ref().unwrap_or(&out), n, false)?).ok()?;
        let tie = ret_borrows(&ret) && !wait;
        let leak = last_generics(&c.path) > 0 && c.path[c.path.len() - last_generics(&c.path)..].contains("&str");
        let (mut pre, mut e, mut fit) = (String::new(), vec![], vec!["true".to_string()]);
        for (i, p) in params.iter().enumerate() {
            if c.params[i].starts_with("{closure@") {
                // Compiled code calls back into the interpreter.
                let (ps, r) = self.clos.get(&c.params[i])?;
                let t = |s: &str, h: bool| clean(s, n, h).and_then(|t| syn::parse_str::<Type>(&t).ok());
                let ps: Vec<(Type, String)> = ps.iter().map(|p| Some((t(p, false)?, clean(p, n, true)?))).collect::<Option<_>>()?;
                let list = ps.iter().enumerate().map(|(k, p)| format!("x{k}: {}", p.1)).collect::<Vec<_>>().join(", ");
                let vals = ps.iter().enumerate().map(|(k, p)| to_v(&p.0, &format!("x{k}"))).collect::<Vec<_>>().join(", ");
                pre += &format!("let a{i} = a.next()?;"); fit.push(format!("matches!(&a[{i}], V::Clo(_) | V::FnP(_) | V::Ctor(..))"));
                e.push(format!("move |{list}| rt::callback(&a{i}, vec![{vals}], |v| {})", from_v(&t(r, false)?, "v")?));
                continue;
            }
            let (s, x) = arg(p, i, "a.next()?", if leak || keep { For::Ever } else if tie { For::Result } else { For::Call })?; pre += &s; e.push(x); fit.push(fits(p, &format!("&a[{i}]"), false)?); }
        // `&mut self` builders return themselves.
        let chain = matches!((&ret, params.first()), (Type::Reference(r), Some(Type::Reference(q))) if r.mutability.is_some() && q.mutability.is_some() && txt(&r.elem) == txt(&q.elem));
        let run = with_formatter(params.iter(), call(&e));
        let tie = tie && !chain && it.is_none();
        if tie { pre = format!("let own = rt::owners(a.as_slice()); {pre}"); }
        let run = if chain { pre = format!("let me = a.as_slice()[0].clone(); {pre}"); format!("{{ let _ = {run}; me }}") } else if wait { to_v(&ret, &format!("{run}.await")) } else if it.is_some() { format!("arr({run}.map(|x| {}).collect())", to_v(&ret, "x")) } else { tied(&ret, &run, tie) };
        let body = if wait { format!("rt::fut(async move {{ let mut a = a.into_iter(); {pre} Some({run}) }})") } else { format!("let mut a = a.into_iter(); {pre} Some({run})") };
        let (reg, name) = if method { ("method", last_seg(&c.path)) } else { ("stat", two(id)) };
        let rn = match &ret { Type::Reference(r) => ty_name(&r.elem), t if matches!(ty_name(t).as_str(), "Result" | "Option") => args(t).first().map_or(String::new(), ty_name), t => ty_name(t) };
        let loose = callee.contains("rt::Dyn") || c.params.iter().any(|p| p.contains('{'));
        Some(Line { id: format!("{reg} {name} {callee}{}", if keep { " +keep" } else { "" }), code: format!("r.{reg}(Shim {{ name: {name:?}, args: {:?}, ret: {rn:?}, full: {:?}, n: {}, loose: {loose}, fits: |a| {}, call: |a| {{ {body} }} }});", params.iter().map(|p| txt(p)).collect::<Vec<_>>().join(","), crate::prog::norm(&ret), params.len(), fit.join(" && ")), alt: None })
    }
    /// `?` turning one error type into another.
    fn attempt(&self, c: &Call, n: &Names) -> Option<Line> {
        let e = args(&syn::parse_str(&clean(c.params.first()?, n, false)?).ok()?).pop()?;
        let f = args(&syn::parse_str(&clean(&c.ret, n, false)?).ok()?).pop()?;
        if txt(&e) == txt(&f) { return None; }
        Some(Line { id: format!("try {} -> {}", txt(&e), txt(&f)), code: format!("r.attempt(Shim {{ name: \"?\", args: \"\", ret: {:?}, full: \"\", n: 1, loose: {}, fits: |a| {}, call: |a| {{ let mut a = a.into_iter(); let a0 = {}?; Some({}) }} }});", txt(&f).split('<').next().unwrap().replace(' ', "").trim_start_matches("::").trim_start_matches("crate::"), txt(&e).contains("Dyn"), fits(&e, "&a[0]", false)?, from_v(&e, "a.next()?")?, to_v(&f, &format!("<{} as ::std::convert::From<{}>>::from(a0)", fixed(&f), fixed(&e)))), alt: None })
    }

    /// The app's own types, field by field. Lives next to the type, so private fields are fine.
    fn conv(&self, t: &crate::prog::Ty, inst: Option<&Vec<Type>>) -> Option<Line> {
        let (key, n) = (&t.key, &t.name);
        let vars: Vec<(String, &Fields)> = match t.src.as_ref()? { Item::Struct(s) => vec![(n.clone(), &s.fields)], Item::Enum(e) => e.variants.iter().map(|v| (format!("{}{n}::{}", v.attrs.iter().filter(|a| a.path().is_ident("cfg")).map(|a| txt(a) + " ").collect::<String>(), v.ident), &v.fields)).collect(), _ => return None };
        let g = match t.src.as_ref()? { Item::Struct(s) => &s.generics, Item::Enum(s) => &s.generics, _ => return None };
        let mut with = HashMap::new();
        for (p, a) in g.type_params().zip(inst.into_iter().flatten()) { with.insert(p.ident.to_string(), a.to_token_stream()); }
        let params: Vec<String> = g.lifetimes().map(|_| "'static".to_string()).chain(inst.into_iter().flatten().map(fixed)).collect();
        let whole = if params.is_empty() { n.clone() } else { format!("{n}<{}>", params.join(", ")) };
        if let Ok(w) = syn::parse_str::<Type>(&whole) { with.insert("Self".into(), w.to_token_stream()); }
        let (mut view, mut store, mut from) = (String::new(), String::new(), String::new());
        for (i, (v, f)) in vars.iter().enumerate() {
            let names: Vec<String> = f.iter().enumerate().map(|(i, f)| f.ident.as_ref().map_or(i.to_string(), |i| i.to_string())).collect();
            let tys: Vec<Type> = f.iter().map(|f| self.unalias(&t.module, &subst(&f.ty, &with))).collect();
            let pat = names.iter().enumerate().map(|(k, n)| format!("{n}: f{k}")).collect::<Vec<_>>().join(", ");
            let _ = write!(view, "{v} {{ {pat} }} => data(rt::tid({key:?}), {i}, vec![{}]), ", tys.iter().enumerate().map(|(k, t)| see(t, &format!("f{k}"), "false")).collect::<Vec<_>>().join(", "));
            let (cfg, v) = v.rfind("] ").map_or(("", v.as_str()), |i| v.split_at(i + 2));
            let _ = write!(store, "{cfg}({v} {{ {pat} }}, {i}) => {{ {} }} ", tys.iter().enumerate().map(|(k, t)| format!("c |= {}; ", put_v(t, &format!("f{k}"), &format!("&f[{k}]")))).collect::<String>());
            // Some types can be looked into but not put together again.
            let made = names.iter().zip(&tys).map(|(n, t)| Some(format!("{n}: {}?, ", from_v(t, "f.next()?")?))).collect::<Option<String>>();
            let _ = write!(from, "{cfg}{i} => {}, ", made.map_or("None".into(), |fs| format!("Some({v} {{ {fs} }})")));
        }
        let copy = by_ref(from.clone());
        Some(Line { id: if inst.is_some() { format!("inst {key} {whole}") } else { format!("type {key}") }, code: format!("impl rt::App for {whole} {{ const KEY: &'static str = {key:?}; fn view(&self) -> V {{ match self {{ {view} }} }} fn store(&mut self, v: &V) -> Option<bool> {{ let mut c = false; let Some((k, f)) = rt::fields({key:?}, v) else {{ return rt::renew(self, v, <Self as rt::App>::build); }}; match (&mut *self, k) {{ {store} _ => return rt::renew(self, v, <Self as rt::App>::build) }} Some(c) }} fn build(v: V) -> Option<Self> {{ let (k, mut f) = rt::parts({key:?}, v)?; match k {{ {from} _ => None }} }} fn copy(v: V) -> Option<Self> {{ let (k, mut f) = rt::parts({key:?}, v)?; match k {{ {copy} _ => None }} }} }}"), alt: None })
    }

    /// `#[derive(Default)]` is compiled code.
    fn default(&self, t: &crate::prog::Ty) -> Option<Line> {
        let (attrs, g) = match t.src.as_ref()? { Item::Struct(s) => (&s.attrs, &s.generics), Item::Enum(s) => (&s.attrs, &s.generics), _ => return None };
        if !attrs.iter().any(|a| a.path().is_ident("derive") && txt(a).contains("Default")) || self.p.method(&t.key, "default").is_some() { return None; }
        let whole = if g.params.is_empty() { t.name.clone() } else { format!("{}<{}>", t.name, vec!["'static"; g.params.len()].join(", ")) };
        Some(Line { id: format!("default {}", t.key), code: format!("r.stat(Shim {{ name: {:?}, args: \"\", ret: \"\", full: \"\", n: 0, loose: false, fits: |_| true, call: |_| Some(::rustlive::own!(<{whole} as ::std::default::Default>::default())) }});", format!("default::{}", t.key.replace("::", "."))), alt: None })
    }
    /// The app's generic types with the parameters they are really used with:
    /// `Table<'src, Alias<'src>>`. Found in the types rustc inferred and in fields.
    fn insts(&self) -> Vec<(usize, Vec<Type>)> {
        struct Find<'a>(&'a Gen, Vec<(usize, Vec<Type>)>, HashSet<String>);
        impl Find<'_> {
            fn add(&mut self, module: &str, t: &Type, depth: usize) {
                let t = self.0.qualify(module, &self.0.unalias(module, t));
                struct All(Vec<TypePath>);
                impl<'a> syn::visit::Visit<'a> for All { fn visit_type_path(&mut self, t: &'a TypePath) { self.0.push(t.clone()); syn::visit::visit_type_path(self, t); } }
                let mut l = All(vec![]);
                syn::visit::Visit::visit_type(&mut l, &t);
                for t in l.0 {
                    let s: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
                    if s[0] != "crate" { continue; }
                    let Some(&i) = self.0.p.tnames.get(&s[1..].join("::")).or_else(|| self.0.p.tnames.get(&format!("lib::{}", s[1..].join("::")))).or_else(|| self.0.p.tnames.get(&format!("main::{}", s[1..].join("::")))) else { continue };
                    let ty = &self.0.p.types[i as usize];
                    let g = match &ty.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => continue };
                    if only_lifetimes(g) || g.const_params().next().is_some() || self.0.p.is_test(&ty.module) || !self.0.p.mods.contains(&ty.module) { continue; }
                    let given = args(&Type::Path(t));
                    let a: Option<Vec<Type>> = g.type_params().enumerate().map(|(k, p)| given.get(k).cloned().or_else(|| p.default.as_ref().map(|d| self.0.qualify(&ty.module, &self.0.unalias(&ty.module, d))))).collect();
                    let Some(a) = a else { continue };
                    // Still a type parameter of the code around it, or something without a name?
                    let vague = |t: &Type| { let x = txt(t); x.contains("Dyn") || x.contains("impl ") || x.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w.len() == 1 && w.chars().all(|c| c.is_uppercase())) };
                    if a.iter().any(vague) { continue; }
                    let a: Vec<Type> = a.iter().map(|t| syn::parse_str(&forever(t)).unwrap_or_else(|_| t.clone())).collect();
                    if !self.2.insert(format!("{i} {}", a.iter().map(crate::prog::norm).collect::<Vec<_>>().join(","))) { continue; }
                    self.1.push((i as usize, a.clone()));
                    if depth > 6 { continue; }
                    let with = g.type_params().map(|p| p.ident.to_string()).zip(a.iter().map(|a| a.to_token_stream())).collect();
                    for v in &ty.variants { for f in &v.ftypes { self.add(&ty.module, &subst(f, &with), depth + 1); } }
                }
            }
        }
        let mut f = Find(self, vec![], HashSet::new());
        for c in &self.calls {
            let n = Names { top: self.top.clone(), generics: self.generics(&c.file, c.line), alias: &self.alias };
            for t in c.params.iter().chain([&c.ret]) { if t.contains('<') && !t.contains('{') { if let Some(t) = clean(t, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) { f.add("", &t, 0); } } }
        }
        for t in &self.p.types { if self.types.contains(&strip(&t.key)) { for v in &t.variants { for x in &v.ftypes { f.add(&t.module, x, 0); } } } }
        f.1
    }
    /// Each `take!(T; v)` makes the compiler answer a dozen questions about `T`.
    /// One function per type, and it answers them once.
    fn share(&self, module: &str, text: &str, bad: &HashSet<String>, help: &mut BTreeMap<String, String>) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(i) = rest.find("::rustlive::") {
            let (head, r) = rest.split_at(i);
            out.push_str(head);
            let name = r["::rustlive::".len()..].split('!').next().unwrap_or("");
            let open = "::rustlive::".len() + name.len() + 1;
            if !matches!(name, "take" | "copied" | "arg" | "fits" | "shape") || !r[open..].starts_with('(') { out.push_str("::rustlive::"); rest = &r["::rustlive::".len()..]; continue; }
            let end = close(r, open).unwrap();
            let inner = &r[open + 1..end - 1];
            let mut d = 0;
            let k = inner.char_indices().find(|(_, c)| { match c { '[' | '(' => d += 1, ']' | ')' => d -= 1, _ => {} } *c == ';' && d == 0 }).map_or(0, |x| x.0);
            let (t, more) = (inner[..k].trim(), &inner[k + 1..]);
            let more = self.share(module, more, bad, help);
            rest = &r[end..];
            let id = format!("help {name} {module} {t}");
            let spelled = syn::parse_str::<Type>(t).ok().and_then(|x| self.spell(module, &x));
            let Some(x) = spelled.filter(|_| !bad.contains(&id)) else { let _ = write!(out, "::rustlive::{name}!({t}; {more})"); continue };
            let h = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); (name, t).hash(&mut h); format!("{name}_{:012x}", h.finish() & 0xffff_ffff_ffff) };
            help.entry(h.clone()).or_insert_with(|| format!("/*L:{}*/ {}\n", id.replace("*/", "* /"), match name {
                "take" | "copied" => format!("fn {h}(v: V) -> Option<{x}> {{ ::rustlive::{name}!({x}; v) }}"),
                "arg" => format!("fn {h}(v: V, m: bool) -> Option<rt::Arg<{x}>> {{ ::rustlive::arg!({x}; v, m) }}"),
                "fits" => format!("fn {h}(v: &V, r: bool) -> bool {{ ::rustlive::fits!({x}; v, r) }}"),
                _ => format!("fn {h}() -> &'static Vt {{ ::rustlive::shape!({x}; {more}) }}"),
            }));
            if name == "shape" { let _ = write!(out, "{h}()"); } else { let _ = write!(out, "{h}({})", more.trim()); }
        }
        out.push_str(rest);
        out
    }
    /// With every lifetime written out, or `None` if we cannot tell where they go.
    fn spell(&self, module: &str, t: &Type) -> Option<String> {
        struct S<'a>(&'a Gen, &'a str, bool);
        impl syn::visit_mut::VisitMut for S<'_> {
            fn visit_type_mut(&mut self, t: &mut Type) { if matches!(t, Type::Infer(_) | Type::BareFn(_) | Type::ImplTrait(_)) { self.2 = false; } syn::visit_mut::visit_type_mut(self, t); }
            fn visit_type_path_mut(&mut self, t: &mut TypePath) {
                syn::visit_mut::visit_type_path_mut(self, t);
                let s: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let p = &self.0.p;
                let ty = if s[0] == "crate" { let k = s[1..].join("::"); p.tnames.get(&k).or_else(|| p.tnames.get(&format!("lib::{k}"))).or_else(|| p.tnames.get(&format!("main::{k}"))).copied() } else if s.len() == 1 { p.resolve_ty(self.1, &s[0]) } else { None };
                let n = ty.and_then(|i| match &p.types[i as usize].src { Some(Item::Struct(s)) => Some(s.generics.lifetimes().count()), Some(Item::Enum(s)) => Some(s.generics.lifetimes().count()), _ => None }).unwrap_or(0);
                let n = if n == 0 && s.last().unwrap() == "Formatter" { 1 } else { n };
                let last = t.path.segments.last_mut().unwrap();
                if n == 0 || matches!(&last.arguments, syn::PathArguments::AngleBracketed(a) if a.args.iter().any(|a| matches!(a, syn::GenericArgument::Lifetime(_)))) { return; }
                let given: Vec<TokenStream> = match &last.arguments { syn::PathArguments::AngleBracketed(a) => a.args.iter().map(|a| a.to_token_stream()).collect(), _ => vec![] };
                let l = vec![quote::quote!('static); n];
                last.arguments = syn::PathArguments::AngleBracketed(syn::parse2(quote::quote!(<#(#l,)* #(#given),*>)).unwrap());
            }
        }
        let mut t = t.clone();
        let mut s = S(self, module, true);
        syn::visit_mut::VisitMut::visit_type_mut(&mut s, &mut t);
        if s.2 { Some(forever(&t)) } else { None }
    }
    /// The same type, written so that it means the same in any module.
    fn qualify(&self, module: &str, t: &Type) -> Type {
        struct Q<'a>(&'a Gen, &'a str);
        impl syn::visit_mut::VisitMut for Q<'_> {
            fn visit_type_path_mut(&mut self, t: &mut TypePath) {
                syn::visit_mut::visit_type_path_mut(self, t);
                if t.qself.is_some() || t.path.leading_colon.is_some() || t.path.segments.len() != 1 || self.1.is_empty() { return; }
                let n = t.path.segments[0].ident.to_string();
                // `use std::str` does not change what `str` is.
                if n == "str" || prim(&Type::Path(t.clone())) { return; }
                let p = &self.0.p;
                let full = match p.resolve_ty(self.1, &n).map(|i| &p.types[i as usize]).filter(|t| t.src.is_some()) {
                    Some(t) => format!("crate::{}", strip(&t.key)),
                    None => match p.around(self.1).find_map(|m| p.uses.get(m).and_then(|u| u.get(&n))) { Some(u) if !u.starts_with("crate") && !u.starts_with("super") && !u.starts_with("self") => format!("::{u}"), _ => return },
                };
                let a = t.path.segments[0].arguments.clone();
                if let Ok(mut q) = syn::parse_str::<syn::Path>(&full) { q.segments.last_mut().unwrap().arguments = a; t.path = q; }
            }
        }
        let mut t = t.clone();
        syn::visit_mut::VisitMut::visit_type_mut(&mut Q(self, module), &mut t);
        t
    }
    /// Replaces the app's type aliases: `CompileResult<T>` is really `Result<T, CompileError>`.
    fn unalias(&self, module: &str, t: &Type) -> Type {
        struct Un<'a>(&'a Gen, &'a str);
        impl syn::visit_mut::VisitMut for Un<'_> {
            fn visit_type_mut(&mut self, t: &mut Type) {
                for _ in 0..8 {
                    let Type::Path(p) = &*t else { break };
                    let q: Vec<String> = p.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).collect();
                    if q.len() == 2 && q[0] == "Result" && q[1] == "fmt" { *t = syn::parse_quote!(::std::result::Result<(), ::std::fmt::Error>); break; }
                    if q.len() == 2 && q[0] == "Result" && q[1] == "io" && args(t).len() == 1 { let x = args(t).remove(0); *t = syn::parse_quote!(::std::result::Result<#x, ::std::io::Error>); break; }
                    if p.path.segments.len() != 1 { break; }
                    let Some((m, a)) = self.0.p.alias_of(self.1, &p.path.segments[0].ident.to_string()) else { break };
                    let given = args(t);
                    let mut with = HashMap::new();
                    for (k, g) in a.generics.type_params().enumerate() { let v = given.get(k).map(|t| t.to_token_stream()).or(g.default.as_ref().map(|t| t.to_token_stream())); if let Some(v) = v { with.insert(g.ident.to_string(), v); } }
                    let n = subst(&if m == self.1 { (*a.ty).clone() } else { self.0.qualify(m, &a.ty) }, &with);
                    if txt(&n) == txt(t) { break; }
                    *t = n;
                }
                syn::visit_mut::visit_type_mut(self, t);
            }
        }
        let mut t = t.clone();
        syn::visit_mut::VisitMut::visit_type_mut(&mut Un(self, module), &mut t);
        t
    }

    /// Concrete enough to wrap?
    fn plain(&self, f: &FnE) -> bool {
        let s = &f.sig;
        let me = f.imp.as_ref().map_or(true, |i| only_lifetimes(&i.2));
        me && (f.self_ty.is_none() || f.imp.is_some()) && !f.is_test && !self.p.is_test(&f.module) && s.constness.is_none() && s.unsafety.is_none() && s.abi.is_none() && s.variadic.is_none()
            && s.ident != "main" && !s.generics.params.iter().any(|g| !matches!(g, GenericParam::Lifetime(_))) && !txt(s).contains("impl ") && f.body.brace_token.span.open().byte_range().end > 0
    }
    fn params(&self, f: &FnE) -> Option<Vec<(String, Type)>> {
        let me = f.imp.as_ref().map(|i| i.0.clone());
        f.sig.inputs.iter().map(|a| match a {
            FnArg::Receiver(r) if r.colon_token.is_none() => { let t = me.clone()?; Some(("self".into(), match (&r.reference, &r.mutability) { (None, _) => t, (_, None) => syn::parse_quote!(&#t), _ => syn::parse_quote!(&mut #t) })) }
            FnArg::Typed(t) => match &*t.pat { syn::Pat::Ident(i) => Some((i.ident.to_string(), self.unalias(&f.scope, &t.ty))), _ => None },
            _ => None,
        }).collect()
    }
    fn this(f: &FnE, t: &Type) -> Type { // `Self` has no meaning outside the impl
        let Some(i) = &f.imp else { return t.clone() };
        fn go(t: TokenStream, me: &TokenStream, of: &TokenStream) -> TokenStream { let mut out = TokenStream::new(); let mut it = t.into_iter().peekable(); while let Some(t) = it.next() { match t { TokenTree::Ident(i) if i == "Self" => out.extend(if matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':') { of.clone() } else { me.clone() }), TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream(), me, of)))]), t => out.extend([t]) } } out }
        // `Self::Error` is `<T as TryFrom<X>>::Error`.
        let me = &i.0;
        let of = i.1.as_ref().map_or(quote::quote!(<#me>), |t| quote::quote!(<#me as #t>));
        syn::parse2(go(t.to_token_stream(), &me.to_token_stream(), &of)).unwrap_or_else(|_| t.clone())
    }
    fn ret(s: &Signature) -> Type { match &s.output { ReturnType::Default => syn::parse_quote!(()), ReturnType::Type(_, t) => (**t).clone() } }
    /// Lets interpreted code call this compiled function.
    fn native(&self, f: &FnE) -> Option<Line> {
        let mut l = self.native_as(f, false)?;
        l.alt = self.native_as(f, true).filter(|a| a.code != l.code).map(|a| Box::new(Line { id: format!("{} +all", a.id), ..a }));
        Some(l)
    }
    /// `all`: the result may borrow from any argument, not only from those that Rust's rules suggest.
    fn native_as(&self, f: &FnE, all: bool) -> Option<Line> {
        if let Some(how) = f.key.split("::fmt@").nth(1) {
            let me = txt(&f.imp.as_ref()?.0);
            return Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, |a| {{ let mut a = a.into_iter(); let x = ::rustlive::arg!({me}; a.next()?, false)?; if let V::S(b) = a.next()? {{ b.borrow_mut().push_str(&format!(\"{}\", &*x)); }} Some(ok(V::Unit)) }}));", f.key, if how == "Debug" { "{:?}" } else { "{}" }), alt: None });
        }
        let (mut pre, mut e) = (String::new(), vec![]);
        let ret = Self::this(f, &self.unalias(&f.scope, &Self::ret(&f.sig)));
        let tie = ret_borrows(&ret) || self.borrows(f, &ret);
        let ps = self.params(f)?;
        let free = |t: &Type| matches!(t, Type::Reference(r) if r.lifetime.as_ref().map_or(true, |l| l.ident == "_"));
        // Without names, the result's lifetime is that of `self`, or of the only reference there is.
        let from = if !self.elides(f, &ret) { None } else if ps.first().map_or(false, |p| p.0 == "self" && free(&p.1)) { Some(0) } else if ps.iter().filter(|p| free(&p.1)).count() == 1 { ps.iter().position(|p| free(&p.1)) } else { None };
        for (i, (_, t)) in ps.iter().enumerate() {
            // With a lifetime that has a name it may end up in another argument.
            let long = if matches!(t, Type::Reference(r) if r.lifetime.as_ref().map_or(false, |l| l.ident != "_")) { For::Ever } else if tie && (all || from == Some(i)) { For::Result } else { For::Call };
            let (s, x) = arg(&Self::this(f, t), i, "a.next()?", long)?; pre += &s; e.push(x);
        }
        let name = &f.sig.ident;
        let callee = match &f.imp { None => name.to_string(), Some(i) => match &i.1 { None => format!("<{}>::{name}", elided(&i.0)), Some(t) => format!("<{} as {}>::{name}", elided(&i.0), elided(t)) } };
        let run = tied(&ret, &with_formatter(ps.iter().map(|p| &p.1), format!("{callee}({}){}", e.join(", "), if f.sig.asyncness.is_some() { ".await" } else { "" })), tie);
        if tie { pre = format!("let own = rt::owners(a.as_slice()); {pre}"); }
        let body = if f.sig.asyncness.is_some() { format!("rt::fut(async move {{ let mut a = a.into_iter(); {pre} Some({run}) }})") } else { format!("let mut a = a.into_iter(); {pre} Some({run})") };
        Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, |a| {{ {body} }}));", f.key), alt: None })
    }
    /// The function in its new version, compiled outside of the app: it sees what its
    /// module sees, and a method becomes one of a trait that only we know.
    fn over(&self, f: &FnE, lib: &str, bad: &HashSet<String>, base: &Path) -> Option<String> {
        if f.sig.generics.type_params().next().is_some() { return None; }
        let at = |m: &str| { let m = strip(m); if matches!(m.as_str(), "lib" | "main") { format!("::{lib}") } else { format!("::{lib}::{m}") } };
        let here = at(&f.module);
        // `crate::`, `self::` and `super::` start from somewhere else now.
        fn moved(t: TokenStream, lib: &str, here: &str) -> TokenStream {
            let (mut out, mut it) = (TokenStream::new(), t.into_iter().peekable());
            while let Some(t) = it.next() {
                match &t {
                    TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), moved(g.stream(), lib, here)); n.set_span(g.span()); out.extend([TokenTree::Group(n)]); }
                    TokenTree::Ident(i) if (i == "crate" || i == "self" || i == "super") && matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == proc_macro2::Spacing::Joint) => {
                        let up = |h: &str| h.rsplit_once("::").map_or(h.to_string(), |x| x.0.to_string());
                        let mut to = if i == "crate" { format!("::{lib}") } else if i == "super" { up(here) } else { here.to_string() };
                        // `super::super::`: the first `::` is still to come.
                        loop { let mut ahead = it.clone(); ahead.next(); ahead.next(); if !matches!(ahead.next(), Some(TokenTree::Ident(i)) if i == "super") || !matches!(ahead.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':') { break; } for _ in 0..3 { it.next(); } to = up(&to); }
                        out.extend(to.parse::<TokenStream>().unwrap());
                    }
                    _ => out.extend([t]),
                }
            }
            out
        }
        // `include_str!("x.html")` looks next to the file, `Self::Error` is in the `impl`.
        fn fixed_up(t: TokenStream, dir: &Path, own: &HashMap<String, TokenStream>) -> TokenStream {
            let l: Vec<TokenTree> = t.into_iter().collect();
            let is = |t: Option<&TokenTree>, c: char| matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c);
            let (mut out, mut i) = (TokenStream::new(), 0);
            while i < l.len() {
                match &l[i] {
                    TokenTree::Group(g) => {
                        let file = if i > 1 && is(l.get(i - 1), '!') && matches!(&l[i - 2], TokenTree::Ident(m) if m == "include_str" || m == "include_bytes" || m == "include") { syn::parse2::<syn::LitStr>(g.stream()).ok() } else { None };
                        let inner = match file { Some(f) => { let p = dir.join(f.value()); let p = p.to_string_lossy(); quote::quote!(#p) } None => fixed_up(g.stream(), dir, own) };
                        let mut n = proc_macro2::Group::new(g.delimiter(), inner); n.set_span(g.span()); out.extend([TokenTree::Group(n)]);
                    }
                    TokenTree::Ident(s) if s == "Self" && is(l.get(i + 1), ':') && matches!(l.get(i + 3), Some(TokenTree::Ident(n)) if own.contains_key(&n.to_string())) => { if let TokenTree::Ident(n) = &l[i + 3] { out.extend(own[&n.to_string()].clone()); } i += 3; }
                    t => out.extend([t.clone()]),
                }
                i += 1;
            }
            out
        }
        let dir = self.root_src.join(f.file.strip_prefix(&self.root).ok()?.parent()?);
        let mut own = HashMap::new();
        if let Some(im) = &f.imp { if let Some(tr) = &im.1 { let t = &im.0; for n in &im.3 { let id = quote::format_ident!("{n}"); own.insert(n.clone(), quote::quote!(<#t as #tr>::#id)); } } }
        let go = |t: TokenStream| moved(fixed_up(t, &dir, &own), lib, &here).to_string();
        // The items of its module, which may be inside of the file's.
        let file = module(&self.root, &f.file);
        let inner = f.module.strip_prefix(&file)?;
        let built = std::fs::read_to_string(base.join(f.file.strip_prefix(&self.root).ok()?)).unwrap_or_default();
        let text = self.src.get(&*f.file)?;
        let items = crate::prog::items_of(text, inner)?;
        let (added, more) = crate::prog::added(&built, text, inner);
        let mut out = format!("use {here}::*;\nuse ::rustlive::{{rt::{{self, Reg}}, value::*}};\n");
        for i in &items { if let Item::Use(u) = i { let mut u = u.clone(); u.vis = Visibility::Inherited; let _ = writeln!(out, "{}", go(quote::quote!(#u))); } }
        for i in &added {
            // One for every patch would not be one.
            if matches!(i, Item::Static(_)) { return None; }
            let _ = writeln!(out, "{}", go(quote::quote!(#i)));
        }
        let same = |sig: &Signature, b: &syn::Block| *sig == f.sig && *b == *f.body;
        let attrs = items.iter().find_map(|i| match i { Item::Fn(x) if same(&x.sig, &x.block) => Some(x.attrs.clone()), Item::Impl(x) => x.items.iter().find_map(|i| if let syn::ImplItem::Fn(x) = i { if same(&x.sig, &x.block) { Some(x.attrs.clone()) } else { None } } else { None }), _ => None })?;
        let (sig, body, name) = (&f.sig, &*f.body, &f.sig.ident);
        let l = self.native(f)?;
        let l = if !bad.contains(&l.id) { l.code } else { l.alt.filter(|a| !bad.contains(&a.id))?.code };
        // The list of `rejected.txt` is for wrappers. Here the function itself is what counts.
        let mut l = l.replacen(&format!("r.fns.push(({:?}, ", f.key), &format!("r.over.push(({:?}, {}, ", f.key, crate::prog::finger(&f.sig, &f.body, more)), 1);
        match &f.imp {
            None => { let _ = writeln!(out, "{}", go(quote::quote!(#(#attrs)* pub #sig #body))); }
            Some(i) => {
                let (t, g) = (&i.0, &i.2);
                // Inside of an `impl`, the methods of its trait can be used without importing it.
                if let Some(tr) = &i.1 { let mut tr = tr.clone(); for s in &mut tr.segments { s.arguments = syn::PathArguments::None; } let _ = writeln!(out, "{}", go(quote::quote!(use #tr as _;))); }
                let (params, _, wher) = g.split_for_impl();
                let mut decl = f.sig.clone();
                for a in &mut decl.inputs { match a { FnArg::Receiver(r) => if r.reference.is_none() { r.mutability = None; }, FnArg::Typed(t) => *t.pat = syn::parse_quote!(_) } }
                let lt: Vec<_> = g.lifetimes().map(|l| &l.lifetime).collect();
                let _ = writeln!(out, "{}\n{}", go(quote::quote!(trait __Over #params: Sized #wher { #decl; })), go(quote::quote!(impl #params __Over<#(#lt),*> for #t #wher { #(#attrs)* #sig #body })));
                let t = elided(t);
                if let Some(how) = f.key.split("::fmt@").nth(1) {
                    // Its native version formats the value. This one has to be asked for.
                    let how = if how == "Debug" { "Debug" } else { "Display" };
                    let _ = writeln!(out, "struct __Fmt<T>(T);\nimpl {} ::std::fmt::{how} for __Fmt<&{t}> {{ fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {{ <{t} as __Over>::fmt(self.0, f) }} }}", params.to_token_stream(), t = go(i.0.to_token_stream()));
                    if !l.contains("&*x));") { return None; }
                    l = l.replace("&*x));", "__Fmt(&*x)));");
                    let _ = writeln!(out, "pub fn register(r: &mut Reg) {{\n{}\n}}", outside(&l, lib));
                    return Some(out);
                }
                let old = match &i.1 { None => format!("<{t}>::{name}("), Some(tr) => format!("<{t} as {}>::{name}(", elided(tr)) };
                if !l.contains(&old) { return None; }
                l = l.replace(&old, &format!("<{t} as __Over>::{name}("));
            }
        }
        let _ = writeln!(out, "pub fn register(r: &mut Reg) {{\n{}\n}}", outside(&l, lib));
        Some(out)
    }
    /// The check at a function's entry: edited since the build? Then interpret it.
    fn entry(&self, f: &FnE) -> Option<Line> {
        if let Some(how) = f.key.split("::fmt@").nth(1) {
            let (k, _) = (&f.key, how);
            let b = f.sig.inputs.iter().nth(1).and_then(|a| if let FnArg::Typed(t) = a { if let syn::Pat::Ident(i) = &*t.pat { Some(i.ident.to_string()) } else { None } } else { None })?;
            return Some(Line { id: format!("entry {k}"), code: format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; let s = string(\"\"); rt::enter({k:?}, rt::args(|| vec![{}, s.clone()]), |_| Some(())); return {b}.write_str(&rt::str_arg(&s).unwrap()); }}", see(&f.imp.as_ref()?.0, &format!("unsafe {{ &*rt::erase::<_, {}>(self as *const _) }}", fixed(&f.imp.as_ref()?.0)), "true")), alt: None });
        }
        if !self.known(f) { return None; }
        let mut a = vec![];
        for (n, t) in self.params(f)? {
            let t = Self::this(f, &t);
            a.push(match &t {
                Type::Reference(r) => {
                    let (e, mu) = (&*r.elem, r.mutability.is_some());
                    if matches!(e, Type::TraitObject(_) | Type::ImplTrait(_)) { return None; }
                    if matches!(ty_name(e).as_str(), "str" | "Path" | "OsStr") { if mu { return None; } a.push(ref_v(e, &n)); continue; }
                    if let Type::Slice(s) = e { if mu { return None; } a.push(format!("arr(unsafe {{ rt::recast::<_, {}>({n}) }}.iter().map(|x| {}).collect())", forever(&t), see(&s.elem, "x", "true"))); continue; }
                    // The value outlives this call; only the name of its lifetime is hidden.
                    let p = format!("unsafe {{ &*rt::erase::<_, {}>({} as *const _) }}", fixed(e), if mu { format!("(&mut *{n})") } else { n.clone() });
                    if mu && !shape(e) && !boxed(e) && !matches!(e, Type::Reference(_)) { format!("::rustlive::lent!({p}, false)") } else { see(e, &format!("({p})"), if mu { "false" } else { "true" }) }
                }
                t if self.borrows(f, t) => to_v(t, &format!("unsafe {{ rt::recast::<_, {}>({n}) }}", forever(t))),
                t => to_v(t, &n),
            });
        }
        let ret = Self::this(f, &self.unalias(&f.scope, &Self::ret(&f.sig)));
        let conv = from_v(&ret, "v")?;
        let (a, k) = (a.join(", "), &f.key);
        // What it returns may borrow from what it was given.
        let l = if self.borrows(f, &ret) { (format!("unsafe {{ rt::recast::<{}, _>(", forever(&ret)), ") }") } else { (String::new(), "") };
        Some(Line { id: format!("entry {k}"), code: if f.sig.asyncness.is_some() { format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; let f = rt::enter_async({k:?}, rt::args(|| vec![{a}]), |v| {conv}); return {}f.await{}; }}", l.0, l.1) } else { format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; return {}rt::enter({k:?}, rt::args(|| vec![{a}]), |v| {conv}){}; }}", l.0, l.1) }, alt: None })
    }
    /// May contain a lifetime, written or not: `Token` can be short for `Token<'src>`.
    fn borrows(&self, f: &FnE, t: &Type) -> bool {
        let x = txt(t);
        x.contains(['\'', '&']) || x.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| self.p.resolve_ty(&f.module, w).map_or(false, |i| match &self.p.types[i as usize].src { Some(Item::Struct(s)) => !s.generics.params.is_empty(), Some(Item::Enum(e)) => !e.generics.params.is_empty(), _ => false }))
    }
    /// Function pointers: calling the ones that compiled code has, and making them
    /// from our functions wherever one is used as a value.
    fn pointers(&self) -> Vec<(String, Line)> {
        struct B(Vec<Type>);
        impl<'a> syn::visit::Visit<'a> for B { fn visit_type(&mut self, t: &'a Type) { if let Type::BareFn(f) = t { if f.unsafety.is_none() && f.abi.is_none() { self.0.push(t.clone()); } } syn::visit::visit_type(self, t); } }
        let mut all: BTreeMap<String, Type> = BTreeMap::new();
        let mut add = |module: &str, t: &Type| { let mut b = B(vec![]); syn::visit::Visit::visit_type(&mut b, &self.qualify(module, &self.unalias(module, t))); for t in b.0 { all.entry(fn_norm(&t)).or_insert(t); } };
        for t in self.p.types.iter().filter(|t| t.src.is_some() && self.p.mods.contains(&t.module) && !self.p.is_test(&t.module)) { for v in &t.variants { for x in &v.ftypes { add(&t.module, x); } } }
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { for a in &f.sig.inputs { if let FnArg::Typed(a) = a { add(&f.module, &a.ty); } } }
        if all.is_empty() { return vec![]; }
        // Functions named somewhere without being called.
        struct U(Vec<Vec<String>>);
        impl<'a> syn::visit::Visit<'a> for U {
            fn visit_expr_call(&mut self, c: &'a syn::ExprCall) { if !matches!(&*c.func, syn::Expr::Path(_)) { syn::visit::Visit::visit_expr(self, &c.func); } for a in &c.args { syn::visit::Visit::visit_expr(self, a); } }
            fn visit_expr_path(&mut self, p: &'a syn::ExprPath) { self.0.push(p.path.segments.iter().map(|s| s.ident.to_string()).collect()); }
        }
        let mut used = BTreeSet::new();
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { let mut u = U(vec![]); syn::visit::Visit::visit_block(&mut u, &f.body); for s in u.0 { if let Some(i) = self.p.resolve_fn(&f.scope, &s) { used.insert(i); } } }
        let mut out = vec![];
        for (n, t) in &all {
            let Type::BareFn(b) = t else { continue };
            let ret = if let ReturnType::Type(_, t) = &b.output { (**t).clone() } else { syn::parse_quote!(()) };
            if let Some((pre, e, fit)) = b.inputs.iter().enumerate().map(|(i, a)| { let (p, e) = arg(&a.ty, i + 1, "a.next()?", For::Call)?; Some((p, e, fits(&a.ty, &format!("&a[{}]", i + 1), false)?)) }).collect::<Option<Vec<_>>>().map(|l| (l.iter().map(|x| x.0.clone()).collect::<String>(), l.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", "), l.iter().map(|x| format!(" && {}", x.2)).collect::<String>())) {
                let x = txt(t);
                out.push((String::new(), Line { id: format!("call {n}"), code: format!("r.method(Shim {{ name: \"call!\", args: {n:?}, ret: \"\", full: \"\", n: {}, loose: false, fits: |a| ::rustlive::fits!({x}; &a[0], false){fit}, call: |a| {{ let mut a = a.into_iter(); let a0 = rt::fn_from::<{x}>(a.next()?, {n:?})?; {pre} Some({}) }} }});", b.inputs.len() + 1, to_v(&ret, &format!("a0({e})"))), alt: None }));
            }
            for f in used.iter().map(|i| &self.p.fns[*i as usize]).filter(|f| f.imp.is_none() && self.p.mods.contains(&f.module) && only_lifetimes(&f.sig.generics)) {
                let Some(ps) = self.params(f) else { continue };
                let as_ptr: Type = { let i = ps.iter().map(|p| &p.1); let r = self.unalias(&f.scope, &Self::ret(&f.sig)); if matches!(&f.sig.output, ReturnType::Default) { syn::parse_quote!(fn(#(#i),*)) } else { syn::parse_quote!(fn(#(#i),*) -> #r) } };
                if fn_norm(&as_ptr) == *n { out.push((f.module.clone(), Line { id: format!("pointer {} {n}", f.key), code: format!("r.ptrs.push(({:?}, {n:?}, || ::rustlive::own!(super::{} as {})));", f.key, f.sig.ident, txt(t)), alt: None })); }
            }
        }
        out
    }
    /// Has a lifetime that is not written out, so that Rust's elision rules apply.
    fn elides(&self, f: &FnE, t: &Type) -> bool {
        struct E<'a>(&'a Gen, &'a FnE, bool);
        impl<'a> syn::visit::Visit<'a> for E<'_> {
            fn visit_type_reference(&mut self, r: &'a TypeReference) { if r.lifetime.is_none() { self.2 = true; } syn::visit::visit_type_reference(self, r); }
            fn visit_lifetime(&mut self, l: &'a Lifetime) { if l.ident == "_" { self.2 = true; } }
            fn visit_type_path(&mut self, t: &'a TypePath) { let l = t.path.segments.last().unwrap(); if l.arguments.is_empty() && self.0.borrows(self.1, &Type::Path(t.clone())) { self.2 = true; } syn::visit::visit_type_path(self, t); }
        }
        let mut e = E(self, f, false);
        syn::visit::Visit::visit_type(&mut e, t);
        e.2
    }
    /// Values of types that are not ours, in patterns: `ErrorKind::NotFound =>`.
    /// Compiled code compares them without ever making one.
    fn pattern_values(&self, f: &FnE) -> Vec<Line> {
        struct Pats(Vec<syn::Path>);
        impl<'a> syn::visit::Visit<'a> for Pats { fn visit_pat(&mut self, p: &'a syn::Pat) { if let syn::Pat::Path(p) = p { if p.qself.is_none() && p.path.segments.len() > 1 { self.0.push(p.path.clone()); } } syn::visit::visit_pat(self, p); } }
        let mut l = Pats(vec![]);
        syn::visit::Visit::visit_block(&mut l, &f.body);
        l.0.iter().filter_map(|p| {
            let s: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
            let of = &s[s.len() - 2];
            if of == "Self" || self.p.resolve_ty(&f.scope, of).map_or(false, |i| self.p.types[i as usize].src.is_some() || i < 6) || self.p.alias_of(&f.scope, of).is_some() || self.p.gnames.contains_key(s.last().unwrap()) { return None; }
            let id = format!("{of}::{}", s.last().unwrap());
            Some(Line { id: format!("value {} {id}", f.module), code: format!("r.consts.insert({id:?}, || ::rustlive::own!({}));", txt(p)), alt: None })
        }).collect()
    }
    /// Why a function cannot be edited live, in words.
    fn why(&self, f: &FnE, bad: &HashSet<String>) -> String {
        let s = &f.sig;
        if s.ident == "main" || f.is_test { return "main or a test".into(); }
        if s.constness.is_some() || s.unsafety.is_some() || s.abi.is_some() { return "const or unsafe fn".into(); }
        if s.generics.params.iter().any(|g| !matches!(g, GenericParam::Lifetime(_))) || txt(s).contains("impl ") { return "generic function".into(); }
        let Some(imp) = f.imp.as_ref().map_or(Some(None), |i| Some(Some(i))) else { return String::new() };
        if imp.map_or(false, |i| !only_lifetimes(&i.2)) { return "method of a generic type".into(); }
        if f.self_ty.is_some() && f.imp.is_none() { return "default method of a trait".into(); }
        let Some(p) = self.params(f) else { return "parameter pattern".into() };
        let _ = &p;
        if !self.known(f) {
            return "returns an iterator or trait object".into();
        }
        if bad.contains(&format!("entry {}", f.key)) { return "rejected by rustc".into(); }
        "signature has no conversion".into()
    }
    /// Every type in the signature is one we can hand over. Iterators of `std` have no counterpart here.
    fn known(&self, f: &FnE) -> bool {
        fn names(t: TokenStream, out: &mut Vec<String>) { let mut tick = false; for t in t { let was = tick; tick = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); match t { TokenTree::Ident(i) if !was => out.push(i.to_string()), TokenTree::Group(g) => names(g.stream(), out), _ => {} } } }
        if self.params(f).is_none() { return false; }
        let mut r = vec![];
        names(self.unalias(&f.scope, &Self::this(f, &Self::ret(&f.sig))).to_token_stream(), &mut r);
        if r.iter().any(|n| matches!(n.as_str(), "dyn" | "Iter" | "IterMut" | "IntoIter" | "Keys" | "Values" | "Chars" | "Lines" | "Split" | "Map" | "Filter" | "Item")) { return false; }
        true
    }

    fn write(&mut self, app: &Path, base: &Path, bad: &HashSet<String>) -> Res<Summary> {
        let dropped = bad.iter().filter(|b| b.starts_with("type ")).map(|b| strip(&b[5..])).collect::<Vec<_>>();
        for d in dropped { if self.types.remove(&d) { self.cache = None; } }
        // A type we cannot rebuild from its fields is not one we can take apart.
        let hopeless: Vec<String> = self.p.types.iter().filter(|t| self.types.contains(&strip(&t.key)) && self.conv(t, None).is_none()).map(|t| strip(&t.key)).collect();
        if !hopeless.is_empty() { for h in hopeless { self.types.remove(&h); } self.cache = None; }
        let mark = |l: &Line| format!("/*L:{}*/ {}\n", l.id.replace("*/", "* /"), l.code.replace('\n', " "));
        let ok = |l: &Line| !bad.contains(&l.id);
        let mut sum = Summary { fns: 0, entry: 0, types: 0, calls: 0, consts: 0, dropped: bad.iter().filter(|b| !b.starts_with('!')).count() };
        let mut reg = String::new();
        let mut edits: BTreeMap<PathBuf, Vec<(usize, String)>> = BTreeMap::new();
        let mut tail: BTreeMap<String, (String, String)> = BTreeMap::new();
        for t in &self.p.types { if self.types.contains(&strip(&t.key)) { if let Some(l) = self.conv(t, None).filter(ok) { sum.types += 1; tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); }
            if let Some(l) = self.default(t).filter(ok) { tail.entry(t.module.clone()).or_default().1.push_str(&mark(&l)); } } }
        for (m, l) in self.pointers() { if ok(&l) { if m.is_empty() { reg += &mark(&l); } else { tail.entry(m).or_default().1.push_str(&mark(&l)); } } }
        // `&T` to `&dyn Trait`, for the traits of the app that are used that way.
        let used: BTreeSet<String> = { struct D(BTreeSet<String>); impl<'a> syn::visit::Visit<'a> for D { fn visit_type_trait_object(&mut self, t: &'a syn::TypeTraitObject) { self.0.insert(dyn_name(&Type::TraitObject(t.clone()))); } } let mut d = D(BTreeSet::new()); for t in &self.p.types { for v in &t.variants { for t in &v.ftypes { syn::visit::Visit::visit_type(&mut d, t); } } } for f in &self.p.fns { syn::visit::Visit::visit_signature(&mut d, &f.sig); } d.0 };
        let mut whole: Vec<(usize, String)> = self.p.types.iter().enumerate().filter(|t| self.types.contains(&strip(&t.1.key))).map(|(i, t)| { let g = match &t.src { Some(Item::Struct(s)) => s.generics.params.len(), Some(Item::Enum(s)) => s.generics.params.len(), _ => 0 }; (i, if g == 0 { t.name.clone() } else { format!("{}<{}>", t.name, vec!["'static"; g].join(", ")) }) }).collect();
        for (i, a) in &self.insts() { let t = &self.p.types[*i]; let g = match &t.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => continue }; whole.push((*i, format!("{}<{}>", t.name, g.lifetimes().map(|_| "'static".to_string()).chain(a.iter().map(fixed)).collect::<Vec<_>>().join(", ")))); }
        for (i, w) in whole { let t = &self.p.types[i]; for tr in t.traits.iter().filter(|x| used.contains(*x)) {
            let l = Line { id: format!("dyn {tr} {w}"), code: format!("r.dyns.push(({tr:?}, |v| if ::rustlive::fits!({w}; &v, true) {{ ::rustlive::arg!({w}; v, false).map(|a| ::rustlive::own!(&*rt::stay(a) as &'static dyn {tr})) }} else {{ None }}));"), alt: None };
            if ok(&l) { tail.entry(t.module.clone()).or_default().1.push_str(&mark(&l)); }
        } }
        for (t, a) in &self.insts() { let t = &self.p.types[*t]; if let Some(l) = self.conv(t, Some(a)).filter(ok) { sum.types += 1; tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); } }
        for f in &self.p.fns {
            if self.p.is_test(&f.module) || f.body.brace_token.span.open().byte_range().end == 0 { continue; }
            sum.fns += 1;
            if self.p.mods.contains(&f.module) { for l in self.pattern_values(f) { let t = &mut tail.entry(f.module.clone()).or_default().1; if ok(&l) && !t.contains(&mark(&l)) { t.push_str(&mark(&l)); } } }
            if self.verbose && (!self.plain(f) || self.entry(f).filter(ok).is_none()) { self.report.borrow_mut().insert(f.key.clone(), self.why(f, bad)); }
            if !self.plain(f) { continue; }
            if let Some(l) = self.native(f).and_then(|l| if ok(&l) { Some(l) } else if bad.contains(&format!("!{}", l.id)) { None } else { l.alt.map(|l| *l).filter(ok) }).filter(|_| self.p.mods.contains(&f.module)) { tail.entry(f.module.clone()).or_default().1.push_str(&mark(&l)); }
            if let Some(l) = self.entry(f).filter(ok) { sum.entry += 1; let _ = write!(reg, "r.entries.insert({:?});", f.key); edits.entry((*f.file).clone()).or_default().push((f.body.brace_token.span.open().byte_range().end, format!("\n{}", mark(&l)))); }
        }
        let way = NARROW.iter().filter(|n| bad.contains(**n)).count();
        for (file, l) in &self.wide { edits.entry(file.clone()).or_default().extend(l[way].iter().cloned()); }
        reg.push('\n');
        if self.cache.is_none() { let mut l = vec![]; self.shims(&mut l); self.cache = Some(l); }
        let calls = self.cache.as_ref().unwrap();
        // Many small modules, and every wrapper always in the same one: rustc compiles
        // a module again as soon as one line of it changes or moves.
        let small = |n: usize| (n / 8).next_power_of_two().clamp(8, 256);
        let place = |s: &str, n: usize| { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() as usize % n };
        let mut parts = vec![vec![]; small(calls.len())];
        for l in calls.iter().filter_map(|l| { let mut l = Some(l); while let Some(x) = l { if ok(x) { break; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } l }) { if l.id.starts_with("const") { sum.consts += 1 } else { sum.calls += 1 } let k = place(&l.id, parts.len()); parts[k].push(mark(l)); }
        for (m, _) in &tail { let l = Line { id: format!("module {m}"), code: format!("crate::{}__live_here::register(r);", if matches!(m.as_str(), "lib" | "main") { String::new() } else { format!("{}::", m.trim_start_matches("lib::").trim_start_matches("main::")) }), alt: None }; if ok(&l) { reg += &mark(&l); } }
        for (file, l) in &mut edits {
            let mut s = self.src[file].clone();
            l.sort_by(|a, b| b.0.cmp(&a.0));
            for (at, t) in l.iter() { s.insert_str(*at, t); }
            let m = module(&self.root, file);
            if let Some((ty, f)) = tail.get(&m) {
                let mut help = BTreeMap::new();
                let (ty, f) = (self.share(&m, ty, bad, &mut help), self.share(&m, f, bad, &mut help));
                let ty = help.into_values().collect::<String>() + &ty;
                // In a file of its own, so that its lines stay where they are when yours move.
                let p = app.join("src/__live").join(format!("in_{}.rs", m.replace("::", "_")));
                put(&p, &format!("use super::*;\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::*}};\n{ty}pub(crate) fn register(r: &mut Reg) {{\n{f}}}\n"))?;
                let _ = write!(s, "\n#[allow(warnings, clippy::all)]\n#[path = {p:?}]\npub(crate) mod __live_here;\n"); }
            if matches!(m.as_str(), "lib" | "main") { s += "\n#[allow(warnings, clippy::all)]\npub(crate) mod __live;\n"; }
            // This copy is full of generated code; warnings about it help nobody.
            if matches!(m.as_str(), "lib" | "main") && !s.starts_with("#!/") { s.insert_str(0, "#![allow(warnings)] "); }
            put(&app.join("src").join(file.strip_prefix(&self.root).unwrap()), &s)?;
        }
        let mut extra = String::new();
        let uses = |s: &str| self.src.values().any(|t| t.contains(s));
        let toml = std::fs::read_to_string(app.join("Cargo.toml")).unwrap_or_default();
        if toml.contains("postgres") && (uses("query!") || uses("query_as!") || uses("query_scalar!")) {
            let mut a = include_str!("../adapters/sqlx_postgres.rs").to_string();
            for (dep, tag) in [("uuid", "//uuid "), ("chrono", "//chrono "), ("serde_json", "//json ")] { let on = toml.lines().any(|l| l.trim_start().starts_with(dep)) && (dep != "serde_json" || toml.contains("\"json\"") && toml.contains("sqlx/json")); if on { a = a.replace(tag, ""); } }
            put(&app.join("src/__live/sqlx_postgres.rs"), &a)?;
            extra += "mod sqlx_postgres;\n"; reg += "sqlx_postgres::register(r);\n";
        }
        let multi = toml.contains("tokio") && (toml.contains("rt-multi-thread") || toml.contains("\"full\""));
        let stay = if multi { "Some(|f| if let Ok(h) = ::tokio::runtime::Handle::try_current() { if h.runtime_flavor() == ::tokio::runtime::RuntimeFlavor::MultiThread { ::tokio::task::block_in_place(|| h.block_on(f)); } })" } else { "None" };
        let mut help = BTreeMap::new();
        let mut reg = self.share("", &reg, bad, &mut help);
        for (k, mut l) in parts.into_iter().enumerate() {
            l.sort();
            let l = self.share("", &l.concat(), bad, &mut help);
            put(&app.join(format!("src/__live/calls_{k}.rs")), &format!("use super::*;\npub(super) fn register(r: &mut Reg) {{\n{l}}}\n"))?;
            let _ = write!(extra, "mod calls_{k};\n"); let _ = write!(reg, "calls_{k}::register(r);\n");
        }
        let mut parts = vec![String::new(); small(help.len())];
        for (n, l) in help { let k = place(&n, parts.len()); parts[k] += &l.replacen("*/ fn ", "*/ pub(super) fn ", 1); }
        for (k, l) in parts.into_iter().enumerate() { put(&app.join(format!("src/__live/help_{k}.rs")), &format!("use super::*;\n{l}"))?; let _ = write!(extra, "mod help_{k};\nuse help_{k}::*;\n"); }
        put(&app.join("src/__live/mod.rs"), &format!("//! Generated by rustlive. Do not edit.\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::*}};\n{extra}fn register(r: &mut Reg) {{\n{reg}}}\n#[inline]\npub(crate) fn on(k: &'static str) -> bool {{ static S: ::std::sync::Once = ::std::sync::Once::new(); S.call_once(|| rt::init(rt::Setup {{ src: {:?}, base: {:?}, register, stay: {stay} }})); rt::live(k) }}\n", self.root_src, base.with_file_name("base").join("src")))
            .map(|_| sum)
    }
}
/// Type parameters replaced by what they stand for.
fn subst(t: &Type, with: &HashMap<String, TokenStream>) -> Type {
    fn put(t: TokenStream, with: &HashMap<String, TokenStream>) -> TokenStream { let mut out = TokenStream::new(); let mut tick = false; for t in t { let was = tick; tick = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); match t { TokenTree::Ident(i) if !was && with.contains_key(&i.to_string()) => out.extend(with[&i.to_string()].clone()), TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), put(g.stream(), with)))]), t => out.extend([t]) } } out }
    if with.is_empty() { t.clone() } else { syn::parse2(put(t.to_token_stream(), with)).unwrap_or_else(|_| t.clone()) }
}
fn only_lifetimes(g: &syn::Generics) -> bool { g.params.iter().all(|p| matches!(p, GenericParam::Lifetime(_))) }
fn strip(k: &str) -> String { k.trim_start_matches("lib::").trim_start_matches("main::").to_string() }
/// Private modules and types become visible to the generated module.
/// The wrappers are in other modules than the types they name. With a library, a
/// patch names them from another crate even.
fn widen(l: &[Item], top: bool, all: bool, uses: bool, out: &mut Vec<(usize, String)>) {
    for i in l {
        // A function that is compiled again, outside of the app, uses what its module has.
        if all {
            let mut open = |v: &Visibility, at: usize| if matches!(v, Visibility::Inherited) { out.push((at, "pub ".into())); } else if let Visibility::Restricted(r) = v { out.push((r.pub_token.span.byte_range().start, "pub /*".into())); out.push((r.paren_token.span.close().byte_range().end, "*/".into())); };
            use syn::spanned::Spanned;
            match i {
                Item::Fn(f) => open(&f.vis, f.sig.span().byte_range().start),
                Item::Static(f) => open(&f.vis, f.static_token.span.byte_range().start),
                // Those that other modules see: through `use super::*`, at the top of the crate.
                Item::Use(u) if uses && (matches!(u.vis, Visibility::Restricted(_)) || top && !txt(&u.tree).contains('*')) => open(&u.vis, u.use_token.span.byte_range().start),
                Item::Struct(s) => for f in &s.fields { open(&f.vis, f.ident.as_ref().map_or_else(|| f.ty.span(), |i| i.span()).byte_range().start); },
                Item::Impl(x) if x.trait_.is_none() => for i in &x.items { match i { syn::ImplItem::Fn(f) => open(&f.vis, f.sig.span().byte_range().start), syn::ImplItem::Const(c) => open(&c.vis, c.const_token.span.byte_range().start), _ => {} } },
                _ => {}
            }
        }
        let (v, s) = match i { Item::Mod(m) => { if let Some((_, l)) = &m.content { widen(l, false, all, uses, out); } (&m.vis, m.mod_token.span) } Item::Struct(s) => (&s.vis, s.struct_token.span), Item::Enum(s) => (&s.vis, s.enum_token.span), Item::Type(s) => (&s.vis, s.type_token.span), Item::Const(s) => (&s.vis, s.const_token.span), Item::Trait(s) if s.unsafety.is_none() => (&s.vis, s.trait_token.span), _ => continue };
        match v {
            Visibility::Inherited => out.push((s.byte_range().start, if all { "pub " } else { "pub(crate) " }.into())),
            Visibility::Restricted(r) if all => { out.push((r.pub_token.span.byte_range().start, "pub /*".into())); out.push((r.paren_token.span.close().byte_range().end, "*/".into())); }
            _ => {}
        }
    }
}
fn put(p: &Path, s: &str) -> Res<()> { if std::fs::read_to_string(p).map_or(false, |o| o == s) { return Ok(()); } io(std::fs::create_dir_all(p.parent().unwrap()), p)?; io(std::fs::write(p, s), p) }

// ---- the whole thing ----

fn mirror(krate: &Path, to: &Path) -> Res<()> {
    io(std::fs::create_dir_all(to), to)?;
    for e in io(std::fs::read_dir(krate), krate)?.flatten() {
        let n = e.file_name();
        let d = to.join(&n);
        // Cargo finds the settings of the project, which is around the copy. Twice the
        // same flags would be other flags, and all libraries would be built again.
        if n == ".cargo" { let _ = std::fs::remove_file(&d); continue; }
        if matches!(n.to_str(), Some("target" | ".git" | "src" | "Cargo.toml" | "Cargo.lock")) { continue; }
        if d.symlink_metadata().is_err() { io(std::os::unix::fs::symlink(e.path(), &d), &d)?; }
    }
    let lock = krate.join("Cargo.lock");
    if lock.exists() { put(&to.join("Cargo.lock"), &io(std::fs::read_to_string(&lock), &lock)?)?; }
    Ok(())
}
/// Same manifest, with relative paths made absolute. Not one dependency more: then
/// the libraries are the same as those that plain cargo builds.
fn manifest(krate: &Path) -> Res<String> {
    let mut s = io(std::fs::read_to_string(krate.join("Cargo.toml")), krate)?;
    if s.contains("workspace = true") { return Err("this crate inherits settings from a workspace, which rustlive does not support yet".into()); }
    let mut k = 0;
    while let Some(i) = s[k..].find("path = \"") {
        let i = k + i + 8; let e = i + s[i..].find('"').ok_or("Cargo.toml: a path without an end")?;
        let abs = krate.join(&s[i..e]);
        // Not `path = "src/lib.rs"`, which is the copy's own.
        if s[i..e].starts_with("..") || abs.join("Cargo.toml").exists() { let abs = abs.canonicalize().unwrap_or(abs); s.replace_range(i..e, &abs.to_string_lossy()); }
        k = i;
    }
    if !s.contains("[workspace]") { s += "\n[workspace]\n"; }
    Ok(s)
}

/// And if there is no need for a patch, or nothing it could have.
pub const NOTHING: &str = "nothing that could be added";
type Found = (Vec<Call>, Vec<Konst>, Vec<Named>, Closures);
/// Every type in the current source, from rustc. It compiles a copy of the app just
/// far enough to know, and tells us only about functions that changed since the last
/// time. What it said about the others is in `dump`. Gives back the copy as well.
fn look(krate: &Path, out: &Path) -> Res<(PathBuf, Found)> {
    let (next, dump, new) = (out.join("next"), out.join("dump"), out.join("dump-new"));
    let src = next.join("src");
    let texts = |src: &Path| { let mut l = vec![]; if src.exists() { files(src, &mut l); } l.into_iter().map(|f| (format!("src/{}", f.strip_prefix(src).unwrap().display()), std::fs::read_to_string(&f).unwrap_or_default())).collect::<HashMap<String, String>>() };
    let old = texts(&src);
    let _ = std::fs::remove_dir_all(&src); let _ = std::fs::remove_dir_all(&new);
    mirror(krate, &next)?; copy(&krate.join("src"), &src)?;
    put(&next.join("Cargo.toml"), &manifest(krate)?)?;
    share(krate, out)?;
    let wrap = out.join("rustc-dump.sh");
    let (words, vars) = (out.join("types.args"), out.join("types.env"));
    let _ = std::fs::create_dir_all(out);
    script(&wrap, &format!("{TYPES}printf '%s\\n' \"$@\" > '{}'; env | grep -E '^(CARGO|OUT_DIR=)' | grep -v '^CARGO_MAKEFLAGS=' > '{}'\nexport RUSTC_BOOTSTRAP=1\nset -- \"$@\" -Zdump-mir=built -Zdump-mir-dir=\"$RUSTLIVE_DUMP\" -Zmir-include-spans=yes -Ztrim-diagnostic-paths=no -Zdump-mir-exclude-pass-number=yes\n{EMPTY}", words.display(), vars.display()))?;
    // Says that `dump` is complete and belongs to what rustc remembers.
    let (mark, id) = (out.join("dump.txt"), format!("{} {}", env!("CARGO_PKG_VERSION"), rustc_version()));
    let whole = std::fs::read_to_string(&mark).map_or(true, |m| m != id) || old.is_empty();
    let _ = std::fs::remove_file(&mark);
    // The same folder as for the app: the libraries are then there only once.
    let check = out.join("target");
    if whole { let _ = std::fs::remove_dir_all(&dump); let _ = std::fs::remove_dir_all(check.join("debug/incremental")); }
    // Cargo needs as long as rustc, only to find out that it has to call rustc. If
    // nothing changed but the source, the command is the same as the last time. With an
    // error, cargo has the last word.
    let same = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); for f in ["Cargo.toml", "Cargo.lock", "../rustc-dump.sh"] { std::fs::read(next.join(f)).unwrap_or_default().hash(&mut h); } format!("{:x}", h.finish()) };
    let same_mark = out.join("types.txt");
    let lines = |f: &Path| std::fs::read_to_string(f).unwrap_or_default().lines().map(String::from).collect::<Vec<_>>();
    let alone = !whole && !krate.join("build.rs").exists() && !std::fs::read_to_string(next.join("Cargo.toml")).unwrap_or_default().contains("path = \"/") && std::fs::read_to_string(&same_mark).map_or(false, |s| s == same);
    let quick = alone && Command::new(&wrap).args(lines(&words)).envs(lines(&vars).iter().filter_map(|l| l.split_once('='))).env("RUSTLIVE_DUMP", &new).current_dir(&next).output().map_or(false, |r| r.status.success());
    if !quick {
    let _ = std::fs::remove_file(&same_mark);
    let r = Command::new("cargo").current_dir(&next).args(["build", if krate.join("src/lib.rs").exists() { "--lib" } else { "--bins" }]).env("RUSTC_WORKSPACE_WRAPPER", &wrap).env("RUSTLIVE_DUMP", &new).env("CARGO_INCREMENTAL", "1").env("CARGO_TARGET_DIR", &check).output().map_err(|e| e.to_string())?;
    if !r.status.success() {
        // rustc still remembers what last compiled, so we do too.
        let _ = std::fs::remove_dir_all(&src);
        for (f, t) in &old { put(&next.join(f), t)?; }
        if !whole { put(&mark, &id)?; }
        return Err(format!("{BROKEN}:\n{}", String::from_utf8_lossy(&r.stderr)));
    }
    put(&same_mark, &same)?;
    }
    let now = texts(&src);
    let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    if !whole {
        // Functions that are gone, or stand somewhere else now.
        let changed: HashMap<&str, (Vec<&str>, Vec<&str>)> = old.iter().filter(|(f, t)| now.get(*f) != Some(t)).map(|(f, t)| (f.as_str(), (t.lines().collect(), now.get(f).map_or(vec![], |t| t.lines().collect())))).collect();
        if !changed.is_empty() { for f in list(&dump) {
            let t = std::fs::read_to_string(&f).unwrap_or_default();
            let moved = t.match_indices("src/").filter_map(|(i, _)| { let mut p = t[i..].split(':'); let file = p.next()?; let (a, b) = changed.get(file)?; let (l, _, m) = (p.next()?.trim().parse::<usize>().ok()?, p.next()?, p.next()?.trim().parse::<usize>().ok()?); Some((l..=m.max(l)).any(|l| a.get(l - 1) != b.get(l - 1))) }).any(|x| x);
            if moved { let _ = std::fs::remove_file(f); }
        } }
    }
    io(std::fs::create_dir_all(&dump), &dump)?;
    for f in list(&new) { io(std::fs::rename(&f, dump.join(f.file_name().unwrap())), &f)?; }
    let found = read_dump(&dump)?;
    put(&mark, &id)?;
    Ok((next, found))
}
fn script(p: &Path, s: &str) -> Res<()> { use std::os::unix::fs::PermissionsExt; put(p, s)?; io(std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)), p) }
/// `cargo check` would check every library, and `cargo build` build them after that.
/// So we always say `build`, and this script lets rustc stop after the types when it
/// comes to the app itself. Cargo gets an empty file for what it expects to find.
const TYPES: &str = r#"#!/bin/sh
# Generated by rustlive: rustc, but the app itself is only checked.
n=; t=; d=; x=; p=
for a in "$@"; do case "$p" in --crate-name) n=$a;; --crate-type) t=$a;; --out-dir) d=$a;; -C) case "$a" in extra-filename=*) x=${a#*=};; esac;; esac; p=$a; done
case "$n" in build_script_*) exec "$@";; esac
i=$#; while [ $i -gt 0 ]; do a=$1; shift; case "$a" in --emit=*link*) a=--emit=dep-info,metadata;; esac; set -- "$@" "$a"; i=$((i-1)); done
"#;
const EMPTY: &str = r#""$@" || exit
case "$t" in bin) f=$d/$n$x;; *) f=$d/lib$n$x.rlib;; esac
rm -f "$f"; : > "$f"
"#;
/// Cargo builds the generated copy through this script. It adds our part, which is
/// not in `Cargo.toml`, and remembers how the app was compiled, so that `patch` can
/// add to it. With `check`, only to see what rustc says. The debug information of the
/// app is only what a backtrace needs: all of it would be most of the size.
pub fn keeper(krate: &Path, out: &Path, check: bool) -> Res<PathBuf> {
    let (lib, deps, id) = runtime(krate)?;
    let add = format!("set -- \"$@\" --extern 'rustlive={}' -L 'dependency={}'\n", lib.display(), deps.display());
    // Cargo builds the app again if the name of the script changes, and only then.
    let (p, dir) = (out.join(format!("rustc-{}-{id}.sh", if check { "check" } else { "keep" })), out.join("args"));
    io(std::fs::create_dir_all(&dir), &dir)?;
    // Scripts of versions before this one.
    for e in std::fs::read_dir(out).into_iter().flatten().flatten() { if e.file_name().to_str().map_or(false, |n| n.starts_with("rustc-") && n.ends_with(".sh") && n != "rustc-dump.sh" && !n.contains(&id)) { let _ = std::fs::remove_file(e.path()); } }
    if check { script(&p, &format!("{TYPES}{add}{EMPTY}"))?; return Ok(p); }
    script(&p, &format!("#!/bin/sh\n# Generated by rustlive: rustc, remembering how the app was compiled.\nn=; t=; p=\nfor a in \"$@\"; do case \"$p\" in --crate-name) n=$a;; --crate-type) t=$a;; esac; p=$a; done\ncase \"$n\" in build_script_*) exec \"$@\";; esac\n{add}case \" $* \" in *\" debuginfo=2 \"*) set -- \"$@\" -Cdebuginfo=line-tables-only;; esac\ncase \"$t $*\" in lib*emit=*link*|bin*emit=*link*) printf '%s\\n' \"$@\" > '{0}'/\"$t-$n\"; env | grep -E '^(CARGO|OUT_DIR=)' | grep -v '^CARGO_MAKEFLAGS=' > '{0}'/\"env-$n\";; esac\n{1}exec \"$@\"\n", dir.display(),
        // A patch may need what the app does not use, but not a second copy of the data that goes with it.
        if crate::patch::HERE { "[ \"$t\" = bin ] && exec \"$@\" -Clink-arg=-Wl,--no-gc-sections\n" } else { "" }))?;
    Ok(p)
}
/// The part of rustlive that runs inside of your app: the library, the folder with
/// what it depends on, and a name for this version of it. Built once for every
/// version of Rust, not for every project.
fn runtime(krate: &Path) -> Res<(PathBuf, PathBuf, String)> {
    static DONE: std::sync::Mutex<Option<(PathBuf, PathBuf, String)>> = std::sync::Mutex::new(None);
    let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = &*done { return Ok(d.clone()); }
    use std::hash::{Hash, Hasher};
    let ask = |a: &[&str]| Command::new("rustc").current_dir(krate).args(a).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).map_err(|e| format!("rustc: {e}"));
    let name = |s: &dyn Fn(&mut std::collections::hash_map::DefaultHasher)| { let mut h = std::collections::hash_map::DefaultHasher::new(); s(&mut h); format!("{:08x}", h.finish() as u32) };
    let (me, version) = (Path::new(env!("CARGO_MANIFEST_DIR")), ask(&["-vV"])?);
    let dir = me.join("target/runtime").join(name(&|h| version.hash(h)));
    if !dir.exists() { eprintln!("[rustlive] building the part that goes into apps, once for this version of Rust"); }
    // Your project may use another version than the one that is the default here.
    let rustc = PathBuf::from(ask(&["--print", "sysroot"])?).join("bin/rustc");
    let mut c = Command::new("cargo");
    c.current_dir(me).args(["build", "--lib", "--no-default-features", "--profile", "live", "--message-format=json-render-diagnostics", "--quiet"]).env("CARGO_TARGET_DIR", &dir);
    for v in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET", "RUSTC_WORKSPACE_WRAPPER"] { c.env_remove(v); }
    if rustc.exists() { c.env("RUSTC", rustc); }
    let r = c.output().map_err(|e| e.to_string())?;
    let lib = String::from_utf8_lossy(&r.stdout).lines().filter_map(|l| { let j: serde_json::Value = serde_json::from_str(l).ok()?; if j["target"]["name"] != "rustlive" { return None; } j["filenames"].as_array()?.iter().find_map(|f| f.as_str().filter(|f| f.ends_with(".rlib")).map(PathBuf::from)) }).last();
    let Some(lib) = lib else { return Err(format!("rustlive itself does not compile:\n{}", String::from_utf8_lossy(&r.stderr))) };
    let id = name(&|h| crate::stamp_text(crate::stamp(&lib).unwrap()).hash(h));
    let d = (lib, dir.join("live/deps"), id);
    *done = Some(d.clone());
    Ok(d)
}
/// The libraries that plain cargo already built for this project are the ones we
/// need. Hard links to them take neither time nor space.
fn share(krate: &Path, out: &Path) -> Res<()> {
    use std::hash::{Hash, Hasher};
    let (to, mut h) = (out.join("target"), std::collections::hash_map::DefaultHasher::new());
    (std::fs::read(krate.join("Cargo.lock")).unwrap_or_default(), rustc_version()).hash(&mut h);
    let (mark, id) = (to.join("shared.txt"), format!("1 {:x}\n", h.finish()));
    let old = std::fs::read_to_string(&mark).unwrap_or_default();
    if old == id { return Ok(()); }
    // Made by a version that built everything by itself, for a different set of libraries.
    if old.is_empty() && to.exists() { eprintln!("[rustlive] starting over, with the libraries of plain cargo"); io(std::fs::remove_dir_all(&to), &to)?; }
    io(std::fs::create_dir_all(&to), &to)?;
    let r = Command::new("cargo").current_dir(krate).args(["metadata", "--no-deps", "--format-version=1"]).output().map_err(|e| e.to_string())?;
    let j: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap_or_default();
    if let Some(from) = j["target_directory"].as_str().map(|d| Path::new(d).join("debug")).filter(|d| d.join("deps").exists()) {
        // Not the app itself: ours is another, and the link would keep the old one alive.
        let mine: Vec<String> = j["packages"].as_array().into_iter().flatten().flat_map(|p| std::iter::once(&p["name"]).chain(p["targets"].as_array().into_iter().flatten().map(|t| &t["name"]))).filter_map(|n| n.as_str()).flat_map(|n| [n.to_string(), n.replace('-', "_"), format!("lib{}", n.replace('-', "_"))]).collect();
        let theirs = |n: &str| !mine.iter().any(|m| n.strip_prefix(m.as_str()).map_or(false, |r| r.starts_with('-') && r[1..].bytes().take_while(|b| b.is_ascii_hexdigit()).count() == 16 && r.as_bytes().get(17).map_or(true, |c| *c == b'.')));
        // The list of what is done comes first. If cargo is at work right now, what is
        // on the list was there before.
        for d in [".fingerprint", "build", "deps"] { for e in std::fs::read_dir(from.join(d)).into_iter().flatten().flatten() { if e.file_name().to_str().map_or(false, theirs) { link(&e.path(), &to.join("debug").join(d).join(e.file_name())); } } }
    }
    put(&mark, &id)
}
/// Small files are copied, because cargo writes into some of them. One that cannot be
/// linked is left out: cargo then builds that library again.
fn link(from: &Path, to: &Path) {
    let Ok(m) = std::fs::symlink_metadata(from) else { return };
    if m.is_dir() { let _ = std::fs::create_dir_all(to); for e in std::fs::read_dir(from).into_iter().flatten().flatten() { link(&e.path(), &to.join(e.file_name())); } return; }
    if to.symlink_metadata().is_ok() { return; }
    if let Some(p) = to.parent() { let _ = std::fs::create_dir_all(p); }
    if m.len() > 1 << 16 || m.is_symlink() { let _ = std::fs::hard_link(from, to); return; }
    // With its time: cargo compares them.
    if std::fs::copy(from, to).is_ok() { if let (Ok(t), Ok(f)) = (m.modified(), std::fs::File::options().write(true).open(to)) { let _ = f.set_modified(t); } }
}
/// What the code uses now and the running app has no compiled code for, as a
/// library that the app can load, and the functions `whole` in their new version.
/// `maybe`: only those that use something that cannot have a wrapper. `before`: where
/// the earlier ones are in memory.
pub fn patch(krate: &Path, app: &Running, anchor: u64, before: &[u64], whole: &[&str], maybe: bool, verbose: bool) -> Res<PathBuf> {
    if !crate::patch::HERE { return Err("only on x86-64 Linux".into()); }
    let n = before.len();
    let krate = io(krate.canonicalize(), krate)?;
    let t = std::time::Instant::now();
    let step = |what: &str| if verbose { eprintln!("[time] {what}: at {:.2} s", t.elapsed().as_secs_f64()) };
    let (out, exe) = (krate.join("target/rustlive"), &app.exe);
    let dir = out.join("patch");
    let (next, found) = look(&krate, &out)?;
    step("types");
    let mut g = Gen::new(&next.join("src"), krate.join("src"), found)?;
    g.alias = aliases(&next, &out);
    // Building it again replaces the libraries. What fits those does not fit the app.
    if let Some((f, _)) = app.libs.iter().find(|(f, s)| crate::stamp(f) != *s) { return Err(format!("the app was built again since: {}", f.file_name().unwrap_or_default().to_string_lossy())); }
    let mut have = app.have.clone();
    for i in 0..n { ids(&dir.join(format!("{i}.rs")), &mut have); }
    let mut lines = vec![]; g.shims(&mut lines);
    let mut bad: HashSet<String> = std::fs::read_to_string(out.join("rejected.txt")).unwrap_or_default().lines().skip(1).map(String::from).collect();
    let args = Kept::read(&out.join("args"), exe)?;
    // The app does not have the types that are new, so nothing outside can name them.
    let mut fresh: HashSet<String> = HashSet::new();
    for (f, now) in &g.src {
        let built = std::fs::read_to_string(app.base.join(f.strip_prefix(&g.root).unwrap_or(f))).unwrap_or_default();
        if built != *now { fresh.extend(crate::prog::added(&built, now, "").0.iter().filter_map(|i| match i { Item::Struct(x) => Some(x.ident.to_string()), Item::Enum(x) => Some(x.ident.to_string()), _ => None })); }
    }
    if !fresh.is_empty() { for l in &lines { let mut l = Some(l); while let Some(x) = l { if x.code.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| fresh.contains(w)) { bad.insert(x.id.clone()); } l = x.alt.as_deref(); } } }
    step("list of calls");
    let (src, obj) = (dir.join(format!("{n}.rs")), dir.join(format!("{n}.o")));
    let whole: Vec<&FnE> = whole.iter().filter_map(|k| Some(&g.p.fns[*g.p.fnames.get(*k)? as usize])).collect();
    let by_id: HashMap<&str, &Line> = lines.iter().map(|l| (l.id.as_str(), l)).collect();
    let some = |id: &str, bad: &HashSet<String>| { let mut l = by_id.get(id).copied(); while let Some(x) = l { if have.contains(&x.id) || !bad.contains(&x.id) { return true; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } false };
    // Uses a call that rustc does not let us wrap: a new type of yours, say.
    let alone = |f: &FnE, bad: &HashSet<String>| { let (a, b) = (f.sig.fn_token.span.start().line, f.body.brace_token.span.close().end().line); g.places.borrow().iter().any(|(file, l, id)| *file == *f.file && a <= *l && *l <= b && !some(id, bad)) };
    // Or calls a helper that does, and that is new as well.
    let stuck = |f: &FnE, bad: &HashSet<String>| {
        let fresh: Vec<&FnE> = g.p.fns.iter().filter(|h| h.imp.is_none() && h.module == f.module && !have.contains(&format!("fn {}", h.key)) && alone(h, bad)).collect();
        alone(f, bad) || !fresh.is_empty() && { let t = txt(&*f.body); t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| fresh.iter().any(|h| h.sig.ident == w)) }
    };
    let mut overs: Vec<Option<Option<String>>> = vec![None; whole.len()];
    for _ in 0..6 {
        let mut text = String::new(); let mut count = 0;
        for l in &lines {
            let mut l = Some(l);
            while let Some(x) = l { if have.contains(&x.id) || !bad.contains(&x.id) { break; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; }
            if let Some(l) = l.filter(|l| !have.contains(&l.id)) { count += 1; let _ = write!(text, "/*L:{}*/ {}\n", l.id.replace("*/", "* /"), l.code.replace('\n', " ")); }
        }
        let mut mods = String::new();
        for (k, f) in whole.iter().enumerate() {
            if maybe && !stuck(f, &bad) { continue; }
            let id = format!("over {}", f.key);
            // Written once, when it turns out that we need it.
            if overs[k].is_none() { overs[k] = Some(args.lib.as_ref().and_then(|l| g.over(f, l, &bad, &app.base)).map(|t| put(&dir.join(format!("{n}_over_{k}.rs")), &format!("//L:{id}\n{t}")).map(|_| id.clone())).transpose()?); }
            if overs[k] == Some(Some(id.clone())) && !bad.contains(&id) { count += 1; let _ = write!(mods, "#[path = \"{n}_over_{k}.rs\"]\nmod over_{k};\n"); let _ = write!(text, "over_{k}::register(r);\n"); if stuck(f, &bad) { let _ = write!(text, "{{ let l = r.over.last().unwrap(); let s = (l.0, l.1); r.stuck.push(s); }}\n"); } } }
        if count == 0 { return Err(NOTHING.into()); }
        let mut help = BTreeMap::new();
        let text = g.share("", &text, &bad, &mut help);
        let mut all = format!("#![allow(warnings)]\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::*}};\n{mods}{}#[no_mangle]\npub fn rustlive_patch(r: &mut Reg) {{\n{text}}}\n", help.into_values().collect::<String>());
        if let Some(l) = &args.lib { all = outside(&all, l); }
        put(&src, &all)?;
        let r = Command::new("rustc").envs(args.env.iter().cloned()).env("RUSTC_BOOTSTRAP", "1").args(["--crate-name", "rustlive_patch", "--crate-type", "lib", "--emit=obj", "--error-format=json", "-Ccodegen-units=1", "-Cdebuginfo=0", "-Zshare-generics=no"]).arg(format!("-Cmetadata=patch{n}")).args(&args.args).arg(&src).arg("-o").arg(&obj).output().map_err(|e| e.to_string())?;
        step("compiling");
        if r.status.success() {
            let so = dir.join(format!("{n}.so"));
            crate::patch::link(&obj, exe, &args.libs, anchor, &before.iter().enumerate().map(|(i, at)| (dir.join(format!("{i}.so")), *at)).collect::<Vec<_>>(), &so)?;
            step("linking");
            return Ok(so);
        }
        let before = bad.len();
        for l in String::from_utf8_lossy(&r.stderr).lines() {
            let Ok(m) = serde_json::from_str::<serde_json::Value>(l) else { continue };
            if m["level"] != "error" { continue; }
            let mut ids = HashSet::new(); blame(&m, Path::new("/"), &mut ids);
            if verbose { for i in &ids { eprintln!("dropped {i}\n  {}", m["rendered"].as_str().unwrap_or("").lines().take(2).collect::<Vec<_>>().join(" ")); } }
            if !matches!(m["code"]["code"].as_str(), Some("E0107" | "E0597" | "E0716" | "E0505" | "E0515" | "E0521")) { bad.extend(ids.iter().map(|i| format!("!{i}"))); }
            bad.extend(ids);
        }
        if bad.len() == before {
            let text = String::from_utf8_lossy(&r.stderr);
            let first = text.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()).find(|m| m["level"] == "error").and_then(|m| m["rendered"].as_str().map(String::from)).unwrap_or(text.chars().take(400).collect());
            return Err(format!("the new calls do not compile: {first}"));
        }
    }
    Err("too many of the new calls do not compile".into())
}
/// Gets ready for patches to the app that just started.
pub fn warm(krate: &Path, exe: &Path) { if crate::patch::HERE { if let Ok(k) = Kept::read(&krate.join("target/rustlive/args"), exe) { crate::patch::index(exe, &k.libs); } } }
/// The app as it was built and started.
pub struct Running { exe: PathBuf, /** The source as it was built. */ base: PathBuf, /** The wrappers it has. */ have: HashSet<String>, /** What we compile against. */ libs: Vec<(PathBuf, Option<crate::Stamp>)> }
impl Running {
    pub fn new(krate: &Path, base: &str, exe: &Path) -> Running {
        let out = krate.canonicalize().unwrap_or(krate.into()).join("target/rustlive");
        let (mut have, mut l) = (HashSet::new(), vec![]);
        files(&out.join("app/src/__live"), &mut l);
        for f in l { ids(&f, &mut have); }
        let kept = Kept::read(&out.join("args"), exe).map(|k| k.args).unwrap_or_default();
        // Only the app's own library can change under us.
        let libs = kept.iter().filter_map(|a| Some(PathBuf::from(a.split_once('=')?.1))).filter(|p| p.starts_with(&out) && p.is_file()).map(|p| { let s = crate::stamp(&p); (p, s) }).filter(|x| x.1.is_some()).collect();
        Running { exe: exe.into(), base: out.join(base).join("src"), have, libs }
    }
}
fn ids(f: &Path, out: &mut HashSet<String>) { for l in std::fs::read_to_string(f).unwrap_or_default().lines() { if let Some((id, _)) = l.strip_prefix("/*L:").and_then(|l| l.split_once("*/")) { out.insert(id.into()); } } }
/// How the app was compiled: options for rustc, and the libraries it consists of.
struct Kept { args: Vec<String>, env: Vec<(String, String)>, lib: Option<String>, libs: Vec<PathBuf> }
impl Kept {
    fn read(dir: &Path, exe: &Path) -> Res<Kept> {
        let name = exe.file_name().and_then(|n| n.to_str()).unwrap_or("").replace('-', "_");
        let load = |f: &Path| std::fs::read_to_string(f).map(|s| s.lines().map(String::from).collect::<Vec<_>>());
        let bin = dir.join(format!("bin-{name}"));
        let mut all = io(load(&bin), &bin)?;
        let libs: Vec<String> = io(std::fs::read_dir(dir), dir)?.flatten().filter_map(|e| e.file_name().to_str()?.strip_prefix("lib-").map(String::from)).collect();
        // The library next to it, if this program uses it.
        let lib = libs.into_iter().find(|l| all.iter().any(|a| a.starts_with(&format!("{l}="))));
        if let Some(l) = &lib { all.extend(load(&dir.join(format!("lib-{l}"))).unwrap_or_default()); }
        let (mut args, mut seen, mut dirs) = (vec![], HashSet::new(), vec![]);
        let mut it = all.iter();
        while let Some(a) = it.next() {
            if a.starts_with("--edition") { if seen.insert("--edition") { args.push(a.clone()); } }
            else if a == "--extern" || a == "-L" { if let Some(v) = it.next() { if seen.insert(if a == "-L" { v } else { v.split('=').next().unwrap() }) { args.extend([a.clone(), v.clone()]); if let Some(d) = v.strip_prefix("dependency=") { dirs.push(PathBuf::from(d)); } } } }
        }
        // Every library that the app could have been built from. Names are unique
        // to a build, so one that was not used does no harm.
        let mut libs = vec![];
        let std = Command::new("rustc").args(["--print", "target-libdir"]).output().map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())).map_err(|e| e.to_string())?;
        dirs.push(std);
        for d in dirs { for e in std::fs::read_dir(&d).into_iter().flatten().flatten() { let p = e.path(); if p.extension().map_or(false, |x| x == "rlib") { libs.push(p); } } }
        let env = std::fs::read_to_string(dir.join(format!("env-{}", lib.as_ref().unwrap_or(&name)))).unwrap_or_default().lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Ok(Kept { args, env, lib, libs })
    }
}
/// Generated code for inside of the app, as seen from another crate.
/// The label of a line stays as it is, or its errors would not be recognized.
fn outside(s: &str, lib: &str) -> String {
    let to = format!("::{lib}::");
    s.split_inclusive('\n').map(|l| { let (id, code) = if l.starts_with("/*L:") { l.split_at(l.find("*/").map_or(0, |i| i + 2)) } else { ("", l) }; format!("{id}{}", code.replace("crate ::", "crate::").replace("crate::", &to)) }).collect()
}
const NARROW: [&str; 2] = ["!public imports", "!everything public"];
/// With `build`, the app is built as well.
/// `base` is the name of the folder for a copy of the source as it was built.
pub fn generate(krate: &Path, base: &str, build: bool, verbose: bool) -> Res<Summary> {
    let krate = io(krate.canonicalize(), krate)?;
    let clock = std::cell::Cell::new(std::time::Instant::now());
    let step = |what: &str| { if verbose { eprintln!("[time] {what}: {:.2} s", clock.get().elapsed().as_secs_f64()); } clock.set(std::time::Instant::now()); };
    let out = krate.join("target/rustlive");
    let (base, app) = (out.join(base), out.join("app"));
    // Taken before the copy: what changes after this moment counts as an edit.
    let stamps = { let src = krate.join("src"); let mut l = vec![]; files(&src, &mut l); l.iter().filter_map(|f| Some(format!("{}\t{}\n", f.strip_prefix(&src).ok()?.display(), crate::stamp_text(crate::stamp(f)?)))).collect::<String>() };
    // 1. Ask rustc for types.
    let (next, found) = look(&krate, &out)?;
    step("asking rustc for types");
    let _ = std::fs::remove_dir_all(base.join("src")); let _ = std::fs::remove_dir_all(app.join("src"));
    mirror(&krate, &app)?;
    copy(&next.join("src"), &base.join("src"))?; copy(&next.join("src"), &app.join("src"))?;
    put(&base.join("stamps.txt"), &stamps)?;
    put(&app.join("Cargo.toml"), &manifest(&krate)?)?;
    // Without a lock file of your own, both copies still have to agree.
    if !krate.join("Cargo.lock").exists() { let _ = std::fs::copy(next.join("Cargo.lock"), app.join("Cargo.lock")); }
    let lib = krate.join("src/lib.rs").exists();
    step("copying");
    let mut g = Gen::new(&base.join("src"), krate.join("src"), found)?;
    g.alias = aliases(&next, &out);
    g.verbose = verbose;
    step("parsing and names");
    // 2 and 3. Write, check, drop what rustc rejects, repeat.
    // What rustc rejected last time it will reject again: start from there.
    let memory = out.join("rejected.txt");
    let stamp = format!("{} {}", env!("CARGO_PKG_VERSION"), rustc_version());
    let old = std::fs::read_to_string(&memory).unwrap_or_default();
    let mut bad: HashSet<String> = old.strip_prefix(&stamp).map(|r| r.lines().filter(|l| !l.is_empty()).map(String::from).collect()).unwrap_or_default();
    for round in 0..40 {
        let t = std::time::Instant::now();
        g.report.borrow_mut().clear();
        let sum = g.write(&app, &base, &bad)?;
        let wrote = t.elapsed();
        step("writing wrappers");
        let mut c = Command::new("cargo");
        // With an error, rustc stops before it compiles anything. So this costs no more
        // than a check, and the last round is the build.
        c.args(["build", "--message-format=json"]).env("RUSTC_WORKSPACE_WRAPPER", keeper(&krate, &out, !build)?);
        if !build { c.arg(if lib { "--lib" } else { "--bins" }); }
        let r = c.current_dir(&app).env("CARGO_TARGET_DIR", out.join("target")).output().map_err(|e| e.to_string())?;
        step("checking wrappers");
        if r.status.success() { for (k, w) in g.report.borrow().iter() { eprintln!("not live: {k}: {w}"); } let mut l: Vec<&str> = bad.iter().map(|s| s.as_str()).collect(); l.sort(); put(&memory, &format!("{stamp}\n{}\n", l.join("\n")))?; return Ok(sum); }
        let (n, mut first) = (bad.len(), String::new());
        for l in String::from_utf8_lossy(&r.stdout).lines() {
            let Ok(j) = serde_json::from_str::<serde_json::Value>(l) else { continue };
            let m = &j["message"];
            if m["level"] != "error" { continue; }
            let mut ids = HashSet::new();
            blame(m, &app, &mut ids);
            let text = m["rendered"].as_str().unwrap_or("");
            if ids.is_empty() { if first.is_empty() && !text.contains("aborting due to") { first = text.into(); } continue; }
            if verbose { for i in &ids { if !bad.contains(i) { eprintln!("dropped {i}\n  {}", text.lines().take(if std::env::var("LIVE_LOG").map_or(false, |v| v == "2") { 40 } else { 2 }).map(|l| l.chars().take(400).collect::<String>()).collect::<Vec<_>>().join(" ")); } } }
            // Other ways to write the call only help against these.
            if !matches!(m["code"]["code"].as_str(), Some("E0107" | "E0597" | "E0716" | "E0505" | "E0515" | "E0521")) { bad.extend(ids.iter().map(|i| format!("!{i}"))); }
            bad.extend(ids);
        }
        if verbose { eprintln!("round {round}: {} dropped so far (writing {:.1} s, rustc {:.1} s)", bad.len(), wrote.as_secs_f64(), (t.elapsed() - wrote).as_secs_f64()); }
        // Making everything public can give errors of its own. Patches can do less without.
        if bad.len() == n && lib { if let Some(x) = NARROW.iter().find(|x| !bad.contains(**x)) { if verbose { eprintln!("{x} does not work here: {first}"); } bad.insert(x.to_string()); continue; } }
        if bad.len() == n { return Err(format!("generated code does not compile:\n{first}\n{}", if first.is_empty() { String::from_utf8_lossy(&r.stderr).into_owned() } else { String::new() })); }
    }
    Err("gave up after 40 rounds".into())
}
/// `pub use sqlx_postgres::{self as postgres}` in crate `sqlx`: rustc prints the
/// private name, we need the public one.
fn aliases(app: &Path, out: &Path) -> HashMap<(String, String), String> {
    // Only the choice of dependencies changes this, and it takes a while.
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in ["Cargo.toml", "Cargo.lock"] { std::fs::read(app.join(f)).unwrap_or_default().hash(&mut h); }
    let (memory, id) = (out.join("names.txt"), format!("{:x} {}", h.finish(), env!("CARGO_PKG_VERSION")));
    if let Some(l) = std::fs::read_to_string(&memory).ok().and_then(|s| s.strip_prefix(&id).map(String::from)) { return l.lines().filter_map(|l| { let mut p = l.split(' '); Some(((p.next()?.into(), p.next()?.into()), p.next()?.into())) }).collect(); }
    let l = find_aliases(app);
    if !l.is_empty() { let _ = put(&memory, &format!("{id}\n{}", l.iter().map(|((a, b), c)| format!("{a} {b} {c}\n")).collect::<String>())); }
    l
}
fn find_aliases(app: &Path) -> HashMap<(String, String), String> {
    fn go(t: &syn::UseTree, krate: &str, first: Option<String>, out: &mut HashMap<(String, String), String>) {
        match t {
            syn::UseTree::Path(p) => if first.is_none() { go(&p.tree, krate, Some(p.ident.to_string()), out) },
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| go(t, krate, first.clone(), out)),
            syn::UseTree::Rename(r) => { let from = if r.ident == "self" { first } else if first.is_none() { Some(r.ident.to_string()) } else { None }; if let Some(f) = from { out.insert((krate.into(), f), r.rename.to_string()); } }
            _ => {}
        }
    }
    let mut out = HashMap::new();
    // Only this platform's dependencies: the others may never have been downloaded.
    let host = Command::new("rustc").arg("-vV").output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.strip_prefix("host: ").map(String::from))).unwrap_or_default();
    let Ok(r) = Command::new("cargo").current_dir(app).args(["metadata", "--format-version=1", "--filter-platform", &host]).output() else { return out };
    let Ok(j) = serde_json::from_slice::<serde_json::Value>(&r.stdout) else { return out };
    for p in j["packages"].as_array().into_iter().flatten() {
        let Some(lib) = p["targets"].as_array().into_iter().flatten().find(|t| t["kind"].as_array().map_or(false, |k| k.iter().any(|k| k == "lib"))) else { continue };
        let (Some(f), Some(n)) = (lib["src_path"].as_str(), lib["name"].as_str()) else { continue };
        let Ok(t) = syn::parse_file(&std::fs::read_to_string(f).unwrap_or_default()) else { continue };
        for i in t.items { if let Item::Use(u) = i { if matches!(u.vis, Visibility::Public(_)) { go(&u.tree, &n.replace('-', "_"), None, &mut out); } } }
    }
    out
}
fn rustc_version() -> String { Command::new("rustc").arg("-V").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }
fn copy(a: &Path, b: &Path) -> Res<()> { io(std::fs::create_dir_all(b), b)?; for e in io(std::fs::read_dir(a), a)?.flatten() { let (p, q) = (e.path(), b.join(e.file_name())); if p.is_dir() { copy(&p, &q)?; } else { io(std::fs::copy(&p, &q), &p)?; } } Ok(()) }
/// Which generated lines does this compiler message point at?
fn blame(m: &serde_json::Value, app: &Path, out: &mut HashSet<String>) {
    fn at(s: &serde_json::Value, app: &Path, out: &mut HashSet<String>) {
        if let (Some(f), Some(n)) = (s["file_name"].as_str(), s["line_start"].as_u64()) {
            if f.contains("/patch/") && f.contains("_over_") { if let Some(id) = std::fs::read_to_string(f).unwrap_or_default().lines().next().and_then(|l| l.strip_prefix("//L:")) { out.insert(id.to_string()); } }
            else if f.starts_with("src/") || f.contains("/target/rustlive/") { if let Some(l) = std::fs::read_to_string(app.join(f)).unwrap_or_default().lines().nth(n as usize - 1) { if let Some((id, _)) = l.strip_prefix("/*L:").and_then(|r| r.split_once("*/")) { out.insert(id.to_string()); } } }
        }
        if s["expansion"].is_object() { at(&s["expansion"]["span"], app, out); }
    }
    let spans: Vec<_> = m["spans"].as_array().into_iter().flatten().collect();
    for s in spans.iter().filter(|s| s["is_primary"] == true) { at(s, app, out); }
    if out.is_empty() { for s in spans { at(s, app, out); } }
}
