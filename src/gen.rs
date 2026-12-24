//! Generates the hybrid build of a crate, in `target/rustlive/app`:
//!  1. `cargo check` a copy of the crate and have rustc dump the type of every
//!     expression and call;
//!  2. write one typed wrapper per distinct call into compiled code, conversions
//!     for the app's own types, and an "edited?" check at each function's entry;
//!  3. let rustc check the result, dropping wrappers it rejects.
//! The crate's own sources are never touched.
use crate::eval::M;
use crate::prog::{ty_name, FnE, Prog};
use crate::{files, module, parse};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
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
                let Some((file, line, col)) = at.clone().filter(|a| a.0.starts_with("src/")) else { continue };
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
fn boxed(t: &Type) -> bool { ty_name(t) == "Box" && !args(t).first().map_or(true, |a| matches!(a, Type::TraitObject(_) | Type::Slice(_)) || txt(a) == "str") }

/// Expression of type `V` from `e: t`.
fn to_v(t: &Type, e: &str) -> String {
    let a = args(t);
    match t {
        Type::Paren(p) => return to_v(&p.elem, e), Type::Group(p) => return to_v(&p.elem, e),
        Type::Reference(r) => return if r.mutability.is_some() { format!("::rustlive::lent!({e})") } else { ref_v(&r.elem, e) },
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
        ("Box", [x]) if boxed(t) => to_v(x, &format!("(*{e})")),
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
        ("Box", [x]) if boxed(t) => ref_v(x, &format!("(&**{e})")),
        _ => format!("::rustlive::shared!({e})"),
    }
}
/// Expression of type `Option<t>` from `v: V`.
fn from_v(t: &Type, v: &str) -> Option<String> {
    let a = args(t);
    match t {
        Type::Paren(p) => return from_v(&p.elem, v), Type::Group(p) => return from_v(&p.elem, v),
        Type::Reference(r) if r.mutability.is_none() && txt(&r.elem) == "str" => return Some(format!("rt::leak(&{v})")),
        // A struct with a borrowed field: whatever it points to is kept for good.
        Type::Reference(r) if r.mutability.is_none() && matches!(ty_name(&r.elem).as_str(), "Path" | "OsStr") => return Some(format!("::rustlive::arg!({}; {v}).map(|a| &***Box::leak(Box::new(a)))", if ty_name(&r.elem) == "Path" { "::std::path::PathBuf" } else { "::std::ffi::OsString" })),
        Type::Reference(r) if r.mutability.is_none() && matches!(&*r.elem, Type::Path(_)) && !matches!(ty_name(&r.elem).as_str(), "Option" | "Result" | "Vec" | "Box") => return Some(format!("::rustlive::arg!({}; {v}).map(|a| &**Box::leak(Box::new(a)))", fixed(&r.elem))),
        Type::Reference(_) | Type::Never(_) | Type::ImplTrait(_) | Type::TraitObject(_) | Type::Slice(_) => return None,
        Type::Tuple(p) if p.elems.is_empty() => return Some(format!("{{ let _ = {v}; Some(()) }}")),
        Type::Tuple(p) => { let n = p.elems.len(); let mut s = format!("(|| {{ let [{}] = rt::tup_from::<{n}>({v})?; Some((", (0..n).map(|i| format!("a{i}")).collect::<Vec<_>>().join(", ")); for (i, t) in p.elems.iter().enumerate() { let _ = write!(s, "{}?, ", from_v(t, &format!("a{i}"))?); } return Some(s + ")) })()"); }
        _ => {}
    }
    Some(match (ty_name(t).as_str(), a.as_slice()) {
        ("Option", [x]) => format!("rt::opt_from({v}, |v| {})", from_v(x, "v")?),
        ("Result", [x, y]) => format!("rt::res_from({v}, |v| {}, |v| {})", from_v(x, "v")?, from_v(y, "v")?),
        ("Vec", [x]) => format!("rt::vec_from({v}, |v| {})", from_v(x, "v")?),
        ("Box", [x]) if boxed(t) => format!("{}.map(Box::new)", from_v(x, v)?),
        ("Range" | "RangeInclusive", [x]) => format!("(|| {{ let V::Range(r) = {v} else {{ return None }}; let (a, b) = ({}?, {}?); if r.2 != {inc} {{ return None; }} Some(a{dots}b) }})()", from_v(x, "r.0.clone()")?, from_v(x, "r.1.clone()")?, inc = ty_name(t) == "RangeInclusive", dots = if ty_name(t) == "Range" { ".." } else { "..=" }),
        // Errors made by an interpreted `anyhow!` start out as plain text.
        ("Error", _) if txt(t).replace(' ', "").ends_with("anyhow::Error") => format!("{{ let v = {v}; if let V::D(d) = &v {{ Some(<{t}>::msg(rt::str_arg(&d.f.borrow()[0])?.to_string())) }} else {{ ::rustlive::take!({t}; v) }} }}", t = fixed(t)),
        _ => format!("::rustlive::take!({}; {v})", fixed(t)),
    })
}
/// Does `v: &V` look like a `t`?
fn fits(t: &Type, v: &str, by_ref: bool) -> Option<String> {
    let a = args(t);
    match t {
        Type::Paren(p) => return fits(&p.elem, v, by_ref), Type::Group(p) => return fits(&p.elem, v, by_ref),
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
        ("Vec", [x]) => format!("rt::vec_ok({v}, |v| {})", fits(x, "v", by_ref)?),
        ("Box", [x]) if boxed(t) => fits(x, v, by_ref)?,
        ("Error", _) if txt(t).replace(' ', "").ends_with("anyhow::Error") => format!("(::rustlive::fits!({}; {v}, {by_ref}) || matches!({v}, V::D(d) if d.tid == ERROR))", fixed(t)),
        _ => format!("::rustlive::fits!({}; {v}, {by_ref})", fixed(t)),
    })
}
/// A `&T` argument must leave the original where it is: copy it or refuse.
fn by_ref(s: String) -> String { s.replace("::rustlive::take!", "::rustlive::copied!") }
/// Statement that prepares argument `i` from `v: V`, and the expression to pass.
fn arg(t: &Type, i: usize, v: &str, leak: bool) -> Option<(String, String)> {
    if let Type::Reference(r) = t {
        let e = &*r.elem;
        if txt(e) == "str" { return Some(if leak { (format!("let a{i} = rt::leak(&{v})?;"), format!("a{i}")) } else { (format!("let a{i} = rt::str_arg(&{v})?;"), format!("&*a{i}")) }); }
        for (n, own) in [("Path", "::std::path::PathBuf"), ("OsStr", "::std::ffi::OsString")] { if ty_name(e) == n && r.mutability.is_none() { return Some((format!("let a{i} = ::rustlive::arg!({own}; {v})?;"), format!("&**a{i}"))); } }
        let deep = matches!(e, Type::Tuple(_) | Type::Slice(_)) || matches!(ty_name(e).as_str(), "Option" | "Result" | "Vec") || boxed(e);
        if let Type::Slice(s) = e { return Some((format!("let mut a{i} = rt::vec_from({v}, |v| {})?;", by_ref(from_v(&s.elem, "v")?)), format!("&{}a{i}[..]", if r.mutability.is_some() { "mut " } else { "" }))); }
        let get = if deep { format!("{}?", by_ref(from_v(e, v)?)) } else if let Type::Reference(_) | Type::TraitObject(_) | Type::ImplTrait(_) = e { return None } else { format!("::rustlive::arg!({}; {v})?", fixed(e)) };
        let m = if r.mutability.is_some() { "mut " } else { "" };
        return Some((format!("let mut a{i} = {get};"), format!("&{m}{}a{i}", if deep { "" } else { "*" })));
    }
    Some((format!("let a{i} = {}?;", from_v(t, v)?), format!("a{i}")))
}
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
    if matches!(name, "into" | "try_into" | "as_ref" | "as_mut" | "borrow" | "from" | "try_from" | "parse") { let none = HashSet::new(); return self::plain(&c.ret, &none) && c.params.iter().all(|p| self::plain(p, &none)); }
    if matches!(name, "to_string" | "clone" | "eq" | "ne" | "fmt" | "to_owned") { return true; }
    if !method && c.params.iter().chain([&c.ret]).all(|p| plain(p)) { return !matches!(c.path.split("::").nth(1), Some("env" | "fs" | "thread" | "time" | "io" | "net")); }
    // Our own `Option`, `Vec`... do not care what is inside.
    let outer = |p: &str| { let t = p.trim_start_matches(['&', ' ']); let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t }; let t = t.trim_start_matches("mut "); ["std::option::Option<", "std::result::Result<", "std::vec::Vec<", "std::collections::Hash", "std::collections::BTree", "std::collections::VecDeque", "std::boxed::Box<"].iter().any(|c| t.starts_with(c)) };
    method && M::of(name) != M::Other && c.params.first().map_or(true, |p| plain(p) || outer(p))
}

// ---- writing ----

struct Gen { p: Prog, root: PathBuf, root_src: PathBuf, src: HashMap<PathBuf, String>, calls: Vec<Call>, consts: Vec<Konst>, futs: Vec<Named>, clos: Closures, scopes: HashMap<PathBuf, Vec<(usize, usize, HashSet<String>)>>, wide: BTreeMap<PathBuf, Vec<(usize, String)>>, cache: Option<Vec<Line>>, verbose: bool, report: std::cell::RefCell<BTreeMap<String, String>>, types: HashSet<String>, top: HashSet<String>, alias: HashMap<(String, String), String> }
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
        let types = p.types.iter().filter(|t| !p.is_test(&t.module)).filter(|t| match &t.src { Some(Item::Struct(s)) => only_lifetimes(&s.generics), Some(Item::Enum(s)) => only_lifetimes(&s.generics), _ => false }).map(|t| strip(&t.key)).collect();
        // Where each type parameter is in scope, by line.
        let mut scopes: HashMap<PathBuf, Vec<(usize, usize, HashSet<String>)>> = HashMap::new();
        for x in &p.fns {
            let g: HashSet<String> = x.sig.generics.params.iter().chain(x.imp.iter().flat_map(|i| i.2.params.iter())).filter_map(|g| if let GenericParam::Type(t) = g { Some(t.ident.to_string()) } else { None }).collect();
            if !g.is_empty() { scopes.entry((*x.file).clone()).or_default().push((x.sig.fn_token.span.start().line, x.body.brace_token.span.close().end().line, g)); }
        }
        let mut wide = BTreeMap::new();
        for (file, text) in &src { let mut l = vec![]; widen(&syn::parse_file(text).map_err(|e| e.to_string())?.items, &mut l); wide.insert(file.clone(), l); }
        Ok(Gen { p, scopes, wide, cache: None, verbose: false, report: Default::default(), root: root.into(), root_src, src, calls, consts, futs, clos, types, top, alias: HashMap::new() })
    }
    fn generics(&self, file: &str, line: usize) -> HashSet<String> {
        self.scopes.get(&self.root.parent().unwrap().join(file)).into_iter().flatten().filter(|s| s.0 <= line && line <= s.1).flat_map(|s| s.2.iter().cloned()).collect()
    }
    /// Wrappers for every distinct call into other crates.
    fn shims(&self, out: &mut Vec<Line>) -> (usize, usize) {
        let mut seen = BTreeSet::new();
        let top = self.root.parent().unwrap();
        let lines: HashMap<&str, Vec<&str>> = self.src.iter().filter_map(|(f, t)| Some((f.strip_prefix(top).ok()?.to_str()?, t.lines().collect()))).collect();
        let (mut nc, mut nk) = (0, 0);
        for c in &self.calls {
            let Some(src) = lines.get(c.file.as_str()) else { continue };
            let n = Names { top: self.top.clone(), generics: self.generics(&c.file, c.line), alias: &self.alias };
            let fname = last_seg(&c.path);
            if fname == "from_residual" { if let Some(l) = self.attempt(c, &n) { if seen.insert(l.id.clone()) { out.push(l); } } continue; }
            let looped = c.path.ends_with(" as std::iter::Iterator>::next") || c.path.ends_with(" as std::iter::IntoIterator>::into_iter");
            let Some((id, method)) = (if looped { Some((fname.to_string(), true)) } else { ident_at(src, c.line, c.col) }) else { continue };
            if id.rsplit("::").next() != Some(fname) { continue; }
            if self.is_app(&c.path) || builtin(c, fname, method, &self.types) { continue; }
            if let Some(l) = self.shim(c, &n, &id, method) { if seen.insert(l.id.clone()) { nc += 1; out.push(l); } }
        }
        for f in &self.futs {
            let n = Names { top: self.top.clone(), generics: HashSet::new(), alias: &self.alias };
            let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok());
            let (Some(ty), Some(o)) = (t(&f.ty), t(&f.out)) else { continue };
            let (Some(fit), Some(take)) = (fits(&ty, "&a[0]", false), from_v(&ty, "a.next()?")) else { continue };
            let l = Line { id: format!("await {}", txt(&ty)), code: format!("r.method(Shim {{ name: \"await\", args: \"\", ret: \"\", n: 1, loose: false, fits: |a| {fit}, call: |a| {{ rt::fut(async move {{ let mut a = a.into_iter(); let a0 = {take}?; Some({}) }}) }} }});", to_v(&o, "a0.await")), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        for k in &self.consts {
            let Some(src) = lines.get(k.file.as_str()) else { continue };
            let Some((id, _)) = ident_at(src, k.line, k.col) else { continue };
            if id.rsplit("::").next() != Some(last_seg(&k.path)) || self.is_app(&k.path) { continue; }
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
        if c.ret.contains("<'") || c.ret.contains("&'") || c.ret.contains("<&") { all.push((&callee, true)); if bare != callee { all.push((bare, true)); } }
        all.into_iter().rev().fold(None, |alt, (f, keep)| { let mut l = self.shim_as(c, n, id, method, f, keep)?; l.alt = alt.map(Box::new); Some(l) })
    }
    fn shim_as(&self, c: &Call, n: &Names, id: &str, method: bool, callee: &str, keep: bool) -> Option<Line> {
        let params: Vec<Type> = c.params.iter().map(|p| syn::parse_str(&clean(p, n, false)?).ok()).collect::<Option<_>>()?;
        let (out, wait) = match output(&c.ret) { Some(o) => (o, true), None => (c.ret.clone(), false) };
        let call = |e: &[String]| format!("{callee}({})", e.join(", "));
        let it = if wait { None } else { items(&c.ret) };
        let ret: Type = syn::parse_str(&clean(it.as_ref().unwrap_or(&out), n, false)?).ok()?;
        let leak = !matches!(&ret, Type::Reference(_)) && (c.ret.contains("<'") || c.ret.contains("&'")) && !wait || last_generics(&c.path) > 0 && c.path[c.path.len() - last_generics(&c.path)..].contains("&str");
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
                e.push(format!("|{list}| rt::callback(&a{i}, vec![{vals}], |v| {})", from_v(&t(r, false)?, "v")?));
                continue;
            }
            let (s, x) = arg(p, i, "a.next()?", leak || keep)?; pre += &s; if keep && x.starts_with('&') && !x.starts_with("&mut") { pre += &format!("let a{i} = ::std::boxed::Box::leak(::std::boxed::Box::new(a{i}));"); } e.push(if keep && x.starts_with("&*") { format!("&**a{i}") } else { x }); fit.push(fits(p, &format!("&a[{i}]"), false)?); }
        // `&mut self` builders return themselves.
        let chain = matches!((&ret, params.first()), (Type::Reference(r), Some(Type::Reference(q))) if r.mutability.is_some() && q.mutability.is_some() && txt(&r.elem) == txt(&q.elem));
        let run = call(&e);
        let run = if chain { pre = format!("let me = a.as_slice()[0].clone(); {pre}"); format!("{{ let _ = {run}; me }}") } else if wait { to_v(&ret, &format!("{run}.await")) } else if it.is_some() { format!("arr({run}.map(|x| {}).collect())", to_v(&ret, "x")) } else { to_v(&ret, &run) };
        let body = if wait { format!("rt::fut(async move {{ let mut a = a.into_iter(); {pre} Some({run}) }})") } else { format!("let mut a = a.into_iter(); {pre} Some({run})") };
        let (reg, name) = if method { ("method", last_seg(&c.path)) } else { ("stat", two(id)) };
        let rn = match &ret { Type::Reference(r) => ty_name(&r.elem), t if matches!(ty_name(t).as_str(), "Result" | "Option") => args(t).first().map_or(String::new(), ty_name), t => ty_name(t) };
        let loose = callee.contains("rt::Dyn") || c.params.iter().any(|p| p.contains('{'));
        Some(Line { id: format!("{reg} {name} {callee}{}", if keep { " +keep" } else { "" }), code: format!("r.{reg}(Shim {{ name: {name:?}, args: {:?}, ret: {rn:?}, n: {}, loose: {loose}, fits: |a| {}, call: |a| {{ {body} }} }});", params.iter().map(|p| txt(p)).collect::<Vec<_>>().join(","), params.len(), fit.join(" && ")), alt: None })
    }
    /// `?` turning one error type into another.
    fn attempt(&self, c: &Call, n: &Names) -> Option<Line> {
        let e = args(&syn::parse_str(&clean(c.params.first()?, n, false)?).ok()?).pop()?;
        let f = args(&syn::parse_str(&clean(&c.ret, n, false)?).ok()?).pop()?;
        if txt(&e) == txt(&f) { return None; }
        Some(Line { id: format!("try {} -> {}", txt(&e), txt(&f)), code: format!("r.attempt(Shim {{ name: \"?\", args: \"\", ret: {:?}, n: 1, loose: {}, fits: |a| {}, call: |a| {{ let mut a = a.into_iter(); let a0 = {}?; Some({}) }} }});", txt(&f).split('<').next().unwrap().replace(' ', "").trim_start_matches("::").trim_start_matches("crate::"), txt(&e).contains("Dyn"), fits(&e, "&a[0]", false)?, from_v(&e, "a.next()?")?, to_v(&f, &format!("<{} as ::std::convert::From<{}>>::from(a0)", fixed(&f), fixed(&e)))), alt: None })
    }

    /// The app's own types, field by field. Lives next to the type, so private fields are fine.
    fn conv(&self, t: &crate::prog::Ty) -> Option<Line> {
        let (key, n) = (&t.key, &t.name);
        let vars: Vec<(String, &Fields)> = match t.src.as_ref()? { Item::Struct(s) => vec![(n.clone(), &s.fields)], Item::Enum(e) => e.variants.iter().map(|v| (format!("{}{n}::{}", v.attrs.iter().filter(|a| a.path().is_ident("cfg")).map(|a| txt(a) + " ").collect::<String>(), v.ident), &v.fields)).collect(), _ => return None };
        let g = match t.src.as_ref()? { Item::Struct(s) => &s.generics, Item::Enum(s) => &s.generics, _ => return None }.params.len();
        let whole = if g == 0 { n.clone() } else { format!("{n}<{}>", vec!["'static"; g].join(", ")) };
        let (mut own, mut by, mut from) = (String::new(), String::new(), String::new());
        for (i, (v, f)) in vars.iter().enumerate() {
            let names: Vec<String> = f.iter().enumerate().map(|(i, f)| f.ident.as_ref().map_or(i.to_string(), |i| i.to_string())).collect();
            let pat = names.iter().enumerate().map(|(k, n)| format!("{n}: f{k}")).collect::<Vec<_>>().join(", ");
            let list = |g: fn(&Type, &str) -> String| f.iter().enumerate().map(|(k, f)| g(&self.unalias(&f.ty), &format!("f{k}"))).collect::<Vec<_>>().join(", ");
            let _ = write!(own, "{v} {{ {pat} }} => data(rt::tid({key:?}), {i}, vec![{}]), ", list(to_v));
            let _ = write!(by, "{v} {{ {pat} }} => data(rt::tid({key:?}), {i}, vec![{}]), ", list(ref_v));
            let mut fs = String::new();
            for (n, f) in names.iter().zip(f.iter()) { let _ = write!(fs, "{n}: {}?, ", from_v(&self.unalias(&f.ty), "f.next()?")?); }
            let (cfg, v) = v.rfind("] ").map_or(("", v.as_str()), |i| v.split_at(i + 2));
            let _ = write!(from, "{cfg}{i} => Some({v} {{ {fs} }}), ");
        }
        Some(Line { id: format!("type {key}"), code: format!("impl rt::Conv for {whole} {{ fn to_v(self) -> V {{ match self {{ {own} }} }} fn ref_v(&self) -> V {{ match self {{ {by} }} }} fn from_v(v: V) -> Option<Self> {{ let (k, mut f) = rt::parts({key:?}, v)?; match k {{ {from} _ => None }} }} fn ok(v: &V) -> bool {{ rt::is_type({key:?}, v) }} }}"), alt: None })
    }

    /// Replaces the app's type aliases: `CompileResult<T>` is really `Result<T, CompileError>`.
    fn unalias(&self, t: &Type) -> Type {
        fn put(t: TokenStream, with: &HashMap<String, TokenStream>) -> TokenStream { let mut out = TokenStream::new(); let mut tick = false; for t in t { let was = tick; tick = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); match t { TokenTree::Ident(i) if !was && with.contains_key(&i.to_string()) => out.extend(with[&i.to_string()].clone()), TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), put(g.stream(), with)))]), t => out.extend([t]) } } out }
        struct Un<'a>(&'a Gen);
        impl syn::visit_mut::VisitMut for Un<'_> {
            fn visit_type_mut(&mut self, t: &mut Type) {
                for _ in 0..8 {
                    let Type::Path(p) = &*t else { break };
                    if p.path.segments.len() != 1 { break; }
                    let Some(a) = self.0.p.alias_items.get(&p.path.segments[0].ident.to_string()) else { break };
                    let given = args(t);
                    let mut with = HashMap::new();
                    for (k, g) in a.generics.type_params().enumerate() { let v = given.get(k).map(|t| t.to_token_stream()).or(g.default.as_ref().map(|t| t.to_token_stream())); if let Some(v) = v { with.insert(g.ident.to_string(), v); } }
                    let Ok(n) = syn::parse2::<Type>(put(a.ty.to_token_stream(), &with)) else { break };
                    if txt(&n) == txt(t) { break; }
                    *t = n;
                }
                syn::visit_mut::visit_type_mut(self, t);
            }
        }
        let mut t = t.clone();
        syn::visit_mut::VisitMut::visit_type_mut(&mut Un(self), &mut t);
        t
    }

    /// Concrete enough to wrap?
    fn plain(&self, f: &FnE) -> bool {
        let s = &f.sig;
        let me = f.imp.as_ref().map_or(true, |i| only_lifetimes(&i.2) && f.self_ty.as_ref().map_or(true, |t| self.types.contains(&strip(t))));
        me && (f.self_ty.is_none() || f.imp.is_some()) && !f.is_test && !self.p.is_test(&f.module) && s.constness.is_none() && s.unsafety.is_none() && s.abi.is_none() && s.variadic.is_none()
            && s.ident != "main" && !s.generics.params.iter().any(|g| !matches!(g, GenericParam::Lifetime(_))) && !txt(s).contains("impl ") && f.body.brace_token.span.open().byte_range().end > 0
            && !matches!(&s.output, ReturnType::Type(_, t) if matches!(&**t, Type::Reference(r) if r.mutability.is_some() || txt(&r.elem) != "str"))
    }
    fn params(&self, f: &FnE) -> Option<Vec<(String, Type)>> {
        let me = f.imp.as_ref().map(|i| i.0.clone());
        f.sig.inputs.iter().map(|a| match a {
            FnArg::Receiver(r) if r.colon_token.is_none() => { let t = me.clone()?; Some(("self".into(), match (&r.reference, &r.mutability) { (None, _) => t, (_, None) => syn::parse_quote!(&#t), _ => syn::parse_quote!(&mut #t) })) }
            FnArg::Typed(t) => match &*t.pat { syn::Pat::Ident(i) => Some((i.ident.to_string(), self.unalias(&t.ty))), _ => None },
            _ => None,
        }).collect()
    }
    fn this(f: &FnE, t: &Type) -> Type { // `Self` has no meaning outside the impl
        let Some(i) = &f.imp else { return t.clone() };
        fn go(t: TokenStream, me: &TokenStream) -> TokenStream { t.into_iter().flat_map(|t| match t { TokenTree::Ident(i) if i == "Self" => me.clone(), TokenTree::Group(g) => TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream(), me))).into(), t => t.into() }).collect() }
        syn::parse2(go(t.to_token_stream(), &i.0.to_token_stream())).unwrap_or_else(|_| t.clone())
    }
    fn ret(s: &Signature) -> Type { match &s.output { ReturnType::Default => syn::parse_quote!(()), ReturnType::Type(_, t) => (**t).clone() } }
    /// Lets interpreted code call this compiled function.
    fn native(&self, f: &FnE) -> Option<Line> {
        if let Some(how) = f.key.split("::fmt@").nth(1) {
            let me = txt(&f.imp.as_ref()?.0);
            return Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, |a| {{ let mut a = a.into_iter(); let x = ::rustlive::arg!({me}; a.next()?)?; if let V::S(b) = a.next()? {{ b.borrow_mut().push_str(&format!(\"{}\", &*x)); }} Some(ok(V::Unit)) }}));", f.key, if how == "Debug" { "{:?}" } else { "{}" }), alt: None });
        }
        let (mut pre, mut e) = (String::new(), vec![]);
        for (i, (_, t)) in self.params(f)?.iter().enumerate() { let (s, x) = arg(&Self::this(f, t), i, "a.next()?", false)?; pre += &s; e.push(x); }
        let name = &f.sig.ident;
        let callee = match &f.imp { None => name.to_string(), Some(i) => match &i.1 { None => format!("<{}>::{name}", elided(&i.0)), Some(t) => format!("<{} as {}>::{name}", elided(&i.0), elided(t)) } };
        let run = to_v(&Self::this(f, &self.unalias(&Self::ret(&f.sig))), &format!("{callee}({}){}", e.join(", "), if f.sig.asyncness.is_some() { ".await" } else { "" }));
        let body = if f.sig.asyncness.is_some() { format!("rt::fut(async move {{ let mut a = a.into_iter(); {pre} Some({run}) }})") } else { format!("let mut a = a.into_iter(); {pre} Some({run})") };
        Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, |a| {{ {body} }}));", f.key), alt: None })
    }
    /// The check at a function's entry: edited since the build? Then interpret it.
    fn entry(&self, f: &FnE) -> Option<Line> {
        if let Some(how) = f.key.split("::fmt@").nth(1) {
            let (k, _) = (&f.key, how);
            let b = f.sig.inputs.iter().nth(1).and_then(|a| if let FnArg::Typed(t) = a { if let syn::Pat::Ident(i) = &*t.pat { Some(i.ident.to_string()) } else { None } } else { None })?;
            return Some(Line { id: format!("entry {k}"), code: format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; let s = string(\"\"); rt::enter({k:?}, vec![rt::Conv::ref_v(self), s.clone()], |_| Some(())); return {b}.write_str(&rt::str_arg(&s).unwrap()); }}"), alt: None });
        }
        if !self.known(f) { return None; }
        let (mut a, mut back) = (vec![], String::new());
        for (n, t) in self.params(f)? {
            a.push(match &t {
                Type::Reference(r) if txt(&r.elem) == "str" || matches!(&*r.elem, Type::Slice(_) | Type::Tuple(_)) || matches!(ty_name(&r.elem).as_str(), "Option" | "Result" | "Vec" | "HashMap" | "BTreeMap") => { if r.mutability.is_some() { return None; } ref_v(&r.elem, &if txt(&r.elem) == "str" { n } else { format!("unsafe {{ rt::recast::<_, {}>({n}) }}", forever(&t)) }) }
                Type::Reference(r) if matches!(&*r.elem, Type::Reference(_)) => { if r.mutability.is_some() { return None; } ref_v(&r.elem, &n) }
                Type::Reference(r) => {
                    // The value outlives this call; only the name of its lifetime is hidden.
                    let p = if r.mutability.is_some() { let _ = write!(back, " /* {n} */"); format!("(&mut *{n})") } else { n.clone() };
                    let e = &*r.elem;
                    if matches!(e, Type::TraitObject(_)) { return None; }
                    // We hand over a copy of these, so changes to it would be lost.
                    if r.mutability.is_some() && (self.types.contains(&self.key_of(f, e)) || crate::value::T::parse(&ty_name(e)).is_some() || matches!(ty_name(e).as_str(), "String" | "bool" | "char" | "f64" | "f32")) { return None; }
                    if matches!(ty_name(e).as_str(), "Path" | "OsStr") { a.push(ref_v(e, &n)); continue; }
                    let p = format!("unsafe {{ &*rt::erase::<_, {}>({p} as *const _) }}", fixed(e));
                    format!("::rustlive::lent!({p})")
                }
                t if self.borrows(f, t) => to_v(t, &format!("unsafe {{ rt::recast::<_, {}>({n}) }}", forever(t))),
                t => to_v(t, &n),
            });
        }
        if back.contains("self") { return None; } // `&mut self`: changes would be lost
        let ret = self.unalias(&Self::ret(&f.sig));
        let conv = from_v(&ret, "v")?;
        let (a, k) = (a.join(", "), &f.key);
        Some(Line { id: format!("entry {k}"), code: if f.sig.asyncness.is_some() { format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; let f = rt::enter_async({k:?}, vec![{a}], |v| {conv}); return f.await; }}") } else { format!("if crate::__live::on({k:?}) {{ use ::rustlive::{{rt, value::*}}; return rt::enter({k:?}, vec![{a}], |v| {conv}); }}") }, alt: None })
    }
    /// May contain a lifetime, written or not: `Token` can be short for `Token<'src>`.
    fn borrows(&self, f: &FnE, t: &Type) -> bool {
        let x = txt(t);
        x.contains(['\'', '&']) || x.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| self.p.resolve_ty(&f.module, w).map_or(false, |i| match &self.p.types[i as usize].src { Some(Item::Struct(s)) => !s.generics.params.is_empty(), Some(Item::Enum(e)) => !e.generics.params.is_empty(), _ => false }))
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
        if let Some(t) = &f.self_ty { if !self.types.contains(&strip(t)) { return format!("self type cannot be taken apart: {}", strip(t)); } }
        if let ReturnType::Type(_, t) = &s.output { if let Type::Reference(r) = &**t { if r.mutability.is_some() { return "returns &mut".into(); } if txt(&r.elem) != "str" { return "returns a reference".into(); } } }
        let Some(p) = self.params(f) else { return "parameter pattern".into() };
        if p.iter().any(|(n, t)| n == "self" && matches!(t, Type::Reference(r) if r.mutability.is_some())) { return "&mut self".into(); }
        if !self.known(f) {
            for t in p.iter().map(|x| Self::this(f, &x.1)).chain([self.unalias(&Self::this(f, &Self::ret(s)))]) { let x = txt(&t); for t in &self.p.types { if t.src.is_some() && !self.types.contains(&strip(&t.key)) && x.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == t.name) { return format!("signature uses a type that cannot be taken apart: {}", strip(&t.key)); } } }
            return "returns an iterator or trait object".into();
        }
        if p.iter().any(|(_, t)| matches!(t, Type::Reference(r) if r.mutability.is_some())) { return "&mut parameter".into(); }
        if bad.contains(&format!("entry {}", f.key)) { return "rejected by rustc".into(); }
        "signature has no conversion".into()
    }
    /// Every type in the signature is one we can hand over: the app's own must be
    /// ones we can take apart, and iterators of `std` have no counterpart here.
    fn known(&self, f: &FnE) -> bool {
        fn names(t: TokenStream, out: &mut Vec<String>) { let mut tick = false; for t in t { let was = tick; tick = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); match t { TokenTree::Ident(i) if !was => out.push(i.to_string()), TokenTree::Group(g) => names(g.stream(), out), _ => {} } } }
        let mut l = vec![];
        let Some(p) = self.params(f) else { return false };
        for (_, t) in p { names(Self::this(f, &t).to_token_stream(), &mut l); }
        let mut r = vec![];
        names(self.unalias(&Self::this(f, &Self::ret(&f.sig))).to_token_stream(), &mut r);
        if r.iter().any(|n| matches!(n.as_str(), "dyn" | "Iter" | "IterMut" | "IntoIter" | "Keys" | "Values" | "Chars" | "Lines" | "Split" | "Map" | "Filter" | "Item")) { return false; }
        l.iter().chain(&r).all(|n| self.p.resolve_ty(&f.module, n).map_or(true, |i| { let t = &self.p.types[i as usize]; t.src.is_none() || self.types.contains(&strip(&t.key)) }))
    }
    fn key_of(&self, f: &FnE, t: &Type) -> String { let n = ty_name(t); if n == "Self" { return f.self_ty.as_deref().map(strip).unwrap_or_default(); } self.p.resolve_ty(&f.module, &n).map_or(String::new(), |i| strip(&self.p.types[i as usize].key)) }

    fn write(&mut self, app: &Path, base: &Path, bad: &HashSet<String>) -> Res<Summary> {
        let dropped = bad.iter().filter(|b| b.starts_with("type ")).map(|b| strip(&b[5..])).collect::<Vec<_>>();
        for d in dropped { if self.types.remove(&d) { self.cache = None; } }
        // A type we cannot rebuild from its fields is not one we can take apart.
        let hopeless: Vec<String> = self.p.types.iter().filter(|t| self.types.contains(&strip(&t.key)) && self.conv(t).is_none()).map(|t| strip(&t.key)).collect();
        if !hopeless.is_empty() { for h in hopeless { self.types.remove(&h); } self.cache = None; }
        let mark = |l: &Line| format!("/*L:{}*/ {}\n", l.id.replace("*/", "* /"), l.code.replace('\n', " "));
        let ok = |l: &Line| !bad.contains(&l.id);
        let mut sum = Summary { fns: 0, entry: 0, types: 0, calls: 0, consts: 0, dropped: bad.iter().filter(|b| !b.starts_with('!')).count() };
        let mut reg = String::new();
        let mut edits: BTreeMap<PathBuf, Vec<(usize, String)>> = BTreeMap::new();
        let mut tail: BTreeMap<String, (String, String)> = BTreeMap::new();
        for t in &self.p.types { if self.types.contains(&strip(&t.key)) { if let Some(l) = self.conv(t).filter(ok) { sum.types += 1; tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); } } }
        for f in &self.p.fns {
            if self.p.is_test(&f.module) || f.body.brace_token.span.open().byte_range().end == 0 { continue; }
            sum.fns += 1;
            if self.verbose && (!self.plain(f) || self.entry(f).filter(ok).is_none()) { self.report.borrow_mut().insert(f.key.clone(), self.why(f, bad)); }
            if !self.plain(f) { continue; }
            if let Some(l) = self.native(f).filter(ok) { tail.entry(f.module.clone()).or_default().1.push_str(&mark(&l)); }
            if let Some(l) = self.entry(f).filter(ok) { sum.entry += 1; let _ = write!(reg, "r.entries.insert({:?});", f.key); edits.entry((*f.file).clone()).or_default().push((f.body.brace_token.span.open().byte_range().end, format!("\n{}", mark(&l)))); }
        }
        for (file, l) in &self.wide { edits.entry(file.clone()).or_default().extend(l.iter().cloned()); }
        reg.push('\n');
        if self.cache.is_none() { let mut l = vec![]; self.shims(&mut l); self.cache = Some(l); }
        let calls = self.cache.as_ref().unwrap();
        for l in calls.iter().filter_map(|l| { let mut l = Some(l); while let Some(x) = l { if ok(x) { break; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } l }) { if l.id.starts_with("const") { sum.consts += 1 } else { sum.calls += 1 } reg += &mark(l); }
        for (m, _) in &tail { let l = Line { id: format!("module {m}"), code: format!("crate::{}__live_here::register(r);", if matches!(m.as_str(), "lib" | "main") { String::new() } else { format!("{}::", m.trim_start_matches("lib::").trim_start_matches("main::")) }), alt: None }; if ok(&l) { reg += &mark(&l); } }
        for (file, l) in &mut edits {
            let mut s = self.src[file].clone();
            l.sort_by(|a, b| b.0.cmp(&a.0));
            for (at, t) in l.iter() { s.insert_str(*at, t); }
            let m = module(&self.root, file);
            if let Some((ty, f)) = tail.get(&m) { let _ = write!(s, "\n#[allow(warnings, clippy::all)]\npub(crate) mod __live_here {{\nuse super::*;\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::*}};\n{ty}pub(crate) fn register(r: &mut Reg) {{\n{f}}}\n}}\n"); }
            if matches!(m.as_str(), "lib" | "main") { s += "\n#[allow(warnings, clippy::all)]\npub(crate) mod __live;\n"; }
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
        put(&app.join("src/__live/mod.rs"), &format!("//! Generated by rustlive. Do not edit.\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::*}};\n{extra}fn register(r: &mut Reg) {{\n{reg}}}\n#[inline]\npub(crate) fn on(k: &'static str) -> bool {{ static S: ::std::sync::Once = ::std::sync::Once::new(); S.call_once(|| rt::init(rt::Setup {{ src: {:?}, base: {:?}, register, stay: {stay} }})); rt::live(k) }}\n", self.root_src, base.join("src")))
            .map(|_| sum)
    }
}
fn only_lifetimes(g: &syn::Generics) -> bool { g.params.iter().all(|p| matches!(p, GenericParam::Lifetime(_))) }
fn strip(k: &str) -> String { k.trim_start_matches("lib::").trim_start_matches("main::").to_string() }
/// Private modules and types become visible to the generated module.
fn widen(l: &[Item], out: &mut Vec<(usize, String)>) {
    for i in l {
        let (v, s) = match i { Item::Mod(m) => { if let Some((_, l)) = &m.content { widen(l, out); } (&m.vis, m.mod_token.span) } Item::Struct(s) => (&s.vis, s.struct_token.span), Item::Enum(s) => (&s.vis, s.enum_token.span), Item::Type(s) => (&s.vis, s.type_token.span), Item::Const(s) => (&s.vis, s.const_token.span), Item::Trait(s) if s.unsafety.is_none() => (&s.vis, s.trait_token.span), _ => continue };
        if matches!(v, Visibility::Inherited) { out.push((s.byte_range().start, "pub(crate) ".into())); }
    }
}
fn put(p: &Path, s: &str) -> Res<()> { if std::fs::read_to_string(p).map_or(false, |o| o == s) { return Ok(()); } io(std::fs::create_dir_all(p.parent().unwrap()), p)?; io(std::fs::write(p, s), p) }

// ---- the whole thing ----

fn mirror(krate: &Path, to: &Path) -> Res<()> {
    io(std::fs::create_dir_all(to), to)?;
    for e in io(std::fs::read_dir(krate), krate)?.flatten() {
        let n = e.file_name();
        if matches!(n.to_str(), Some("target" | ".git" | "src" | "Cargo.toml" | "Cargo.lock")) { continue; }
        let d = to.join(&n);
        if d.symlink_metadata().is_err() { io(std::os::unix::fs::symlink(e.path(), &d), &d)?; }
    }
    let lock = krate.join("Cargo.lock");
    if lock.exists() && !to.join("Cargo.lock").exists() { io(std::fs::copy(&lock, to.join("Cargo.lock")), &lock)?; }
    Ok(())
}
/// Same manifest, with relative paths made absolute.
fn manifest(krate: &Path, extra: &str) -> Res<String> {
    let mut s = io(std::fs::read_to_string(krate.join("Cargo.toml")), krate)?;
    if s.contains("workspace = true") { return Err("this crate inherits settings from a workspace, which rustlive does not support yet".into()); }
    let mut k = 0;
    while let Some(i) = s[k..].find("path = \"..") { let i = k + i + 8; let e = i + s[i..].find('"').unwrap(); let abs = krate.join(&s[i..e]); let abs = abs.canonicalize().unwrap_or(abs); s.replace_range(i..e, &abs.to_string_lossy()); k = i; }
    s += extra;
    if !s.contains("[workspace]") { s += "\n[workspace]\n"; }
    Ok(s)
}

pub fn generate(krate: &Path, verbose: bool) -> Res<Summary> {
    let krate = io(krate.canonicalize(), krate)?;
    let out = krate.join("target/rustlive");
    let (base, app, dump) = (out.join("base"), out.join("app"), out.join("dump"));
    let _ = std::fs::remove_dir_all(base.join("src")); let _ = std::fs::remove_dir_all(app.join("src")); let _ = std::fs::remove_dir_all(&dump);
    mirror(&krate, &base)?; mirror(&krate, &app)?;
    copy(&krate.join("src"), &base.join("src"))?; copy(&krate.join("src"), &app.join("src"))?;
    put(&base.join("Cargo.toml"), &manifest(&krate, "")?)?;
    let me = env!("CARGO_MANIFEST_DIR");
    put(&app.join("Cargo.toml"), &(manifest(&krate, &format!("\n[dependencies.rustlive]\npath = {me:?}\n"))? + "\n[profile.dev.package.rustlive]\nopt-level = 3\n[profile.dev.package.syn]\nopt-level = 3\n[profile.dev.package.proc-macro2]\nopt-level = 3\n"))?;
    // 1. Ask rustc for types.
    let wrap = out.join("rustc-dump.sh");
    put(&wrap, &format!("#!/bin/sh\n# Generated by rustlive: rustc, plus a dump of the types it inferred.\nexport RUSTC_BOOTSTRAP=1\nexec \"$@\" -Zdump-mir=built -Zdump-mir-dir='{}' -Zmir-include-spans=yes -Ztrim-diagnostic-paths=no -Zdump-mir-exclude-pass-number=yes\n", dump.display()))?;
    { use std::os::unix::fs::PermissionsExt; io(std::fs::set_permissions(&wrap, std::fs::Permissions::from_mode(0o755)), &wrap)?; }
    let lib = krate.join("src/lib.rs").exists();
    let r = Command::new("cargo").current_dir(&base).args(["check", if lib { "--lib" } else { "--bins" }]).env("RUSTC_WORKSPACE_WRAPPER", &wrap).env("CARGO_INCREMENTAL", "0").env("CARGO_TARGET_DIR", out.join("check")).output().map_err(|e| e.to_string())?;
    if !r.status.success() { return Err(format!("the crate does not compile:\n{}", String::from_utf8_lossy(&r.stderr))); }
    let found = read_dump(&dump)?;
    let mut g = Gen::new(&base.join("src"), krate.join("src"), found)?;
    g.alias = aliases(&base);
    g.verbose = verbose;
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
        let r = Command::new("cargo").current_dir(&app).args(["check", if lib { "--lib" } else { "--bins" }, "--message-format=json"]).env("CARGO_TARGET_DIR", out.join("target")).output().map_err(|e| e.to_string())?;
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
            if verbose { for i in &ids { if !bad.contains(i) { eprintln!("dropped {i}\n  {}", text.lines().take(2).map(|l| l.chars().take(160).collect::<String>()).collect::<Vec<_>>().join(" ")); } } }
            // Other ways to write the call only help against these.
            if !matches!(m["code"]["code"].as_str(), Some("E0107" | "E0597" | "E0716" | "E0505" | "E0515" | "E0521")) { bad.extend(ids.iter().map(|i| format!("!{i}"))); }
            bad.extend(ids);
        }
        if verbose { eprintln!("round {round}: {} dropped so far (writing {:.1} s, rustc {:.1} s)", bad.len(), wrote.as_secs_f64(), (t.elapsed() - wrote).as_secs_f64()); }
        if bad.len() == n { return Err(format!("generated code does not compile:\n{first}\n{}", if first.is_empty() { String::from_utf8_lossy(&r.stderr).into_owned() } else { String::new() })); }
    }
    Err("gave up after 40 rounds".into())
}
/// `pub use sqlx_postgres::{self as postgres}` in crate `sqlx`: rustc prints the
/// private name, we need the public one.
fn aliases(app: &Path) -> HashMap<(String, String), String> {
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
            if f.starts_with("src/") { if let Some(l) = std::fs::read_to_string(app.join(f)).unwrap_or_default().lines().nth(n as usize - 1) { if let Some((id, _)) = l.strip_prefix("/*L:").and_then(|r| r.split_once("*/")) { out.insert(id.to_string()); } } }
        }
        if s["expansion"].is_object() { at(&s["expansion"]["span"], app, out); }
    }
    let spans: Vec<_> = m["spans"].as_array().into_iter().flatten().collect();
    for s in spans.iter().filter(|s| s["is_primary"] == true) { at(s, app, out); }
    if out.is_empty() { for s in spans { at(s, app, out); } }
}
