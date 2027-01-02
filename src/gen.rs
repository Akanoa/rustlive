//! Generates the hybrid build of a crate, in `target/rustlive/app`:
//!  1. `cargo check` a copy of the crate and have rustc dump the type of every
//!     expression and call;
//!  2. write one typed wrapper per distinct call into compiled code, conversions
//!     for the app's own types, and an "edited?" check at each function's entry;
//!  3. let rustc check the result, dropping wrappers it rejects.
//!
//! The crate's own sources are never touched.
use crate::eval::M;
use crate::prog::{ty_name, FnE, Prog, renamed, subst};
use crate::ws::{rustc_version, Unit, Ws};
use crate::{files, module, parse};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::{Lifetime, TypePath, TypeReference};
use syn::{Fields, FnArg, GenericParam, Item, ReturnType, Signature, Type, Visibility};

pub struct Summary { pub fns: usize, pub entry: usize, pub types: usize, pub calls: usize, pub consts: usize, pub dropped: usize }
impl Summary {
    fn line(&self) -> String { format!("{} {} {} {} {} {}", self.fns, self.entry, self.types, self.calls, self.consts, self.dropped) }
    fn read(s: &str) -> Option<Summary> { let l: Vec<usize> = s.split(' ').map(|n| n.parse().ok()).collect::<Option<_>>()?; let [fns, entry, types, calls, consts, dropped] = l[..] else { return None }; Some(Summary { fns, entry, types, calls, consts, dropped }) }
}
pub type Res<X> = Result<X, String>;
pub fn io<X>(r: std::io::Result<X>, what: &Path) -> Res<X> { r.map_err(|e| format!("{}: {e}", what.display())) }

// ---- reading rustc's dump ----

#[derive(Clone, Debug)]
struct Call { file: String, line: usize, col: usize, /** Of an operator: its last line and column. */ end: (usize, usize), params: Vec<String>, ret: String, path: String, /** An `unsafe fn`. */ wild: bool, /** What it gives still has the `&mut` to a number that it was given, see `keeps`. */ keeps: bool }
/// A variable or, without a name, what a function gives back.
#[derive(Clone, Debug)]
struct Var { file: String, line: usize, col: usize, name: String, ty: String }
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
fn span_end(s: &str) -> (usize, usize) { let mut p = s.split(':').skip(3).map(|n| n.trim().parse().unwrap_or(0)); (p.next().unwrap_or(0), p.next().unwrap_or(0)) }

/// `_5 = axum::Json::<Note>(move _6); // scope 0 at ..`: a value of a type that is not ours
/// is made. For us that is a call.
fn made(t: &str, locals: &HashMap<&str, &str>) -> Option<Call> {
    let (d, r) = t.split_once(" = ")?;
    let (r, s) = r.rsplit_once("; // scope ")?;
    let (file, line, col) = span(s.split_once(" at ")?.1).filter(|s| s.0.starts_with("src/"))?;
    if !r.ends_with(')') || !r.starts_with(|c: char| c.is_ascii_lowercase()) || r.starts_with("std::option::Option::") || r.starts_with("std::result::Result::") || r.starts_with("std::borrow::Cow::") { return None; }
    let (mut deep, mut at) = (0, None);
    for (i, c) in r.char_indices() { match c { '<' => deep += 1, '>' if r[..i].ends_with(['-', '=']) => {} '>' => deep -= 1, '(' if deep == 0 => { at = Some(i); break; } ' ' if deep == 0 => return None, _ => {} } }
    let path = &r[..at?];
    if !path.contains("::") || !last_seg(path).starts_with(|c: char| c.is_uppercase()) { return None; }
    let params = split(&r[at? + 1..r.len() - 1], ',').into_iter().map(|a| {
        if let Some(l) = a.strip_prefix("move ").or(a.strip_prefix("copy ")) { return locals.get(l).map(|t| t.to_string()); }
        let c = a.strip_prefix("const ")?;
        match c { "true" | "false" => Some("bool".into()), c if c.starts_with('"') => Some("&str".into()), c => c.rsplit_once('_').filter(|x| x.0.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '.')).map(|x| x.1.to_string()) }
    }).collect::<Option<Vec<_>>>()?;
    if params.is_empty() || params.iter().any(|p| p.contains("{closure@")) { return None; }
    Some(Call { file, line, col, end: (0, 0), params, ret: locals.get(d)?.to_string(), path: path.to_string(), wild: false, keeps: false })
}

/// Closure position to parameter types and result.
type Closures = HashMap<String, (Vec<String>, String)>;
type Dump = (Vec<Call>, Vec<Konst>, Vec<Named>, Closures, Vec<Var>, BTreeSet<Turn>, BTreeSet<(String, String)>, BTreeSet<Moved>);
/// `pair.1` of a `(u8, &mut Dot)`: nobody makes a copy of that, it is the same `Dot`. Where it is, and its type.
type Moved = (String, At, At, String);
/// A pointer that became one to a `dyn Trait`: from which type to which, and where.
type Turn = (String, String, String, At);
/// `#[derive(Serialize)]` makes a second name for the crate, and rustc may say `ser::_::_serde::Serializer`.
fn by_crate(text: String) -> String {
    const NAME: &str = "::_::_serde::";
    if !text.contains(NAME) { return text; }
    let mut out = String::with_capacity(text.len()); let mut l = text.split(NAME).peekable();
    while let Some(p) = l.next() { if l.peek().is_none() { out.push_str(p); break; } out.push_str(p.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == ':')); out.push_str("serde::"); }
    out
}
/// `_2 = move (_3.1: &mut i32); // scope 0 at ..`, or `_0 = &mut (*((*_1).0: &mut i32)); // ..` for the same as it is given on.
fn moved(t: &str, locals: &HashMap<&str, &str>) -> Option<Moved> {
    let (_, r) = t.split_once(" = ")?; let (r, s) = r.split_once("; ")?;
    let (r, again) = match r.strip_prefix("move ") { Some(r) => (r, false), None => (r.strip_prefix("&mut (*")?.strip_suffix(')')?, true) };
    let ty = match r.strip_suffix(')').and_then(|r| r.rsplit_once(": ").filter(|x| x.0.matches('(').count() == x.0.matches(')').count() + 1)) {
        Some((_, t)) => t,
        // It is a variable, or what is behind one.
        None => { let n = r.trim_start_matches(['(', '*']); let n = &n[..n.find(|c: char| c != '_' && !c.is_ascii_digit()).unwrap_or(n.len())]; let t = *locals.get(n)?; if again && r == n { return None; } t }
    };
    let s = s.split_once(" at ")?.1; let (file, line, col) = span(s).filter(|s| s.0.starts_with("src/"))?;
    Some((file, (line, col), span_end(s), ty.to_string()))
}
/// `_5 = Shl(const 1_u128, const 100_i32); // scope 0 at ..`: nothing in `1 << 100` says that it has 128 bits.
fn has_128(t: &str) -> Option<Moved> {
    let (r, s) = t.split_once(" = ")?.1.split_once("; ")?; let (o, a) = r.split_once('(')?; if !o.starts_with(|c: char| c.is_uppercase()) || !o.chars().all(|c| c.is_alphanumeric()) { return None; }
    let ty = ["u128", "i128"].into_iter().find(|t| a.contains(&format!("_{t}")))?;
    let s = s.split_once(" at ")?.1; let (file, line, col) = span(s).filter(|s| s.0.starts_with("src/"))?;
    Some((file, (line, col), span_end(s), ty.to_string()))
}
/// `_4 = [const 170141183460469231731687303715884105700_i128, ..]`: what fits into no other number, and its type.
fn larges(t: &str, to: &mut BTreeSet<Moved>) {
    if !t.contains("128") || !t.contains("const ") { return; } let Some(s) = t.rsplit_once(" at ").map(|x| x.1) else { return }; let Some((file, line, col)) = span(s).filter(|s| s.0.starts_with("src/")) else { return };
    for c in t.split("const ").skip(1) {
        let (n, ty) = if c.starts_with("i128::M") { (if c.starts_with("i128::MAX") { "170141183460469231731687303715884105727" } else { "170141183460469231731687303715884105728" }, "i128") } else { let Some((n, r)) = c.split_once('_') else { continue }; (n.trim_start_matches('-'), &r[..r.len().min(4)]) };
        if n.len() > 18 && crate::wide::is(ty) && n.bytes().all(|b| b.is_ascii_digit()) { to.insert((file.clone(), (line, col), (0, 0), format!("={n}\t{ty}"))); }
    }
}
/// `extern crate num_bigint;` in a module `math`: rustc says `math::num_bigint::BigUint` from there on, everywhere.
fn externs(src: &Path) -> Vec<(String, String)> {
    fn go(items: &[Item], at: &str, out: &mut Vec<(String, String)>) { for i in items { match i {
        Item::ExternCrate(x) if x.ident != "self" => { let n = x.rename.as_ref().map_or(&x.ident, |r| &r.1).to_string(); let n = if at.is_empty() { n } else { format!("{at}::{n}") }; if x.ident != n && !n.ends_with("::_") && n != "_" { out.push((format!("{n}::"), format!("{}::", x.ident))); } }
        Item::Mod(m) => if let Some((_, l)) = &m.content { go(l, &if at.is_empty() { m.ident.to_string() } else { format!("{at}::{}", m.ident) }, out); },
        _ => {}
    } } }
    let mut out = vec![]; let mut dirs = vec![src.to_path_buf()];
    while let Some(d) = dirs.pop() { for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.is_dir() { dirs.push(p); continue; } if p.extension().is_none_or(|e| e != "rs") { continue; }
        let Some(f) = std::fs::read_to_string(&p).ok().filter(|t| t.contains("extern crate ")).and_then(|t| syn::parse_file(&t).ok()) else { continue };
        let at = module(src, &p); go(&f.items, if matches!(at.as_str(), "lib" | "main") { "" } else { &at }, &mut out);
    } }
    out
}
/// `serde::de::Unexpected::<'_>::Seq` is `serde::de::Unexpected::Seq`.
fn without_lifetimes(v: &str) -> String {
    let mut s = v.to_string(); let mut at = 0;
    while let Some(i) = s[at..].find("::<'").map(|i| i + at) { match close(&s, i + 2) { Some(e) if split(&s[i + 3..e - 1], ',').iter().all(|g| g.trim().starts_with('\'')) => s.replace_range(i..e, ""), _ => at = i + 3 } }
    s
}
/// Each path that starts with one of these starts with the other.
fn by_own_name(text: String, names: &[(String, String)]) -> String {
    names.iter().fold(text, |t, (from, to)| { if !t.contains(from.as_str()) { return t; } let mut out = String::with_capacity(t.len()); let mut at = 0;
        for (i, _) in t.match_indices(from.as_str()) { if t[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':') { continue; } out.push_str(&t[at..i]); out.push_str(to); at = i + from.len(); }
        out.push_str(&t[at..]); out })
}
fn read_dump(dir: &Path, src: &Path) -> Res<Dump> {
    let names = externs(src);
    let mut vars = vec![]; let mut coerced = BTreeSet::new(); let mut errs = BTreeSet::new(); let mut same = BTreeSet::new();
    let (mut calls, mut consts, mut futs, mut clos) = (vec![], vec![], vec![], HashMap::new());
    let mut l: Vec<PathBuf> = io(std::fs::read_dir(dir), dir)?.flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|f| f.to_str()).map_or(false, crate::wrap::is_dump)).collect();
    l.sort();
    for f in l {
        let text = by_own_name(by_crate(std::fs::read_to_string(&f).unwrap_or_default()), &names);
        let (mut locals, mut last, mut at): (HashMap<&str, &str>, &str, Option<(String, usize, usize)>) = (HashMap::new(), "", None);
        let (mut named, mut head, mut end): (Vec<(&str, &str, &str)>, bool, (usize, usize)) = (vec![], false, (0, 0));
        let mut body: Option<(String, usize, usize)> = None;
        for line in text.lines() {
            let t = line.trim_start();
            if line.starts_with("fn ") { head = !line.contains("{closure") && !line.contains("async "); if let Some(i) = line.find("(_1: ") { if let Some(e) = close(line, i) { let mut at = i + 1; for p in split(&line[i + 1..e - 1], ',') { let Some(k) = line[at..].find(p.as_str()) else { break }; let p = &line[at + k..at + k + p.len()]; at += k + p.len(); if let Some((n, t)) = p.split_once(": ") { locals.insert(n, t); } } } } }
            if let Some(r) = t.strip_prefix("debug ") { if let Some((n, r)) = r.split_once(" => ") { if let Some((v, r)) = r.split_once(';') { if let Some((_, s)) = r.split_once(" at ") { named.push((n, v, s)); } } } continue; }
            if line.starts_with("fn ") { if let Some(i) = line.find("(_1: ") { if let Some(e) = close(line, i) {
                let l: Vec<String> = split(&line[i + 1..e - 1], ',').into_iter().filter_map(|p| p.split_once(": ").map(|x| x.1.to_string())).collect();
                if let Some(c) = l[0].find("{closure@").map(|k| l[0][k..].to_string()) { clos.insert(c, (l[1..].to_vec(), line[e..].trim().trim_start_matches("->").trim().trim_end_matches('{').trim().to_string())); }
            } } }
            if let Some(r) = t.strip_prefix("// + span: ") { at = span(r); end = span_end(r); continue; }
            if let Some(r) = t.strip_prefix("// + const_: Const { ty: ") {
                // `anyhow!(e)` asks `e` itself what it is.
                if let Some((k, e)) = r.split_once("::kind::").and_then(|(a, b)| Some((a.rsplit(|c: char| !c.is_alphanumeric() && c != '_').next()?, b.split_once("::new::<")?.1))) { if let Some(e) = close(&format!("<{e}"), 0).map(|n| &e[..n - 2]) { if matches!(k, "anyhow" | "eyre") && !matches!(e, "&str" | "std::string::String") { errs.insert((k.to_string(), e.to_string())); } } }
                // `write!` is a macro of `std`, and that is where rustc says it is.
                let Some((file, line, col)) = at.clone().filter(|a| a.0.starts_with("src/")).or_else(|| body.clone().filter(|_| r.contains("::write_fmt}"))) else { continue };
                let r = r.strip_prefix("for<").and_then(|x| x.split_once("> ").map(|x| x.1)).unwrap_or(r);
                let (wild, r) = r.strip_prefix("unsafe ").map_or((false, r), |r| (true, r));
                // `f(x)` with an `f: F`: `extern "rust-call" fn(&'a mut F, (X,)) -> Y`
                let (whatever, r) = r.strip_prefix("extern \"rust-call\" ").map_or((false, r), |r| (true, r));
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
                    let keeps = keeps(&split(params, ','), &ret);
                    // The destination's type has associated types resolved.
                    if let Some((d, c)) = last.split_once(" = ") { if c.starts_with(&format!("{path}(")) { if let Some(t) = locals.get(d) { ret = t.to_string(); } } }
                    if let Some(t) = path.strip_prefix('<').and_then(|p| p.strip_suffix(" as std::future::Future>::poll")) { if let Some(o) = ret.strip_prefix("std::task::Poll<").and_then(|r| r.strip_suffix('>')) { if !t.contains('{') && !t.contains("impl ") && !t.starts_with("std::boxed::Box<dyn ") && !t.starts_with("std::pin::Pin<") { futs.push(Named { ty: t.into(), out: o.into() }); } } }
                    let mut params = split(params, ',');
                    if whatever {
                        let Some(f) = params.first().map(|p| behind(p).trim_start_matches("mut ").to_string()) else { continue };
                        if f.contains('{') || f.contains("dyn ") || f.starts_with("fn(") || f.starts_with("for<") || !path.contains(" as std::ops::Fn") { continue; }
                        let Some(l) = params.pop().and_then(|p| Some(split(p.strip_prefix('(')?.strip_suffix(')')?, ',').into_iter().filter(|p| !p.trim().is_empty()).collect::<Vec<_>>())) else { continue };
                        params.extend(l);
                    }
                    calls.push(Call { file, line, col, end, params, ret, path, wild, keeps });
                } else if let Some((ty, v)) = r.split_once(", val: Unevaluated(") {
                    if let Some(p) = split(v, ',').first() {
                        // `const <T as Unit>::MOST`: see below.
                        if last.match_indices("const <").any(|(i, _)| close(last, i + 6).and_then(|e| last[e..].strip_prefix("::")?.strip_prefix(last_seg(p))).is_some()) { continue; }
                        consts.push(Konst { file, line, col, ty: ty.into(), path: p.clone() });
                    }
                }
                continue;
            }
            if let Some(r) = t.strip_prefix("let mut ").or(t.strip_prefix("let ")) { if let Some((n, r)) = r.split_once(": ") { if let Some(i) = r.rfind("; ") { if n == "_0" { body = r[i..].split_once(" at ").and_then(|x| span(x.1)).filter(|s| s.0.starts_with("src/")); } locals.insert(n, r[..i].trim_end_matches(';').split(" as UserTypeProjection").next().unwrap()); if n == "_0" && head { if let Some((file, line, col)) = r[i..].split_once(" at ").and_then(|x| span(x.1)) { vars.push(Var { file, line, col, name: String::new(), ty: r[..i].trim_end_matches(';').into() }); } } } } continue; }
            if t.starts_with(['_', '(']) && !t.starts_with("(fake)") {
            // `(*_5).1` with a raw pointer in `_5`, `|a, b| a < b` as an `fn(..)`, and a call of whatever `_5` points to.
            let mut at_it = |from: String, to: &str| if let Some(s) = t.rsplit_once(" at ").and_then(|x| span(x.1)).filter(|s| s.0.starts_with("src/")) { coerced.insert((from, to.to_string(), s.0, (s.1, s.2))); };
                let mut r = t; while let Some(i) = r.find("(*_") { r = &r[i + 2..]; let n = r.find(|c: char| c != '_' && !c.is_ascii_digit()).unwrap_or(r.len()); if locals.get(&r[..n]).map_or(false, |l| l.starts_with("*const ") || l.starts_with("*mut ")) { at_it(locals[&r[..n]].into(), "*"); } }
                // `(*((*_1).0: *mut i32))`
                for m in [": *mut ", ": *const "] { for (i, _) in t.match_indices(m) { let mut d = 0; for (k, c) in t[..i].char_indices().rev() { match c { ')' => d += 1, '(' if d > 0 => d -= 1, '(' => { if t[..k].ends_with("(*") { at_it(t[i + 2..].split([')', ';']).next().unwrap().into(), "*"); } break; } _ => {} } } } }
            }
            // `((*_1).3: T) = ..` goes right into a field.
            if t.starts_with('_') || t.starts_with('(') && t.contains(" = ") {
                last = t;
                // `Box<Circle>` that becomes a `Box<dyn Shape>`
                if let Some((l, _)) = t.split_once(" (PointerCoercion(Unsize") { if let Some((v, to)) = l.split_once(" = ").and_then(|x| x.1.trim_start_matches("move ").trim_start_matches("copy ").split_once(" as ")) { if let Some(from) = locals.get(v) { if to.contains("dyn ") { let (file, line) = t.rsplit_once(" at ").and_then(|x| span(x.1)).map_or_else(Default::default, |s| (s.0, (s.1, s.2))); coerced.insert((from.to_string(), to.to_string(), file, line)); } } } }
                let mut at_it = |from: String, to: &str| if let Some(s) = t.rsplit_once(" at ").and_then(|x| span(x.1)).filter(|s| s.0.starts_with("src/")) { coerced.insert((from, to.to_string(), s.0, (s.1, s.2))); };
                if let Some((l, _)) = t.split_once(" (PointerCoercion(ClosureFnPointer") { if let Some((_, to)) = l.rsplit_once(" as ") { at_it("a closure".into(), to); } }
                if let Some((l, _)) = t.split_once(" (PointerCoercion(ReifyFnPointer") { if let Some((v, to)) = l.split_once(" = ").and_then(|x| x.1.split_once(" as ")) { at_it(v.into(), to); } }
                if let Some((_, c)) = t.split_once(" = ") { let c = c.trim_start_matches("move ").trim_start_matches("copy "); if c.starts_with('_') || c.starts_with("(") { let v = c.trim_start_matches('('); let n = v.find(|c: char| c != '_' && !c.is_ascii_digit()).unwrap_or(v.len()); if v[n..].trim_start_matches(')').starts_with('(') { if let Some(l) = locals.get(&v[..n]).filter(|l| l.contains("fn(") && !l.contains(" {")) { at_it(l.to_string(), "()"); } } } }
                // `_16 = <Box<dyn Fn(i32) -> bool> as std::ops::Fn<(i32,)>>::call(move _17, move _18)`
                if let Some((x, r)) = t.split_once(" = <").and_then(|x| x.1.split_once(" as std::ops::Fn")) { if r.contains(">>::call") && x.contains("dyn ") { at_it(x.trim_start_matches("&mut ").trim_start_matches('&').to_string(), "()"); } }
                if let Some(c) = made(t, &locals) { calls.push(c); }
                if let Some(m) = moved(t, &locals).or_else(|| has_128(t)) { same.insert(m); } larges(t, &mut same);
                // `_7 = const <U as Unit>::MOST;`
                if let Some((file, line, col)) = t.rsplit_once(" at ").and_then(|x| span(x.1)).filter(|s| t.contains("const <") && s.0.starts_with("src/")) {
                    for (i, _) in t.match_indices("const <") { let Some(e) = close(t, i + 6) else { continue }; let Some(r) = t[e..].strip_prefix("::") else { continue }; let n = r.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(r.len()); if n == 0 || r[n..].starts_with(['(', ':']) { continue; }
                        consts.push(Konst { file: file.clone(), line, col, ty: String::new(), path: t[i + 6..e + 2 + n].into() }); }
                }
                // A unit struct used as a value: `_3 = rand::distributions::Alphanumeric;`
                if let Some((d, r)) = t.split_once(" = ") { if let Some((v, c)) = r.split_once(';') { let plain = without_lifetimes(v); let v = plain.as_str(); if v.contains("::") && v.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':') {
                    if let (Some(ty), Some((_, s))) = (locals.get(d), c.split_once(" at ")) { if let Some((file, line, col)) = span(s).filter(|s| s.0.starts_with("src/")) { if ty.split('<').next() == Some(v) || v.rsplit_once("::").map_or(false, |x| last_seg(x.0) == last_seg(ty)) { consts.push(Konst { file, line, col, ty: ty.to_string(), path: v.into() }); } } }
                } } }
            }
        }
        for (n, v, s) in named { if let (Some(t), Some((file, line, col))) = (locals.get(v), span(s)) { if file.starts_with("src/") { vars.push(Var { file, line, col, name: n.into(), ty: t.to_string() }); } } }
    }
    Ok((calls, consts, futs, clos, vars, coerced, errs, same))
}

// ---- types ----

struct Names<'a> { top: &'a HashSet<String>, generics: HashSet<String>, alias: &'a HashMap<(String, String), String>, /** What came out for a text without any of the `generics`: most of them are there many times. */ known: &'a std::cell::RefCell<HashMap<(String, bool), Option<String>>> }

/// Turns a type as rustc prints it into one we can write down. What has no name
/// (closures, query rows, type parameters) becomes `Dyn`.
fn clean(s: &str, n: &Names<'_>, callee: bool) -> Option<String> {
    if !n.generics.is_empty() && s.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| n.generics.contains(w)) { return cleaned(s, n, callee); }
    let k = (s.to_string(), callee); if let Some(r) = n.known.borrow().get(&k) { return r.clone(); }
    let r = cleaned(s, n, callee); n.known.borrow_mut().insert(k, r.clone()); r
}
fn cleaned(s: &str, n: &Names<'_>, callee: bool) -> Option<String> {
    let mut s = s.replace("'{erased}", "'static");
    // `config::_::_serde::Serialize`: a derive macro calls the crate that, out of sight.
    while let Some(i) = s.find("::_::_") { let b = s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>(); s.replace_range(i - b..i + 6, ""); }
    // `AtomicU32` is another name for this, but only that name may be used.
    while let Some(i) = s.find("std::sync::atomic::Atomic<").or_else(|| s.find("std::sync::atomic::Atomic::<")) {
        let b = i + s[i..].find('<')?; let e = close(&s, b)?; let t = s[b + 1..e - 1].to_string();
        if t.contains(' ') { return None; }
        s.replace_range(i..e, &format!("std::sync::atomic::Atomic{}{}", t[..1].to_uppercase(), &t[1..]));
    }
    while let Some(i) = s.find("for<'") {
        let e = close(&s, i + 3)?; let names: Vec<String> = split(&s[i + 4..e - 1], ',').into_iter().map(|n| n.trim().to_string()).collect();
        s.replace_range(i..e, "");
        // `Fn(&'a State<'b>)`: another one for each call, and no `State<'static>`.
        let Some(a) = s[i..].find('(').map(|a| a + i) else { continue }; let mut b = close(&s, a)?;
        // `-> &'a str`: with only one of them, that is what comes from the argument, without a word.
        let uses = |s: &str, n: &str| s.matches(n).count() - s.match_indices(n).filter(|x| s[x.0 + n.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')).count();
        if s[b..].starts_with(" -> ") { let (mut d, mut e, mut prev) = (0i32, s.len(), ' '); for (k, c) in s[b + 4..].char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if matches!(prev, '-' | '=') => {} '>' | ')' | ']' => { d -= 1; if d < 0 { e = b + 4 + k; break; } } ',' | '+' | '{' if d == 0 => { e = b + 4 + k; break; } _ => {} } prev = c; } match &names[..] {
            [one] if uses(&s[a..b], one) == 1 => b = e,
            // With more of them it has to say which: `for<'s> Fn(&'s str, &'s str) -> Cow<'s, str>`.
            l if l.iter().any(|n| uses(&s[b..e], n) > 0) => { let mut all = format!("for <{}>{}", l.join(", "), &s[i..e]); for n in l { let to = format!("'for__{}", &n[1..]); let mut from = 0; while let Some(k) = all[from..].find(n.as_str()).map(|k| k + from) { let end = k + n.len(); if all[end..].starts_with(|c: char| c.is_alphanumeric() || c == '_') { from = end; } else { all.replace_range(k..end, &to); from = k + to.len(); } } } s.replace_range(i..e, &all); continue; }
            _ => {}
        } }
        let mut given = s[a..b].to_string(); for n in &names { let mut from = 0; while let Some(k) = given[from..].find(n.as_str()).map(|k| k + from) { let end = k + n.len(); if given[end..].starts_with(|c: char| c.is_alphanumeric() || c == '_') { from = end; } else { given.replace_range(k..end, "'call__"); from = k + 7; } } }
        s.replace_range(a..b, &given);
    }
    // `some::module::<impl Type>::f` is how rustc prints an impl far from its type.
    let mut from = 0;
    while let Some(i) = s[from..].find("::<impl ").map(|i| i + from) {
        let e = close(&s, i + 2)?;
        // `Command::envs::<impl Iterator<..>, &str>` is something else.
        if !s[e..].starts_with("::") || s[i + 3..].starts_with("impl std::iter::Iterator<Item") { from = i + 8; continue; }
        let inner = s[i + 8..e - 1].to_string();
        let b = s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>();
        s.replace_range(i - b..e, &match inner.split_once(" for ") { Some((t, me)) => format!("<{me} as {t}>"), None => format!("<{inner}>") });
    }
    while let Some(i) = s.find('{') {
        let mut e = close(&s, i)?;
        let b = s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>();
        // The name of a function type. A closure takes its place in a call.
        if b == 0 && s[..i].ends_with(' ') && !s[i..].starts_with("{closure") { let from = if callee { s[..i].rfind("fn(") } else { None }; match from { Some(f) => s.replace_range(f..e, "_"), None => s.replace_range(i..e, "") } continue; }
        while s[e..].starts_with("::") { let r = &s[e + 2..]; if r.starts_with('{') { e = close(&s, e + 2)?; } else { e += 2 + r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').map(|c| c.len_utf8()).sum::<usize>(); } }
        s.replace_range(i - b..e, if callee && s[i..].starts_with("{closure@") { "_" } else { "rustlive::rt::Dyn" });
    }
    while let Some(i) = s.find("impl ") {
        if i > 0 && s[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') { return None; }
        let (mut d, mut e, mut prev) = (0i32, s.len(), ' ');
        for (k, c) in s[i..].char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if prev == '-' => {} '>' | ')' | ']' => { d -= 1; if d < 0 { e = i + k; break; } } ',' if d == 0 => { e = i + k; break; } _ => {} } prev = c; }
        s.replace_range(i..e, "rustlive::rt::Dyn");
    }
    // `&dyn Fn(&str) + Send` is how rustc writes a `&(dyn Fn(&str) + Send)`.
    let mut from = 0;
    while let Some(i) = s[from..].find("dyn ").map(|i| i + from) {
        from = i + 4; let b = s[..i].trim_end(); let b = b.strip_suffix("mut").map_or(b, str::trim_end); let life = b.rfind('\'').filter(|k| b[k + 1..].chars().all(|c| c.is_alphanumeric() || c == '_')); if !b[..life.unwrap_or(b.len())].ends_with('&') { continue; }
        let (mut d, mut e, mut prev) = (0i32, s.len(), ' ');
        for (k, c) in s[i..].char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if matches!(prev, '-' | '=') => {} '>' | ')' | ']' => { d -= 1; if d < 0 { e = i + k; break; } } ',' | ';' if d == 0 => { e = i + k; break; } ' ' if d == 0 && s[i + k..].starts_with(" as ") => { e = i + k; break; } _ => {} } prev = c; }
        if s[i..e].contains(" + ") { s.insert(e, ')'); s.insert(i, '('); from += 1; }
    }
    let t: TokenStream = s.parse().ok()?;
    let mut out = String::new();
    write_path(t, n, &mut out, callee);
    Some(out)
}
/// A module of `core` or `alloc`.
fn of_std(x: &str) -> bool { matches!(x, "str" | "slice" | "num" | "char" | "f32" | "f64" | "bool" | "array" | "option" | "result" | "iter" | "fmt" | "cmp" | "ops" | "mem" | "ptr" | "cell" | "hash" | "convert" | "default" | "clone" | "marker" | "any" | "borrow" | "ascii" | "time" | "net" | "pin" | "future" | "task" | "panic" | "vec" | "string" | "boxed" | "rc" | "sync" | "collections") }
/// A parameter that is a source of bytes: it is another one after each call.
fn streams(f: &FnE, t: &Type) -> bool {
    let is = |t: TokenStream| crate::prog::idents(t).iter().any(|i| matches!(i.as_str(), "Read" | "BufRead" | "Seek"));
    if let Type::ImplTrait(t) = t { return is(t.bounds.to_token_stream()); }
    let s = txt(t); let of = |g: &syn::Generics| g.type_params().any(|p| p.ident == s && is(p.bounds.to_token_stream())) || g.where_clause.iter().flat_map(|w| &w.predicates).any(|w| matches!(w, syn::WherePredicate::Type(w) if txt(&w.bounded_ty) == s && is(w.bounds.to_token_stream())));
    of(&f.sig.generics) || f.imp.as_ref().map_or(false, |i| of(&i.2))
}
fn squeezed(s: &str) -> String { s.chars().filter(|c| !c.is_whitespace()).collect() }
/// `&mut impl Write` to `&mut Impl0`.
fn named_impls(s: &mut String, l: &[(String, String)]) {
    let mut from = 0;
    while let Some(i) = s[from..].find("impl ").map(|i| i + from) {
        let (mut d, mut e, mut prev) = (0i32, s.len(), ' ');
        for (k, c) in s[i..].char_indices() { match c { '<' | '(' | '[' => d += 1, '>' if prev == '-' => {} '>' | ')' | ']' => { d -= 1; if d < 0 { e = i + k; break; } } ',' if d == 0 => { e = i + k; break; } _ => {} } prev = c; }
        let whole = squeezed(&s[i..e]);
        // `<impl Write as std::io::Write>`
        let (e, whole) = match s[i..e].find(" as ") { Some(k) if !l.iter().any(|x| x.0 == whole) => (i + k, squeezed(&s[i..i + k])), _ => (e, whole) };
        match l.iter().find(|x| x.0 == whole) { Some((_, n)) => { s.replace_range(i..e, n); from = i + n.len(); } None => from = i + 5 }
    }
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
                    if n.generics.contains(&s) && any_open() { let _ = write!(out, " {}", ours(&s)); colons = 0; continue; }
                    if n.generics.contains(&s) && !path { out.push_str(" ::rustlive::rt::Dyn"); colons = 0; continue; }
                    if s == "rustlive" { out.push_str(" ::rustlive"); colons = 0; continue; }
                    let next = path.then(|| { let mut l = it.clone(); l.next(); l.next(); if let Some(TokenTree::Ident(i)) = l.next() { Some(i.to_string()) } else { None } }).flatten();
                    if let Some(a) = next.and_then(|x| n.alias.get(&(s.clone(), x))) { let _ = write!(out, " ::{s}::{a}"); it.next(); it.next(); it.next(); colons = 0; continue; }
                    // `nu_ansi_term::style::Style`, where `style` is private: by the way that the crate offers.
                    if path && !n.top.contains(&s) && n.alias.keys().any(|k| k.0 == s) {
                        let mut l = it.clone(); let mut segs = vec![]; while segs.len() < 4 { let (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(_)), Some(TokenTree::Ident(i))) = (l.next(), l.next(), l.next()) else { break }; if a.as_char() != ':' { break; } segs.push(i.to_string()); }
                        if let Some((k, a)) = (2..=segs.len()).rev().find_map(|k| Some((k, n.alias.get(&(s.clone(), segs[..k].join("::")))?))) { let _ = write!(out, " ::{s}::{a}"); for _ in 0..3 * k { it.next(); } colons = 0; continue; }
                        if segs.len() > 1 && n.alias.contains_key(&(s.clone(), format!("{}::*", segs[0]))) { let _ = write!(out, " ::{s}"); for _ in 0..3 { it.next(); } colons = 0; continue; }
                    }
                    if n.top.contains(&s) { out.push_str(" crate::"); } else if path && !matches!(s.as_str(), "crate" | "self" | "super") { out.push_str(" ::"); }
                }
                if out.ends_with(|c: char| c.is_alphanumeric() || c == '_') { out.push(' '); }
                if out.ends_with('\'') { out.push_str(if s.starts_with("for__") { &s } else if callee { "_" } else if s == "call__" { "call__" } else { "static" }); } else { out.push_str(&s); }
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
/// Where the `<` is that belongs to the `>` at the end. `fn(char) -> bool` has a `>` as well.
fn opens(s: &str) -> Option<usize> { let b = s.as_bytes(); let mut d = 0; for i in (0..b.len()).rev() { match b[i] { b'>' if i > 0 && matches!(b[i - 1], b'-' | b'=') => {} b'>' => d += 1, b'<' => { d -= 1; if d == 0 { return Some(i); } } _ => {} } } None }
fn last_generics(s: &str) -> usize { opens(s).map_or(0, |i| s.len() - i) }
fn last_seg(s: &str) -> &str { let e = if s.ends_with('>') { opens(s).unwrap_or(s.len()) } else { s.len() }; s[..e].trim_end_matches(':').rsplit("::").next().unwrap().trim() }

fn args(t: &Type) -> Vec<Type> {
    if let Type::Path(p) = t { if let syn::PathArguments::AngleBracketed(a) = &p.path.segments.last().unwrap().arguments { return a.args.iter().filter_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t.clone()) } else { None }).collect(); } }
    vec![]
}
fn txt(t: &impl ToTokens) -> String { t.to_token_stream().to_string() }
fn elided(t: &impl ToTokens) -> String {
    fn go(t: TokenStream) -> TokenStream { let mut out = TokenStream::new(); let mut it = t.into_iter(); while let Some(t) = it.next() { match t { TokenTree::Punct(p) if p.as_char() == '\'' => { it.next(); out.extend(quote::quote!('_)); } TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream())))]), t => out.extend([t]) } } out }
    go(whole(t.to_token_stream())).to_string()
}
/// `&T` becomes `&'static T`, everywhere in the type.
fn forever(t: &Type) -> String {
    struct F;
    impl syn::visit_mut::VisitMut for F {
        fn visit_type_reference_mut(&mut self, r: &mut syn::TypeReference) { if r.lifetime.is_none() { r.lifetime = Some(syn::parse_quote!('static)); } syn::visit_mut::visit_type_reference_mut(self, r); }
        // Not what a function gets, or gives for that: `Fn(&str)` is for any of them.
        fn visit_parenthesized_generic_arguments_mut(&mut self, _: &mut syn::ParenthesizedGenericArguments) {}
        fn visit_type_bare_fn_mut(&mut self, _: &mut syn::TypeBareFn) {}
    }
    let mut t = t.clone(); syn::visit_mut::VisitMut::visit_type_mut(&mut F, &mut t); fixed(&t)
}
/// A borrowed value kept past the call has no owner here, so say `'static` and
/// rely on the wrapper being used only while the original lives.
fn local_name(key: &str) -> String { format!("with_{:012x}", crate::ws::hash(&key) & 0xffff_ffff_ffff) }
fn fixed(t: &Type) -> String { fixed_text(t) }
thread_local!(static ALIKE: std::cell::RefCell<HashMap<String, TokenStream>> = Default::default());
/// A `V` of the app, where a `V` would be one of ours: all of its path.
fn whole(t: TokenStream) -> TokenStream { ALIKE.with(|a| { let a = a.borrow(); if a.is_empty() { t } else { crate::prog::renamed(t, &a) } }) }
fn fixed_text(t: &impl ToTokens) -> String {
    let t = &whole(t.to_token_stream());
    // `for<'s> Fn(&'s str) -> Cow<'s, str>` declares `'s` itself, and it stays: as `'for__s`.
    fn own(t: TokenStream, names: &[String]) -> TokenStream {
        let (mut names, mut out, mut it) = (names.to_vec(), vec![], t.into_iter().peekable());
        while let Some(t) = it.next() {
            let (binder, life) = (matches!(&t, TokenTree::Ident(i) if i == "for") && matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '<'), matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''));
            out.push(match t { TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), own(g.stream(), &names)); n.set_span(g.span()); TokenTree::Group(n) } t => t });
            if binder { let mut l = it.clone().skip(1); while let Some(TokenTree::Punct(p)) = l.next() { if p.as_char() == '\'' { if let Some(TokenTree::Ident(i)) = l.next() { names.push(i.to_string()); } } else if p.as_char() != ',' { break; } } }
            if life { if let Some(TokenTree::Ident(i)) = it.peek() { let n = i.to_string(); if names.contains(&n) { it.next(); out.push(TokenTree::Ident(proc_macro2::Ident::new(&format!("for__{n}"), proc_macro2::Span::call_site()))); } } }
        }
        out.into_iter().collect()
    }
    fn go(t: TokenStream) -> TokenStream { let mut out = vec![]; let mut it = t.into_iter(); while let Some(t) = it.next() { match t { TokenTree::Punct(p) if p.as_char() == '\'' => { match it.next() { Some(n) if n.to_string() == "call__" => out.extend(quote::quote!('_)), Some(n) if n.to_string().starts_with("for__") => { out.push(TokenTree::Punct(p)); out.push(n); } _ => out.extend(quote::quote!('static)) } } TokenTree::Group(g) => { let mut n = proc_macro2::Group::new(g.delimiter(), go(g.stream())); n.set_span(g.span()); out.push(TokenTree::Group(n)); } t => out.push(t) } } out.into_iter().collect() }
    go(each_call(own(t.to_token_stream(), &[]))).to_string()
}
/// What a function gets by reference is borrowed for as long as each call, whoever asks:
/// `Fn(&'static str)` is not `Fn(&str)`, and `Fn(&State<'static>)` not `Fn(&State)`.
fn each_call(t: TokenStream) -> TokenStream {
    fn free(t: TokenStream) -> TokenStream { let mut out = vec![]; let mut it = t.into_iter().peekable(); while let Some(t) = it.next() { let amp = matches!(&t, TokenTree::Punct(p) if p.as_char() == '&'); let life = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); out.push(t); let called = |i: &TokenTree| matches!(i, TokenTree::Ident(i) if i == "_" || i == "call__"); if life && matches!(it.peek(), Some(TokenTree::Ident(i)) if i == "_") { it.next(); out.extend(quote::quote!(call__)); } if amp && matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '\'') && it.clone().nth(1).as_ref().map_or(false, called) { it.next(); it.next(); } } out.into_iter().collect() }
    let (mut out, mut call) = (vec![], false);
    for t in t { let was = call; call = matches!(&t, TokenTree::Ident(i) if ["Fn", "FnMut", "FnOnce", "fn"].iter().any(|n| i == n)); out.push(match t { TokenTree::Group(g) => { let s = each_call(g.stream()); let mut n = proc_macro2::Group::new(g.delimiter(), if was && g.delimiter() == proc_macro2::Delimiter::Parenthesis { free(s) } else { s }); n.set_span(g.span()); TokenTree::Group(n) } t => t }); }
    out.into_iter().collect()
}
/// Is one of these names in it?
fn mentions(t: &impl ToTokens, names: &HashSet<String>) -> bool { !names.is_empty() && crate::prog::idents(t.to_token_stream()).iter().any(|i| names.contains(i)) }
/// `fn(&str) -> String`, comparable between places that write it differently.
fn fn_norm(t: &Type) -> String { let Type::BareFn(f) = t else { return String::new() }; let n = |t: &Type| if matches!(t, Type::Reference(_)) { format!("&{}", crate::prog::norm(t)) } else { crate::prog::norm(t) }; format!("fn({})->{}", f.inputs.iter().map(|a| n(&a.ty)).collect::<Vec<_>>().join(","), if let ReturnType::Type(_, t) = &f.output { n(t) } else { "()".into() }) }
fn formatter(t: &Type) -> bool { matches!(t, Type::Reference(r) if r.mutability.is_some() && ty_name(&r.elem) == "Formatter") }
/// The call, with a real `Formatter` for the argument that needs one.
fn with_formatter<'a>(ts: impl Iterator<Item = &'a Type>, run: String) -> String { match ts.enumerate().find(|t| formatter(t.1)) { Some((i, _)) => format!("rt::formatting(&a{i}, |f| {run})?"), None => run } }
/// `next` of a `&mut I` is that of the `I`.
fn direct_next(c: &Call) -> Option<Call> {
    fn inner(t: &str) -> Option<&str> { let t = t.strip_prefix('&')?; let t = if t.starts_with('\'') { t.split_once(' ')?.1 } else { t }; t.strip_prefix("mut ") }
    let of = inner(c.path.strip_prefix('<')?.strip_suffix(" as std::iter::Iterator>::next")?)?;
    let mut d = c.clone();
    d.path = format!("<{of} as std::iter::Iterator>::next"); d.params = vec![inner(c.params.first()?)?.to_string()];
    Some(d)
}
/// `T` in `impl Iterator<Item = T>` or `dyn DoubleEndedIterator<Item = T>`.
fn iter_item<'a>(l: impl IntoIterator<Item = &'a syn::TypeParamBound>) -> Option<Type> {
    l.into_iter().find_map(|b| { let syn::TypeParamBound::Trait(t) = b else { return None }; let s = t.path.segments.last()?; if !matches!(s.ident.to_string().as_str(), "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator" | "FusedIterator") { return None; } let syn::PathArguments::AngleBracketed(a) = &s.arguments else { return None }; a.args.iter().find_map(|a| if let syn::GenericArgument::AssocType(a) = a { (a.ident == "Item").then(|| a.ty.clone()) } else { None }) })
}
/// `Box Error Send Sync` for `Box<dyn std::error::Error + Send + Sync>`.
/// A short name for a generic function of ours with types.
/// `Table::new`, for a `Table<K = u8>`: rustc leaves out what it has by default. In `<Table>::new`, so can we.
fn by_default(callee: String) -> String {
    let e = if callee.ends_with('>') { callee[..callee.len() - last_generics(&callee)].trim_end_matches(':').len() } else { callee.len() };
    let Some(i) = callee[..e].rfind("::") else { return callee }; let t = callee[..i].trim();
    if t.starts_with('<') || t.ends_with('>') || !t.contains("::") || !t.rsplit("::").next().map_or(false, |n| n.trim().starts_with(|c: char| c.is_uppercase())) { return callee; }
    format!("<{t}>{}", &callee[i..])
}
/// `parse::<Alias>(text)`: nothing that it is given says which one it is, so it is only for the places where rustc said so.
/// `impl<F: for<'a> Fn(&'a str)>` and `fn call<'a>`: here they are in one list, where a name can only be used once.
fn apart(g: &syn::Generics) -> syn::Generics {
    use syn::visit_mut::{self, VisitMut};
    struct R(Vec<String>); impl VisitMut for R { fn visit_lifetime_mut(&mut self, l: &mut syn::Lifetime) { if self.0.contains(&l.ident.to_string()) { *l = syn::Lifetime::new(&format!("'{}__", l.ident), l.span()); } } }
    let names = |l: &syn::BoundLifetimes| l.lifetimes.iter().filter_map(|p| if let GenericParam::Lifetime(l) = p { Some(l.lifetime.ident.to_string()) } else { None }).collect::<Vec<_>>();
    struct A<'a>(&'a dyn Fn(&syn::BoundLifetimes) -> Vec<String>);
    impl VisitMut for A<'_> {
        fn visit_trait_bound_mut(&mut self, b: &mut syn::TraitBound) { visit_mut::visit_trait_bound_mut(self, b); if let Some(l) = &b.lifetimes { let mut r = R((self.0)(l)); visit_mut::visit_trait_bound_mut(&mut r, b); } }
        fn visit_predicate_type_mut(&mut self, b: &mut syn::PredicateType) { visit_mut::visit_predicate_type_mut(self, b); if let Some(l) = &b.lifetimes { let mut r = R((self.0)(l)); visit_mut::visit_predicate_type_mut(&mut r, b); } }
    }
    let mut g = g.clone(); A(&names).visit_generics_mut(&mut g); g
}
/// Not an operator, or what a loop or a `?` calls by itself.
fn ident_like(path: &str) -> bool { !path.contains(" as std::ops::") && !matches!(last_seg(path), "into_iter" | "next" | "from_residual" | "branch" | "eq" | "ne" | "partial_cmp" | "lt" | "le" | "gt" | "ge" | "from") }
fn only_there(code: &str) -> String { code.replacen(", full: \"\",", ", full: \"!\",", 1) }
/// Rust 1.101 says for a whole function what it has said for the wrappers in it already. That is no reason to throw away all of them.
fn sums_up(m: &serde_json::Value) -> bool { m["message"].as_str().map_or(false, |m| m.starts_with("one or more lifetime errors were found")) }
/// Rustc says that something does not live as long as it should. The same with other lifetimes may do.
fn about_lifetimes(m: &serde_json::Value) -> bool {
    matches!(m["code"]["code"].as_str(), Some("E0107" | "E0309" | "E0310" | "E0478" | "E0491" | "E0505" | "E0515" | "E0521" | "E0597" | "E0621" | "E0716")) || m["message"].as_str().map_or(false, |m| m.contains("lifetime") || m.contains("long enough"))
}
/// `Map<u8, T>` with a `type Map<K, V> = HashMap<K, V, Fast>`. `from`: what the names in there are for somebody else.
/// The `V` of the alias is none of them, even if there is a `struct V`.
fn stands_for(a: &syn::ItemType, given: &[Type], from: impl Fn(&Type) -> Type) -> Type {
    let names: Vec<_> = a.generics.type_params().collect(); let hidden = |k: usize| quote::format_ident!("Param{k}__");
    let t = from(&subst(&a.ty, &names.iter().enumerate().map(|(k, g)| (g.ident.to_string(), hidden(k).to_token_stream())).collect()));
    subst(&t, &names.iter().enumerate().map(|(k, g)| (hidden(k).to_string(), given.get(k).map(|t| t.to_token_stream()).or(g.default.as_ref().map(|t| from(t).to_token_stream())).unwrap_or_else(|| g.ident.to_token_stream()))).collect())
}
fn version(id: &str) -> String { format!("{:x}", crate::ws::hash(&id)) }
/// Is there more in it than numbers, texts and what `std` puts around them?
fn moves(t: &Type) -> bool { crate::prog::idents(t.to_token_stream()).iter().any(|i| !matches!(i.as_str(), "std" | "core" | "alloc" | "string" | "vec" | "option" | "result" | "collections" | "hash_map" | "btree_map" | "String" | "str" | "Vec" | "VecDeque" | "Option" | "Result" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "bool" | "char" | "f32" | "f64" | "static") && !crate::value::int(i)) }
fn box_key(t: &Type) -> String {
    let mut s = ty_name(t);
    if let Some(Type::TraitObject(o)) = args(t).first() { for b in &o.bounds { if let syn::TypeParamBound::Trait(t) = b { s.push(' '); s += &t.path.segments.last().unwrap().ident.to_string(); } } }
    s
}
/// A function whose result is an iterator that only rustc has a name for: what it goes over.
fn goes_over(ret: &Type) -> Option<Type> { if let Type::ImplTrait(i) = ret { iter_item(&i.bounds).filter(|x| !matches!(x, Type::Reference(r) if r.mutability.is_some())) } else { None } }
/// `Trait` in `dyn Trait + Send`.
fn dyn_name(t: &Type) -> String { match t { Type::Paren(p) => dyn_name(&p.elem), Type::Group(p) => dyn_name(&p.elem), Type::TraitObject(o) => o.bounds.iter().find_map(|b| if let syn::TypeParamBound::Trait(t) = b { Some(t.path.segments.last().unwrap().ident.to_string()) } else { None }).unwrap_or_default(), _ => String::new() } }
fn dynamic(t: &Type) -> bool { match t { Type::Paren(p) => dynamic(&p.elem), Type::Group(p) => dynamic(&p.elem), t => matches!(t, Type::TraitObject(_)) } }
/// What to do with the arguments of a call, what to call it with, and how to tell that they are the right ones.
fn args_of(l: &[Type], how: For) -> Option<(String, String, String)> { l.iter().enumerate().map(|(i, t)| { let (p, e) = arg(t, i + 1, how)?; Some((p, e, fit(t)?)) }).collect::<Option<Vec<_>>>().map(|l| (l.iter().map(|x| x.0.clone()).collect::<String>(), l.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", "), l.iter().map(|x| format!(", {}", x.2)).collect::<String>())) }
/// Calls whatever is in a `Box<dyn Fn(A) -> B>`, or in another place for a `dyn Fn(A) -> B`.
fn boxed_calls(t: &Type, shared: &[&str]) -> Vec<Line> {
    let mut out = vec![]; let id = &fixed(t);
    let Some((tr, inputs, ret, bare)) = dyn_fn(t) else { return out };
    let r = txt(&ret); if r.contains('&') && !matches!(r.as_str(), "& str" | "& 'static str") { return out; }
    // `for<'s> Fn(&'s str) -> Cow<'s, str>`: what comes out borrows from what went in.
    let tie = id.contains("'for__") && fixed_text(&t.to_token_stream()).rsplit("->").next().map_or(false, |r| r.contains("'for__"));
    let Some((pre, e, fit)) = args_of(&inputs, if tie { For::Result } else { For::Call }) else { return out };
    let d = fixed(t); let run = out_v(&ret, if tie { "r".into() } else { format!("a0({e})") }.as_str()); let run = if tie { format!("{{ let r = a0({e}); let _l = c.lend(); {run} }}") } else { run };
    // `Rc<dyn Fn()>` cannot be called itself, but what is in it can.
    let holds: Vec<String> = if bare { let d = if d.contains('+') { format!("({d})") } else { d }; let mut l = vec![format!("&'static {d}"), format!("&'static mut {d}")]; for (n, p) in [("Rc", "::std::rc::Rc"), ("Arc", "::std::sync::Arc")] { if shared.contains(&n) { l.push(format!("{p}<{d}>")); } } l } else { vec![d] };
    for (i, x) in holds.iter().enumerate() {
        let f = match tr.as_str() { "Fn" => format!("let v0 = ::rustlive::or_no!(c.next()); let p0 = ::rustlive::or_no!(<{x} as rt::Of>::ptr_to(&v0)); let a0 = unsafe {{ &**p0 }}; "), "FnMut" if x.starts_with("::std::rc") || x.starts_with("::std::sync") || x.starts_with("&'static dyn") || x.starts_with("&'static (") => continue, "FnMut" => format!("let v0 = ::rustlive::or_no!(c.next()); let p0 = ::rustlive::or_no!(<{x} as rt::Of>::ptr_to(&v0)); let a0 = unsafe {{ &mut **p0 }}; "), _ if bare => continue, _ => format!("let a0 = ::rustlive::or_no!(<{x} as rt::Of>::take(::rustlive::or_no!(c.next()))); ") };
        out.push(Line { id: if i == 0 || !bare && i == 0 || tr == "FnMut" { format!("call {id}") } else { format!("call {id} {i}") }, code: format!("r.method(Shim {{ name: \"call!\", args: {x:?}, ret: \"\", full: \"\", n: {}, loose: false, fits: &[rt::Fit::There(<{x} as ::rustlive::any::Shape>::TABLE){fit}], call: |a| {{ {}{f}{pre}Some({}) }} }});", inputs.len() + 1, begin(tie), run), alt: None });
    }
    out
}
/// `a :: B < C >` as rustc writes it.
fn tight(s: &str) -> String { s.replace(" :: ", "::").replace(":: ", "::").replace(" < ", "<").replace(" >", ">").replace("& ", "&").replace(" ,", ",").replace("( ", "(").replace(" )", ")").replace("[ ", "[").replace(" ]", "]") }
fn no_spaces(s: &str) -> String { s.replace(' ', "") }
/// Makes a `BinaryHeap<T>` or a `Map<String, Value>` out of what an iterator gives: a `T`, or a pair.
fn collector(t: &Type) -> Option<Line> {
    let (x, a) = (fixed(t), args(t).iter().map(fixed).collect::<Vec<_>>());
    let name = crate::prog::norm(t);
    let line = |item: String| Line { id: format!("collect {x} of {item}"), code: format!("r.stat(Shim {{ name: {:?}, args: \"\", ret: \"\", full: \"\", n: 1, loose: false, fits: &[rt::Fit::All], call: |a| Some(::rustlive::own!(::rustlive::or_no!(::rustlive::any::goes_over::<{item}>(::rustlive::or_no!(rt::Args::new(a).next()))).collect::<{x}>())) }});", format!("collect::{name}")), alt: None };
    let one = line(a.first()?.clone());
    Some(match a.get(1) { Some(b) => { let mut l = line(format!("({}, {b})", a[0])); l.alt = Some(Box::new(one)); l } None => one })
}
/// `Box<dyn Fn(A) -> B>`, or just the `dyn Fn(A) -> B`: which of the three, `A` and `B`, and if it is without a box.
fn dyn_fn(t: &Type) -> Option<(String, Vec<Type>, Type, bool)> {
    let (d, bare) = match t { Type::Paren(p) => return dyn_fn(&p.elem), Type::TraitObject(d) => (d.clone(), true), _ if ty_name(t) == "Box" => (match args(t).into_iter().next()? { Type::TraitObject(d) => d, Type::Paren(p) => match *p.elem { Type::TraitObject(d) => d, _ => return None }, _ => return None }, false), _ => return None };
    d.bounds.iter().find_map(|b| { let syn::TypeParamBound::Trait(b) = b else { return None }; let s = b.path.segments.last()?; let n = s.ident.to_string(); let syn::PathArguments::Parenthesized(p) = &s.arguments else { return None }; if !matches!(n.as_str(), "Fn" | "FnMut" | "FnOnce") { return None; } Some((n, p.inputs.iter().cloned().collect(), if let ReturnType::Type(_, t) = &p.output { (**t).clone() } else { syn::parse_quote!(()) }, bare)) })
}
/// What this points to.
fn pointed(t: Type) -> Type { match t { Type::Reference(r) => pointed(*r.elem), Type::Paren(p) => pointed(*p.elem), Type::Group(p) => pointed(*p.elem), t => t } }
/// `&mut Box<T>` is a `&mut T`: a number in a box can be changed as well.
fn unboxed(t: &Type, e: String) -> (Type, String) { let (mut t, mut e) = (t.clone(), e); while boxed(&t) { t = args(&t)[0].clone(); e = format!("(&mut **{e})"); } (t, e) }
fn boxed(t: &Type) -> bool { ty_name(t) == "Box" && !args(t).first().map_or(true, |a| matches!(a, Type::TraitObject(_) | Type::Slice(_)) || txt(a) == "str") }

// Names that other crates have for a `Result`, a list or the like: `nom::IResult`.
thread_local!(static MASKS: std::cell::RefCell<HashSet<String>> = Default::default());
thread_local!(static OPEN: std::cell::RefCell<HashSet<String>> = Default::default());
/// Type parameters that have a name where the code will stand, while this is alive.
struct Open;
impl Open { fn new(l: HashSet<String>) -> Open { OPEN.with(|o| *o.borrow_mut() = l); Open } }
impl Drop for Open { fn drop(&mut self) { OPEN.with(|o| o.borrow_mut().clear()); LARGE.with(|o| o.borrow_mut().clear()); } }
thread_local!(static LARGE: std::cell::RefCell<HashSet<String>> = Default::default());
/// A pointer to a `T: ?Sized`. The pointer has a size, so that is what we take.
fn large(t: &Type) -> bool { matches!(t, Type::Reference(r) if matches!(&*r.elem, Type::Path(p) if p.path.segments.len() > 1 && p.path.segments.last().map_or(false, |s| s.arguments.is_empty() && (s.ident == "Output" || s.ident == "Target")) && open(&r.elem))) || matches!(t, Type::Reference(r) if LARGE.with(|o| { let o = o.borrow(); !o.is_empty() && matches!(&*r.elem, Type::Path(p) if p.path.get_ident().map_or(false, |i| o.contains(&i.to_string()))) })) }
/// Then only the compiled code will know what this type is, and finds out by itself: `any.rs`.
fn open(t: &impl ToTokens) -> bool { OPEN.with(|o| { let o = o.borrow(); mentions(t, &o) || o.iter().any(|n| n.starts_with('\'')) && { let s = t.to_token_stream().to_string(); s.split('\'').skip(1).any(|w| o.contains(&format!("'{}", w.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap()))) } }) }
/// A map with a hasher of its own. Its shape is that of all maps, and rustc knows the rest.
/// Or a pointer to a list or a text of its own.
fn hashed(t: &Type) -> bool { if MASKS.with(|m| !m.borrow().is_empty() && m.borrow().contains(&ty_name(t))) { return true; } let a = args(t); matches!((ty_name(t).as_str(), a.as_slice()), ("Box" | "Rc" | "Arc", [Type::Slice(_)])) || matches!((ty_name(t).as_str(), a.as_slice()), ("Box" | "Rc" | "Arc", [x]) if txt(x) == "str") || matches!((ty_name(t).as_str(), args(t).len()), ("HashMap", 3) | ("HashSet", 2)) }
fn any_open() -> bool { OPEN.with(|o| !o.borrow().is_empty()) }
/// What `T` is called there. A `V` of theirs is not our `V`.
fn ours(i: &str) -> String { format!("{i}__") }
/// Numbers, text and the like: the same type everywhere, nothing to find out.
fn prim(t: &Type) -> bool { matches!(t, Type::Path(p) if p.qself.is_none() && p.path.segments.len() == 1) && (crate::value::int(&ty_name(t)) || matches!(ty_name(t).as_str(), "String" | "bool" | "char" | "f64" | "f32")) }
/// Loops, because every closure and every iterator adaptor is a type of its own, with
/// machine code of its own.
fn list_v(e: &str, x: &str) -> String { format!("{{ let mut l__ = rt::vals(); for x in {e} {{ l__.push({x}); }} arr(l__) }}") }
fn map_v(of: &Type, p: &str, e: &str, k: &str, v: &str, set: bool) -> String { let f = if ty_name(of).starts_with('B') { "tree_v" } else { "map_v" }; format!("{{ let mut m__ = rt::pairs_v(); for {p} in {e} {{ m__.push(({k}, {v})); }} rt::{f}(m__, {set}) }}") }
/// A function where a closure would do. A closure needs a second function to be called by.
/// But a function cannot use the type parameters around it, and a closure can.
fn native(body: &str) -> String { if any_open() { return format!("|a: Vec<V>| -> Option<V> {{ {body} }}"); } format!("{{ fn f__(a: Vec<V>) -> Option<V> {{ {body} }} f__ }}") }
fn value_of(e: &str) -> String { if any_open() { return format!("|| -> V {{ {e} }}"); } format!("{{ fn f() -> V {{ {e} }} f }}") }
/// Expression of type `V` from `e: t`.
fn to_v(t: &Type, e: &str) -> String {
    if open(t) || hashed(t) { return format!("::rustlive::any::Shape::to_v({e})"); }
    let a = args(t);
    match t {
        Type::Paren(p) => return to_v(&p.elem, e), Type::Group(p) => return to_v(&p.elem, e),
        Type::Reference(r) if matches!(&*r.elem, Type::Slice(_)) && r.mutability.is_none() => return format!("Ext::own({e}, {})", shape_vt(t)),
        Type::Reference(r) if r.mutability.is_some() && boxed(&r.elem) => { let (t, e) = unboxed(&r.elem, format!("(&mut *{e})")); return to_v(&syn::parse_quote!(&'static mut #t), &e); }
        // A part of a list that is still there.
        Type::Reference(r) if r.mutability.is_some() && matches!(&*r.elem, Type::Slice(_)) => return format!("::rustlive::any::Shape::to_v({e})"),
        Type::Reference(r) if r.mutability.is_some() && !shape(&r.elem) => return format!("::rustlive::lent!({e}, false)"),
        Type::Reference(r) if matches!(ty_name(&r.elem).as_str(), "str" | "Path" | "OsStr") => return ref_v(&r.elem, e),
        Type::Reference(r) if r.mutability.is_none() && dynamic(&r.elem) => return format!("::rustlive::own!({e})"),
        Type::Reference(r) => return format!("{{ let x = {e}; {} }}", see(&r.elem, "(&*x)", if r.mutability.is_some() { "false" } else { "true" })),
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ {e}; V::Unit }}"),
        Type::Tuple(p) => return format!("{{ let t = {e}; tuple(vec![{}]) }}", p.elems.iter().enumerate().map(|(i, t)| to_v(t, &format!("t.{i}"))).collect::<Vec<_>>().join(", ")),
        Type::Never(_) => return e.into(),
        Type::Array(s) => return format!("rt::array({})", list_v(&e, &to_v(&s.elem, "x"))),
        Type::ImplTrait(_) => return format!("::rustlive::any::Shape::to_v({e})"),
        _ => {}
    }
    match (ty_name(t).as_str(), a.as_slice()) {
        ("Option", [x]) => format!("match {e} {{ Some(x) => some({}), None => none() }}", to_v(x, "x")),
        ("Result", [x, y]) => format!("match {e} {{ Ok(x) => ok({}), Err(x) => err({}) }}", to_v(x, "x"), to_v(y, "x")),
        ("Vec" | "VecDeque", [x]) => list_v(&e, &to_v(x, "x")),
        ("HashMap" | "BTreeMap", [k, v]) => map_v(t, "(k, x)", &e, &to_v(k, "k"), &to_v(v, "x"), false),
        ("HashSet" | "BTreeSet", [k]) => map_v(t, "k", &e, &to_v(k, "k"), "V::Unit", true),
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
    if open(t) || hashed(t) { return format!("::rustlive::any::copy({e})"); }
    let a = args(t);
    match t {
        Type::Paren(p) => return ref_v(&p.elem, e), Type::Group(p) => return ref_v(&p.elem, e),
        Type::Reference(r) => return ref_v(&r.elem, &format!("(*{e})")),
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ {e}; V::Unit }}"),
        Type::Tuple(p) => return format!("{{ let t = {e}; tuple(vec![{}]) }}", p.elems.iter().enumerate().map(|(i, t)| ref_v(t, &format!("(&t.{i})"))).collect::<Vec<_>>().join(", ")),
        Type::Slice(s) => return list_v(&format!("{e}.iter()"), &ref_v(&s.elem, "x")),
        Type::Array(s) => return list_v(&format!("{e}.iter()"), &ref_v(&s.elem, "x")),
        _ => {}
    }
    match (ty_name(t).as_str(), a.as_slice()) {
        ("str", _) => format!("sstr({e})"),
        ("Path", _) => format!("::rustlive::own!({e}.to_path_buf())"),
        ("OsStr", _) => format!("::rustlive::own!({e}.to_os_string())"),
        ("Option", [x]) => format!("match {e} {{ Some(x) => some({}), None => none() }}", ref_v(x, "x")),
        ("Result", [x, y]) => format!("match {e} {{ Ok(x) => ok({}), Err(x) => err({}) }}", ref_v(x, "x"), ref_v(y, "x")),
        ("Vec" | "VecDeque", [x]) => list_v(&format!("{e}.iter()"), &ref_v(x, "x")),
        ("HashMap" | "BTreeMap", [k, v]) => map_v(t, "(k, x)", &format!("{e}.iter()"), &ref_v(k, "k"), &ref_v(v, "x"), false),
        ("HashSet" | "BTreeSet", [k]) => map_v(t, "k", &format!("{e}.iter()"), &ref_v(k, "k"), "V::Unit", true),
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
    if open(t) || hashed(t) { return format!("::rustlive::any::Shape::see({e}, {sh})"); }
    match t {
        Type::Paren(p) => return see(&p.elem, e, sh), Type::Group(p) => return see(&p.elem, e, sh),
        Type::Reference(r) if txt(&r.elem) == "str" => return format!("text(&**{e})"),
        Type::Reference(r) if matches!(ty_name(&r.elem).as_str(), "Path" | "OsStr") => return ref_v(&r.elem, &format!("(*{e})")),
        Type::Reference(r) if matches!(&*r.elem, Type::Slice(_)) && r.mutability.is_some() => return format!("::rustlive::any::Shape::see({e}, {sh})"),
        Type::Reference(r) if dynamic(&r.elem) || matches!(&*r.elem, Type::ImplTrait(_)) => return format!("::rustlive::lend!({e}, {sh})"),
        Type::Reference(r) if !matches!(&*r.elem, Type::Slice(_)) => return if r.mutability.is_some() { format!("::rustlive::value::far({})", see(&r.elem, &format!("(&**{e})"), sh)) } else { see(&r.elem, &format!("(&**{e})"), "true") },
        Type::Tuple(p) if p.elems.is_empty() => return format!("{{ let _ = {e}; V::Unit }}"),
        _ => {}
    }
    if shape(t) { return format!("Ext::lend({e} as *const _ as *const (), {}, {})", shape_vt(t), if matches!(t, Type::Reference(_)) { "true" } else { sh }); }
    if boxed(t) { return see(&args(t)[0], &format!("(&**{e})"), sh); }
    if ty_name(t) == "String" && prim(t) { return format!("::rustlive::lend!({e}, {sh})"); }
    if prim(t) { return format!("rt::Conv::ref_v({e})"); }
    if matches!((ty_name(t).as_str(), args(t).as_slice()), ("Range" | "RangeInclusive", [x]) if prim(x)) { return ref_v(t, e); }
    format!("::rustlive::lend!({e}, {sh})")
}
/// How to look into one of the types above.
fn shape_vt(t: &Type) -> String { format!("::rustlive::shape!({}; )", fixed(t)) }
/// The type, as it is called where the code will stand.
fn name(t: &Type) -> String { if open(t) { txt(t) } else { fixed(t) } }
/// Its table: what `any.rs` knows about it.
fn table(t: &Type) -> String { format!("<{} as ::rustlive::any::Shape>::TABLE", name(t)) }
/// Can compiled code get one of these from us? What is said here about each type is done in `any.rs`.
fn giveable(t: &Type) -> bool {
    if hashed(t) && !open(t) { return true; }
    if open(t) { return !txt(t).contains("dyn "); }
    let a = args(t);
    match t {
        Type::Paren(p) => return giveable(&p.elem), Type::Group(p) => return giveable(&p.elem),
        Type::Reference(r) => return if r.mutability.is_none() && matches!(ty_name(&r.elem).as_str(), "str" | "Path" | "OsStr") || dynamic(&r.elem) { true } else { match &*r.elem { Type::Slice(s) => r.mutability.is_none() && giveable(&s.elem), e => matches!(e, Type::Path(_) | Type::Tuple(_) | Type::Array(_)) && !boxed(e) && !matches!(ty_name(e).as_str(), "str" | "Path" | "OsStr" | "CStr") && (!shape(e) || giveable(e)) } },
        Type::Array(s) => return giveable(&s.elem), Type::Tuple(p) => return p.elems.iter().all(giveable), Type::BareFn(_) => return true,
        Type::Never(_) | Type::ImplTrait(_) | Type::TraitObject(_) | Type::Slice(_) => return false,
        _ => {}
    }
    match (ty_name(t).as_str(), a.as_slice()) {
        ("Box", [Type::TraitObject(o)]) if iter_item(&o.bounds).is_some() => iter_item(&o.bounds).map_or(false, |x| !matches!(&x, Type::Reference(r) if r.mutability.is_some()) && giveable(&x)),
        ("Cow", [Type::Slice(s)]) => giveable(&s.elem),
        ("Cow", [x]) if matches!(x, Type::TraitObject(_)) || matches!(ty_name(x).as_str(), "str" | "Path" | "OsStr" | "CStr") => true,
        ("Option" | "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "Cow" | "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeToInclusive", [x]) => giveable(x),
        ("Result" | "HashMap" | "BTreeMap", [x, y]) => giveable(x) && giveable(y),
        ("Box", [x]) if boxed(t) => giveable(x),
        _ => true,
    }
}
/// Expression of type `Option<t>` from `v: V`.
fn from_v(t: &Type, v: &str) -> Option<String> { giveable(t).then(|| format!("<{} as ::rustlive::any::Shape>::from_v({v})", name(t))) }
/// Can we tell whether a value is one of these?
fn told(t: &Type) -> bool {
    match t {
        Type::Paren(p) => told(&p.elem), Type::Group(p) => told(&p.elem), t if formatter(t) => true,
        Type::Reference(r) if r.mutability.is_none() && dynamic(&r.elem) => true, Type::Reference(r) => told(&r.elem),
        Type::Never(_) | Type::ImplTrait(_) | Type::TraitObject(_) => false,
        Type::Tuple(p) => p.elems.iter().all(told), Type::Slice(s) => told(&s.elem), Type::Array(s) => told(&s.elem),
        t => match (ty_name(t).as_str(), args(t).as_slice()) { ("Option" | "Vec" | "VecDeque" | "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeToInclusive", [x]) => told(x), ("Result", [x, y]) => told(x) && told(y), ("Box", [x]) if boxed(t) => told(x), _ => true },
    }
}
/// What tells that, and if something that points to one will do.
fn fit_of(t: &Type, by_ref: bool) -> (String, bool) {
    match t {
        Type::Paren(p) => fit_of(&p.elem, by_ref), Type::Group(p) => fit_of(&p.elem, by_ref),
        Type::Reference(r) if dynamic(&r.elem) => (table(&syn::parse_str(&forever(t)).unwrap_or(t.clone())), false),
        Type::Reference(r) if matches!(&*r.elem, Type::Slice(_)) || matches!(ty_name(&r.elem).as_str(), "str" | "Path" | "OsStr") => { let e = &r.elem; (table(&if open(e) { syn::parse_quote!(&#e) } else { syn::parse_quote!(&'static #e) }), true) }
        Type::Reference(r) => fit_of(&r.elem, true),
        t => (table(t), by_ref),
    }
}
/// Does `v: &V` look like a `t`?
fn fits(t: &Type, v: &str, by_ref: bool) -> Option<String> { told(t).then(|| { let (t, by_ref) = fit_of(t, by_ref); format!("rt::fits_at({v}, {by_ref}, {t})") }) }
/// The same for an argument, as data.
fn fit(t: &Type) -> Option<String> {
    if large(t) { let Type::Reference(r) = t else { return None }; return Some(format!("rt::Fit::By(<{} as ::rustlive::any::Behind>::{})", txt(&r.elem), if r.mutability.is_some() { "fits_mut" } else { "fits" })); }
    if let Type::Reference(r) = t { if r.mutability.is_some() && dynamic(&r.elem) && !formatter(t) { return Some(format!("rt::Fit::By(rt::Args::is_dynamic::<{}>)", fixed(&r.elem))); } }
    if formatter(t) { return Some("rt::Fit::Fmt".into()); } if !told(t) { return None; }
    let (f, by_ref) = fit_of(t, false);
    Some(if matches!(t, Type::Reference(r) if r.mutability.is_some() && ty_name(&r.elem) == "Vec" && matches!(&*r.elem, Type::Path(_))) { format!("rt::Fit::Grows({f})") } else { format!("rt::Fit::Is({f}, {by_ref})") })
}
/// Does rustc have to be told how long what is in there lives? A text is copied, and whoever has a list
/// or a number of ours needs no lifetime.
fn lives(t: &Type) -> bool {
    if open(t) || hashed(t) || prim(t) { return false; }
    match t {
        Type::Paren(p) => lives(&p.elem), Type::Group(p) => lives(&p.elem), Type::Tuple(p) => p.elems.iter().any(lives), Type::Array(s) => lives(&s.elem), Type::Never(_) | Type::ImplTrait(_) => false,
        Type::Reference(r) => match &*r.elem { Type::Slice(_) => false, e if matches!(ty_name(e).as_str(), "str" | "Path" | "OsStr") => false, e if dynamic(e) => true, e if shape(e) => false, e => lives(e) || r.mutability.is_some() },
        t if boxed(t) => lives(&args(t)[0]),
        t if shape(t) || matches!(ty_name(t).as_str(), "Range" | "RangeInclusive") => args(t).iter().any(lives),
        _ => true,
    }
}
/// `V` from what a call gave: `e: t`.
fn out_v(t: &Type, e: &str) -> String {
    match t { Type::Never(_) => e.into(), Type::Tuple(p) if p.elems.is_empty() => format!("{{ {e}; V::Unit }}"), 
        // What the reference points to has to live for as long as it likes, but not the reference.
        Type::Reference(r) if lives(t) && !txt(&r.elem).contains('&') => format!("::rustlive::give!({e}, *)"),
        // Where `T` has a name, nobody can say so of a reference in a list.
        t if lives(t) && any_open() && txt(t).contains('&') => to_v(t, e),
        t if lives(t) => format!("::rustlive::give!({e})"), _ => format!("::rustlive::any::Shape::to_v({e})") }
}
/// How long an argument that is a reference has to stay valid.
#[derive(Clone, Copy, PartialEq)]
enum For { Call, Result, Ever }
/// Gets argument `i` out of `c: rt::Args`, and the expression to pass.
fn arg(t: &Type, i: usize, long: For) -> Option<(String, String)> {
    let own = |t: &Type| giveable(t).then(|| (format!("let a{i} = ::rustlive::or_no!(c.get::<{}>()); ", name(t)), format!("a{i}")));
    if large(t) { let Type::Reference(r) = t else { return None }; let (x, m) = (txt(&r.elem), r.mutability.is_some()); return Some((format!("let a{i} = ::rustlive::or_no!(::rustlive::any::Behind::at(&mut c, {})); ", if m { MUT | VAGUE } else { VAGUE } | if long == For::Call { 0 } else { TIED }), format!("unsafe {{ &{}*(a{i} as *mut {x}) }}", if m { "mut " } else { "" }))); }
    let Type::Reference(r) = t else { return own(t) };
    let e = &*r.elem;
    let mu = r.mutability.is_some();
    // `&&Path`, which is what `a == b` hands over.
    if let (Type::Reference(x), false) = (e, mu) { if x.mutability.is_none() && matches!(ty_name(e).as_str(), "Path" | "OsStr") { let (s, x) = arg(e, i, long)?; return Some((s, if long == For::Call { format!("&{x}") } else { format!("&*Box::leak(Box::new({x}))") })); } }
    let m = if mu { "mut " } else { "" };
    let how = |more: u32| (if mu { MUT } else { 0 }) | match long { For::Call => 0, For::Result => TIED, For::Ever => EVER } | more;
    let get = |f: String| format!("let mut a{i} = ::rustlive::or_no!(c.{f}); ");
    if txt(e) == "str" { return Some((format!("let a{i} = ::rustlive::or_no!(c.text({})); ", how(0)), if long == For::Call { format!("rt::near(&z, a{i})") } else { format!("a{i}") })); }
    if formatter(t) { return Some((format!("let a{i} = ::rustlive::or_no!(c.next()); "), "f".into())); }
    if let (true, false, Type::Slice(_)) = (open(t), mu, e) { return own(t); }
    // Also from behind a `&`: what is in there is not copied but moved into the argument, and comes back.
    let moved = |t: &Type| if moves(t) || open(t) { MOVES } else { 0 };
    if let Type::Slice(s) = e { if !giveable(&s.elem) { return None; } return Some((get(format!("list::<{}>({})", name(&s.elem), how(moved(&s.elem)))), if long == For::Call { format!("&{m}*a{i}") } else { format!("a{i}.long{}()", if mu { "_mut" } else { "" }) })); }
    let (f, deref) = if open(t) && !dynamic(e) || hashed(e) { (format!("at::<{}>({})", name(e), how(VAGUE)), false) }
        else if dynamic(e) && !mu { return if long == For::Call { own(t) } else { giveable(t).then(|| (format!("let a{i} = ::rustlive::or_no!(c.kept::<{}>()); ", name(t)), format!("a{i}"))) } }
        else if !mu && matches!(ty_name(e).as_str(), "Path" | "OsStr") { (format!("path::<{}>({})", if ty_name(e) == "Path" { "::std::path::PathBuf" } else { "::std::ffi::OsString" }, how(0)), true) }
        else if let Type::BareFn(_) = e { (format!("at::<{}>({})", name(e), how(MADE)), false) }
        else if shape(e) || boxed(e) || matches!(ty_name(e).as_str(), "Range" | "RangeInclusive") || ty_name(e) == "Cow" && args(e).first().map_or(false, |x| matches!(ty_name(x).as_str(), "str" | "Path" | "OsStr")) { if !giveable(e) { return None; } (format!("at::<{}>({})", name(e), how(MADE | moved(e))), false) }
        else if let Type::Reference(_) = e { (format!("at::<{}>({})", name(e), how(VAGUE)), false) }
        else if dynamic(e) { (format!("dynamic::<{}>()", fixed(e)), false) }
        else if let Type::ImplTrait(_) = e { return None }
        else { (format!("at::<{}>({})", name(e), how(0)), false) };
    Some((get(f), match long { For::Call => format!("&{m}*{}a{i}", if deref { "*" } else { "" }), _ => format!("{}a{i}.long{}(){}", if deref { "::core::ops::Deref::deref(" } else { "" }, if mu { "_mut" } else { "" }, if deref { ")" } else { "" }) }))
}
use crate::of::{EVER, MADE, MOVES, MUT, VAGUE, TIED};
/// What gets the arguments. If the result may point into them, they are kept with it.
fn begin(tie: bool) -> &'static str { if tie { "let z = (); let mut c = rt::Args::tied(a); " } else { "let z = (); let mut c = rt::Args::new(a); " } }
/// Like `out_v`, for a result that may point into the arguments.
fn tied(t: &Type, e: &str, tie: bool) -> String { if tie { format!("{{ let r = {e}; let _l = c.lend(); {} }}", out_v(t, "r")) } else { out_v(t, e) } }
fn ret_borrows(t: &Type) -> bool { txt(t).contains(['&', '\'']) }
/// `Output` of a future type.
fn output(ret: &str) -> Option<String> { let i = ret.find("Future<Output = ")?; if !(ret.starts_with("impl ") || ret.starts_with("std::pin::Pin<std::boxed::Box<dyn ")) { return None; } let e = close(ret, i + 6)?; Some(ret[i + 16..e - 1].into()) }
fn items(ret: &str) -> Option<String> { let i = ret.find("Iterator<Item = ")?; if !ret.starts_with("impl ") { return None; } let e = close(ret, i + 8)?; Some(ret[i + 16..e - 1].into()) }

/// `std::collections::hash_map::Values<'_, T, u8>` is like one over a list.
fn of_ours(p: &str) -> String {
    let mut out = String::new(); let mut rest = p;
    while let Some(i) = rest.find("std::collections::") { let e = rest[i..].find('<').map_or(rest.len(), |e| i + e); out.push_str(&rest[..i]); out.push_str(if crate::sure::of_a_map(&rest[i..e]) { "std::slice::Iter" } else { &rest[i..e] }); rest = &rest[e..]; }
    out + rest
}
/// An iterator that the interpreter makes itself: `std::str::SplitWhitespace`, or `std::iter::Rev` of one.
fn we_make(p: &str) -> bool {
    let Some(i) = p.find('<').or(Some(p.len())) else { return false };
    let mut name = String::new(); for c in p[..i].rsplit("::").next().unwrap_or("").chars() { if c.is_uppercase() && !name.is_empty() { name.push('_'); } name.extend(c.to_lowercase()); }
    if p.starts_with("std::slice::Iter") || p.starts_with("std::vec::IntoIter") || p.starts_with("std::array::IntoIter") || p.starts_with("std::ops::Range") { return true; }
    if p.starts_with("std::str::") { return crate::lower::has_method("string", &name); }
    if p.starts_with("std::slice::") { return crate::lower::has_method("array", &name); }
    if !p.starts_with("std::iter::") { return false; }
    if crate::lower::has_static("iter", &name) { return true; }
    // As good as what it is made of.
    let of = if i < p.len() { split(&p[i + 1..p.len() - 1], ',') } else { vec![] };
    crate::lower::has_method("iter_method", &name.replace("cloned", "copied")) && of.iter().filter(|a| a.contains("::") && !a.starts_with(['&', '{', '(']) && (a.contains("iter") || a.contains("Iter") || a.starts_with("std::str::") || a.starts_with("std::ops::"))).all(|a| we_make(a))
        // `Enumerate<Matches>`, with a `Matches` of the app: that may have come out of compiled code as a whole.
        && !of.first().map_or(false, |a| a.starts_with(|c: char| c.is_alphabetic()) && a.len() > 2 && !a.starts_with("std::") && !a.starts_with("dyn ") && !a.starts_with("impl ") && !matches!(name.as_str(), "map" | "filter" | "filter_map" | "flat_map" | "take_while" | "skip_while" | "map_while" | "scan" | "inspect"))
}
/// Types the interpreter has its own version of.
fn plain(t: &str, types: &HashSet<String>) -> bool {
        let t = t.trim_start_matches(['&', ' ']);
        let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t };
        let t = t.trim_start_matches("mut ").trim_start_matches(['&', ' ']);
        let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t };
        for c in ["std::option::Option<", "std::result::Result<", "std::vec::Vec<", "std::boxed::Box<", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<"] { if t.starts_with(c) { let Some(i) = t.find('<') else { return false }; return split(&t[i + 1..t.len() - 1], ',').iter().all(|a| a.starts_with("std::hash") || plain(a, types)); } }
        if t.starts_with('(') && t.len() > 2 { return split(&t[1..t.len() - 1], ',').iter().all(|a| plain(a, types)); }
        crate::value::int(t) || ["std::string::String", "(", "[", "str", "bool", "char", "f64", "f32", "std::iter::", "std::slice::", "std::str::", "std::ops::Range", "std::vec::IntoIter", "std::array::IntoIter", "std::cmp::Ordering", "std::fmt::Formatter"].iter().any(|p| t.starts_with(p)) || types.contains(t.split('<').next().unwrap()) || t == "!"
    }
/// The type behind a reference.
fn behind(p: &str) -> &str { let t = p.trim_start_matches(['&', ' ']); let t = if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t }; t.trim_start_matches("mut ") }
/// `.is_none_or(char::is_whitespace)`: what the function takes and gives.
fn fn_item(p: &str) -> Option<(Vec<String>, String)> {
    let r = p.strip_prefix("for<").map_or(Some(p), |x| x.split_once("> ").map(|x| x.1))?.strip_prefix("fn(")?;
    if !p.ends_with('}') { return None; }
    let e = close(&format!("({r}"), 0)? - 1;
    let ret = r[e..].trim_start().strip_prefix("->").map_or("()", |x| x.trim_start());
    let ret = if let Some(x) = ret.strip_prefix('{') { let _ = x; "()" } else { ret[..ret.rfind(" {")?].trim() };
    Some((split(&r[..e - 1], ','), ret.into()))
}
/// Our own `Option`, `Vec`... do not care what is inside.
fn outer(p: &str) -> bool { let t = behind(p); ["std::option::Option<", "std::result::Result<", "std::vec::Vec<", "std::collections::Hash", "std::collections::BTree", "std::collections::VecDeque", "std::boxed::Box<"].iter().any(|c| t.starts_with(c)) }
/// `a + b`, `a[b]` or `a == b` with a type that the interpreter cannot look into.
fn operator(c: &Call, name: &str, types: &HashSet<String>) -> bool {
    let ours = |p: &str| plain(p, types) || outer(p);
    // What a method call or an argument goes through on its own. Pointers of `std` we follow ourselves.
    if c.path.ends_with(" as std::ops::Deref>::deref") { return !ours(&c.params[0]) && !["std::rc::", "std::sync::", "std::cell::", "std::pin::", "std::path::", "std::ffi::", "std::sync::"].iter().any(|s| behind(&c.params[0]).starts_with(s)); }
    if c.path.contains(" as std::ops::") { return matches!(name, "add" | "sub" | "mul" | "div" | "rem" | "bitand" | "bitor" | "bitxor" | "shl" | "shr" | "index" | "index_mut") && !c.params.iter().all(|p| ours(p)) || (name.ends_with("_assign") || matches!(name, "not" | "neg")) && !ours(&c.params[0]); }
    // Of one type, they compare themselves.
    c.path.contains(" as std::cmp::PartialEq<") && matches!(name, "eq" | "ne") && c.params.len() == 2 && no_lifetimes(behind(behind(&c.params[0]))) != no_lifetimes(behind(behind(&c.params[1]))) && !c.params.iter().all(|p| ours(p))
}
/// `String` and `from_utf8` of `std::string::String::from_utf8`, or of `core::str::<impl str>::from_utf8`.
fn last_two_segs(p: &str) -> (String, String) {
    let mut p = p.to_string();
    while let Some(i) = p.find("::<impl ") { let Some(e) = close(&p, i + 2) else { break }; let t = p[i + 8..e - 1].to_string(); p.replace_range(i..e, &format!("::{}", t.split_whitespace().last().unwrap_or("").split('<').next().unwrap_or(""))); }
    if let Some(r) = p.strip_prefix('<') { if let Some((t, r)) = r.split_once(" as ") { p = format!("{t}::{}", r.rsplit("::").next().unwrap_or("")); } }
    while let Some(i) = p.find("::<") { let Some(e) = close(&p, i + 2) else { break }; p.replace_range(i..e, ""); }
    let mut s = p.rsplit("::"); let (a, b) = (s.next().unwrap_or("").to_string(), s.next().unwrap_or("").to_string()); (b, a)
}
/// Which part of the interpreter has the methods of this type.
fn kind_of(p: &str) -> Option<&'static str> {
    let t = behind(p);
    let t = if let Some(i) = t.strip_prefix("std::boxed::Box<") { behind(&i[..i.len() - 1]) } else { t };
    if t.starts_with("std::option::Option<") || t.starts_with("std::result::Result<") { return Some("optm"); }
    if t.starts_with('[') || t.starts_with("std::vec::Vec<") || t.starts_with("std::collections::VecDeque<") { return Some("array"); }
    if ["std::collections::Hash", "std::collections::BTree"].iter().any(|s| t.starts_with(s)) { return Some("mapm"); }
    match t { "str" | "std::string::String" => Some("string"), "char" => Some("chr"), "f64" | "f32" => Some("float"), t if crate::value::int(t) => Some("int"), _ => None }
}
/// The interpreter does these itself.
fn builtin(c: &Call, name: &str, method: bool, types: &HashSet<String>) -> bool {
    if !(c.path.starts_with("std::") || c.path.starts_with("<") && c.path.contains(" as std::") || c.path.starts_with("core::") || c.path.starts_with("alloc::") || c.path.starts_with("<impl ")) { return false; }
    let plain = |t: &str| plain(t, types);
    // The type they give depends on who receives it. Knowing only some of them would be guessing.
    // `Option::as_ref` is not that of the trait: there is only one.
    let one = matches!(name, "as_ref" | "as_mut") && ["std::option::Option::", "std::result::Result::"].iter().any(|s| c.path.starts_with(s));
    if matches!(name, "into" | "try_into" | "as_ref" | "as_mut" | "borrow" | "parse") && !one { return false; }
    // A part of a list that is kept: of one that we made there is none, before it is in the memory of the app.
    if name == "get_mut" && c.path.contains("::get_mut::<std::ops::Range") { return false; }
    // `iter().sum::<Duration>()`
    if matches!(name, "sum" | "product") && c.path.contains("Iterator>::") { let t = c.ret.as_str(); let t = t.strip_prefix("std::option::Option<").or(t.strip_prefix("std::result::Result<")).map_or(t, |t| t.split([',', '>']).next().unwrap()); if !crate::value::int(t) && !matches!(t, "f32" | "f64") { return false; } }
    if matches!(name, "from" | "try_from") { let none = HashSet::new(); let (t, f) = last_two_segs(&c.path); return crate::lower::has_static(&t, &f) && self::plain(&c.ret, &none) && c.params.iter().all(|p| self::plain(p, &none)); }
    // An iterator that sits somewhere: the interpreter only has those that it made itself.
    if method && c.params.first().map_or(false, |p| p.starts_with('&') && (c.path.contains("Iterator>::") && !c.path.contains("IntoIterator>") || (M::of(name) != M::Other || name == "as_str") && name != "clone" && ["std::str::", "std::iter::", "std::vec::IntoIter", "std::array::IntoIter", "std::slice::Iter"].iter().any(|s| behind(p).starts_with(s)))) { return false; }
    if matches!(name, "to_string" | "clone" | "eq" | "ne" | "fmt" | "to_owned") && !c.path.contains("Iterator>::") { return true; }
    if !method && c.params.iter().chain([&c.ret]).all(|p| plain(p)) { let (t, f) = last_two_segs(&c.path); return crate::lower::has_static(&t, &f); }
    method && M::of(name) != M::Other && c.params.first().map_or(true, |p| (plain(p) || outer(p)) && kind_of(p).map_or(true, |k| crate::lower::has_method(k, name)))
}

// ---- writing ----

/// Who runs a call: `i` the interpreter, `f` a function of ours, `w` a wrapper, `g` only
/// compiled code, `?` whoever knows it when it runs. And that function or wrapper.
#[derive(Clone)]
struct Note { kind: char, id: String, /** The interpreter may find a way without a wrapper. */ soft: bool, /** Its wrapper in a generic function. */ local: Option<String>, /** What tells a generic function its types, if it runs interpreted from there: that line, and under which name. See `Gen::frame_of`. */ frame: Option<(String, String)> }
/// A call that needs a wrapper: how the source calls it, and which wrapper that is, if there can be one.
struct Place { file: PathBuf, at: At, id: Option<String> }
/// Line and column, as rustc counts them.
type At = (usize, usize);
/// Where a function starts and ends. There may be others on the same line.
fn extent(f: &FnE) -> (At, At) { let (a, b) = (f.sig.fn_token.span.start(), f.body.brace_token.span.close().end()); ((a.line, a.column + 1), (b.line, b.column + 1)) }
struct Gen { /** `num_bigint::BigInt::bits`: methods that a type of others has without any trait, as far as somebody calls them. */ traitless: std::cell::OnceCell<HashSet<(String, String)>>, /** What is moved and not copied, as far as that is not clear from its type. */ moves: BTreeSet<Moved>, /** Types and which variant of them that we cannot put together. */ unmade: std::cell::RefCell<Vec<(String, u32)>>, /** See `Names`. */ known: std::cell::RefCell<HashMap<(String, bool), Option<String>>>, /** See `own_key`. */ keys: std::cell::RefCell<HashMap<String, Option<String>>>, /** See `masks`. */ hidden_std: std::cell::OnceCell<HashSet<String>>, /** See `insts`. */ made: std::cell::OnceCell<Vec<(usize, Vec<Type>)>>, inner: std::cell::OnceCell<HashMap<String, String>>, /** `Rc` or `Arc`, if a `dyn` is kept in one. */ shared: std::cell::OnceCell<Vec<&'static str>>, /** What rustc calls the crate. */ name: String, /** `anyhow!(e)`: the macro, and the type of `e`. */ errs: BTreeSet<(String, String)>, vars: Vec<Var>, /** What rustc turned into a `dyn Trait`. */ coerced: BTreeSet<Turn>, /** For which of those there is a way to do that at run time. */ ways: std::cell::RefCell<HashSet<String>>, /** For each of `calls`: who runs it. */ notes: std::cell::RefCell<Vec<Note>>, /** Wrappers for the calls in a generic function, by its name. */ locals: std::cell::RefCell<HashMap<String, Vec<Line>>>, p: Prog, /** What we know of the other crates that can be edited. */ kin: Prog, /** Every call. */ places: std::cell::RefCell<Vec<Place>>, root: PathBuf, root_src: PathBuf, src: HashMap<PathBuf, String>, calls: Vec<Call>, consts: Vec<Konst>, futs: Vec<Named>, clos: Closures, scopes: HashMap<PathBuf, Vec<(At, At, HashSet<String>)>>, /** What to insert to make things visible, by how much of that rustc takes. */ wide: BTreeMap<PathBuf, Vec<Vec<(usize, String)>>>, cache: Option<Vec<Line>>, verbose: bool, report: std::cell::RefCell<BTreeMap<String, String>>, types: HashSet<String>, top: HashSet<String>, alias: HashMap<(String, String), String> }
/// One generated line. rustc's complaints are traced back to it through its id.
struct Line { id: String, code: String, alt: Option<Box<Line>> }

/// `a.len() * R::STEP`: rustc only says where all of it starts.
fn said_after(src: &[&str], line: usize, col: usize, name: &str) -> Option<String> {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    src.iter().enumerate().skip(line - 1).take(8).find_map(|(i, l)| {
        let l = if i == line - 1 { &l[l.char_indices().nth(col - 1)?.0..] } else { l };
        l.match_indices(name).find_map(|(i, _)| { if !l[..i].ends_with("::") || l[i + name.len()..].starts_with(part) { return None; } let a = l[..i].rfind(|c: char| !part(c) && c != ':').map_or(0, |i| i + l[i..].chars().next().map_or(1, char::len_utf8)); Some(l[a..i + name.len()].to_string()) })
    })
}
/// `fn(&'a mut u64) -> &'a mut [u64]`, like `slice::from_mut`. A number of ours only has a place in memory
/// while compiled code is called, so what is written there later would be lost.
fn keeps(params: &[String], ret: &str) -> bool {
    params.iter().any(|p| p.match_indices('&').any(|(i, _)| {
        let r = p[i + 1..].trim_start(); let (name, r) = if r.starts_with('\'') { r.split_once(' ').unwrap_or((r, "")) } else { ("", r) };
        let Some(t) = r.trim_start().strip_prefix("mut ") else { return false }; let t = t.split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').next().unwrap_or("");
        if !(crate::value::int(t) || matches!(t, "f64" | "f32" | "bool" | "char")) { return false; }
        if name.is_empty() || name == "'_" { return ret.contains("'_") || ret.match_indices('&').any(|(i, _)| !ret[i + 1..].starts_with('\'')); }
        ret.match_indices(name).any(|(i, _)| !ret[i + name.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    }))
}
/// `(a + b) * c`: for rustc, `a + b` starts at the parenthesis. Everybody else means what is in there.
fn peeled(lines: &[&str], from: At, to: At) -> Option<(At, At)> {
    let byte = |(l, c): At| { let l = lines.get(l.checked_sub(1)?)?; l.char_indices().map(|x| x.0).chain([l.len()]).nth(c.checked_sub(1)?) };
    let (a, b) = (byte(from)?, byte(to)?); if !lines[from.0 - 1][a..].starts_with('(') || to <= from { return None; }
    let text = if from.0 == to.0 { lines[from.0 - 1].get(a..b)?.to_string() } else { let mut t = lines[from.0 - 1][a..].to_string(); for l in &lines[from.0..to.0 - 1] { t.push('\n'); t.push_str(l); } t.push('\n'); t.push_str(&lines[to.0 - 1][..b]); t };
    if !text.ends_with(')') { return None; }
    let mut l = text.parse::<TokenStream>().ok()?.into_iter(); let (Some(TokenTree::Group(g)), None) = (l.next(), l.next()) else { return None };
    let l: Vec<TokenTree> = g.stream().into_iter().collect(); if l.iter().any(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ',')) { return None; }
    let at = |p: proc_macro2::LineColumn| (from.0 + p.line - 1, if p.line == 1 { from.1 + p.column } else { p.column + 1 });
    Some((at(l.first()?.span().start()), at(l.last()?.span().end())))
}
fn ident_at(src: &[&str], line: usize, col: usize) -> Option<(String, bool)> {
    let l = *src.get(line - 1)?;
    let i = l.char_indices().nth(col - 1)?.0;
    let mut out = String::new();
    let mut rest = &l[i..];
    // `<char as TryFrom<u32>>::try_from`
    if rest.starts_with('<') { let e = close(rest, 0)?; let t = syn::parse_str::<Type>(rest[1..e - 1].split_once(" as ")?.0).ok()?; rest = rest[e..].strip_prefix("::")?; if !matches!(&t, Type::Path(p) if p.qself.is_none()) { return None; } out = ty_name(&t) + "::"; }
    loop {
        let n = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').map(|c| c.len_utf8()).sum::<usize>();
        out.push_str(&rest[..n]); rest = &rest[n..];
        if rest.starts_with("::<") { rest = &rest[close(rest, 2)?..]; if !rest.starts_with("::") { break; } }
        if rest.starts_with("::") && n > 0 { out.push_str("::"); rest = &rest[2..]; } else { break; }
    }
    // `a\n // why\n .b()`, or the dot at the end of the line before. But not that of a comment.
    let before = || src[..line - 1].iter().rev().map(|l| l.split("//").next().unwrap_or("").trim_end()).find(|l| !l.is_empty()).map_or(false, |l| l.ends_with('.') && !l.ends_with(".."));
    // `0..last()` is not a method.
    let dot = |l: &str| l.ends_with('.') && !l.ends_with("..");
    Some((out, dot(l[..i].trim_end()) || l[..i].trim().is_empty() && before()))
}

/// Whether an iterator has a name, as in `self.inner.zip(more)`, on the left and in the brackets: nobody knows then who made it.
/// That of `l.iter().count()` is ours.
fn on_names(src: &[&str], (line, col): At, method: &str) -> [bool; 2] {
    let name = |t: &str| t.starts_with(|c: char| c.is_alphabetic() || c == '_') && t.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    let mut before = String::new();
    for i in (line.saturating_sub(6)..line).rev() {
        let Some(t) = src.get(i) else { break }; let t: String = if i + 1 == line { t.chars().take(col - 1).collect() } else { t.split("//").next().unwrap_or("").trim_end().into() };
        before = t + before.trim_start(); if before.trim().len() > 1 && !before.trim_start().starts_with('.') { break; }
    }
    let on = before.trim_end().strip_suffix('.').map_or("", |b| b.trim_end().rsplit(|c: char| !c.is_alphanumeric() && c != '_' && c != '.').next().unwrap_or(""));
    let after: String = src.get(line - 1).map_or(String::new(), |t| t.chars().skip(col - 1).collect());
    [name(on), after.strip_prefix(method).and_then(|a| a.strip_prefix('(')).and_then(|a| a.split_once(')')).map_or(false, |a| name(a.0))]
}
/// Is there another way to write the wrapper that rustc took?
fn bad_alt(g: &Gen, id: &str, bad: &HashSet<String>) -> bool { g.locals.borrow().iter().any(|(k, l)| l.iter().any(|l| format!("local {k} {}", l.id) == id && { let mut x = l.alt.as_deref(); let mut any = false; while let Some(a) = x { any |= !bad.contains(&format!("local {k} {}", a.id)); x = a.alt.as_deref(); } any })) }
/// The one that rustc took: this wrapper of a generic function, or another way to write it.
fn taken(g: &Gen, id: &str, bad: &HashSet<String>) -> Option<String> {
    if !bad.contains(id) { return Some(id.into()); } if bad.contains(&format!("!{id}")) { return None; }
    g.locals.borrow().iter().find_map(|(k, l)| l.iter().filter(|l| format!("local {k} {}", l.id) == id).find_map(|l| { let mut x = l.alt.as_deref(); while let Some(a) = x { let i = format!("local {k} {}", a.id); if !bad.contains(&i) { return Some(i); } x = a.alt.as_deref(); } None }))
}
/// Is `.await` what comes after the call at this place?
fn awaited(src: &[&str], line: usize, col: usize) -> bool {
    let (mut deep, mut open) = (0, false);
    for (i, l) in src.iter().enumerate().skip(line - 1).take(60) {
        let l = if i == line - 1 { l.char_indices().nth(col - 1).map_or("", |x| &l[x.0..]) } else { l };
        let l = l.split("//").next().unwrap_or("");
        for (k, c) in l.char_indices() {
            if open && deep == 0 { let r = l[k..].trim_start(); if r.is_empty() { break; } return r.starts_with(".await"); }
            match c { '(' | '[' | '{' => { deep += 1; open |= c == '('; } ')' | ']' | '}' => { deep -= 1; if deep < 0 { return false; } } ';' if deep == 0 => return false, _ => {} }
        }
    }
    false
}
/// Where the first `::<T>` is, which `::<impl T>` is not.
fn of_std_root(p: &syn::Path) -> bool { ["std", "core", "alloc"].iter().any(|s| p.segments[0].ident == s) }
/// One that the language has by itself.
fn plain_type(t: &Type) -> bool { matches!(t, Type::Path(p) if p.path.get_ident().map_or(false, |i| crate::value::int(&i.to_string()) || matches!(i.to_string().as_str(), "f32" | "f64" | "bool" | "char" | "str"))) }
/// `<S as Trait>::name` in its three parts.
fn as_trait(p: &str) -> Option<(&str, &str, &str)> {
    let e = close(p, 0).filter(|_| p.starts_with('<'))?; let i = &p[1..e - 1]; let mut d = 0; let mut prev = ' ';
    for (k, c) in i.char_indices() { match c { '<' | '(' | '[' | '{' => d += 1, '>' if matches!(prev, '-' | '=') => {} '>' | ')' | ']' | '}' => d -= 1, ' ' if d == 0 && i[k..].starts_with(" as ") => return Some((&i[..k], &i[k + 4..], p[e..].strip_prefix("::")?)), _ => {} } prev = c; }
    None
}
/// `<Even as Display>::fmt::name`: a function inside of a method of a trait.
fn within(p: &str) -> bool { as_trait(p).is_some_and(|t| t.2.find("::").is_some_and(|i| !t.2[i..].starts_with("::<"))) }
/// `sort::<impl Fn(u8)>` has one, and `page::<impl Name for u8>::name` is a place.
fn generics_at(p: &str) -> Option<usize> { p.match_indices("::<").map(|x| x.0).find(|i| !p[*i..].starts_with("::<impl ") || close(p, i + 2).map_or(false, |e| !p[e..].starts_with("::"))) }
fn method_like(at: &Option<(String, bool)>) -> bool { at.as_ref().map_or(true, |a| a.1) }
impl Gen {
    fn new(root: &Path, root_src: PathBuf, u: &Unit, cfgs: &str, (mut calls, consts, futs, clos, vars, mut coerced, errs, moves): Dump) -> Res<Gen> {
        let mut p = Prog::new(); p.cfgs = crate::cfgs::Cfgs::read(cfgs, None);
        let mut l = vec![]; files(root, &mut l);
        // With a library, main.rs is a separate crate that just uses it.
        if u.lib { let m = crate::of_others(root); l.retain(|f| !m.contains(f) && !f.starts_with(root.join("bin"))); }
        // A template that ends in `.rs`, say. It cannot be part of the crate, or that would not compile.
        l.retain(|f| f.parent() == Some(root) && matches!(module(root, f).as_str(), "lib" | "main") || parse(f).is_ok());
        for f in &l { if let Some(mut t) = parse(f)? { p.scan(&module(root, f), &mut t); } }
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
        let lines: HashMap<&PathBuf, Vec<&str>> = src.iter().map(|(f, t)| (f, t.split('\n').collect())).collect();
        for c in calls.iter_mut().filter(|c| c.end.0 != 0) { if let Some(l) = lines.get(&root.join(c.file.strip_prefix("src/").unwrap_or(&c.file))) { while let Some((a, b)) = peeled(l, (c.line, c.col), c.end) { (c.line, c.col) = a; c.end = b; } } }
        // What a macro made there. rustc says `Object::new`, and names of crates are never like that.
        for c in &calls { let p = c.path.strip_prefix("_::<impl ").unwrap_or(&c.path); let h: String = p.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if h.starts_with(|c: char| c.is_uppercase()) && (p[h.len()..].starts_with("::") || p.len() < c.path.len()) { top.insert(h); } }
        // Types we can take apart: no parameters, and we know where they live.
        let types = p.types.iter().filter(|t| !p.is_test(&t.module) && p.mods.contains(&t.module)).filter(|t| match &t.src { Some(Item::Struct(s)) => only_lifetimes(&s.generics), Some(Item::Enum(s)) => only_lifetimes(&s.generics), _ => false }).map(|t| strip(&t.key)).collect();
        let (mut calls, mut vars, mut clos) = (calls, vars, clos);
        // `core::str::<impl str>::len` in a crate that has a module `core` as well.
        for lib in ["core", "alloc"].into_iter().filter(|l| top.contains(*l)) {
            let here = |x: &str| !of_std(x) || { let k = format!("{lib}::{x}"); ["", "lib::", "main::"].iter().any(|r| { let k = format!("{r}{k}"); p.mods.contains(&k) || p.tnames.contains_key(&k) || p.fnames.contains_key(&k) }) };
            let fix = |s: &mut String| { let mut from = 0; while let Some(i) = s[from..].find(&format!("{lib}::")).map(|i| i + from) { let n = i + lib.len() + 2; let x: String = s[n..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if !s[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':') && !here(&x) { s.replace_range(i..n, "std::"); from = i + 5; } else { from = n; } } };
            for s in calls.iter_mut().flat_map(|c| c.params.iter_mut().chain([&mut c.path, &mut c.ret])).chain(vars.iter_mut().map(|v| &mut v.ty)) { fix(s); }
        }
        // `u32::from_be_bytes([u8; <some constant in there>])`
        for c in calls.iter_mut().filter(|c| c.params.iter().chain([&c.ret]).any(|p| p.contains("::{constant#"))) {
            let Some(n) = c.path.split_once("::<impl ").and_then(|x| x.1.split_once('>')).and_then(|x| match x.0 { "usize" | "isize" => Some(std::mem::size_of::<usize>()), t => t[1..].parse::<usize>().ok().map(|b| b / 8) }) else { continue };
            for s in c.params.iter_mut().chain([&mut c.ret]) { if let (Some(a), true) = (s.find("[u8; "), s.contains("::{constant#")) { if let Some(e) = close(s, a) { s.replace_range(a..e, &format!("[u8; {n}]")); } } }
        }
        // `rgb::bytemuck::core::slice::<impl [T]>::iter`: rustc takes the first way there that it finds.
        let around = |s: &mut String| { for lib in ["::core::", "::alloc::", "::std::"] { let mut from = 0; while let Some(i) = s[from..].find(lib).map(|i| i + from) {
            let n = i + lib.len(); let x: String = s[n..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let b = i - s[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').map(|c| c.len_utf8()).sum::<usize>();
            if of_std(&x) && b < i && !s[b..].starts_with("std::") && s[n + x.len()..].starts_with("::") { s.replace_range(b..n, "std::"); from = b + 5; } else { from = n; }
        } } };
        for s in calls.iter_mut().flat_map(|c| c.params.iter_mut().chain([&mut c.path, &mut c.ret])).chain(vars.iter_mut().map(|v| &mut v.ty)) { around(s); }
        for (ps, r) in clos.values_mut() { for s in ps.iter_mut().chain([r]) { around(s); } }
        // `a != b` is `!(a == b)`, and that may be a function of the app.
        for c in calls.iter_mut() { if c.path.starts_with('<') && c.path.ends_with(">::ne") && c.path.contains(" as std::cmp::PartialEq") { let n = c.path.len() - 2; let t = behind(&c.path[1..]).split(['<', ' ']).next().unwrap_or("").to_string(); if p.fnames.keys().any(|k| k.strip_suffix("::eq").map_or(false, |k| k == t || k.strip_prefix("lib::").or(k.strip_prefix("main::")) == Some(&t))) { c.path.replace_range(n.., "eq"); } } }
        // A name for each `impl Trait` that a function takes, here and in what rustc said.
        for x in &p.fns {
            let l: Vec<(String, String)> = crate::prog::impl_params(x).into_iter().flat_map(|(t, n)| {
                // `impl IntoIterator<Item = impl Into<String>>`: the inner one has a name as well.
                let mut l = vec![];
                for b in &t.bounds { let syn::TypeParamBound::Trait(b) = b else { continue }; let s = b.path.segments.last().unwrap(); let tr = match &*s.ident.to_string() { t @ ("IntoIterator" | "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator") => format!("std::iter::{}", if t == "IntoIterator" { t } else { "Iterator" }), _ => continue };
                    if let syn::PathArguments::AngleBracketed(a) = &s.arguments { for a in &a.args { if let syn::GenericArgument::AssocType(a) = a { if let Type::ImplTrait(i) = &a.ty { l.push((squeezed(&txt(i)), format!("<{n} as {tr}>::{}", a.ident))); } } } } }
                // The outer one first: it has the other in it.
                l.insert(0, (squeezed(&txt(&t)), n)); l
            }).collect();
            if l.is_empty() { continue; }
            let (file, from, to) = (x.file.strip_prefix(root).map(|f| format!("src/{}", f.display()).replace('\\', "/")).unwrap_or_default(), extent(x).0, extent(x).1);
            let here = |f: &str, line: usize, col: usize| f == file && from <= (line, col) && (line, col) <= to;
            for c in calls.iter_mut().filter(|c| here(&c.file, c.line, c.col)) { for s in c.params.iter_mut().chain([&mut c.path, &mut c.ret]) { named_impls(s, &l); } }
            for v in vars.iter_mut().filter(|v| here(&v.file, v.line, v.col)) { named_impls(&mut v.ty, &l); }
            coerced = coerced.into_iter().map(|mut c| { if c.1.contains("dyn ") && here(&c.2, c.3.0, c.3.1) { named_impls(&mut c.0, &l); } c }).collect();
            for (k, (ps, r)) in clos.iter_mut() { if k.strip_prefix("{closure@").and_then(|k| { let mut w = k.split(':'); Some(here(w.next()?, w.next()?.trim().parse().ok()?, w.next()?.trim().parse().ok()?)) }) == Some(true) { for s in ps.iter_mut().chain([r]) { named_impls(s, &l); } } }
        }
        // Where each type parameter is in scope.
        let mut scopes: HashMap<PathBuf, Vec<(At, At, HashSet<String>)>> = HashMap::new();
        for x in &p.fns {
            let g: HashSet<String> = crate::prog::type_params(x).into_iter().chain(crate::prog::impl_params(x).into_iter().map(|x| x.1)).collect();
            if !g.is_empty() { scopes.entry((*x.file).clone()).or_default().push((extent(x).0, extent(x).1, g)); }
        }
        let (lib, mut wide) = (u.lib, BTreeMap::new());
        let mut files = vec![];
        for (file, text) in &src { let mut whole = syn::parse_file(text).map_err(|e| e.to_string())?; p.cfgs.prune(&mut whole, false); files.push((file, whole.items)); }
        // Of which name there are several, and into which modules somebody looks with a `use m::*`.
        fn names<'a>(l: &'a [Item], at: &str, out: &mut HashMap<String, HashSet<String>>) { for i in l { if let Some((n, _)) = item_name(i) { out.entry(n).or_default().insert(at.into()); } if let Item::Mod(syn::ItemMod { content: Some((_, l)), ident, .. }) = i { names(l, &format!("{at}::{ident}"), out); } } }
        let mut all_names = HashMap::new(); for (f, l) in &files { names(l, &module(root, f), &mut all_names); }
        let seen: HashSet<&str> = p.globs.values().flatten().filter_map(|g| g.rsplit("::").next()).collect();
        let clashes = |at: &str, n: &str| at.rsplit("::").next().map_or(false, |m| seen.contains(m)) && (PRELUDE.contains(&n) || crate::value::int(n) || all_names.get(n).map_or(false, |l| l.len() > 1));
        for (file, items) in &files { let at = module(root, file); let mut ways = vec![]; for (all, uses) in [(lib, lib), (lib, false), (false, false)] { let mut l = vec![]; widen(items, &at, **file == root.join(&u.top), all, uses, &clashes, &mut l); ways.push(l); } ways.push(vec![]); wide.insert((*file).clone(), ways); }
        Ok(Gen { traitless: Default::default(), moves, unmade: Default::default(), known: Default::default(), keys: Default::default(), made: Default::default(), hidden_std: Default::default(), inner: Default::default(), shared: Default::default(), name: u.name.clone(), errs, vars, coerced, ways: Default::default(), notes: Default::default(), locals: Default::default(), p, kin: Prog::default(), places: Default::default(), scopes, wide, cache: None, verbose: false, report: Default::default(), root: root.into(), root_src, src, calls, consts, futs, clos, types, top, alias: HashMap::new() })
    }
    /// The function at this place. One inside of another comes first.
    fn around(&self, file: &Path, at: At) -> Option<&FnE> { self.p.fns.iter().filter(|f| **f.file == *file && extent(f).0 <= at && at <= extent(f).1).max_by_key(|f| extent(f).0) }
    /// Where a file of the crate is, which rustc calls `src/a.rs`.
    fn file(&self, f: &str) -> PathBuf { self.root.join(f.strip_prefix("src/").unwrap_or(f)) }
    fn names(&self, generics: HashSet<String>) -> Names<'_> { Names { top: &self.top, generics, alias: &self.alias, known: &self.known } }
    fn generics(&self, file: &str, at: At) -> HashSet<String> {
        self.scopes.get(&self.file(file)).into_iter().flatten().filter(|s| s.0 <= at && at <= s.1).flat_map(|s| s.2.iter().cloned()).collect()
    }
    /// Wrappers for every distinct call into other crates.
    fn shims(&self, out: &mut Vec<Line>) -> (usize, usize) {
        let mut seen = BTreeSet::new();
        self.places.borrow_mut().clear(); self.locals.borrow_mut().clear(); *self.notes.borrow_mut() = vec![Note { kind: '?', id: String::new(), soft: false, local: None, frame: None }; self.calls.len()];
        let lines: HashMap<String, Vec<&str>> = self.src.iter().filter_map(|(f, t)| Some((format!("src/{}", f.strip_prefix(&self.root).ok()?.to_str()?).replace('\\', "/"), t.lines().collect()))).collect();
        let (mut nc, mut nk) = (0, 0);
        // Constructors that give different types: `Arena::new()`.
        let two_plain = |p: &str| { let mut p = p.to_string(); while let Some(i) = p.find("::<") { let Some(e) = close(&p, i + 2) else { break }; p.replace_range(i..e, ""); } let mut s = p.rsplit("::"); let (a, b) = (s.next().unwrap_or("").to_string(), s.next().unwrap_or("").to_string()); format!("{b}::{a}") };
        let none = HashSet::new();
        let mut statics: HashMap<String, HashSet<&str>> = HashMap::new();
        for c in &self.calls { if c.params.is_empty() { statics.entry(two_plain(&c.path)).or_default().insert(&c.ret); } }
        // `name.make_ascii_uppercase()` of a `String`. A `&mut str` may be a part of anything, and only compiled code knows where that is.
        let of_string = |c: &Call| self.calls.iter().any(|d| d.file == c.file && d.line == c.line && d.path.starts_with("<std::string::String as std::ops::") && match last_seg(&d.path) { "deref_mut" => d.col < c.col && c.end <= d.end, "index_mut" => d.end.0 == c.line && d.end.1 + 1 == c.col, _ => false });
        for (at_, c) in self.calls.iter().enumerate() {
            let note = |kind: char, id: &str| { let l = &mut self.notes.borrow_mut()[at_]; *l = Note { kind, id: id.into(), soft: false, local: l.local.take(), frame: l.frame.take() }; };
            let direct = direct_next(c); let c = direct.as_ref().unwrap_or(c);
            // `w.write_u8(b'*').await`: often there is no name for what `write_u8` gives, and no need for one.
            let future = lines.get(c.file.as_str()).filter(|_| output(&c.ret).is_none()).and_then(|l| if awaited(l, c.line, c.col) { self.futs.iter().find(|f| no_lifetimes(&f.ty) == no_lifetimes(&c.ret)) } else { None }).map(|f| Call { ret: format!("impl std::future::Future<Output = {}>", f.out), ..c.clone() });
            let c = future.as_ref().unwrap_or(c);
            let n = self.names(self.generics(&c.file, (c.line, c.col)));
            let fname = last_seg(&c.path);
            if fname == "write_fmt" {
                let local = self.local(c, lines.get(c.file.as_str()).map_or(&[][..], |l| l));
                if let Some((key, l)) = local { if seen.insert(format!("{key} {}", l.id)) { self.locals.borrow_mut().entry(key).or_default().push(l); } continue; }
                let l = self.written(c, &n);
                if c.path.starts_with("<dyn ") { note(if l.is_some() { 'w' } else { 'g' }, l.as_ref().map_or("", |l| &l.id)); }
                if let Some(l) = l { if seen.insert(l.id.clone()) { out.push(l); } }
                continue;
            }
            let Some(src) = lines.get(c.file.as_str()) else { continue };
            let local = self.local(c, src); let has = local.is_some(); let lid = local.as_ref().map(|(k, l)| format!("local {k} {}", l.id)); self.notes.borrow_mut()[at_].local = lid.clone();
            if let Some((key, l)) = local { if seen.insert(format!("{key} {}", l.id)) { self.locals.borrow_mut().entry(key).or_default().push(l); } }
            if Self::of_fn(c) { continue; }
            // A generic function of ours, and rustc says for which types.
            if let Some(k) = self.own_generic(&c.path).map(String::from).or_else(|| self.own_key(&c.path).filter(|k| c.path.starts_with('<') && !as_trait(&c.path).map_or(false, |t| n.generics.contains(t.0) || t.0.starts_with('<')) && self.p.fnames.get(k).map_or(false, |i| crate::prog::is_generic(&self.p.fns[*i as usize])))) {
                let vague = self.vague(c, &n.generics);
                // One that is called by the name of its trait. The others come further down.
                if !vague && !has && c.path.starts_with('<') && !c.ret.starts_with("impl std::iter::") {
                    let l = self.shim(c, &n, &format!("fn {k}"), false).map(|mut l| { if !Self::told(c) { let mut x = Some(&mut l); while let Some(l) = x { l.code = only_there(&l.code); x = l.alt.as_deref_mut(); } } l });
                    if let Some(l) = l { self.notes.borrow_mut()[at_].local = Some(l.id.clone()); if seen.insert(l.id.clone()) { nc += 1; out.push(l); } }
                }
                if let Some((key, l, ver)) = self.frame_of(c, &k, if vague { &n.generics } else { &none }) {
                    let bad = if let Some(f) = &key { format!("local {f} {}", l.id) } else { l.id.clone() };
                    self.notes.borrow_mut()[at_].frame = Some((bad, ver));
                    if seen.insert(format!("{} {}", key.as_deref().unwrap_or(""), l.id)) { match key { Some(f) => self.locals.borrow_mut().entry(f).or_default().push(l), None => out.push(l) } }
                }
            }
            // With a closure of this function in it, only the interpreter can have made it: `names.into_iter().map(|n| ..)`.
            if (c.path.contains(" as std::iter::Iterator>::") || c.path.starts_with("std::iter::")) && !matches!(fname, "collect" | "sum" | "product") && crate::lower::has_method("iter_method", fname) && c.params.first().map_or(false, |p| { let p = behind(p).trim_start_matches("mut "); p.starts_with("std::iter::") && p.contains("{closure@") }) && c.params[1..].iter().all(|p| p.starts_with("{closure@")) { note('i', ""); continue; }
            // Whatever `I` is, to go over it takes its `next`.
            if c.path.contains(" as std::iter::Iterator>::") && fname != "next" && self.vague(c, &n.generics) {
                let named = lines.get(&c.file).map_or([false; 2], |l| on_names(l, (c.line, c.col), fname));
                for (k, p) in c.params.iter().enumerate() { self.goes_over(&c.file, (c.line, c.col), behind(p).trim_start_matches("mut "), p.starts_with('&') || named.get(k) == Some(&true), &n.generics, &mut seen); }
                // `.flat_map(|op| self.changes(op))`: what the closure gives, too.
                let inner = match fname { "flat_map" => c.path.rfind("::flat_map::<").and_then(|i| split(&c.path[i + 13..c.path.len() - 1], ',').first().map(|t| t.trim().to_string())), "flatten" => c.params.first().and_then(|p| self.item_of(p)), _ => None };
                if let Some(t) = inner { self.goes_over(&c.file, (c.line, c.col), &t, true, &n.generics, &mut seen); }
            }
            if fname == "from_residual" { if let Some(l) = self.attempt(c, &n) { if seen.insert(l.id.clone()) { out.push(l); } } continue; }
            // `l.iter().flat_map(|c| escape_default(*c))`: an iterator of somebody else in one of ours, which will ask it for the next one.
            if c.path.ends_with('>') && matches!(fname, "flat_map" | "zip" | "chain" | "extend" | "from_iter") && (c.path.contains(" as std::iter::") || c.path.starts_with("std::")) {
                let of = &c.path[c.path.len() - last_generics(&c.path)..];
                for t in split(&of[1..of.len() - 1], ',') {
                    if t.starts_with(['&', '{', '[', '(', '<', '\'']) || !t.contains("::") || ["std::vec::", "std::ops::", "std::option::", "std::result::", "std::string::", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<", "impl ", "std::boxed::Box<dyn"].iter().any(|s| t.starts_with(s)) || t.contains("{closure@") || we_make(&t) || self.is_app(&t) || n.generics.iter().any(|g| t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == g)) { continue; }
                    let Some(t) = clean(&t, &n, false) else { continue };
                    let id = format!("next of {}", no_lifetimes(&t));
                    let test = format!("&[rt::Fit::Is(<{t} as ::rustlive::any::Shape>::TABLE, true)]");
                    if seen.insert(id.clone()) { out.push(Line { id: id.clone(), code: format!("r.method(Shim {{ name: \"next\", args: {:?}, ret: \"\", full: \"\", n: 1, loose: false, fits: {test}, call: {} }});", format!("& mut {t}"), native(&format!("{}let mut a0 = ::rustlive::or_no!(c.at::<{t}>({})); Some(::rustlive::any::Shape::to_v(::std::iter::Iterator::next(&mut *a0)))", begin(false), MUT | VAGUE))), alt: None }); }
                    self.notes.borrow_mut()[at_].local = Some(id);
                }
            }
            // What only rustc knows the type of, at this very place.
            let ours = |p: &str| matches!(p, "Vec::new" | "String::new" | "HashMap::new" | "BTreeMap::new" | "HashSet::new" | "BTreeSet::new" | "VecDeque::new");
            let default = fname == "unwrap_or_default" || fname == "or_default";
            // Our own lists and maps are the same for every `T`. Other values are not.
            let any = |t: &str| { let t = t.trim_start_matches("&mut "); ["std::vec::Vec<", "std::string::String", "std::option::Option<", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<"].iter().any(|c| t.starts_with(c)) };
            let vague = self.vague(c, &n.generics);
            if default && vague && !any(&c.ret) {
                // Which one that is, its own wrappers know.
                let file = self.file(&c.file);
                let l = self.around(&file, (c.line, c.col)).filter(|f| f.sig.asyncness.is_none() && self.loose(f).is_some() && self.home(f).is_some()).and_then(|f| {
                    let name = crate::lower::site_name(&f.key, &crate::lower::sites(&f.body), (c.line, c.col - 1))?;
                    let _open = Open::new(n.generics.iter().map(|g| crate::gen::ours(g)).collect()); let t = clean(if fname == "or_default" { behind(&c.ret).trim_start_matches("mut ") } else { &c.ret }, &n, true)?;
                    Some((f.key.clone(), Line { id: format!("value {name}"), code: format!("r.value({name:?}, || ::rustlive::any::Shape::to_v(<{t} as ::std::default::Default>::default()));"), alt: None }))
                });
                note(if l.is_some() { 'i' } else { 'g' }, ""); if let Some((f, l)) = l { self.notes.borrow_mut()[at_].local = Some(format!("local {f} {}", l.id)); if seen.insert(format!("{f} {}", l.id)) { self.locals.borrow_mut().entry(f).or_default().push(l); } } continue;
            }
            // A list of `T` is one of ours, which knows nothing of `T`.
            if !vague && (default || c.params.is_empty() && !self.is_app(&c.path) && !ours(&two_plain(&c.path)) && statics.get(&two_plain(&c.path)).map_or(false, |r| r.len() > 1)) {
                let file = self.file(&c.file);
                let l = self.p.fns.iter().filter(|f| *f.file == file).find_map(|f| crate::lower::site_name(&f.key, &crate::lower::sites(&f.body), (c.line, c.col - 1))).and_then(|name| {
                    let t = syn::parse_str::<Type>(&clean(&c.ret, &n, false)?).ok()?;
                    // `or_default` gives a `&mut` to the new value.
                    let t = match t { Type::Reference(r) if fname == "or_default" => (*r.elem).clone(), t => t };
                    let e = if default { format!("<{} as ::std::default::Default>::default()", fixed(&t)) } else { format!("{}()", clean(&c.path, &n, true)?) };
                    Some(Line { id: format!("const {name}"), code: format!("r.value({name:?}, {});", value_of(&out_v(&t, &e))), alt: None })
                });
                if let Some(l) = l { if seen.insert(l.id.clone()) { nk += 1; out.push(l); } }
            }
            // Into a type of others: what comes out of the iterator is ours, and they make one of it.
            if fname == "collect" && c.path.contains(" as std::iter::Iterator>::collect::<") {
                if let Some(t) = clean(&c.ret, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).filter(|t| !self.collects(t)) {
                    let l = if self.vague(c, &n.generics) { None } else { collector(&t) };
                    self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: l.as_ref().map(|l| l.id.clone()) });
                    note(if l.is_some() { 'w' } else { 'g' }, l.as_ref().map_or("", |l| l.id.as_str()));
                    if let Some(l) = l { if seen.insert(l.id.clone()) { nc += 1; out.push(l); } }
                    continue;
                }
            }
            if matches!(two_plain(&c.path).as_str(), "Box::new" | "Rc::new" | "Arc::new") && c.params.first().map_or(false, |p| p.starts_with("{closure@") || fn_item(p).is_some()) { note('i', ""); continue; }
            // For us a `Box<T>` is the `T` in it, so what these point to is there already. A wrapper would make another box.
            if matches!(fname, "as_ref" | "as_mut" | "borrow" | "borrow_mut" | "deref" | "deref_mut") && c.path.starts_with("<std::boxed::Box<") && c.params.first().map_or(false, |p| { let p = behind(p).trim_start_matches("mut "); p.starts_with("std::boxed::Box<") && !["dyn ", "[", "str>", "(dyn "].iter().any(|s| p[16..].starts_with(s)) }) { note('i', ""); continue; }
            // A raw pointer into what we keep would point to a copy of it. And formats like `{:x}` of
            // a type that is not a number, or `{:p}`, need the type itself.
            let shapes = c.path.starts_with("core::fmt::rt::Argument::") && match fname { "new_pointer" => true, "new_lower_hex" | "new_upper_hex" | "new_binary" | "new_octal" | "new_lower_exp" | "new_upper_exp" => c.params.first().map_or(true, |p| { let mut p = p.as_str(); while let Some(r) = p.strip_prefix('&') { p = if r.starts_with('\'') { r.split_once(' ').map_or(r, |x| x.1) } else { r }; } p = p.trim_start_matches("mut "); !matches!(p, "f32" | "f64") && !crate::value::int(p) }), _ => false };
            // And these change a list behind its back.
            let unseen = c.path.starts_with("std::vec::Vec::<") && matches!(fname, "set_len" | "spare_capacity_mut" | "from_raw_parts") || matches!(fname, "as_mut_vec" | "as_bytes_mut" | "from_raw_parts_mut" | "get_unchecked_mut");
            if unseen || shapes || c.ret.starts_with("*const ") || c.ret.starts_with("*mut ") { self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: None }); note('g', ""); continue; }
            let looped = c.path.ends_with(" as std::iter::Iterator>::next") || c.path.ends_with(" as std::iter::IntoIterator>::into_iter");
            let at = if looped { Some((fname.to_string(), true)) } else { ident_at(src, c.line, c.col) }.filter(|x| x.0.rsplit("::").next() == Some(fname));
            if fname.starts_with("make_ascii_") && c.path.contains("str::<impl str>::") && !of_string(c) { note('g', ""); continue; }
            // Our own types have a function for it, which can be interpreted.
            // `-x` of a `T`: whatever that is has a function for it, or a wrapper under its own name.
            let sign = (at.is_none() || matches!(fname, "eq" | "ne")) && operator(c, fname, &self.types) && !(matches!(fname, "neg" | "not") && self.vague(c, &n.generics));
            let mine = self.is_app(&c.path) && !self.macro_made(&c.path) || within(&c.path) && self.own_key(&c.path).is_some();
            if mine { note('f', &self.own_key(&c.path).unwrap_or_default()); self.notes.borrow_mut()[at_].local = lid.clone(); } else if !sign && builtin(c, fname, method_like(&at), &self.types) { note('i', ""); }
            let (id, method) = match at { Some(x) => x, None if sign => (fname.to_string(), true), None => continue };
            // A generic function of ours, with types that have names: compiled code for those.
            if self.is_app(&c.path) && !self.vague(c, &n.generics) { if let Some(k) = self.own_generic(&c.path) { /* An `impl Iterator` of ours has a `next` of ours, which would run interpreted. */ let l = if c.ret.starts_with("impl std::iter::") { None } else { self.shim(c, &n, &format!("fn {k}"), method).map(|mut l| { if !Self::told(c) { let mut x = Some(&mut l); while let Some(l) = x { l.code = only_there(&l.code); x = l.alt.as_deref_mut(); } } l }) }; if !has { self.notes.borrow_mut()[at_].local = Some(l.as_ref().map_or(String::new(), |l| l.id.clone())); } if let Some(l) = l { if seen.insert(l.id.clone()) { nc += 1; out.push(l); } } } } else if self.is_app(&c.path) && self.own_generic(&c.path).is_some() && self.notes.borrow()[at_].local.is_none() { self.notes.borrow_mut()[at_].local = Some(String::new()); }
            // Any iterator of another crate that we go over ourselves: what comes out, rustc knows.
            if c.path.contains(" as std::iter::Iterator>::") && !self.vague(c, &n.generics) {
                let mut first = false; let named = lines.get(&c.file).map_or([false; 2], |l| on_names(l, (c.line, c.col), fname));
                for (k, p) in c.params.iter().enumerate() {
                    // `chars.take(2)` with the `&mut Chars` of somebody else: not one that we made.
                    let lent = p.strip_prefix("&mut ").or_else(|| p.strip_prefix("&'").and_then(|p| p.split_once(" mut ")).map(|x| x.1)).filter(|p| k == 0 && fname != "next" && p.contains("::") && !p.contains(['{', '?']) && !p.contains("dyn ") && !p.starts_with("impl "));
                    let theirs = lent.is_some() || fname != "next" && named.get(k) == Some(&true); let p = lent.unwrap_or(p);
                    if p.starts_with(['&', '{', '[', '(']) || p.contains(['{', '?']) || p.contains("rustlive") || !p.contains("::") || ["std::vec::", "std::ops::", "std::option::Option<", "std::string::", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<", "impl "].iter().any(|s| p.starts_with(s) && !(theirs && p.starts_with("std::vec::IntoIter"))) || !theirs && we_make(p) { continue; }
                    let Some(t) = clean(p, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) else { continue };
                    let l = Self::next_of(&t);
                    if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
                    first |= k == 0;
                }
                // The rest we do ourselves.
                if first && crate::lower::has_method("iter_method", fname) { note('i', ""); continue; }
            }
            if mine || !sign && builtin(c, fname, method, &self.types) { continue; }
            // `Keep::first` for `Vec<u64>` is a trait of ours. A wrapper has only the name of the method, and
            // `list.first()` would find it too.
            // Nothing else is a `dyn Keep`.
            if (M::of(fname) != M::Other || self.p.shared_name(fname)) && c.path.starts_with('<') && !c.path.starts_with("<dyn ") { if let Some((_, t)) = c.path.split_once(" as ") { if self.is_app(t) { continue; } } }
            // `split_paths(..).map(|p| ..)`: we do the `map`, so we need its `next`.
            if let (true, Some(k)) = (c.path.contains(" as std::iter::Iterator>::") && !c.params.is_empty() && !c.params[0].contains('{') && !c.params[0].contains("rustlive"), c.params.iter().rev().find(|p| p.starts_with("{closure@")).and_then(|k| self.clos.get(k))) {
                if let Some(item) = k.0.last() {
                    let item = if matches!(fname, "filter" | "take_while" | "skip_while" | "inspect" | "find" | "max_by_key" | "min_by_key") { let t = item.trim_start_matches('&'); if t.starts_with('\'') { t.split_once(' ').map_or(t, |x| x.1) } else { t } } else { item };
                    let me = &c.params[0];
                    let next = Call { file: c.file.clone(), line: c.line, col: c.col, end: c.end, params: vec![format!("&mut {me}")], ret: format!("std::option::Option<{item}>"), path: format!("<{me} as std::iter::Iterator>::next"), wild: false, keeps: false };
                    let next = direct_next(&next).unwrap_or(next); if !builtin(&next, "next", true, &self.types) { if let Some(l) = self.shim(&next, &n, "next", true) { if seen.insert(l.id.clone()) { nc += 1; out.push(l); } } }
                }
            }
            let place = |id: Option<&String>| { note(if id.is_some() { 'w' } else { 'g' }, id.map_or("", |s| s)); self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: id.cloned() }); };
            // What has to do with a `T` may well work for the types that it stands for.
            // An iterator that is only passed on is one that we made, and we have to have the method.
            let ours_only = (c.path.contains("Iterator>::") || fname == "peek_mut") && c.params.first().map_or(false, |p| ["std::iter::", "std::slice::Iter", "std::str::"].iter().any(|s| behind(p).starts_with(s))) && !crate::lower::has_method("iter_method", fname) && !matches!(fname, "next" | "next_back" | "nth" | "as_str" | "by_ref" | "size_hint");
            // `iter().sum::<Duration>()`
            let ours_only = ours_only || matches!(fname, "sum" | "product") && c.path.contains(" as std::iter::Iterator>::");
            // For us a `&mut` is what it points to, so that would be swapped instead.
            let refs = matches!(fname, "swap" | "replace" | "take") && c.path.contains("mem::") && c.params.first().map_or(false, |p| p.split_once("mut ").map_or(false, |p| p.1.starts_with('&') && p.1.split_once("mut ").map_or(false, |t| p.1[..p.1.len() - t.1.len()].split(' ').count() <= 3 && !t.1.starts_with('['))));
            if refs { self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: None }); note('g', ""); continue; }
            if ours_only { self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: None }); note('g', ""); continue; }
            let soft = !(c.path.contains("ptr::NonNull") || c.path.contains("mem::MaybeUninit")) && (matches!(fname, "deref" | "as_ref" | "as_mut" | "borrow" | "by_ref") || ours(&two_plain(&c.path)) || two_plain(&c.path) == "Box::new" || c.path.split_once(" as ").map_or(false, |t| self.is_app(t.1)) || has || Self::own_way(c) || looped && c.params.iter().any(|p| p.contains("{closure@")) || M::of(fname) != M::Other && (self.vague(c, &n.generics) || c.path.contains("impl ") || c.params.iter().any(|p| p.contains("impl "))));
            // We would go over it with its `next`, and there is none for a type with a `T` in it.
            let foreign = |p: &str| { let p = behind(p); !p.starts_with(['{', '[', '(', '<']) && p.contains("::") && !["std::vec::", "std::ops::", "std::option::", "std::string::", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<", "impl ", "std::boxed::Box<dyn"].iter().any(|s| p.starts_with(s)) && !we_make(p) && !self.is_app(p) };
            // `counts.values().max()`: that map is one of ours, and so is what goes over it. Under a name, it may have come from outside.
            let named = || lines.get(&c.file).map_or([false; 2], |l| on_names(l, (c.line, c.col), fname))[0];
            if soft && c.path.contains(" as std::iter::Iterator>::") && fname != "next" && self.vague(c, &n.generics) && c.params.first().map_or(false, |p| foreign(p) && (named() || foreign(&of_ours(p)))) { place(None); continue; }
            // `for c in l.chunks_mut(2)`: nobody has to write down what it gives.
            let next = || if fname == "next" && c.path.ends_with(" as std::iter::Iterator>::next") && !self.vague(c, &n.generics) && c.params.first().map_or(false, |p| foreign(p) && !p.contains(['{', '?'])) { clean(behind(&c.params[0]), &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).map(|t| Self::next_of(&t)) } else { None };
            // It has the same name as a method that the type has without any trait, and that one is who gets called by it.
            if self.behind_another(&c.path) { self.places.borrow_mut().push(Place { file: self.file(&c.file), at: (c.line, c.col), id: None }); note('g', ""); continue; }
            let line = match self.shim(c, &n, &id, method) {
                Some(mut l) => { if let Some(x) = next() { let mut e = &mut l; while e.alt.is_some() { e = e.alt.as_mut().unwrap(); } e.alt = Some(Box::new(x)); } Some(l) }
                None => next(),
            };
            match line {
                Some(l) => {
                    // `decode_utf16(once(c))` is not a `DecodeUtf16<Once<u16>>` if that `once` comes from us, and somebody will ask it for the next one.
                    let mut of = c.ret.clone(); for p in c.params.iter().filter(|p| l.code.contains("any::goes_over::<") && p.starts_with("std::") && we_make(p)) { if let Some(t) = self.item_of(p) { of = of.replace(p.as_str(), &format!("std::vec::IntoIter<{t}>")); } }
                    if of != c.ret && !self.vague(c, &n.generics) { if let Some(t) = clean(&of, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) { let l = Self::next_of(&t); if seen.insert(l.id.clone()) { nc += 1; out.push(l); } } }
                    if !soft { place(Some(&l.id)); } { let n = &mut self.notes.borrow_mut()[at_]; *n = Note { kind: 'w', id: l.id.clone(), soft, local: lid.clone().or_else(|| n.local.take()), frame: n.frame.take() }; } if seen.insert(l.id.clone()) { nc += 1; out.push(l); } }
                None => if !soft { place(None); } else if lid.is_some() { let n = &mut self.notes.borrow_mut()[at_]; *n = Note { kind: '?', id: String::new(), soft, local: lid.clone().or_else(|| n.local.take()), frame: n.frame.take() }; }
            }
        }
        for (from, _, file, at) in self.coerced.iter().filter(|c| c.1 == "()" && c.0.contains("dyn ")) {
            let generics = self.generics(file, *at); if generics.is_empty() || !from.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| generics.contains(w)) { continue; }
            let whole = self.file(file); let Some(f) = self.around(&whole, *at) else { continue };
            let _open = Open::new(generics.iter().map(|g| ours(g)).collect());
            let Some(t) = self.boxed_at(f, from) else { continue };
            for l in boxed_calls(&t, self.shares()) { if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); } }
        }
        // `&f as &dyn Fn(u8)`, with an `F` of its own.
        for (from, to, file, at) in self.coerced.iter().filter(|c| c.1.contains("dyn ")) {
            let generics = self.generics(file, *at); if generics.is_empty() { continue; }
            let whole = self.file(file); let Some(f) = self.around(&whole, *at) else { continue };
            for l in self.widened(f, from, to) { if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); } }
        }
        // `const N: usize`
        for f in self.p.fns.iter().filter(|f| self.home(f).is_some() && f.sig.asyncness.is_none()) {
            let mut l: Vec<String> = f.sig.generics.const_params().chain(f.imp.iter().flat_map(|i| i.2.const_params())).chain(f.of_trait.iter().flat_map(|t| t.1.const_params())).map(|c| c.ident.to_string()).collect(); if l.is_empty() || self.loose(f).is_none() { continue; }
            let all = crate::prog::idents(f.body.to_token_stream()); l.retain(|n| all.contains(n));
            for n in l { let name = self.p.outside(&f.scope, &[n.clone()]); let l = Line { id: format!("value {}", name.replace('\n', " ")), code: format!("r.value({name:?}, || ::rustlive::any::Shape::to_v({}));", ours(&n)), alt: None }; if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); } }
        }
        // `fn longest<I: IntoIterator<Item = String>>(names: I)`
        for f in self.p.fns.iter().filter(|f| self.home(f).is_some() && f.of_trait.is_none() && f.sig.asyncness.is_none()) {
            for (name, bounds) in crate::prog::bounds(f) {
                // `seq.sort_by(f)` with an `F: FnMut(&T, &T) -> Ordering`: nobody sees a call of it, and we do the sorting.
                if bounds.iter().any(|b| matches!(&**b, "Fn" | "FnMut" | "FnOnce")) { if let Some(l) = self.calls_of(f, &name) {
                    // Rustc saw a call: this is for when that one does not compile.
                    let mut all = self.locals.borrow_mut(); let all = all.entry(f.key.clone()).or_default();
                    match all.iter_mut().find(|l| l.id.starts_with("method call! ") && l.id.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == ours(&name))) { Some(mut x) => { while x.alt.is_some() { x = x.alt.as_mut().unwrap(); } x.alt = Some(Box::new(l)); } None => if seen.insert(format!("{} {}", f.key, l.id)) { all.push(l) } }
                } }
                let file = format!("src/{}", f.file.strip_prefix(&self.root).unwrap_or(&f.file).display()).replace('\\', "/"); let at = extent(f).0; let g: HashSet<String> = [name.clone()].into();
                if bounds.iter().any(|b| b == "Iterator" || b == "DoubleEndedIterator" || b == "ExactSizeIterator") { self.goes_over(&file, at, &name, false, &g, &mut seen); }
                if bounds.iter().any(|b| b == "IntoIterator") { let into = format!("<{name} as std::iter::IntoIterator>::into_iter"); let of = format!("<{name} as std::iter::IntoIterator>::IntoIter");
                    self.goes_over(&file, at, &of, false, &g, &mut seen);
                    let c = Call { file: file.clone(), line: at.0, col: at.1, end: (0, 0), params: vec![name.clone()], ret: of, path: into, wild: false, keeps: false };
                    let _open = Open::new(g.iter().map(|g| ours(g)).collect()); let n = self.names(g.clone());
                    if let Some(l) = self.shim(&c, &n, "into_iter", true) { if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); } } }
            }
        }
        let with: Vec<&FnE> = self.p.fns.iter().filter(|f| self.locals.borrow().contains_key(&f.key)).collect();
        if !with.is_empty() {
            let mut vars: HashMap<PathBuf, Vec<&Var>> = HashMap::new();
            let mut files: HashMap<&str, PathBuf> = HashMap::new();
            for v in &self.vars { let p = files.entry(&v.file).or_insert_with(|| self.file(&v.file)).clone(); vars.entry(p).or_default().push(v); }
            for f in with { if let Some(l) = vars.get(&*f.file).and_then(|v| self.itself(f, v)) { if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().get_mut(&f.key).unwrap().push(l); } } }
        }
        for k in ["anyhow", "eyre"] { if self.src.values().any(|t| t.contains(k)) || self.calls.iter().any(|c| c.ret.contains(&format!("{k}::"))) { let t = if k == "eyre" { "::eyre::Report" } else { "::anyhow::Error" }; out.push(Line { id: format!("error {k}"), code: format!("r.errors.push((::rustlive::value::id_of::<{t}>(), |s| ::rustlive::own!(<{t}>::msg(s))));"), alt: None }); } }
        // `bail!("text")` makes the real thing as well: with a chain, and with its own way to be printed.
        let mut errs = self.errs.clone();
        for k in ["anyhow", "eyre"] { if self.src.values().any(|t| t.contains(&format!("{k}::")) && ["anyhow!(", "eyre!(", "bail!(", "ensure!("].iter().any(|m| t.contains(m))) { errs.insert((k.into(), "std::string::String".into())); } }
        for (k, e) in &errs {
            let n = self.names(HashSet::new());
            let Some(t) = clean(e, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) else { continue };
            let (Some(fit), true) = (fit(&t), giveable(&t)) else { continue };
            let l = Line { id: format!("stat {k}! {}", txt(&t)), code: format!("r.stat(Shim {{ name: \"anyhow!\", args: {:?}, ret: \"Error\", full: \"\", n: 1, loose: false, fits: {}, call: {} }});", txt(&t), format!("&[{fit}]"), native(&format!("{}let a0 = ::rustlive::or_no!(c.get::<{}>()); Some(::rustlive::own!(::{k}::{}!(a0)))", begin(false), name(&t), if k == "eyre" { "eyre" } else { "anyhow" }))), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        // `output.status`: rustc knows whose field that is, and where.
        let book = crate::sure::Book::of(self.sites(&out, &HashSet::new()));
        for (t, name) in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)).flat_map(|f| crate::sure::fields(&self.p, f, &book)).collect::<BTreeSet<_>>() {
            let n = self.names(HashSet::new());
            let Some(ty) = clean(&t.replace(" :: ", "::"), &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) else { continue };
            let id = crate::sure::field_name(&t, &name); let x = fixed(&ty);
            let l = Line { id: id.clone(), code: format!("r.field({id:?}, {name:?}, ::rustlive::value::id_of::<{x}>(), ::core::mem::offset_of!({x}, {name}), ::rustlive::any::of_field(|x: &{x}| &x.{name}));"), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        // What it logs. A target that is only known now is nothing for `tracing`.
        let logs = |k: &str| self.src.values().any(|t| t.contains(k) && ["error!(", "warn!(", "info!(", "debug!(", "trace!("].iter().any(|m| t.contains(m)));
        for (k, code) in [("log", format!("let to = match &*to {{ t if n < 0 => t.to_string(), \"\" => String::from({0:?}), t => format!(\"{{}}::{{t}}\", {0:?}) }}; ::log::log!(target: &to, match n.abs() {{ 1 => ::log::Level::Error, 2 => ::log::Level::Warn, 3 => ::log::Level::Info, 4 => ::log::Level::Debug, _ => ::log::Level::Trace }}, \"{{}}\", s);", self.name)),
            ("tracing", format!("let _ = to; match n.abs() {{ {} }}", ["error", "warn", "info", "debug"].iter().enumerate().map(|(i, l)| format!("{} => ::tracing::{l}!(target: {:?}, \"{{}}\", s), ", i + 1, self.name)).collect::<String>() + &format!("_ => ::tracing::trace!(target: {:?}, \"{{}}\", s)", self.name)))] {
            if !logs(k) { continue; }
            let l = Line { id: format!("stat log! {k}"), code: format!("r.stat(Shim {{ name: \"log! {k}\", args: \"\", ret: \"\", full: \"\", n: 3, loose: false, fits: &[], call: |a| {{ let mut c = rt::Args::new(a); let n = ::rustlive::or_no!(c.get::<i64>()); let to = ::rustlive::or_no!(c.text(0)); let s = ::rustlive::or_no!(c.text(0)); {code} Some(V::Unit) }} }});"), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        // `env!("CARGO_PKG_VERSION")`, which only a compiler can look up.
        let mut envs = BTreeSet::new();
        for t in self.src.values() { for m in ["option_env!(\"", "env!(\""] { for (i, _) in t.match_indices(m) { if let (Some(n), false) = (t[i + m.len()..].split('"').next(), m.starts_with('e') && t[..i].ends_with("option_")) { envs.insert((&m[..m.len() - 3], n)); } } } for (m, n) in crate::lower::OF_CLAP { if t.contains(&format!("{m}!()")) { envs.insert(("env", n)); } } }
        for (m, n) in envs {
            let l = Line { id: format!("const {m} {n}"), code: format!("r.value({:?}, {});", format!("{m} {n}"), value_of(&if m == "env" { format!("sstr(env!({n:?}))") } else { format!("opt(option_env!({n:?}).map(|s| sstr(s)))") })), alt: None };
            if seen.insert(l.id.clone()) { nk += 1; out.push(l); }
        }
        for f in &self.futs {
            let n = self.names(HashSet::new());
            let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok());
            let (Some(ty), Some(o)) = (t(&f.ty), t(&f.out)) else { continue };
            let (Some(fit), true) = (fit(&ty), giveable(&ty)) else { continue };
            let l = Line { id: format!("await {}", txt(&ty)), code: format!("r.method(Shim {{ name: \"await\", args: \"\", ret: \"\", full: \"\", n: 1, loose: false, fits: &[{fit}], call: |a| {{ rt::fut(async move {{ let mut c = rt::Args::new(a); let a0 = ::rustlive::or_no!(c.get::<{}>()); Some({}) }}) }} }});", name(&ty), out_v(&o, "a0.await")), alt: None };
            if seen.insert(l.id.clone()) { nc += 1; out.push(l); }
        }
        for k in &self.consts {
            let Some(src) = lines.get(k.file.as_str()) else { continue };
            let Some((id, _)) = ident_at(src, k.line, k.col).filter(|i| !k.path.starts_with('<') || i.0.ends_with(last_seg(&k.path))).or_else(|| said_after(src, k.line, k.col, last_seg(&k.path)).map(|i| (i, false))) else { continue };
            // An enum of ours is known to the interpreter, unless a derive macro made it.
            let made = k.path.rsplit_once("::").map_or(false, |x| ["", "lib::", "main::"].iter().all(|r| { let n = format!("{r}{}", x.0); !self.p.mods.contains(&n) && self.p.tnames.get(&n).map_or(true, |i| self.p.types[*i as usize].src.is_none()) }));
            let ours = self.is_app(&k.path) && !made;
            let open = self.generics(&k.file, (k.line, k.col));
            if k.path.starts_with('<') && k.path.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| open.contains(w)) {
                let file = self.file(&k.file);
                let Some(f) = self.around(&file, (k.line, k.col)).filter(|f| f.sig.asyncness.is_none() && !self.plain(f) && self.loose(f).is_some() && self.home(f).is_some()) else { continue };
                let _open = Open::new(open.iter().map(|g| crate::gen::ours(g)).collect()); let n = self.names(open);
                let Some(p) = clean(&k.path, &n, true) else { continue };
                let name = self.outside(&k.file, (k.line, k.col), &id);
                let l = Line { id: format!("value {}", name.replace('\n', " ")), code: format!("r.value({name:?}, {});", value_of(&format!("::rustlive::any::Shape::to_v({p})"))), alt: None };
                if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); }
                continue;
            }
            // One of a trait of ours the interpreter finds itself.
            if k.path.starts_with('<') && as_trait(&k.path).map_or(true, |t| self.is_app(t.1)) { continue; }
            // `Self::Red` means something else in every `impl`.
            let id = match id.strip_prefix("Self::") { Some(n) => { let file = self.file(&k.file); let Some(i) = self.p.fns.iter().find(|f| *f.file == file && extent(f).0 <= (k.line, k.col) && (k.line, k.col) <= extent(f).1).and_then(|f| f.imp.as_ref()) else { continue }; format!("{}::{n}", ty_name(&i.0)) } _ => id };
            if id.rsplit("::").next() != Some(last_seg(&k.path)) || ours { continue; }
            let n = self.names(HashSet::new());
            let Some(p) = clean(&k.path, &n, true) else { continue };
            let e = if k.ty.is_empty() { format!("::rustlive::any::Shape::to_v({p})") } else { let Some(t) = clean(&k.ty, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) else { continue }; out_v(&t, &p) };
            let name = self.outside(&k.file, (k.line, k.col), &id);
            let l = Line { id: format!("const {}", name.replace('\n', " ")), code: format!("r.value({name:?}, {});", value_of(&e)), alt: None };
            if seen.insert(l.id.clone()) { nk += 1; out.push(l); }
        }
        (nc, nk)
    }
    /// Has it to do with one of these type parameters?
    fn vague(&self, c: &Call, generics: &HashSet<String>) -> bool {
        let names = |s: &str| s.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| generics.contains(w));
        !generics.is_empty() && (names(&c.path) || c.params.iter().any(|p| names(p)) || names(&c.ret))
    }
    /// Our name of the function that rustc calls `<value::Value as std::fmt::Display>::fmt`.
    fn own_key(&self, path: &str) -> Option<String> {
        if let Some(k) = self.keys.borrow().get(path) { return k.clone(); }
        let k = self.key_of(path); self.keys.borrow_mut().insert(path.into(), k.clone()); k
    }
    /// `TryFrom<value::Value>`: only we can have that for a type that is not ours.
    fn about_ours(&self, tr: &syn::PathSegment) -> bool {
        let syn::PathArguments::AngleBracketed(a) = &tr.arguments else { return false };
        a.args.iter().any(|a| if let syn::GenericArgument::Type(t) = a { let mut t = t; while let Type::Reference(r) = t { t = &r.elem; } self.p.said(t).map_or(false, |i| self.p.types[i as usize].src.is_some()) } else { false })
    }
    /// `Checked<Map<Iter<u8>, {closure@..}>>`, with a `Checked` of ours.
    fn holds_closure(&self, t: &str) -> bool {
        t.contains("{closure@") && t.match_indices('<').any(|(i, _)| { let of = t[..i].rsplit(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').next().unwrap_or(""); of.contains("::") && self.is_app(of) && close(t, i).map_or(false, |e| t[i..e].contains("{closure@")) })
    }
    /// `flag.into()` is the `from` of what comes out of it, if it is known here what `flag` is.
    fn own_into(&self, c: &Call) -> Option<String> {
        let (a, r) = c.path.strip_prefix('<')?.split_once(" as std::convert::Into<")?; let r = r.strip_suffix(">>::into")?;
        let of = self.generics(&c.file, (c.line, c.col));
        if a.starts_with("impl ") || a.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| of.contains(w)) { return None; }
        self.own_key(&format!("<{r} as std::convert::From<{a}>>::from"))
    }
    fn key_of(&self, path: &str) -> Option<String> {
        let mut p = path.to_string();
        while let Some(i) = generics_at(&p) { let e = close(&p, i + 2)?; p.replace_range(i..e, ""); }
        // `Exact::<Real>::add`, which is not the `add` of an `Exact<Complex>`.
        let twice = |k: &String| self.p.multi.contains_key(k);
        if let Some(k) = ["", "lib::", "main::"].iter().map(|r| format!("{r}{p}")).find(|k| self.p.fnames.contains_key(k)).filter(twice) {
            let (of, name) = k.rsplit_once("::")?;
            let mut at = path.to_string(); let cut = last_seg(path); let _ = name; if let Some(i) = at.rfind(&format!("::{cut}")) { at.truncate(i); }
            if let Some(t) = syn::parse_str::<Type>(&at.replace("::<", "<")).ok().filter(|t| self.p.said(t).is_some()) { if self.p.every(of, name).iter().any(|i| self.p.fns[*i as usize].imp.as_ref().map_or(false, |x| x.1.is_none())) { return self.p.inherent(of, &t, name).map(|f| self.p.fns[f as usize].key.clone()); } }
        }
        ["", "lib::", "main::"].iter().map(|r| format!("{r}{p}")).find(|k| self.p.fnames.contains_key(k)).or_else(|| self.inner().get(&p).filter(|k| !k.is_empty()).cloned()).or_else(|| {
            // An `impl` in another module than its type.
            let at = path.find("::<impl ").and_then(|i| Some((&path[i + 8..close(path, i + 2)? - 1], path[close(path, i + 2)?..].strip_prefix("::")?)));
            let (t, r, m) = match at {
                Some((i, m)) => match i.split_once(" for ") { Some((r, t)) => (t, r, m), None => { let t = syn::parse_str::<Type>(i).ok()?; let i = self.p.said(&t)?; return self.p.inherent(&self.p.types[i as usize].key, &t, last_seg(m.find("::<").map_or(m, |e| &m[..e]))).map(|f| self.p.fns[f as usize].key.clone()); } },
                None => as_trait(path)?,
            };
            // `<Value as Check>::check::fail`, which is `Value.check::fail` here.
            if let Some(i) = m.find("::").filter(|_| within(path)) { let (of, n) = { let k = self.own_key(&path[..path.len() - m.len() + i])?; let (a, b) = k.rsplit_once("::")?; (a.to_string(), b.to_string()) }; let mut rest = m[i + 2..].to_string(); while let Some(i) = generics_at(&rest) { let e = close(&rest, i + 2)?; rest.replace_range(i..e, ""); } return Some(format!("{of}.{n}::{rest}")).filter(|k| self.p.fnames.contains_key(k)); }
            let t = syn::parse_str::<Type>(t).ok()?;
            let tr = syn::parse_str::<syn::Path>(r).ok()?.segments.into_iter().last()?;
            let ty = match self.p.said(&t).filter(|i| self.p.types[*i as usize].src.is_some()) {
                Some(i) => self.p.types[i as usize].key.clone(),
                // `impl Named for str` is ours as well, even if the type is not. And `impl TryFrom<Value> for i64`.
                None => match &t { Type::Path(q) if q.qself.is_none() && (!["std::", "core::", "alloc::"].iter().any(|s| r.starts_with(s)) || self.about_ours(&tr)) && (q.path.segments.len() > 1 && of_std_root(&q.path) || plain_type(&t)) => ty_name(&t), Type::Path(q) if q.qself.is_none() && q.path.segments.len() > 1 => return self.for_theirs(&q.path, r, last_seg(m)), _ => return None },
            };
            // Two modules may each have a trait of this name, for a type of `std`.
            let full = r[..r.find('<').unwrap_or(r.len())].trim_end_matches("::"); let name = last_seg(m);
            let l: Vec<u32> = self.p.every(&ty, name).into_iter().filter(|i| { let f = &self.p.fns[*i as usize]; f.imp.as_ref().and_then(|x| x.1.as_ref()).and_then(|x| self.p.trait_key(&f.module, &x.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"))).map_or(false, |k| k == full) }).collect();
            if let [f] = l[..] { return Some(self.p.fns[f as usize].key.clone()); }
            self.p.method_for(&ty, Some(&t), &tr, name).map(|f| self.p.fns[f as usize].key.clone())
        })
    }
    /// `<serde_json::Value as json::JsonRender>::render`: an `impl JsonRender for Json` of ours, with a `use serde_json::value::Value as Json;`.
    fn for_theirs(&self, of: &syn::Path, tr: &str, name: &str) -> Option<String> {
        let full = tr[..tr.find('<').unwrap_or(tr.len())].trim_end_matches("::"); if !self.is_app(full) { return None; } let ends = |p: &[String]| Some((p.first()?.clone(), p.last()?.clone()));
        let names = |p: &syn::Path| p.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>(); let want = ends(&names(of));
        let l: Vec<&FnE> = self.p.fns.iter().filter(|f| f.sig.ident == name).filter(|f| f.imp.as_ref().is_some_and(|i| i.1.as_ref().and_then(|t| self.p.trait_key(&f.module, &names(t).join("::"))).is_some_and(|k| k == full || k.strip_prefix("lib::").or(k.strip_prefix("main::")) == Some(full)) && matches!(&i.0, Type::Path(t) if ends(&self.p.spelled(&f.module, &names(&t.path)).split("::").map(String::from).collect::<Vec<_>>()) == want))).collect();
        // One that the trait itself has.
        if l.is_empty() { return ["", "lib::", "main::"].iter().map(|r| format!("{r}{full}::{name}")).find(|k| self.p.fnames.get(k).is_some_and(|i| self.p.fns[*i as usize].of_trait.is_some())); }
        if let [f] = l[..] { Some(f.key.clone()) } else { None }
    }
    /// `<ext::Big as Bits>::bits`, and `Big` has another `bits` without any trait, which somebody here calls. By name nobody could tell.
    fn behind_another(&self, path: &str) -> bool {
        let Some((t, _, m)) = as_trait(path) else { return false }; let of = behind(t).trim_start_matches("mut "); if !of.contains("::") || self.is_app(of) || ["std::", "core::", "alloc::", "dyn ", "(dyn ", "impl "].iter().any(|s| of.starts_with(s)) { return false; }
        self.traitless.get_or_init(|| self.calls.iter().filter(|c| !c.path.starts_with('<')).filter_map(|c| c.path.rsplit_once("::")).map(|(t, n)| (crate::sure::last(t).to_string(), n.to_string())).collect()).contains(&(crate::sure::last(t).to_string(), last_seg(m).to_string()))
    }
    fn own_abroad(&self, path: &str) -> Option<String> {
        if !self.behind_another(path) { return None; } let (t, r, m) = as_trait(path)?; let (t, m) = (crate::sure::last(t), last_seg(m));
        let full = r[..r.find('<').unwrap_or(r.len())].trim_end_matches("::");
        let mut l: Vec<u32> = self.p.tsimple.get(t)?.iter().map(|i| &self.p.types[*i as usize]).filter(|t| t.src.is_none()).flat_map(|t| self.p.every(&t.key, m)).filter(|i| { let f = &self.p.fns[*i as usize]; f.imp.as_ref().and_then(|x| x.1.as_ref()).and_then(|x| self.p.trait_key(&f.module, &x.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"))).map_or(false, |k| k == full || k.strip_prefix("lib::").or(k.strip_prefix("main::")) == Some(full)) }).collect();
        l.sort_unstable(); l.dedup(); if let [f] = l[..] { Some(self.p.fns[f as usize].key.clone()) } else { None }
    }
    /// A method that nothing here can lead to: that of a trait which is not one of `std`, for a type
    /// that has none in the source (a macro made it, or it is in another crate), or one of a `T`
    /// that does not come with a value to ask.
    fn nowhere(&self, c: &Call) -> bool {
        let Some((t, r, _)) = as_trait(&c.path) else { return false };
        let open = self.generics(&c.file, (c.line, c.col));
        let any = |t: &str| { let t = behind(t); t.starts_with(['<', '{']) || t.starts_with("impl ") || t.starts_with("dyn ") || t == "Self" || t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| open.contains(w)) };
        let std = ["std::", "core::", "alloc::"].iter().any(|s| r.starts_with(s));
        if !any(t) { return !std; }
        // `value.serialize(to)` with a `T: serde::Serialize`, which may well be a number.
        if !std && !self.is_app(r) { return true; }
        !t.starts_with("dyn ") && !c.params.iter().any(|p| p.contains(behind(t)))
    }
    /// What the source has, by the names that rustc uses: what is inside of a function is
    /// `Op::adj::step` there, and `Op.adj::step` here. Types and variants have no function.
    fn inner(&self) -> &HashMap<String, String> {
        self.inner.get_or_init(|| {
            let say = |k: &str| { let k = k.trim_start_matches("lib::").trim_start_matches("main::"); k.split(['@', '#']).next().unwrap().replace('.', "::") };
            let mut l: HashMap<String, String> = self.p.fnames.keys().map(|k| (say(k), k.clone())).collect();
            for t in self.p.types.iter().filter(|t| t.src.is_some()) { let k = say(&t.key); for v in &t.variants { l.entry(format!("{k}::{}", v.name)).or_default(); } l.entry(k).or_default(); }
            l
        })
    }
    /// A function of this crate that is nowhere in its source, because a macro made it. Only
    /// rustc knows it, so it is like one of another crate.
    fn macro_made(&self, path: &str) -> bool {
        let mut p = path.to_string();
        while let Some(i) = generics_at(&p) { let Some(e) = close(&p, i + 2) else { return false }; p.replace_range(i..e, ""); }
        self.is_app(path) && self.own_key(path).is_none() && self.own_generic(path).is_none() && !self.inner().contains_key(&p)
    }
    /// Our name of a generic function that rustc calls `core::Core::<'_, S>::run`.
    fn own_generic(&self, path: &str) -> Option<&str> {
        let mut p = path.to_string();
        while let Some(i) = p.find("::<") { let e = close(&p, i + 2)?; p.replace_range(i..e, ""); }
        let i = *["", "lib::", "main::"].iter().find_map(|r| self.p.fnames.get(&format!("{r}{p}")))?;
        let f = &self.p.fns[i as usize];
        (!crate::prog::type_params(f).is_empty() || txt(&f.sig.inputs).contains("impl ")).then_some(&*f.key)
    }
    /// Do the arguments tell which `T` it is? `Table::<Alias>::new()` has none.
    fn told(c: &Call) -> bool {
        let mut rest = c.path.as_str();
        while let Some(i) = rest.find("::<") {
            let Some(e) = close(rest, i + 2) else { return false };
            if !split(&rest[i + 3..e - 1], ',').iter().all(|a| a.starts_with('\'') || c.params.iter().any(|p| p.contains(a.trim()))) { return false; }
            rest = &rest[e..];
        }
        true
    }
    /// A call in a generic function that has to do with its `T`. The wrapper is only of use
    /// there, where `T` has a name: which function that is, and the wrapper.
    /// `write!(f, ...)` to something the interpreter does not have itself.
    fn written(&self, c: &Call, n: &Names) -> Option<Line> {
        let free = any_open();
        let (p, callee) = (syn::parse_str::<Type>(&clean(c.params.first()?, n, free)?).ok()?, no_lifetimes(&clean(&c.path, n, true)?));
        if callee.contains("rt::Dyn>::") { return None; }
        let ret = syn::parse_str::<Type>(&clean(&c.ret, n, free)?).ok()?;
        let (s, x) = arg(&p, 0, For::Call)?;
        Some(Line { id: format!("write {}", txt(&p)), code: format!("r.method(Shim {{ name: \"write!\", args: \"\", ret: \"\", full: \"\", n: 2, loose: false, fits: &[{}], call: {} }});", fit(&p)?, native(&format!("{}{s}let s = ::rustlive::or_no!(c.text(0)); Some({})", begin(false), out_v(&ret, &with_formatter([&p].into_iter(), format!("{callee}({x}, format_args!(\"{{}}\", s))")))))), alt: None })
    }
    /// `f(x)`, with an `f` that only its caller knows.
    fn of_fn(c: &Call) -> bool { c.path.starts_with('<') && c.path.contains(" as std::ops::Fn") && matches!(last_seg(&c.path), "call" | "call_mut" | "call_once") }
    /// The same, as it is written in its bounds.
    fn calls_of(&self, f: &FnE, name: &str) -> Option<Line> {
        if self.plain(f) || self.loose(f).is_none() { return None; }
        let (types, free) = (crate::prog::type_params(f), crate::prog::impl_params(f));
        let mut all: Vec<syn::TypeParamBound> = free.iter().filter(|x| x.1 == name).flat_map(|x| x.0.bounds.iter().cloned()).collect();
        for g in f.imp.iter().map(|i| &i.2).chain([&f.sig.generics]) {
            all.extend(g.type_params().filter(|t| t.ident == name).flat_map(|t| t.bounds.iter().cloned()));
            for w in g.where_clause.iter().flat_map(|w| &w.predicates) { if let syn::WherePredicate::Type(w) = w { if txt(&w.bounded_ty) == name { all.extend(w.bounds.iter().cloned()); } } }
        }
        let (tr, p) = all.iter().find_map(|b| { let syn::TypeParamBound::Trait(b) = b else { return None }; let s = b.path.segments.last()?; let syn::PathArguments::Parenthesized(p) = &s.arguments else { return None }; Some((s.ident.to_string(), p.clone())) })?;
        let names: Vec<String> = types.into_iter().chain(free.into_iter().map(|x| x.1)).collect(); let _open = Open::new(names.iter().map(|g| ours(g)).collect()); self.may_be_large(f);
        let with: HashMap<String, TokenStream> = names.iter().map(|g| (g.clone(), quote::format_ident!("{}", ours(g)).to_token_stream())).collect();
        // `FnOnce(&mut Runs<'t>)`, with the `'t` of this function: a `Runs<'static>` is none.
        let known: Vec<String> = f.imp.iter().map(|i| &i.2).chain([&f.sig.generics]).flat_map(|g| g.lifetimes().map(|l| l.lifetime.ident.to_string())).collect();
        let t = |t: &Type, all: bool| -> Option<Type> { let t = crate::prog::subst(t, &with); if all { return syn::parse_str::<Type>(&no_lifetimes(&txt(&t))).ok().filter(|t| !txt(t).contains("impl ")); } struct K<'a>(&'a [String], bool); impl<'a> syn::visit::Visit<'a> for K<'_> { fn visit_lifetime(&mut self, l: &'a syn::Lifetime) { self.1 |= !self.0.contains(&l.ident.to_string()) && l.ident != "static" && l.ident != "_"; } } let mut k = K(&known, false); syn::visit::Visit::visit_type(&mut k, &t); Some(t).filter(|t| !k.1 && !txt(t).contains("impl ")) };
        let ps = p.inputs.iter().map(|x| t(x, true)).collect::<Option<Vec<Type>>>()?; let out = |all: bool| match &p.output { ReturnType::Type(_, r) => t(r, all), _ => Some(syn::parse_quote!(())) }; let ret = out(true)?;
        let me: Type = syn::parse_str(&format!("{}{}", match tr.as_str() { "Fn" => "&", "FnMut" => "&mut ", _ => "" }, ours(name))).ok()?;
        let tie = ret_borrows(&ret); let (pre, e) = arg(&me, 0, For::Call)?;
        // `Fn(&'a T)`: that is one of the arguments, and lives longer than the call.
        let line = |ps: &[Type], ret: &Type, how: For, more: &str| -> Option<Line> { let (rest, given, fits) = args_of(ps, how)?;
        Some(Line { id: format!("method call! {tr} {name}{more}"), code: format!("r.method(Shim {{ name: \"call!\", args: {:?}, ret: \"\", full: \"\", n: {}, loose: false, fits: &[{}{fits}], call: {} }});", txt(&me), ps.len() + 1, fit(&me)?, native(&format!("{}{pre}{rest}Some({})", begin(tie), tied(ret, &with_formatter([&me].into_iter().chain(ps), format!("({e})({given})")), tie)))), alt: None }) };
        let mut l = line(&ps, &ret, if tie { For::Result } else { For::Call }, "")?;
        if txt(&p.inputs).contains('\'') {
            let own = p.inputs.iter().map(|x| t(x, false)).collect::<Option<Vec<Type>>>().zip(out(false)).and_then(|(ps, ret)| { let _own = Open::new(names.iter().map(|g| ours(g)).chain(known.iter().map(|l| format!("'{l}"))).collect()); line(&ps, &ret, if tie { For::Result } else { For::Call }, " +own") });
            l.alt = match line(&ps, &ret, For::Ever, " +keep") { Some(mut k) => { k.alt = own.map(Box::new); Some(k) } None => own }.map(Box::new);
        }
        Some(l)
    }
    /// `sum::<Vec<T>>(l)` in `total<T>`: if `sum` runs interpreted as well, these are its wrappers. For a closure of ours in
    /// there, which has no type that we could write down, a pointer to such a function will do.
    fn frame_of(&self, c: &Call, k: &str, generics: &HashSet<String>) -> Option<(Option<String>, Line, String)> {
        let g = &self.p.fns[*self.p.fnames.get(k)? as usize];
        if g.sig.asyncness.is_some() || self.plain(g) || self.loose(g).is_none() || !self.home(g).is_some() { return None; }
        let bind = self.binds(g, &self.stand_in(&c.path)?)?;
        let key = if generics.is_empty() { None } else { let f = self.around(&self.file(&c.file), (c.line, c.col))?; if f.sig.asyncness.is_some() || self.plain(f) || self.loose(f).is_none() || !self.home(f).is_some() { return None; } Some(f.key.clone()) };
        let _open = Open::new(generics.iter().map(|g| ours(g)).collect()); let n = self.names(generics.clone());
        let mut l = vec![];
        for p in crate::prog::type_params(g).into_iter().chain(crate::prog::impl_params(g).into_iter().map(|x| x.1)) {
            let t = bind.get(&p)?; let t = if t.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '\'' || c == '"') || t == "true" || t == "false" { t.clone() } else { clean(t, &n, true)? };
            if t.contains("rt::Dyn") || t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "impl" || w == "_") && !t.contains("'_") { return None; }
            l.push(t);
        }
        let m = self.home(g)?; let m = strip(&m); let path = format!("crate::{}__live_here::{}::<{}>", if matches!(m.as_str(), "lib" | "main") { String::new() } else { format!("{m}::") }, local_name(k), l.join(", "));
        let ver = version(&format!("{} {path}", key.as_deref().unwrap_or("")));
        Some((key, Line { id: format!("frame {ver}"), code: format!("r.frame({ver:?}, {path});"), alt: None }, ver))
    }
    /// Closures as pointers to such a function, in what rustc says.
    fn stand_in(&self, s: &str) -> Option<String> {
        let mut s = s.to_string();
        for _ in 0..20 {
            let Some(i) = s.find("{closure@") else { break }; let e = close(&s, i)?; let (ps, r) = self.clos.get(&s[i..e])?;
            let f = format!("fn({}) -> {r}", ps.join(", ")); s.replace_range(i..e, &f);
        }
        // `fn(u8) -> char {char::from}`
        while let Some(i) = s.find(" {").filter(|i| s[..*i].contains("fn(")) { let e = close(&s, i + 1)?; s.replace_range(i..e, ""); }
        (!s.contains('{')).then_some(s)
    }
    /// Which type is which, for a call that rustc writes like this.
    fn binds(&self, g: &FnE, path: &str) -> Option<HashMap<String, String>> {
        fn unify(a: &Type, b: &Type, open: &HashSet<String>, out: &mut HashMap<String, String>) {
            let list = |s: &syn::PathSegment| -> Vec<syn::GenericArgument> { match &s.arguments { syn::PathArguments::AngleBracketed(a) => a.args.iter().filter(|a| !matches!(a, syn::GenericArgument::Lifetime(_))).cloned().collect(), _ => vec![] } };
            match (a, b) {
                (Type::Paren(a), b) => unify(&a.elem, b, open, out), (Type::Group(a), b) => unify(&a.elem, b, open, out), (a, Type::Paren(b)) => unify(a, &b.elem, open, out),
                (Type::Path(p), b) if p.path.get_ident().map_or(false, |i| open.contains(&i.to_string())) => { out.entry(txt(a)).or_insert_with(|| tight(&txt(b))); }
                (Type::Reference(a), Type::Reference(b)) => unify(&a.elem, &b.elem, open, out),
                (Type::Slice(a), Type::Slice(b)) => unify(&a.elem, &b.elem, open, out),
                (Type::Array(a), Type::Array(b)) => { unify(&a.elem, &b.elem, open, out); let n = txt(&a.len); if open.contains(&n) { out.entry(n).or_insert_with(|| txt(&b.len)); } }
                (Type::Tuple(a), Type::Tuple(b)) => for (a, b) in a.elems.iter().zip(&b.elems) { unify(a, b, open, out); },
                (Type::Path(x), Type::Path(y)) if x.qself.is_none() && y.qself.is_none() => {
                    let (x, y) = (x.path.segments.last().unwrap(), y.path.segments.last().unwrap()); if x.ident != y.ident && x.ident != "Self" { return; }
                    for (a, b) in list(x).iter().zip(&list(y)) { match (a, b) {
                        (syn::GenericArgument::Type(a), syn::GenericArgument::Type(b)) => unify(a, b, open, out),
                        (a, b) => { let n = txt(a); if open.contains(&n) { out.entry(n).or_insert_with(|| tight(&txt(b))); } }
                    } }
                }
                _ => {}
            }
        }
        let list = |s: &str| -> Vec<String> { let n = last_generics(s); if n < 2 { return vec![]; } split(&s[s.len() - n + 1..s.len() - 1], ',').into_iter().filter(|a| !a.starts_with('\'')).collect() };
        let parse = |s: &str| syn::parse_str::<Type>(&s.replace("::<", "<")).ok();
        let names = |g: &syn::Generics| -> Vec<String> { g.params.iter().filter_map(|p| match p { GenericParam::Type(t) => Some(t.ident.to_string()), GenericParam::Const(c) => Some(c.ident.to_string()), _ => None }).collect() };
        let mut out = HashMap::new();
        let (me, tr, m) = match as_trait(path) { Some((t, r, m)) => (Some(t.to_string()), Some(r.to_string()), m.to_string()), None => {
            let e = if path.ends_with('>') { path[..path.len() - last_generics(path)].trim_end_matches(':').len() } else { path.len() };
            let i = path[..e].rfind("::"); (i.map(|i| path[..i].to_string()), None, i.map_or(path, |i| &path[i + 2..]).to_string()) } };
        let own: Vec<String> = names(&g.sig.generics).into_iter().chain(crate::prog::impl_params(g).into_iter().map(|x| x.1)).collect(); let given = list(&m);
        if own.len() != given.len() { return None; }
        out.extend(own.into_iter().zip(given));
        if let Some(i) = &g.imp {
            let open: HashSet<String> = names(&i.2).into_iter().collect();
            if !open.is_empty() {
                unify(&self.unalias_in(g, &i.0), &parse(&me?)?, &open, &mut out);
                if let (Some(a), Some(b)) = (&i.1, &tr) { unify(&Type::Path(syn::TypePath { qself: None, path: a.clone() }), &parse(b)?, &open, &mut out); }
            }
        } else if let Some(t) = &g.of_trait {
            let me = me?; if me.starts_with('&') { return None; }
            out.insert("Self".into(), me); let (l, given) = (names(&t.1), list(&tr?)); if l.len() != given.len() { return None; }
            out.extend(l.into_iter().zip(given));
        }
        Some(out)
    }
    /// Nothing that goes in there says of which type what comes out is: `text.parse::<T>()`, `T::default()`.
    fn asks(c: &Call, generics: &HashSet<String>) -> bool {
        let of = |t: &str| t.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| generics.contains(*w)).map(String::from).collect::<HashSet<_>>();
        let out = of(&c.ret); if out.is_empty() { return false; }
        // An empty one is the same for every `T`.
        if (c.params.is_empty() || last_seg(&c.path) == "with_capacity") && ["std::vec::Vec<", "std::option::Option<", "std::collections::", "std::marker::PhantomData<", "std::iter::Empty<"].iter().any(|s| c.ret.starts_with(s)) { return false; }
        // The closure says it: `.map(|x| ..)`.
        if c.params.iter().any(|p| p.starts_with("{closure@") || fn_item(p).is_some()) { return false; }
        !out.is_subset(&c.params.iter().flat_map(|p| of(p)).collect())
    }
    fn local(&self, c: &Call, src: &[&str]) -> Option<(String, Line)> {
        let generics = self.generics(&c.file, (c.line, c.col));
        if generics.is_empty() { return None; }
        if !self.vague(c, &generics) { return None; }
        let file = self.file(&c.file);
        let f = self.around(&file, (c.line, c.col))?;
        if f.sig.asyncness.is_some() || self.plain(f) || self.loose(f).is_none() || !self.home(f).is_some() { return None; }
        let fname = last_seg(&c.path);
        if fname == "write_fmt" { let _open = Open::new(generics.iter().map(|g| ours(g)).collect()); let n = self.names(generics); return Some((f.key.clone(), self.written(c, &n)?)); }
        let looped = c.path.ends_with(" as std::iter::Iterator>::next") || c.path.ends_with(" as std::iter::IntoIterator>::into_iter");
        let of_fn = Self::of_fn(c);
        // `new[i] == old[j]`, whose types may only be known to whoever calls this.
        let apart = c.path.contains(" as std::cmp::PartialEq<") && matches!(fname, "eq" | "ne") && c.params.len() == 2 && no_lifetimes(behind(behind(&c.params[0]))) != no_lifetimes(behind(behind(&c.params[1])));
        let (id, method) = if of_fn { ("call!".to_string(), true) } else if looped { (fname.to_string(), true) } else { match ident_at(src, c.line, c.col).filter(|i| i.0.rsplit("::").next() == Some(fname)) { Some(x) => x, /* `a - b`, with an `a: T` */ None if c.path.contains(" as std::ops::") && !matches!(fname, "deref" | "deref_mut") || operator(c, fname, &self.types) || apart => (fname.to_string(), true), None => return None } };
        if !of_fn && id.rsplit("::").next() != Some(fname) { return None; }
        let id = if of_fn { id } else if self.is_app(&c.path) && !self.macro_made(&c.path) { format!("fn {}", self.own_generic(&c.path)?) }
            // `<&mut Serializer<W> as serde::Serializer>::serialize_f64`, which is ours as well.
            // What `T::name()` is, only the `T` says, even if the trait has one of its own.
            else if let Some(k) = self.own_key(&c.path).filter(|k| c.path.starts_with('<') && !as_trait(&c.path).map_or(false, |t| generics.contains(t.0) || t.0.starts_with('<')) && self.p.fnames.get(k).map_or(false, |i| crate::prog::is_generic(&self.p.fns[*i as usize]))) { format!("fn {k}") }
            else { 
                if builtin(c, fname, method, &self.types) && !apart && !(fname == "collect" && Self::asks(c, &generics)) { return None; } id };
        let _open = Open::new(generics.iter().map(|g| ours(g)).collect());
        self.may_be_large(f);
        let n = self.names(generics);
        // `list.iter().map(|x| ..).sum::<T>()`: the iterator is ours, and only the `T` can add up what comes out of it.
        // `(0..n).rfind(|i| ..)`
        let back = c.path.contains(" as std::iter::DoubleEndedIterator>::") && !matches!(fname, "next_back" | "nth_back") && crate::lower::has_method("iter_method", fname);
        let made = c.path.contains(" as std::iter::Iterator>::") && c.params.first().map_or(false, |p| ["std::iter::", "std::slice::", "std::vec::", "std::str::", "std::ops::"].iter().any(|s| p.starts_with(s)));
        let over = back || c.path.contains(" as std::iter::Iterator>::") && fname != "next" && crate::lower::has_method("iter_method", fname);
        let mut l = if over && matches!(fname, "sum" | "product" | "collect" | "min" | "max") && c.params.len() == 1 { if !Self::asks(c, &self.generics(&c.file, (c.line, c.col))) && !(fname == "collect" && self.is_app(&c.ret)) { return None; } self.gathers(c, &n, fname)? } else { if over { return None; } if made && Self::asks(c, &self.generics(&c.file, (c.line, c.col))) { return None; } self.shim(c, &n, &id, method)? };
        // `g::<T>` in here is another one than `g::<T>` in there.
        let told = Self::told(c);
        let mut x = Some(&mut l); while let Some(l) = x { if l.id.starts_with("gen ") { l.code = l.code.replacen(&version(&l.id), &version(&format!("{} {}", f.key, l.id)), 1); if !told { l.code = only_there(&l.code); } } x = l.alt.as_deref_mut(); }
        if !of_fn { let mut x = Some(&mut l); while let Some(l) = x { let v = version(&format!("{} {}", f.key, l.id)); for k in ["method", "stat"] { if let Some(r) = l.code.strip_prefix(&format!("r.{k}(")) { l.code = format!("r.{k}_as(\"={v}\", {r}"); break; } } x = l.alt.as_deref_mut(); } }
        Some((f.key.clone(), l))
    }
    /// The `next` of something with a `T` in it that only compiled code has. `lent`: somebody else made it, whatever it is.
    fn goes_over(&self, file: &str, at: At, p: &str, lent: bool, generics: &HashSet<String>, seen: &mut BTreeSet<String>) {
        if p.starts_with(['&', '{', '[', '(']) || p.contains(['{', '?']) || p.contains("dyn ") || !p.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| generics.contains(w)) { return; }
        if ["std::vec::Vec<", "std::ops::", "std::option::Option<", "std::string::", "std::collections::HashMap<", "std::collections::HashSet<", "std::collections::BTreeMap<", "std::collections::BTreeSet<", "std::collections::VecDeque<", "std::boxed::Box<"].iter().any(|s| p.starts_with(s)) || !lent && we_make(p) { return; }
        let file = self.file(file);
        let Some(f) = self.around(&file, at).filter(|f| f.sig.asyncness.is_none() && f.of_trait.is_none() && !self.plain(f) && self.loose(f).is_some() && self.home(f).is_some()) else { return };
        let _open = Open::new(generics.iter().map(|g| ours(g)).collect()); let n = self.names(generics.clone());
        let Some(t) = clean(p, &n, true).and_then(|t| syn::parse_str::<Type>(&t).ok()) else { return };
        let mut l = Self::next_of(&t); l.id = l.id.replacen("next ", "method next ", 1);
        if seen.insert(format!("{} {}", f.key, l.id)) { self.locals.borrow_mut().entry(f.key.clone()).or_default().push(l); }
    }
    fn may_be_large(&self, f: &FnE) {
        let mut l: HashSet<String> = crate::prog::no_size(f).iter().map(|n| ours(n)).collect();
        if f.of_trait.is_some() && !self.p.sized(f.key.rsplit_once("::").map_or("", |k| k.0)) && !txt(&f.sig.generics.where_clause).contains("Self : Sized") { l.insert(ours("Self")); }
        LARGE.with(|o| *o.borrow_mut() = l);
    }
    /// `.sum::<T>()` of what comes out of an iterator, whoever made that.
    fn gathers(&self, c: &Call, n: &Names, fname: &str) -> Option<Line> {
        let t = |s: &str| clean(s, n, true).and_then(|t| syn::parse_str::<Type>(&t).ok());
        let (item, ret) = (t(&self.item_of(&c.params[0])?)?, t(&c.ret)?); let (i, r) = (name(&item), name(&ret));
        // `iter.into_iter().collect::<Map>()`: that `T::IntoIter` may be one of the app.
        let whole = if c.params[0].contains(['{', '&']) || !c.params[0].contains("IntoIter>::IntoIter") && !c.params[0].contains("IntoIterator>::IntoIter") { String::new() } else { t(&c.params[0]).map_or(String::new(), |p| { let p = name(&p); format!("if ::rustlive::any::fits::<{p}>(&it, false) {{ let a0 = ::rustlive::or_no!(rt::Args::new(vec![it]).get::<{p}>()); let r: {r} = ::std::iter::Iterator::{fname}(a0); return Some({}); }} ", out_v(&ret, "r")) }) };
        Some(Line { id: format!("method {fname} {i} -> {r}"), code: format!("r.method(Shim {{ name: {fname:?}, args: \"\", ret: \"\", full: {:?}, n: 1, loose: false, fits: &[rt::Fit::All], call: {} }});", crate::prog::norm(&ret), native(&format!("{}let it = ::rustlive::or_no!(c.next()); {whole}let a0 = ::rustlive::or_no!(::rustlive::any::goes_over::<{i}>(it)); let r: {r} = ::std::iter::Iterator::{fname}(a0); Some({})", begin(false), out_v(&ret, "r")))), alt: None })
    }
    /// What code at this place means by `id`: see `Prog::outside`.
    fn outside(&self, file: &str, at: At, id: &str) -> String {
        let file = self.file(file);
        let scope = self.around(&file, at).map_or_else(|| module(&self.root, &file), |f| f.scope.clone());
        self.p.outside(&scope, &id.split("::").map(String::from).collect::<Vec<_>>())
    }
    fn is_app(&self, p: &str) -> bool { let h = p.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap(); self.top.contains(h) && !p.starts_with('<') }
    /// The `next` of an iterator that only compiled code has.
    fn next_of(t: &Type) -> Line {
        Line { id: format!("next {}", txt(&t)), code: format!("r.method(Shim {{ name: \"next\", args: {:?}, ret: \"\", full: \"\", n: 1, loose: false, fits: {}, call: {} }});", format!("&mut {}", txt(&t)), format!("&[rt::Fit::Is({}, true)]", table(&t)), native(&format!("{}let mut a0 = ::rustlive::or_no!(c.at::<{}>({MUT})); let r = ::std::iter::Iterator::next(&mut *a0); let _l = c.lend(); Some(::rustlive::any::Shape::to_v(r))", begin(true), name(&t)))), alt: None }
    }
    /// The interpreter has its own version of what takes a closure here: iterator adaptors,
    /// and theirs have no name, or a thread.
    fn own_way(c: &Call) -> bool { let name = last_seg(&c.path); c.params.iter().any(|p| p.starts_with("{closure@")) && (name == "spawn" || c.path.contains(" as std::iter::Iterator>::") && M::of(name) != M::Other) }
    /// The interpreter can make one of these out of an iterator.
    fn collects(&self, t: &Type) -> bool {
        let a = args(t);
        match ty_name(t).as_str() {
            _ if matches!(t, Type::Tuple(l) if l.elems.is_empty()) => true,
            "Vec" | "VecDeque" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" | "String" | "PathBuf" => true,
            "Option" | "Result" => a.first().map_or(false, |t| self.collects(t)),
            "Box" | "Rc" | "Arc" | "Cow" => a.first().map_or(false, |t| matches!(t, Type::Slice(_)) || txt(t) == "str"),
            _ => self.is_app(no_spaces(&txt(t)).trim_start_matches("::").trim_start_matches("crate::")),
        }
    }
    fn shim(&self, c: &Call, n: &Names, id: &str, method: bool) -> Option<Line> {
        if id == "call!" { return self.shim_as(c, n, id, method, id, false, false); }
        let callee = by_default(no_lifetimes(&clean(&c.path, n, true)?));
        let bare = if callee.ends_with('>') { callee[..callee.len() - last_generics(&callee)].trim_end_matches(':') } else { &callee };
        let mut all = vec![(callee.as_str(), false)];
        if bare != callee { all.push((bare, false)); }
        if Self::own_way(c) { return None; }
        // `mem::swap(a, b)` of what we do not know: it would swap our names for them.
        if !any_open() && c.params.iter().any(|p| p.strip_prefix("&mut ").or_else(|| p.strip_prefix("&'").and_then(|p| p.split_once(" mut ")).map(|p| p.1)).map_or(false, |p| n.generics.contains(p.trim()))) { return None; }
        if callee.contains("rt::Dyn as") || callee.trim_start_matches(['<', ' ', ':']).starts_with("rustlive::rt::Dyn>") { return None; }
        if c.path.contains("::<&str>") { all.push((&callee, true)); if bare != callee { all.push((bare, true)); } }
        // `Bytes::from(&'static [u8])`: only if rustc does not take it for less.
        else if c.params.iter().any(|p| p.starts_with('&') && !p.contains("mut ")) { all.push((&callee, true)); }
        // `from_function(filters::upper)` is one for that very function, which may ask more of it than one of ours has: that it is `Send`, say.
        let named = id.starts_with("fn ") && c.params.iter().any(|p| self.item(p, n).is_some()); let l: Vec<(&str, bool, bool)> = all.iter().filter(|_| named).map(|x| (x.0, x.1, true)).chain(all.iter().map(|x| (x.0, x.1, false))).collect();
        l.into_iter().rev().fold(None, |alt, (f, keep, items)| match self.shim_as(c, n, id, method, f, keep, items) { Some(mut l) => { l.alt = alt.map(Box::new); Some(l) } None if keep || f.contains("std::iter::") || f.contains("rt::Dyn") => alt, None => None })
    }
    /// `fn(u8) -> u8 {double}`: the key of a function of ours, and its path.
    fn item(&self, p: &str, n: &Names) -> Option<(String, String)> { fn_item(p)?; let at = p[p.rfind(" {")? + 2..].strip_suffix('}')?; let k = self.own_key(at)?; Some((k, clean(at, n, true).map(|s| by_default(no_lifetimes(&s))).unwrap_or_else(|| format!("crate::{at}")))) }
    fn shim_as(&self, c: &Call, n: &Names, id: &str, method: bool, callee: &str, keep: bool, itself: bool) -> Option<Line> {
        // Where `T` has a name, lifetimes have none: `'static` would ask too much of it.
        let free = any_open();
        let params: Vec<Type> = c.params.iter().map(|p| syn::parse_str(&clean(p, n, free)?).ok()).collect::<Option<_>>()?;
        // `MapErr<Body, fn(..) -> Error {Error::new}>`: made by us there is a closure in it, which is another type.
        if c.params.iter().any(|p| { let p = behind(p); p.contains("fn(") && p.contains(" {") && !p.contains("{closure") && fn_item(p).is_none() && !p.starts_with("std::") && !p.starts_with(['(', '[']) }) { return None; }
        // `Core<&mut Names>` of ours, handed over as a copy: what changes behind that pointer would be lost.
        if id.starts_with("fn ") && params.iter().any(|p| { let p = if let Type::Reference(r) = p { &*r.elem } else { p }; !args(p).is_empty() && crate::prog::idents(p.to_token_stream()).len() > 1 && txt(p).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "mut") }) { return None; }
        let (out, wait) = match output(&c.ret) { Some(o) => (o, true), None => (c.ret.clone(), false) };
        let call = |e: &[String]| if callee == "call!" { format!("({})({})", e[0], e[1..].join(", ")) } else if c.wild { format!("unsafe {{ {callee}({}) }}", e.join(", ")) } else { format!("{callee}({})", e.join(", ")) };
        let it = if wait { None } else { items(&c.ret) };
        // `list.split(|x| ..)` gives an iterator that nobody can name, because of the closure in it.
        let nameless = !wait && it.is_none() && c.ret.contains("{closure@");
        let ret: Type = if nameless { syn::parse_quote!(()) } else { syn::parse_str(&clean(it.as_ref().unwrap_or(&out), n, free)?).ok()? };
        // `Options<'a>` in a function with an `'a`. Nobody outside can name that, and nobody has to.
        // And an `Option<&dyn Error>` of an `Impl0`, which may not live as long as we say.
        let longer = if free && !wait && it.is_none() && !nameless && c.ret.contains(['\'', '&']) && !matches!(ret, Type::Reference(_)) && !open(&ret) { syn::parse_str::<Type>(&clean(&out, n, false)?).ok() } else { None };
        let ret = longer.clone().unwrap_or(ret);
        let tie = ret_borrows(&ret);
        let leak = last_generics(&c.path) > 0 && c.path[c.path.len() - last_generics(&c.path)..].contains("&str");
        let (mut pre, mut e, mut fits) = (String::new(), vec![], vec![]); let mut said: Vec<String> = params.iter().map(txt).collect();
        for (i, p) in params.iter().enumerate() {
            // An iterator that we made has no such type. What comes out of it has.
            if !(i == 0 && c.path.contains("Iterator>::")) && ["std::iter::", "std::slice::Iter<", "std::vec::IntoIter<", "std::array::IntoIter<", "impl std::iter::Iterator<Item"].iter().any(|s| c.params[i].starts_with(s)) {
                if let Some(t) = self.item_of(&c.params[i]).and_then(|t| syn::parse_str::<Type>(&clean(&t, n, free)?).ok()).filter(|t| !txt(t).contains("Dyn")) {
                    if callee.ends_with('>') && (callee.contains("std::iter::") || callee.contains("rt::Dyn")) { return None; }
                    pre += &format!("let a{i} = ::rustlive::or_no!(::rustlive::any::goes_over::<{}>(::rustlive::or_no!(c.next()))); ", fixed(&t)); fits.push("rt::Fit::Goes".into()); e.push(format!("a{i}")); said[i] = format!("::std::vec::IntoIter<{}>", txt(&t)); continue;
                }
            }
            let named = fn_item(&c.params[i]);
            if let Some((k, at)) = Some(()).filter(|_| itself).and_then(|_| self.item(&c.params[i], n)) { pre += "::rustlive::or_no!(c.next()); "; fits.push(format!("rt::Fit::Item({k:?})")); e.push(at); continue; }
            if c.params[i].starts_with("{closure@") || named.is_some() {
                // Compiled code calls back into the interpreter.
                let (ps, r) = match &named { Some(n) => n, None => self.clos.get(&c.params[i])? };
                let t = |s: &str, h: bool| clean(s, n, h).and_then(|t| syn::parse_str::<Type>(&t).ok());
                let ps: Vec<(Type, String)> = ps.iter().map(|p| Some((t(p, false)?, clean(p, n, true)?))).collect::<Option<_>>()?;
                let list = ps.iter().enumerate().map(|(k, p)| format!("x{k}: {}", p.1)).collect::<Vec<_>>().join(", ");
                let vals = ps.iter().enumerate().map(|(k, p)| to_v(&p.0, &format!("x{k}"))).collect::<Vec<_>>().join(", ");
                pre += &format!("let a{i} = rt::Kept::new(::rustlive::or_no!(c.next())); "); fits.push("rt::Fit::Fun".into());
                e.push(format!("move |{list}| rt::callback(&crate::__live::ME, &a{i}, || vec![{vals}], |v| {})", from_v(&t(r, false)?, "v")?));
                continue;
            }
            // Somebody has to see afterwards what changed in a `&mut`, so that is never for good.
            let changes = matches!(p, Type::Reference(r) if r.mutability.is_some());
            let (s, x) = arg(p, i, if (leak || keep) && !changes { For::Ever } else if tie { For::Result } else { For::Call })?; pre += &s; e.push(x); fits.push(fit(p)?); }
        // `&mut self` builders return themselves. Others of that type do not: `value["key"]`.
        let chain = matches!((&ret, params.first()), (Type::Reference(r), Some(Type::Reference(q))) if r.mutability.is_some() && q.mutability.is_some() && txt(&r.elem) == txt(&q.elem));
        let run = with_formatter(params.iter(), call(&e));
        let run = match &longer { Some(t) => format!("unsafe {{ rt::longer::<_, {}>({run}) }}", txt(t)), None => run };
        let tie = tie && !chain && it.is_none();
        let run = if chain { pre = format!("let me = c.first(); {pre}"); format!("{{ let r = {run}; if rt::is_there(&me, r as *const _ as *const ()) {{ me }} else {{ let _l = c.lend(); {} }} }}", out_v(&ret, "r")) } else if wait { tied(&ret, &format!("{run}.await"), tie) } else if it.is_some() { format!("{{ let mut l__ = rt::vals(); for x in {run} {{ l__.push({}); }} rt::items(l__) }}", out_v(&ret, "x")) } else if nameless { format!("::rustlive::any::gone_over({run})") } else { tied(&ret, &run, tie) };
        let b = begin(tie || chain); let body = if wait { format!("rt::fut(async move {{ {b}{pre}Some({run}) }})") } else { format!("{b}{pre}Some({run})") };
        let fits = format!("&[{}]", fits.join(", "));
        // One of our own, which is generic as well: this is it, for this `T`.
        if let Some(k) = id.strip_prefix("fn ") {
            // Nobody can call a function inside of another one from here.
            if self.p.fnames.get(k).map_or(false, |f| !self.p.mods.contains(&self.p.fns[*f as usize].module)) { return None; }
            // `Pair::new`, without the `::<u64>` that is not allowed where it says `impl Into<..>`: there may be more than one of these.
            let short = if c.path.ends_with('>') && !callee.ends_with('>') { format!(" of {}", params.iter().map(|p| tight(&txt(p))).collect::<Vec<_>>().join(", ")) } else { String::new() };
            let id = if itself { let l: Vec<String> = c.params.iter().filter_map(|p| self.item(p, n)).map(|x| x.0).collect(); format!("gen {k} {callee}{} for {}", if keep { " +keep" } else { "" }, l.join(" ")) } else { format!("gen {k} {callee}{}", if keep { " +keep" } else { "" }) } + &short; let full = if itself { "!" } else { "" }; return Some(Line { code: format!("r.made_for(Shim {{ name: {k:?}, args: {:?}, ret: {:?}, full: {full:?}, n: {}, loose: {}, fits: {}, call: {} }});", params.iter().map(|p| txt(p)).collect::<Vec<_>>().join(","), version(&id), params.len(), callee.contains("rt::Dyn") || c.params.iter().any(|p| p.contains('{')), fits, native(&body)), id, alt: None }); }
        let (reg, name) = if callee == "call!" { ("method", callee.to_string()) } else if method { ("method", last_seg(&c.path).to_string()) } else { ("stat", self.outside(&c.file, (c.line, c.col), id)) };
        let rn = match &ret { Type::Reference(r) => ty_name(&r.elem), t if matches!(ty_name(t).as_str(), "Result" | "Option") => args(t).first().map_or(String::new(), ty_name), t => ty_name(t) };
        let loose = callee.contains("rt::Dyn") || c.params.iter().any(|p| p.contains('{'));
        let named = if callee == "call!" { no_lifetimes(&clean(&c.path, n, true)?) } else { callee.to_string() };
        Some(Line { id: format!("{reg} {} {named}{}", name.replace('\n', " "), if keep { " +keep" } else { "" }), code: format!("r.{reg}(Shim {{ name: {name:?}, args: {:?}, ret: {rn:?}, full: {:?}, n: {}, loose: {loose}, fits: {}, call: {} }});", said.join(","), crate::prog::norm(&ret), params.len(), fits, native(&body)), alt: None })
    }
    /// What comes out of an iterator, by the name of its type.
    fn item_of(&self, p: &str) -> Option<String> {
        if ["Cycle<", "Repeat", "FromFn<", "Successors<", "RangeFrom<"].iter().any(|s| p.contains(s)) { return None; }
        if p.starts_with("impl ") { return items(p); }
        let i = p.find('<')?; let a = split(&p[i + 1..p.len() - 1], ','); let one = || self.item_of(a.first()?);
        let made = |k: &str| self.clos.get(k).map(|c| c.1.clone()).or_else(|| fn_item(k).map(|f| f.1));
        let inside = |t: String| { let i = t.find('<')?; Some(split(&t[i + 1..t.len() - 1], ',').first()?.clone()) };
        Some(match p[..i].rsplit("::").next()? {
            "Map" => made(a.get(1)?)?, "FilterMap" | "MapWhile" => inside(made(a.get(1)?)?)?,
            "Filter" | "Skip" | "Take" | "Rev" | "StepBy" | "SkipWhile" | "TakeWhile" | "Chain" | "Fuse" | "Peekable" | "Inspect" => one()?,
            "Cloned" | "Copied" => one()?.strip_prefix('&')?.to_string(),
            "Enumerate" => format!("(usize, {})", one()?), "Zip" => format!("({}, {})", one()?, self.item_of(a.get(1)?)?),
            "Iter" if p.starts_with("std::slice::") => format!("&{}", a.last()?), "IterMut" if p.starts_with("std::slice::") => format!("&mut {}", a.last()?),
            "IntoIter" if p.starts_with("std::vec::") => a.first()?.clone(), "Once" | "Range" | "RangeInclusive" | "Empty" => a.first()?.clone(),
            _ if !p.contains('{') => format!("<{p} as std::iter::Iterator>::Item"), _ => return None,
        })
    }
    /// `?` turning one error type into another.
    fn attempt(&self, c: &Call, n: &Names) -> Option<Line> {
        // `?` on an `Option`.
        if c.params.first().map_or(false, |p| p.starts_with("std::option::Option<")) { return None; }
        let e = args(&syn::parse_str(&clean(c.params.first()?, n, false)?).ok()?).pop()?;
        let f = args(&syn::parse_str(&clean(&c.ret, n, false)?).ok()?).pop()?;
        if txt(&e) == txt(&f) { return None; }
        Some(Line { id: format!("try {} -> {}", txt(&e), txt(&f)), code: format!("r.attempt(Shim {{ name: \"?\", args: \"\", ret: {:?}, full: {:?}, n: 1, loose: {}, fits: &[{}], call: |a| {{ let mut c = rt::Args::new(a); let a0 = ::rustlive::or_no!(c.get::<{}>()); Some({}) }} }});", txt(&f).split('<').next().unwrap().replace(' ', "").trim_start_matches("::").trim_start_matches("crate::"), crate::prog::box_key(&f), txt(&e).contains("Dyn"), fit(&e)?, if giveable(&e) { name(&e) } else { return None }, out_v(&f, &format!("<{} as ::std::convert::From<{}>>::from(a0)", fixed(&f), fixed(&e)))), alt: None })
    }

    /// The app's own types, field by field. Lives next to the type, so private fields are fine.
    /// `inst`: with these parameters. `any`: with all there may be, which it does not know.
    /// Which types of this module, for this function, are called like one of ours.
    fn alike(&self, module: &str, open: &[String]) {
        let l = ["V", "Ext", "Vt"].iter().filter(|n| !open.iter().any(|o| o == *n)).filter_map(|n| { let t = &self.p.types[self.p.resolve_ty(module, n)? as usize]; t.src.as_ref()?; Some((n.to_string(), syn::parse_str::<syn::Path>(&format!("crate::{}", strip(&t.key))).ok()?.to_token_stream())) }).collect();
        ALIKE.with(|a| *a.borrow_mut() = l);
    }
    fn conv(&self, t: &crate::prog::Ty, inst: Option<&Vec<Type>>, any: bool) -> Option<Line> { self.alike(&t.module, &[]); let l = self.conv_(t, inst, any); ALIKE.with(|a| a.borrow_mut().clear()); l }
    fn conv_(&self, t: &crate::prog::Ty, inst: Option<&Vec<Type>>, any: bool) -> Option<Line> {
        let (key, n) = (&t.key, &ALIKE.with(|a| a.borrow().get(&t.name).map_or(t.name.clone(), |p| tight(&p.to_string()))));
        let vars: Vec<(String, &Fields)> = match t.src.as_ref()? { Item::Struct(s) => vec![(n.clone(), &s.fields)], Item::Enum(e) => e.variants.iter().map(|v| (format!("{}{n}::{}", v.attrs.iter().filter(|a| a.path().is_ident("cfg")).map(|a| txt(a) + " ").collect::<String>(), v.ident), &v.fields)).collect(), _ => return None };
        let g = match t.src.as_ref()? { Item::Struct(s) => &s.generics, Item::Enum(s) => &s.generics, _ => return None };
        let mut with = HashMap::new();
        for (p, a) in g.type_params().zip(inst.into_iter().flatten()) { with.insert(p.ident.to_string(), a.to_token_stream()); }
        // A `V` of theirs is not our `V`.
        let mine = |i: &proc_macro2::Ident| quote::format_ident!("{}", ours(&i.to_string()));
        if any { for p in &g.params { if let GenericParam::Type(syn::TypeParam { ident: i, .. }) | GenericParam::Const(syn::ConstParam { ident: i, .. }) = p { with.insert(i.to_string(), mine(i).to_token_stream()); } } }
        let open: HashSet<String> = if any { g.type_params().map(|p| mine(&p.ident).to_string()).chain(g.const_params().map(|p| mine(&p.ident).to_string())).collect() } else { HashSet::new() };
        let params: Vec<String> = g.lifetimes().map(|_| "'static".to_string()).chain(inst.into_iter().flatten().map(fixed)).chain(g.params.iter().filter_map(|p| match p { GenericParam::Type(t) if any => Some(mine(&t.ident).to_string()), GenericParam::Const(c) if any => Some(mine(&c.ident).to_string()), _ => None })).collect();
        let whole = if params.is_empty() { n.clone() } else { format!("{n}<{}>", params.join(", ")) };
        if let Ok(w) = syn::parse_str::<Type>(&whole) { with.insert("Self".into(), w.to_token_stream()); }
        let (mut each, mut build) = (String::new(), String::new());
        for (i, (v, f)) in vars.iter().enumerate() {
            let names: Vec<String> = f.iter().enumerate().map(|(i, f)| f.ident.as_ref().map_or(i.to_string(), |i| i.to_string())).collect();
            let _ = write!(each, "{v} {{ {} }} => {{ {}{i} }} ", names.iter().enumerate().map(|(k, n)| format!("{n}: f{k}")).collect::<Vec<_>>().join(", "), (0..names.len()).map(|k| format!("f.at(f{k}); ")).collect::<String>());
            let (cfg, v) = v.rfind("] ").map_or(("", v.as_str()), |i| v.split_at(i + 2));
            // Some types can be looked into but not put together again.
            let made = f.iter().map(|f| self.unalias(&t.module, &subst(&f.ty, &with))).all(|t| mentions(&t, &open) || giveable(&t) || matches!(&t, Type::Reference(r) if match &*r.elem { Type::Slice(s) => giveable(&s.elem), _ => false }));
            let _ = write!(build, "{cfg}{i} => {}, ", if made { format!("Some({v} {{ {} }})", names.iter().map(|n| format!("{n}: ::rustlive::or_no!(f.next())")).collect::<Vec<_>>().join(", ")) } else { "None".into() });
            if !made { self.unmade.borrow_mut().push((key.clone(), i as u32)); }
        }
        let head = if any { format!("<{}>", g.params.iter().filter_map(|p| match p { GenericParam::Type(t) => Some(format!("{}: 'static{}", mine(&t.ident), t.bounds.iter().map(|b| format!(" + {}", fixed_text(&renamed(b.to_token_stream(), &with)))).collect::<String>())), GenericParam::Const(c) => Some(format!("const {}: {}", mine(&c.ident), txt(&c.ty))), _ => None }).collect::<Vec<_>>().join(", ")) } else { String::new() };
        let bounds = if any { g.where_clause.as_ref().map(|w| fixed_text(&renamed(w.to_token_stream(), &with))).unwrap_or_default() } else { String::new() };
        Some(Line { id: if any { format!("any {key}") } else if inst.is_some() { format!("inst {key} {whole}") } else { format!("type {key}") }, code: format!("impl{head} rt::App for {whole} {bounds} {{ const KEY: &'static str = {key:?}; fn me() -> &'static rt::Me {{ &crate::__live::ME }} fn each(&self, f: &mut rt::Fields) -> u32 {{ match self {{ {each}}} }} fn build(k: u32, f: &mut rt::Parts) -> Option<Self> {{ match k {{ {build}_ => None }} }} }}"), alt: None })
    }

    /// `#[derive(Default)]` is compiled code.
    fn default(&self, t: &crate::prog::Ty) -> Option<Line> {
        let (attrs, g) = match t.src.as_ref()? { Item::Struct(s) => (&s.attrs, &s.generics), Item::Enum(s) => (&s.attrs, &s.generics), _ => return None };
        if !attrs.iter().any(|a| a.path().is_ident("derive") && txt(a).contains("Default")) || self.p.method(&t.key, "default").is_some() { return None; }
        let whole = if g.params.is_empty() { t.name.clone() } else { format!("{}<{}>", t.name, vec!["'static"; g.params.len()].join(", ")) };
        Some(Line { id: format!("default {}", t.key), code: format!("r.stat(Shim {{ name: {:?}, args: \"\", ret: \"\", full: \"\", n: 0, loose: false, fits: &[], call: |_| Some(::rustlive::own!(<{whole} as ::std::default::Default>::default())) }});", format!("default::{}", t.key.replace("::", "."))), alt: None })
    }
    /// The app's generic types with the parameters they are really used with:
    /// `Table<'src, Alias<'src>>`. Found in the types rustc inferred and in fields.
    fn insts(&self) -> &Vec<(usize, Vec<Type>)> { self.made.get_or_init(|| self.all_insts()) }
    fn all_insts(&self) -> Vec<(usize, Vec<Type>)> {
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
        // Only those have any. And most types are there many times.
        let with: HashSet<&str> = self.p.types.iter().filter(|t| match &t.src { Some(Item::Struct(s)) => !only_lifetimes(&s.generics), Some(Item::Enum(s)) => !only_lifetimes(&s.generics), _ => false }).map(|t| t.name.rsplit("::").next().unwrap()).collect();
        let mut seen = HashSet::new();
        if !with.is_empty() { for c in &self.calls {
            let mut n = None;
            for t in c.params.iter().chain([&c.ret]) { if t.contains('<') && !t.contains('{') && t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| with.contains(w)) {
                let n = n.get_or_insert_with(|| self.names(self.generics(&c.file, (c.line, c.col))));
                if let Some(t) = clean(t, n, false).filter(|t| seen.insert(t.clone())).and_then(|t| syn::parse_str::<Type>(&t).ok()) { f.add("", &t, 0); }
            } }
        } }
        for t in &self.p.types { if self.types.contains(&strip(&t.key)) { for v in &t.variants { for x in &v.ftypes { f.add(&t.module, x, 0); } } } }
        f.1
    }
    /// The same type, written so that it means the same in any module.
    fn qualify(&self, module: &str, t: &Type) -> Type {
        struct Q<'a>(&'a Gen, &'a str);
        impl syn::visit_mut::VisitMut for Q<'_> {
            // `dyn Matcher`: the trait has a place as well.
            fn visit_type_trait_object_mut(&mut self, t: &mut syn::TypeTraitObject) {
                syn::visit_mut::visit_type_trait_object_mut(self, t);
                for b in &mut t.bounds { let syn::TypeParamBound::Trait(b) = b else { continue }; if b.path.leading_colon.is_some() { continue; }
                    let old = b.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
                    let a = b.path.segments.last().unwrap().arguments.clone();
                    // `&mut dyn Write`, where `Write` is what the module calls the one of `std::io`.
                    let k = match self.0.p.trait_key(self.1, &old) { Some(k) => format!("crate::{}", strip(&k)), None => { let s: Vec<String> = old.split("::").map(String::from).collect(); let p = self.0.p.spelled(self.1, &s); if p == old || !p.contains("::") || ["crate", "self", "super"].contains(&p.split("::").next().unwrap()) { continue; } format!("::{p}") } };
                    if let Ok(mut q) = syn::parse_str::<syn::Path>(&k) { q.segments.last_mut().unwrap().arguments = a; b.path = q; } }
            }
            fn visit_type_path_mut(&mut self, t: &mut TypePath) {
                syn::visit_mut::visit_type_path_mut(self, t);
                if t.qself.is_some() || t.path.leading_colon.is_some() || self.1.is_empty() { return; }
                if t.path.segments.len() > 1 {
                    let s: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
                    let p = &self.0.p;
                    if let Some(k) = p.type_at(self.1, &s).map(|i| &p.types[i as usize]).filter(|t| t.src.is_some() && !t.key.contains('.')) { if let Ok(mut q) = syn::parse_str::<syn::Path>(&format!("crate::{}", strip(&k.key))) { q.segments.last_mut().unwrap().arguments = t.path.segments.last().unwrap().arguments.clone(); t.path = q; } }
                    return;
                }
                let n = t.path.segments[0].ident.to_string();
                // `use std::str` does not change what `str` is.
                if n == "str" || prim(&Type::Path(t.clone())) { return; }
                let p = &self.0.p;
                let full = match p.resolve_ty(self.1, &n).map(|i| &p.types[i as usize]).filter(|t| t.src.is_some()) {
                    Some(t) => format!("crate::{}", strip(&t.key)),
                    // `pub type Error = Box<dyn ..>;` in this very module.
                    None if p.alias_of(self.1, &n).map_or(false, |a| a.0 == self.1) => format!("crate::{}", strip(&format!("{}::{n}", self.1))),
                    None => match p.around(self.1).find_map(|m| p.uses.get(m).and_then(|u| u.get(&n))) { Some(u) if !u.starts_with("crate") && !u.starts_with("super") && !u.starts_with("self") => format!("::{u}"),
                        // By way of `use super::*`.
                        None => match p.by_glob(self.1, &n, 0) { Some(u) if u.contains("::") && !["crate", "self", "super"].contains(&u.split("::").next().unwrap()) => format!("::{u}"), _ => return }, _ => return },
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
    fn unalias(&self, module: &str, t: &Type) -> Type { self.unalias_but(module, t, &HashSet::new()) }
    /// In this function an `R` is its type parameter, whatever some other module calls that.
    fn unalias_in(&self, f: &FnE, t: &Type) -> Type { self.unalias_but(&f.scope, t, &crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect()) }
    fn unalias_but(&self, module: &str, t: &Type, own: &HashSet<String>) -> Type {
        struct Un<'a>(&'a Gen, &'a str, &'a HashSet<String>);
        impl syn::visit_mut::VisitMut for Un<'_> {
            fn visit_type_mut(&mut self, t: &mut Type) {
                for _ in 0..8 {
                    let Type::Path(p) = &*t else { break };
                    if p.path.get_ident().map_or(false, |i| self.2.contains(&i.to_string())) { break; }
                    let q: Vec<String> = p.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).collect();
                    if q.len() == 2 && q[0] == "Result" && q[1] == "fmt" { *t = syn::parse_quote!(::std::result::Result<(), ::std::fmt::Error>); break; }
                    if q.len() == 2 && q[0] == "Result" && q[1] == "io" && args(t).len() == 1 { let x = args(t).remove(0); *t = syn::parse_quote!(::std::result::Result<#x, ::std::io::Error>); break; }
                    // `use goods::Items;`, a name another crate of ours has for something.
                    let whole: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                    if p.path.leading_colon.is_none() && (whole.len() > 1 || self.0.p.alias_of(self.1, &q[0]).map_or(true, |a| a.0 != self.1)) { if let Some((m, a)) = self.0.kin.kin_alias(self.1, &whole) {
                        *t = stands_for(a, &args(t), |t| self.0.kin.outward(m, t));
                        continue;
                    } }
                    // `anyhow::Result<T>` is short for `Result<T, anyhow::Error>`, and most
                    // libraries do it like this. For others, rustc rejects the line.
                    if q[0] == "Result" && args(t).len() < 2 {
                        let first = p.path.segments[0].ident.to_string();
                        let p_ = &self.0.p;
                        let from = p_.around(self.1).find_map(|m| p_.used(m, &first, q.len() > 1).cloned()).unwrap_or(if q.len() > 1 { first } else { String::new() });
                        let mut l: Vec<&str> = from.split("::").filter(|s| !s.is_empty()).chain(p.path.segments.iter().skip(1).map(|_| "Result").take(1)).collect();
                        if l.last() == Some(&"Result") { l.pop(); }
                        // `use std::io::Result;`
                        if matches!(l[..], ["std" | "core", "fmt"]) { *t = syn::parse_quote!(::std::result::Result<(), ::std::fmt::Error>); break; }
                        if args(t).is_empty() { break; }
                        if l[..] == ["std", "io"] { let x = args(t).remove(0); *t = syn::parse_quote!(::std::result::Result<#x, ::std::io::Error>); break; }
                        if l.first().map_or(false, |f: &&str| !matches!(*f, "std" | "core" | "crate" | "self" | "super") && !p_.mods.contains(*f)) {
                            if let Ok(e) = syn::parse_str::<syn::Path>(&format!("::{}::Error", l.join("::"))) { let x = args(t).remove(0); *t = syn::parse_quote!(::std::result::Result<#x, #e>); break; }
                        }
                    }
                    if p.path.leading_colon.is_some() { break; }
                    let Some((m, a)) = self.0.p.alias_of(self.1, &whole.join("::")) else { break };
                    let given = args(t);
                    // The `Result<T>` of some other module is not our `Result<T, E>`.
                    if m != self.1 && given.len() > a.generics.type_params().count() { break; }
                    let n = stands_for(a, &given, |t| if m == self.1 { t.clone() } else { self.0.qualify(m, t) });
                    if txt(&n) == txt(t) { break; }
                    *t = n;
                }
                syn::visit_mut::visit_type_mut(self, t);
            }
        }
        // Our code is in a module below this one, where `super` is something else.
        struct Top<'a>(&'a Gen, &'a str);
        impl syn::visit_mut::VisitMut for Top<'_> {
            fn visit_path_mut(&mut self, p: &mut syn::Path) {
                syn::visit_mut::visit_path_mut(self, p);
                if p.leading_colon.is_some() || p.segments.len() < 2 || !matches!(p.segments[0].ident.to_string().as_str(), "self" | "super") { return; }
                let s: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
                if let Some((n, Ok(mut q))) = self.0.p.from_top(self.1, &s).map(|(at, n)| (n, syn::parse_str::<syn::Path>(&at))) { q.segments.extend(p.segments.iter().skip(n).cloned()); *p = q; }
            }
        }
        let mut t = t.clone();
        syn::visit_mut::VisitMut::visit_type_mut(&mut Top(self, module), &mut t);
        syn::visit_mut::VisitMut::visit_type_mut(&mut Un(self, module, own), &mut t);
        t
    }

    /// The module where the wrappers of a function go. That of `fn join() { fn plain<T>() {} }` is the one around `join`.
    fn home(&self, f: &FnE) -> Option<String> {
        let mut m = f.module.as_str();
        loop { if self.p.mods.contains(m) { return Some(m.into()); } if !self.p.fnames.contains_key(m) { return None; } let f = &self.p.fns[self.p.fnames[m] as usize]; m = &f.module; }
    }
    /// Concrete enough to wrap?
    fn plain(&self, f: &FnE) -> bool {
        let s = &f.sig;
        let me = f.imp.as_ref().map_or(true, |i| only_lifetimes(&i.2));
        me && f.of_trait.is_none() && (f.self_ty.is_none() || f.imp.is_some()) && !f.is_test && !self.p.is_test(&f.module) && s.constness.is_none() && s.unsafety.is_none() && s.abi.is_none() && s.variadic.is_none()
            && s.ident != "main" && !s.generics.params.iter().any(|g| !matches!(g, GenericParam::Lifetime(_))) && !txt(&s.inputs).contains("impl ") && f.body.brace_token.span.open().byte_range().end > 0
    }
    /// For a generic function: its type parameters. What they are, its wrappers know: see `local`.
    fn loose(&self, f: &FnE) -> Option<HashSet<String>> {
        let s = &f.sig;
        if f.self_ty.is_some() && f.imp.is_none() || f.is_test || self.p.is_test(&f.module) || s.constness.is_some() || s.unsafety.is_some() || s.abi.is_some() || s.variadic.is_some() || s.ident == "main" || f.body.brace_token.span.open().byte_range().end == 0 { return None; }
        Some(crate::prog::type_params(f).into_iter().collect())
    }
    fn params(&self, f: &FnE) -> Option<Vec<(String, Type)>> {
        let me = f.imp.as_ref().map(|i| self.unalias_in(f, &i.0)).or_else(|| f.of_trait.as_ref().map(|_| syn::parse_quote!(Self)));
        f.sig.inputs.iter().enumerate().map(|(k, a)| match a {
            FnArg::Receiver(r) if r.colon_token.is_none() => { let t = me.clone()?; let l = r.reference.as_ref().and_then(|r| r.1.as_ref()); Some(("self".into(), match (&r.reference, &r.mutability) { (None, _) => t, (_, None) => syn::parse_quote!(&#l #t), _ => syn::parse_quote!(&#l mut #t) })) }
            // `self: &Arc<Self>`
            FnArg::Receiver(r) => { let t: HashMap<String, TokenStream> = [("Self".to_string(), me.clone()?.to_token_stream())].into(); Some(("self".into(), self.unalias_in(f, &crate::prog::subst(&r.ty, &t)))) }
            FnArg::Typed(t) => Some((if let Some(i) = plain_name(&t.pat) { i } else { format!("arg{k}__") }, self.unalias_in(f, &t.ty))),
        }).collect()
    }
    /// Parameters with a pattern get a name in our copy: what to write around and after them.
    /// `None` if it has to stay as it is, for an attribute that looks at the names.
    fn hidden(&self, f: &FnE) -> Option<(Vec<(usize, String)>, String)> {
        use syn::spanned::Spanned;
        let (mut out, mut then) = (vec![], String::new());
        for (k, a) in f.sig.inputs.iter().enumerate() {
            let FnArg::Typed(t) = a else { continue };
            if plain_name(&t.pat).is_some() || !matches!(&*t.ty, Type::Reference(_)) && crate::prog::whole_again(&t.pat).is_some() { continue; }
            let src = &self.src[&*f.file];
            let at = f.sig.fn_token.span.byte_range().start;
            let from = ["}\n", ";\n", "{\n"].iter().filter_map(|e| src[..at].rfind(e)).max().unwrap_or(0);
            if src[from..at].contains("instrument") { return None; }
            let r = t.pat.span().byte_range();
            if r.is_empty() || src[r.clone()].contains("*/") { return None; }
            out.push((r.start, "/*".into())); out.push((r.end, format!("*/ arg{k}__")));
            if !matches!(&*t.pat, syn::Pat::Wild(_)) { let _ = write!(then, "let {} = arg{k}__; ", &src[r].replace('\n', " ")); }
        }
        Some((out, then))
    }
    fn this(f: &FnE, t: &Type) -> Type { // `Self` has no meaning outside the impl
        let Some(i) = &f.imp else { return t.clone() };
        fn go(t: TokenStream, me: &TokenStream, of: &TokenStream) -> TokenStream { let mut out = TokenStream::new(); let mut it = t.into_iter().peekable(); while let Some(t) = it.next() { match t { TokenTree::Ident(i) if i == "Self" => out.extend(if matches!(it.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':') { of.clone() } else { me.clone() }), TokenTree::Group(g) => out.extend([TokenTree::Group(proc_macro2::Group::new(g.delimiter(), go(g.stream(), me, of)))]), t => out.extend([t]) } } out }
        // `Self::Target`, which this `impl` says itself.
        struct A<'a>(&'a [(String, Type)], usize);
        impl syn::visit_mut::VisitMut for A<'_> { fn visit_type_mut(&mut self, t: &mut Type) { if let Type::Path(p) = t { if p.qself.is_none() && p.path.segments.len() == 2 && p.path.segments[0].ident == "Self" { let n = p.path.segments[1].ident.to_string(); if let (Some(x), true) = (self.0.iter().find(|x| x.0 == n), self.1 < 9) { *t = x.1.clone(); self.1 += 1; return self.visit_type_mut(t); } } } syn::visit_mut::visit_type_mut(self, t); } }
        let mut t = t.clone(); syn::visit_mut::VisitMut::visit_type_mut(&mut A(&i.3, 0), &mut t); let t = &t;
        // `Self::Error` is `<T as TryFrom<X>>::Error`.
        let me = &i.0;
        // `Self::Output` in an `impl IndexMut` is that of `Index`.
        let of = i.1.as_ref().map_or(quote::quote!(<#me>), |t| { let mut t = t.clone(); if let Some(l) = t.segments.last_mut() { match &*l.ident.to_string() { "IndexMut" => l.ident = quote::format_ident!("Index"), "DerefMut" => l.ident = quote::format_ident!("Deref"), "DoubleEndedIterator" | "ExactSizeIterator" | "FusedIterator" => l.ident = quote::format_ident!("Iterator"), _ => {} } } let t = match t.segments.last().map(|l| l.ident.to_string()).as_deref() { Some("Index" | "Deref" | "Iterator") if t.segments.len() == 1 => { let l = t.segments.last().unwrap(); if l.ident == "Iterator" { quote::quote!(::std::iter::#l) } else { quote::quote!(::std::ops::#l) } } _ => t.to_token_stream() }; quote::quote!(<#me as #t>) });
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
            let me = elided(&f.imp.as_ref()?.0);
            return Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, {}));", f.key, native(&format!("{}let x = ::rustlive::or_no!(c.at::<{me}>(0)); let f = ::rustlive::or_no!(c.next()); Some(rt::tell(::std::fmt::{how}::fmt(&*x, rt::pen(&f)?)))", begin(false)))), alt: None });
        }
        let (mut pre, mut e) = (String::new(), vec![]);
        let ret = self.unalias_in(f, &Self::this(f, &self.unalias_in(f, &Self::ret(&f.sig))));
        let tie = ret_borrows(&ret) || self.borrows(f, &ret);
        let ps = self.params(f)?;
        // `impl IntoResponse` is some type. Nobody can say here what it borrows, or how to use an iterator.
        if txt(&ret).contains("impl ") && (txt(&ret).contains("Iterator") || ps.iter().any(|(_, t)| txt(t).contains('&') || self.borrows(f, t))) { return None; }
        let free = |t: &Type| matches!(t, Type::Reference(r) if r.lifetime.as_ref().map_or(true, |l| l.ident == "_"));
        // Without names, the result's lifetime is that of `self`, or of the only reference there is.
        let from = if !self.elides(f, &ret) { None } else if ps.first().map_or(false, |p| p.0 == "self" && free(&p.1)) { Some(0) } else if ps.iter().filter(|p| free(&p.1)).count() == 1 { ps.iter().position(|p| free(&p.1)) } else { None };
        for (i, (_, t)) in ps.iter().enumerate() {
            // With a lifetime that has a name it may end up in another argument.
            let long = if matches!(t, Type::Reference(r) if r.lifetime.as_ref().map_or(false, |l| l.ident != "_")) { For::Ever } else if tie && (all || from == Some(i)) { For::Result } else { For::Call };
            let (s, x) = arg(&Self::this(f, t), i, long)?; pre += &s; e.push(x);
        }
        let name = &f.sig.ident;
        let callee = match &f.imp { None => format!("super::{name}"), Some(i) => match &i.1 { None => format!("<{}>::{name}", elided(&i.0)), Some(t) => format!("<{} as {}>::{name}", elided(&i.0), elided(t)) } };
        let run = tied(&ret, &with_formatter(ps.iter().map(|p| &p.1), format!("{callee}({}){}", e.join(", "), if f.sig.asyncness.is_some() { ".await" } else { "" })), tie);
        let b = begin(tie); let body = if f.sig.asyncness.is_some() { format!("rt::fut(async move {{ {b}{pre}Some({run}) }})") } else { format!("{b}{pre}Some({run})") };
        Some(Line { id: format!("fn {}", f.key), code: format!("r.fns.push(({:?}, {}));", f.key, native(&body)), alt: None })
    }
    /// The function in its new version, compiled outside of the app: it sees what its
    /// module sees, and a method becomes one of a trait that only we know.
    fn over(&self, f: &FnE, lib: &str, bad: &HashSet<String>, base: &Path) -> Option<String> {
        if !self.plain(f) { return None; }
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
        if let Some(im) = &f.imp { if let Some(tr) = &im.1 { let t = &im.0; for (n, _) in &im.3 { let id = quote::format_ident!("{n}"); own.insert(n.clone(), quote::quote!(<#t as #tr>::#id)); } } }
        let go = |t: TokenStream| moved(fixed_up(t, &dir, &own), lib, &here).to_string();
        // The items of its module, which may be inside of the file's.
        let file = module(&self.root, &f.file);
        let inner = f.module.strip_prefix(&file)?;
        let built = std::fs::read_to_string(base.join(f.file.strip_prefix(&self.root).ok()?)).unwrap_or_default();
        let text = self.src.get(&*f.file)?;
        let items = crate::prog::items_of(text, inner)?;
        let (added, more) = crate::prog::added(&built, text, inner);
        let mut out = format!("use {here}::*;\nuse ::rustlive::{{rt::{{self, Reg}}, value::names::*}};\n");
        for i in &items { if let Item::Use(u) = i { let mut u = u.clone(); u.vis = Visibility::Inherited; let _ = writeln!(out, "{}", go(quote::quote!(#u))); } }
        for i in &added {
            // One for every patch would not be one.
            if match i { Item::Static(_) => true, Item::Fn(f) => crate::prog::keeps_state(&f.block), Item::Impl(x) => x.items.iter().any(|i| matches!(i, syn::ImplItem::Fn(f) if crate::prog::keeps_state(&f.block))), _ => false } { return None; }
            let _ = writeln!(out, "{}", go(quote::quote!(#i)));
        }
        let same = |sig: &Signature, b: &syn::Block| *sig == f.sig && *b == *f.body;
        let attrs = items.iter().find_map(|i| match i { Item::Fn(x) if same(&x.sig, &x.block) => Some(x.attrs.clone()), Item::Impl(x) => x.items.iter().find_map(|i| if let syn::ImplItem::Fn(x) = i { if same(&x.sig, &x.block) { Some(x.attrs.clone()) } else { None } } else { None }), _ => None })?;
        // Its own `static COUNT` is the one that the app has, see `inner_static`.
        let mut body = (*f.body).clone();
        let mut there: Vec<syn::Stmt> = vec![];
        for s in &mut body.stmts {
            let syn::Stmt::Item(Item::Static(x)) = &*s else { continue };
            if !crate::prog::has_state(&x.ty) { continue; }
            let key = format!("static {}", format!("{}::{}", f.scope, x.ident).replace("::", "."));
            if !self.p.globals.iter().any(|g| g.fixed && g.module == f.scope && x.ident == g.key.rsplit("::").next().unwrap()) || shape(&x.ty) { return None; }
            let (n, t) = (&x.ident, &x.ty);
            there.push(syn::parse_quote!(let #n: &'static #t = ::rustlive::rt::static_of::<#t>(#key);));
            *s = syn::parse_quote!({});
        }
        body.stmts.splice(0..0, there);
        if crate::prog::keeps_state(&body) { return None; }
        let (sig, body, name) = (&f.sig, &body, &f.sig.ident);
        let l = self.native(f)?;
        let l = mangled(&if !bad.contains(&l.id) { l.code } else { l.alt.filter(|a| !bad.contains(&a.id))?.code });
        // The list of `rejected.txt` is for wrappers. Here the function itself is what counts.
        let mut l = l.replacen(&format!("r.fns.push(({:?}, ", f.key), &format!("r.over.push(({:?}, {}, ", f.key, crate::prog::finger(&f.sig, &f.body, more)), 1);
        match &f.imp {
            None => { let _ = writeln!(out, "{}", go(quote::quote!(#(#attrs)* pub #sig #body))); l = l.replace(&format!("super::{name}("), &format!("self::{name}(")); }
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
    fn has_locals(&self, f: &FnE, bad: &HashSet<String>) -> bool { !bad.contains(&format!("locals {}", f.key)) && self.locals.borrow().get(&f.key).map_or(false, |l| l.iter().any(|l| { let mut x = Some(l); while let Some(l) = x { if !bad.contains(&format!("local {} {}", f.key, l.id)) { return true; } x = l.alt.as_deref(); } false })) }
    /// The function itself, for the `T` at hand: if the interpreter gets stuck, it can run from the start as it was built.
    fn itself(&self, f: &FnE, vars: &[&Var]) -> Option<Line> {
        if f.sig.asyncness.is_some() || f.of_trait.is_some() || self.plain(f) || self.loose(f).is_none() || !self.p.mods.contains(&f.module) { return None; }
        let (from, to) = extent(f); let at = |s: proc_macro2::LineColumn| (s.line, s.column + 1);
        let var = |name: &str, a: At, b: At| vars.iter().filter(|v| v.name == name && a <= (v.line, v.col) && (v.line, v.col) <= b).min_by_key(|v| (v.line, v.col)).map(|v| v.ty.clone());
        let mut params = vec![]; let mut me = None;
        for a in &f.sig.inputs { params.push(match a {
            FnArg::Receiver(r) if r.colon_token.is_none() => { let t = var("self", from, to)?; me = Some(if r.reference.is_some() { let t = t.strip_prefix('&')?; let t = if t.starts_with('\'') { t.split_once(' ')?.1 } else { t }; t.strip_prefix("mut ").unwrap_or(t).to_string() } else { t.clone() }); t }
            FnArg::Typed(t) => { let syn::Pat::Ident(i) = &*t.pat else { return None }; var(&i.ident.to_string(), at(syn::spanned::Spanned::span(&*t.pat).start()), at(syn::spanned::Spanned::span(&*t.ty).start()))? }
            _ => return None,
        }); }
        let ret = match &f.sig.output { ReturnType::Default => "()".to_string(), ReturnType::Type(_, t) => { let s = syn::spanned::Spanned::span(&**t); var("", at(s.start()), at(s.end()))? } };
        let name = f.sig.ident.to_string();
        // What it gives may say nothing about its `T`, and neither may what it takes.
        let turbo = f.sig.generics.params.iter().filter_map(|p| match p { GenericParam::Type(t) => Some(t.ident.to_string()), GenericParam::Const(c) => Some(c.ident.to_string()), _ => None }).collect::<Vec<_>>().join(", ");
        let turbo = if turbo.is_empty() { turbo } else { format!("::<{turbo}>") };
        let path = match (&f.imp, &f.self_ty) {
            (Some(i), Some(t)) => match &i.1 {
                None => { let own: HashMap<String, TokenStream> = crate::prog::type_params(f).iter().map(|t| (t.clone(), quote::format_ident!("{}", ours(t)).to_token_stream())).collect();
                    let l: Vec<String> = args(&i.0).iter().map(|t| txt(&self.qualify(&f.module, &crate::prog::subst(t, &own)))).collect(); if l.is_empty() || l.iter().any(|t| t.contains("dyn ")) { format!("{}::{name}{turbo}", strip(t)) } else { format!("{}::<{}>::{name}{turbo}", strip(t), no_spaces(&l.join(", ")).replace("crate::", "")) } }
                Some(r) => {
                    let l: Vec<String> = r.segments.iter().map(|s| s.ident.to_string()).collect();
                    let n = match &r.segments.last()?.arguments { syn::PathArguments::AngleBracketed(a) => a.args.iter().filter(|a| matches!(a, syn::GenericArgument::Type(_))).count(), _ => 0 };
                    // `use serde_derive::Serialize` is for the macro, and the trait has the same name.
                    let full = self.p.spelled(&f.scope, &l).replacen("_derive::", "::", 1);
                    format!("<{} as {}{}>::{name}", me?, strip(full.trim_start_matches("crate::")), if n == 0 { String::new() } else { format!("<{}>", vec!["_"; n].join(", ")) }) + &turbo
                }
            },
            _ => strip(&f.key) + &turbo,
        };
        let c = Call { file: vars.first()?.file.clone(), line: from.0, col: from.1, end: (0, 0), params, ret, path, wild: false, keeps: false };
        let generics = self.generics(&c.file, (c.line, c.col));
        let _open = Open::new(generics.iter().map(|g| ours(g)).collect());
        self.may_be_large(f);
        let n = self.names(generics);
        self.shim(&c, &n, &format!("fn {}", f.key), false)
    }
    /// The wrappers of `local` for one function: a function with the same type parameters.
    /// The function that says which wrappers a generic one has, for its types.
    fn local_fn(&self, f: &FnE, bad: &HashSet<String>, reg: &mut String) -> String {
        // Whoever calls it says which types those are, even if it does nothing with them.
        if bad.contains(&format!("locals {}", f.key)) || self.plain(f) || self.loose(f).is_none() || f.sig.asyncness.is_some() { return String::new(); }
        let locals = self.locals.borrow(); let empty = vec![];
        let (mut code, mut names, mut lack) = (String::new(), vec![], vec![]);
        for l in locals.get(&f.key).unwrap_or(&empty) {
            let had = names.len();
            if let Some(n) = l.id.strip_prefix("method ").and_then(|n| n.split(' ').next()) { lack.push(n.to_string()); }
            let mut l = Some(l);
            while let Some(x) = l { let id = format!("local {} {}", f.key, x.id); if !bad.contains(&id) { let _ = write!(code, "/*L:{}*/ {}\n", id.replace("*/", "* /"), x.code.replace('\n', " ")); let mut w = x.id.split(' '); if x.id.starts_with("frame ") { break; } names.push(match w.next() { Some("gen") => format!("fn {}", w.next().unwrap_or("")), Some(_) => w.next().unwrap_or("").to_string(), None => continue }); break; } l = x.alt.as_deref(); }
            if names.len() > had { if let Some(n) = names.last() { lack.retain(|x| x != n); } }
        }
        let with: HashMap<String, TokenStream> = crate::prog::type_params(f).iter().map(|t| (t.clone(), quote::format_ident!("{}", ours(t)).to_token_stream())).collect();
        let (mut own, mut theirs) = (apart(&f.sig.generics), f.imp.as_ref().map(|i| &i.2).or(f.of_trait.as_ref().map(|t| &t.1)).map(apart));
        // `C: FromIterator<Self::Item>`: outside of the `impl` nobody knows what `Self` is.
        struct Any; impl syn::visit_mut::VisitMut for Any { fn visit_lifetime_mut(&mut self, l: &mut syn::Lifetime) { if l.ident == "_" { l.ident = quote::format_ident!("some__"); } } }
        struct S<'a>(&'a FnE, bool); impl syn::visit_mut::VisitMut for S<'_> { fn visit_type_mut(&mut self, t: &mut Type) {
            let has = |t: &Type| txt(t).contains("'_"); let had = has(t); *t = Gen::this(self.0, t);
            // The one of an `impl Iterator for Union<'_, T>`, which cannot stand in a `where`.
            if !had && has(t) { self.1 = true; Any.visit_type_mut(t); }
            syn::visit_mut::visit_type_mut(self, t);
        } }
        let mut me = S(f, false); if f.imp.is_some() { for g in [&mut own].into_iter().chain(theirs.as_mut()) { syn::visit_mut::VisitMut::visit_generics_mut(&mut me, g); } }
        if me.1 { own.params.insert(0, syn::parse_quote!('some__)); }
        let (g, ig) = (&own, theirs.as_ref());
        let mut all: Vec<&GenericParam> = ig.iter().flat_map(|g| &g.params).chain(&g.params).collect();
        all.sort_by_key(|p| !matches!(p, GenericParam::Lifetime(_)));
        let params = all.iter().map(|p| { let mut p = (*p).clone(); if let GenericParam::Type(t) = &mut p { t.default = None; t.eq_token = None; } renamed(p.to_token_stream(), &with).to_string() }).collect::<Vec<_>>().join(", ");
        // In a default method, `Self` is one as well.
        let params = if let Some(t) = &f.of_trait {
            let tr = f.key.rsplit_once("::").map_or("", |k| k.0); let a = t.1.params.iter().map(|p| match p { GenericParam::Lifetime(l) => txt(&l.lifetime), GenericParam::Type(t) => ours(&t.ident.to_string()), GenericParam::Const(c) => ours(&c.ident.to_string()) }).collect::<Vec<_>>().join(", ");
            let me = format!("{}: {}crate::{}{}", ours("Self"), if self.p.sized(tr) || txt(&g.where_clause).contains("Self : Sized") { "" } else { "?Sized + " }, strip(tr), if a.is_empty() { a } else { format!("<{a}>") });
            // Lifetimes come first.
            let (l, r): (Vec<&GenericParam>, Vec<&GenericParam>) = all.iter().partition(|p| matches!(p, GenericParam::Lifetime(_)));
            let say = |l: &[&GenericParam]| l.iter().map(|p| { let mut p = (*p).clone(); if let GenericParam::Type(t) = &mut p { t.default = None; t.eq_token = None; } renamed(p.to_token_stream(), &with).to_string() }).collect::<Vec<_>>();
            say(&l).into_iter().chain([me]).chain(say(&r)).collect::<Vec<_>>().join(", ")
        } else { params };
        // `impl Write`, which has no name there but one here.
        let free = crate::prog::impl_params(f);
        let params = [params].into_iter().filter(|p| !p.is_empty()).chain(free.iter().map(|(t, n)| format!("{}: {}", ours(n), renamed(t.bounds.to_token_stream(), &with)))).collect::<Vec<_>>().join(", ");
        let bounds = ig.iter().filter_map(|g| g.where_clause.as_ref()).chain(&g.where_clause).flat_map(|w| &w.predicates).map(|p| renamed(p.to_token_stream(), &with).to_string()).collect::<Vec<_>>().join(", ");
        // `f: impl Fn(&'a T)`, with an `l: &'a [T]`: that the `T` lives as long, nobody says here.
        let bounds = {
            struct L<'a>(&'a [String], Vec<(String, String)>); impl<'a> syn::visit::Visit<'a> for L<'_> { fn visit_type_reference(&mut self, r: &'a syn::TypeReference) { if let Some(l) = r.lifetime.as_ref().filter(|l| self.0.contains(&l.to_string())) { let l = l.to_string(); for i in crate::prog::idents(r.elem.to_token_stream()) { self.1.push((i, l.clone())); } } syn::visit::visit_type_reference(self, r); } }
            let known: Vec<String> = ig.iter().chain([&g]).flat_map(|g| g.lifetimes().map(|l| l.lifetime.to_string())).collect(); let mut l = L(&known, vec![]);
            for g in ig.iter().chain([&g]) { syn::visit::Visit::visit_generics(&mut l, g); } for (t, _) in &free { syn::visit::Visit::visit_type_impl_trait(&mut l, t); }
            let of = crate::prog::type_params(f); let mut l: Vec<String> = l.1.into_iter().filter(|x| of.contains(&x.0) && x.0 != "Self").map(|x| format!("{}: {}", ours(&x.0), x.1)).collect(); 
            // `State<'t, 'e>`, a `struct State<'t, 'e: 't>`: the same.
            struct W<'a>(&'a Gen, &'a str, &'a [String], Vec<String>); impl<'a> syn::visit::Visit<'a> for W<'_> { fn visit_type(&mut self, t: &'a Type) {
                if let Type::Path(p) = t { if let (Some(syn::PathArguments::AngleBracketed(a)), Some(i)) = (p.path.segments.last().map(|s| &s.arguments), self.0.p.said(&self.0.p.full_names(self.1, t))) {
                    let g = match &self.0.p.types[i as usize].src { Some(Item::Struct(s)) => Some(&s.generics), Some(Item::Enum(s)) => Some(&s.generics), _ => None };
                    let given: Vec<String> = a.args.iter().filter_map(|a| if let syn::GenericArgument::Lifetime(l) = a { Some(l.to_string()) } else { None }).collect();
                    if let Some(g) = g { let names: Vec<String> = g.lifetimes().map(|l| l.lifetime.to_string()).collect(); if names.len() == given.len() { for l in g.lifetimes() { for b in &l.bounds { let at = |n: String| names.iter().position(|x| *x == n).map(|i| &given[i]).filter(|l| self.2.contains(l)); if let (Some(x), Some(y)) = (at(l.lifetime.to_string()), at(b.to_string())) { self.3.push(format!("{x}: {y}")); } } } } }
                } }
                syn::visit::visit_type(self, t);
            } }
            let mut w = W(self, &f.module, &known, vec![]); if let Some(i) = &f.imp { syn::visit::Visit::visit_type(&mut w, &i.0); } syn::visit::Visit::visit_signature(&mut w, &f.sig); for g in ig.iter().chain([&g]) { syn::visit::Visit::visit_generics(&mut w, g); } l.extend(w.3);
            if let (true, Some(i)) = (me.1, &f.imp) { l.extend(crate::prog::idents(i.0.to_token_stream()).into_iter().filter(|i| of.contains(i)).map(|i| format!("{}: 'some__", ours(&i)))); }
            l.sort(); l.dedup(); if !bounds.is_empty() { l.insert(0, bounds); } l.join(", ")
        };
        names.sort(); names.dedup(); lack.retain(|x| !names.contains(x)); lack.sort(); lack.dedup();
        let _ = write!(reg, "r.local({:?}, &{names:?}, &{lack:?});", f.key);
        // Only the values themselves know what it is.
        let of = if free.is_empty() { String::new() } else {
            struct R<'a>(&'a [(syn::TypeImplTrait, String)]);
            impl syn::visit_mut::VisitMut for R<'_> { fn visit_type_mut(&mut self, t: &mut Type) { if let Type::ImplTrait(i) = t { let s = txt(i); if let Some((_, n)) = self.0.iter().find(|x| txt(&x.0) == s) { *t = syn::parse_str(&ours(n)).unwrap(); return; } } syn::visit_mut::visit_type_mut(self, t); } }
            let given = f.sig.inputs.iter().filter_map(|a| if let FnArg::Typed(a) = a { Some(&*a.ty) } else { None }).filter(|t| txt(t).contains("impl ")).map(|t| { let mut t = t.clone(); syn::visit_mut::VisitMut::visit_type_mut(&mut R(&free), &mut t); format!("_: &{}", renamed(t.to_token_stream(), &with)) }).collect::<Vec<_>>().join(", ");
            let names = crate::prog::type_params(f).iter().chain(free.iter().map(|x| &x.1)).map(|t| ours(t)).collect::<Vec<_>>().join(", ");
            format!("/*L:locals {}*/ pub(crate) fn {name}_of<{params}>({given}) -> fn(&mut Reg) where {bounds} {{ {name}::<{names}> }}\n", f.key, name = local_name(&f.key))
        };
        format!("/*L:locals {}*/ pub(crate) fn {}<{params}>(r: &mut Reg) where {bounds} {{\n{code}}}\n{of}", f.key, local_name(&f.key))
    }
    fn entry(&self, f: &FnE, bad: &HashSet<String>) -> Option<Line> {
        // `Self` of a default method can be a `str`, or any `dyn Trait`.
        let sized = if f.of_trait.is_some() && matches!(f.sig.inputs.first(), Some(FnArg::Receiver(r)) if r.reference.is_some()) { " && ::rustlive::any::Any::known(&*self)" } else { "" };
        if let Some(how) = f.key.split("::fmt@").nth(1) {
            let (k, _) = (&f.key, how);
            let b = f.sig.inputs.iter().nth(1).and_then(|a| if let FnArg::Typed(t) = a { if let syn::Pat::Ident(i) = &*t.pat { Some(i.ident.to_string()) } else { None } } else { None })?;
            // `impl<T: Display> Display for Change<T>`: nobody says that the `T` lives forever, and it has its own wrappers.
            let of = crate::prog::type_params(f);
            if !of.is_empty() {
                let with = if self.has_locals(f, bad) { format!(".with(__live_here::{}::<{}>)", local_name(&f.key), of.join(", ")) } else { String::new() };
                return Some(Line { id: format!("entry {k}"), code: format!("if crate::__live::on({k:?}){sized} {{ use ::rustlive::{{rt, value::names::*}}; let mut e__ = rt::begin(&crate::__live::ME, {k:?}){with}; e__.give(rt::Of::lend(&*self, true)); e__.give(::rustlive::lent!(unsafe {{ &mut *({b} as *mut ::std::fmt::Formatter<'_> as *mut ::std::fmt::Formatter<'static>) }}, false)); return e__.end(|v| Some(rt::told(&v))); }}"), alt: None });
            }
            return Some(Line { id: format!("entry {k}"), code: format!("if crate::__live::on({k:?}){sized} {{ use ::rustlive::{{rt, value::names::*}}; let mut e__ = rt::begin(&crate::__live::ME, {k:?}); e__.give({}); e__.give(::rustlive::lent!(unsafe {{ &mut *({b} as *mut ::std::fmt::Formatter<'_> as *mut ::std::fmt::Formatter<'static>) }}, false)); return e__.end(|v| Some(rt::told(&v))); }}", see(&f.imp.as_ref()?.0, &format!("unsafe {{ &*rt::erase::<_, {}>(self as *const _) }}", fixed(&f.imp.as_ref()?.0)), "true")), alt: None });
        }
        if !self.known(f) { return None; }
        let loose = if self.plain(f) { HashSet::new() } else { self.loose(f)? };
        let (mut a, mut before) = (vec![], String::new());
        self.hidden(f)?;
        for (k, x) in f.sig.inputs.iter().enumerate() { if let FnArg::Typed(t) = x { if plain_name(&t.pat).is_none() && !matches!(&*t.ty, Type::Reference(_)) { if let Some(e) = crate::prog::whole_again(&t.pat) { let _ = write!(before, "let arg{k}__ = {e}; "); } } } }
        for (k, (n, t)) in self.params(f)?.into_iter().enumerate() {
            let t = Self::this(f, &t);
            // A parameter called `data` would lose against our own `data`.
            let mine = |n: &str| ["fn", "const", "static"].iter().any(|k| include_str!("value.rs").lines().any(|l| l.strip_prefix("pub ").and_then(|l| l.strip_prefix(k)).and_then(|l| l.strip_prefix(' ')).and_then(|l| l.strip_prefix(n)).map_or(false, |r| r.starts_with(['(', '<', ':']))));
            let n = if mine(&n) { let _ = write!(before, "let __{n} = {n}; "); format!("__{n}") } else { n };
            a.push(match &t {
                Type::Reference(r) if dynamic(&r.elem) => format!("::rustlive::own!(unsafe {{ rt::Of::recast::<{}>({n}) }})", forever(&t)),
                // It may be a `Self` without a size.
                Type::Reference(r) if f.of_trait.is_some() && k == 0 && n == "self" => format!("::rustlive::any::Any::{}({n})", if r.mutability.is_some() { "me_mut" } else { "me" }),
                Type::Reference(r) if mentions(&t, &loose) || txt(&t).contains("impl ") => format!("::rustlive::any::Shape::to_v(&{}*{n})", if r.mutability.is_some() { "mut " } else { "" }),
                // What is read of it is gone, also if it is a `&[u8]`.
                t if streams(f, t) => format!("::rustlive::any::as_it_is({n})"),
                t if mentions(t, &loose) || txt(t).contains("impl ") => format!("::rustlive::any::Shape::to_v({n})"),
                Type::Reference(r) => {
                    let (e, mu) = (&*r.elem, r.mutability.is_some());
                    if matches!(e, Type::TraitObject(_) | Type::ImplTrait(_)) { return None; }
                    if matches!(ty_name(e).as_str(), "str" | "Path" | "OsStr") { if mu { return None; } a.push(if ty_name(e) == "str" { format!("text({n})") } else { ref_v(e, &n) }); continue; }
                    if ty_name(e) == "String" && prim(e) && !mu { a.push(format!("::rustlive::lend!({n}, true)")); continue; }
                    if let (Type::Slice(s), true) = (e, mu) { a.push(format!("::rustlive::any::Shape::to_v(unsafe {{ rt::Of::recast::<&'static mut [{}]>(&mut *{n}) }})", fixed(&s.elem))); continue; }
                    if let Type::Slice(_) = e { a.push(format!("Ext::own(unsafe {{ rt::Of::recast::<{}>({n}) }}, {})", forever(&t), shape_vt(&t))); continue; }
                    let (e, n) = if mu && boxed(e) { unboxed(e, format!("(&mut *{n})")) } else { (e.clone(), n) }; let e = &e;
                    // The value outlives this call; only the name of its lifetime is hidden.
                    let p = format!("unsafe {{ &*rt::erase::<_, {}>({} as *const _) }}", fixed(e), if mu { format!("(&mut *{n})") } else { n.clone() });
                    if mu && !shape(e) && !boxed(e) && (!matches!(e, Type::Reference(_)) || matches!(e, Type::Reference(r) if txt(&r.elem) == "str")) { format!("::rustlive::lent!({p}, false)") } else { see(e, &format!("({p})"), if mu { "false" } else { "true" }) }
                }
                t if self.borrows(f, t) => out_v(t, &format!("unsafe {{ rt::Of::recast::<{}>({n}) }}", forever(t))),
                t => out_v(t, &n),
            });
        }
        let ret = self.unalias_in(f, &Self::this(f, &self.unalias_in(f, &Self::ret(&f.sig))));
        // Only the parts that it does not know are left to the compiled code.
        fn part(t: &Type, v: &str, loose: &HashSet<String>) -> Option<String> {
            if !mentions(t, loose) && !txt(t).contains("impl ") { return from_v(t, v); }
            let a = args(t);
            Some(match (ty_name(t).as_str(), a.as_slice()) {
                ("Option", [x]) if matches!(t, Type::Path(_)) => format!("rt::Of::opt_from({v}, |v| {})", part(x, "v", loose)?),
                ("Result", [x, y]) if matches!(t, Type::Path(_)) => format!("rt::Of::res_from({v}, |v| {}, |v| {})", part(x, "v", loose)?, part(y, "v", loose)?),
                // Whatever the other ways out of this function return.
                _ if matches!(t, Type::ImplTrait(_)) => format!("::rustlive::any::Shape::from_v({v})"),
                _ if txt(t).contains("impl ") || txt(t).contains("dyn ") => return None,
                _ => format!("::rustlive::any::Shape::from_v({v})"),
            })
        }
        let over = goes_over(&ret);
        let conv = part(over.as_ref().unwrap_or(&ret), "v", &loose)?;
        // `static COUNT: AtomicU32` inside of the function has a name only here.
        let inner: String = self.p.globals.iter().filter(|g| g.fixed && g.module == f.scope && f.scope != f.module).map(|g| format!("rt::inner_static(&crate::__live::ME, {:?}, || {}); ", format!("static {}", g.key.replace("::", ".")), see(&g.ty, &format!("(&{})", g.key.rsplit("::").next().unwrap()), "true"))).collect();
        let with = if f.sig.asyncness.is_none() && self.has_locals(f, bad) { let (t, free) = (crate::prog::type_params(f), crate::prog::impl_params(f)); let turbo = if t.is_empty() && free.is_empty() { String::new() } else { format!("::<{}>", t.iter().map(|t| t.as_str()).chain(free.iter().map(|_| "_")).collect::<Vec<_>>().join(", ")) };
            let given = if free.is_empty() { String::new() } else { let all = self.params(f)?; format!("_of{turbo}({})", all.iter().zip(&f.sig.inputs).filter(|x| matches!(x.1, FnArg::Typed(a) if txt(&a.ty).contains("impl "))).map(|x| format!("&{}", x.0.0)).collect::<Vec<_>>().join(", ")) };
            let _ = write!(before, "let with__: fn(&mut ::rustlive::rt::Reg) = __live_here::{}{}; ", local_name(&f.key), if free.is_empty() { turbo } else { given }); ".with(with__)".to_string() } else { String::new() };
        let (gives, a, k) = (a.iter().map(|a| format!("e__.give({a}); ")).collect::<String>(), a.join(", "), &f.key);
        // What it returns may borrow from what it was given.
        let l = if over.is_none() && self.borrows(f, &ret) && !mentions(&ret, &loose) && !txt(&ret).contains("impl ") { (format!("unsafe {{ <{} as rt::Of>::recast(", forever(&ret)), ") }") } else { (String::new(), "") };
        // Everything in a function of its own: this one would need several times the stack, whether it is
        // interpreted or not. Where rustc does not take that, without.
        let flat = f.sig.asyncness.is_some() || bad.contains(&format!("entry {k}"));
        let (open, close, id) = if flat { ("", "", if f.sig.asyncness.is_some() { format!("entry {k}") } else { format!("entry {k} +flat") }) } else { ("return (|| {", "})();", format!("entry {k}")) };
        Some(Line { id, code: if f.sig.asyncness.is_some() { format!("if crate::__live::on({k:?}){sized} {{ {before}{{ use ::rustlive::{{rt, value::names::*}}; {inner}let f = rt::enter_async(&crate::__live::ME, {k:?}, || vec![{a}], |v| {conv}); return {}f.await{}; }} }}", l.0, l.1) } else { format!("if crate::__live::on({k:?}){sized} {{ {open} {before}{{ use ::rustlive::{{rt, value::names::*}}; {inner}let mut e__ = rt::begin(&crate::__live::ME, {k:?}){with}; {gives}return {}; }} {close} }}", if over.is_some() { format!("::rustlive::rt::Either::B(e__.end_iter(|v| {conv}))") } else { format!("{}e__.done(){}", l.0, l.1) }) }, alt: None })
    }
    /// May contain a lifetime, written or not: `Token` can be short for `Token<'src>`.
    fn borrows(&self, f: &FnE, t: &Type) -> bool {
        let x = txt(t);
        x.contains(['\'', '&']) || x.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| self.p.resolve_ty(&f.module, w).map_or(false, |i| match &self.p.types[i as usize].src { Some(Item::Struct(s)) => !s.generics.params.is_empty(), Some(Item::Enum(e)) => !e.generics.params.is_empty(), _ => false }))
    }
    /// What a function says that it takes or gives, where rustc says that it is something we know well.
    fn masks(&self) -> HashSet<String> {
        let mut out = HashSet::new(); let mut at: HashMap<PathBuf, Vec<&Var>> = HashMap::new();
        for v in &self.vars { at.entry(self.file(&v.file)).or_default().push(v); }
        let known = |t: &str| { let t = behind(t); t.starts_with('(') && t.len() > 2 || t.starts_with("std::") && matches!(last_seg(t), "Result" | "Option" | "Vec" | "VecDeque" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet") };
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) {
            let Some(l) = at.get(&*f.file) else { continue }; let (a, b) = extent(f);
            let mut look = |t: &Type, name: &str| {
                let mut t = &self.unalias_in(f, t); while let Type::Reference(r) = t { t = &r.elem; }
                let Type::Path(p) = t else { return }; let n = p.path.segments.last().unwrap().ident.to_string();
                if p.qself.is_some() || known(&format!("std::{n}")) || matches!(n.as_str(), "Self" | "Box") || prim(t) || self.p.type_of(&f.scope, t).is_some() || crate::prog::type_params(f).contains(&n) { return; }
                if l.iter().any(|v| v.name == name && a <= (v.line, v.col) && (v.line, v.col) <= b && known(&v.ty)) { out.insert(n); }
            };
            look(&Self::ret(&f.sig), "");
            for i in &f.sig.inputs { if let FnArg::Typed(i) = i { if let syn::Pat::Ident(n) = &*i.pat { look(&i.ty, &n.ident.to_string()); } } }
        }
        out
    }
    /// Which of these a function is kept in somewhere.
    /// In the source it may have another name: `Arc<FilterFunc>`.
    fn shares(&self) -> &[&'static str] { self.shared.get_or_init(|| ["Rc", "Arc"].into_iter().filter(|n| { let w = format!("{n}<dyn "); self.src.values().any(|t| t.contains(&w)) || self.vars.iter().any(|v| v.ty.contains(&w)) || self.calls.iter().any(|c| c.ret.contains(&w) || c.params.iter().any(|p| p.contains(&w))) }).collect()) }
    /// A boxed function that has to do with a `T` of this function, as its wrappers call it.
    fn boxed_at(&self, f: &FnE, from: &str) -> Option<Type> {
        let generics: HashSet<String> = crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect();
        if f.sig.asyncness.is_some() || f.of_trait.is_some() || self.plain(f) || self.loose(f).is_none() || !self.home(f).is_some() { return None; }
        let n = self.names(generics);
        clean(from, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).filter(|t| dyn_fn(t).is_some())
    }
    /// A `&T`, `&mut T` or `Box<T>` as one of a `dyn Trait`, in a function with that `T`.
    fn widened(&self, f: &FnE, from: &str, to: &str) -> Option<Line> {
        let generics: HashSet<String> = crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect();
        if f.sig.asyncness.is_some() || self.plain(f) || self.loose(f).is_none() || !self.home(f).is_some() { return None; }
        let own: HashSet<String> = generics.iter().map(|g| ours(g)).collect(); let _open = Open::new(own.clone()); self.may_be_large(f); let n = self.names(generics);
        let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok().or_else(|| { let i = t.find("dyn ").filter(|i| !t[..*i].contains(['<', '(']))?; syn::parse_str::<Type>(&format!("{}({})", &t[..i], &t[i..])).ok() }));
        let (a, b) = (t(from)?, t(to)?); if !mentions(&a, &own) { return None; }
        if let (Type::Reference(x), Type::Reference(y)) = (&a, &b) {
            if !dynamic(&y.elem) || dynamic(&x.elem) { return None; }
            let (w, tr, d) = (fixed(&x.elem), dyn_name(&y.elem), fixed(&y.elem)); let fit = fits(&x.elem, "(&v)", true)?;
            if y.mutability.is_none() { return Some(Line { id: format!("as & {tr} {w}"), code: format!("r.dyns.push(({tr:?}, |v| if {fit} {{ ::rustlive::arg!({w}; v, false).map(|a| rt::Of::own(unsafe {{ &*::rustlive::any::stay(a) }} as &({d}))) }} else {{ None }}));"), alt: None }); }
            // Nobody finds one that is only of this type for one `T`.
            if mentions(&b, &own) { return None; }
            let (pre, e) = arg(&a, 0, For::Call)?; let fit = fits(&x.elem, "v", true)?;
            return Some(Line { id: format!("as &mut {tr} {w}"), code: format!("r.muts.push((::core::any::TypeId::of::<{d}>(), |v| {fit}, |c, out| {{ {pre}let r = {e}; unsafe {{ (out as *mut *mut ({d})).write(rt::Of::recast::<*mut ({d})>(r as &mut ({d}))) }}; Some(()) }}));"), alt: None });
        }
        if !matches!(ty_name(&a).as_str(), "Box" | "Rc" | "Arc") || ty_name(&a) != ty_name(&b) { return None; }
        let (w, key, b) = (fixed(args(&a).first()?), box_key(&b), fixed(&b)); let p = match ty_name(&a).as_str() { "Rc" => "::std::rc::Rc", "Arc" => "::std::sync::Arc", _ => "::std::boxed::Box" };
        Some(Line { id: format!("as {key} {w}"), code: format!("r.boxes.push(({key:?}, |v| if ::rustlive::fits!({w}; &v, false) {{ ::rustlive::take!({w}; v).map(|x| rt::Of::own({p}::new(x) as {b})) }} else if rt::is::<{p}<{w}>>(&v) {{ ::rustlive::take!({p}<{w}>; v).map(|x| rt::Of::own(x as {b})) }} else {{ None }}));"), alt: None })
    }
    /// Function pointers: calling the ones that compiled code has, and making them
    /// from our functions wherever one is used as a value.
    fn pointers(&self) -> Vec<(String, Line)> {
        struct B(Vec<Type>);
        impl<'a> syn::visit::Visit<'a> for B { fn visit_type(&mut self, t: &'a Type) { if let Type::BareFn(f) = t { if f.unsafety.is_none() && f.abi.is_none() { self.0.push(t.clone()); } } syn::visit::visit_type(self, t); } }
        let (mut all, mut boxes): (BTreeMap<String, Type>, BTreeMap<String, Type>) = Default::default();
        let mut add = |module: &str, t: &Type| { let mut b = B(vec![]); syn::visit::Visit::visit_type(&mut b, &self.qualify(module, &self.unalias(module, t))); for t in b.0 { all.entry(fn_norm(&t)).or_insert(t); } };
        for t in self.p.types.iter().filter(|t| t.src.is_some() && self.p.mods.contains(&t.module) && !self.p.is_test(&t.module)) { for v in &t.variants { for x in &v.ftypes { add(&t.module, x); } } }
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { for a in &f.sig.inputs { if let FnArg::Typed(a) = a { add(&f.module, &a.ty); } } add(&f.module, &Self::ret(&f.sig)); }
        // And whatever rustc saw being called that way.
        let n = self.names(HashSet::new());
        // `&(dyn Fn(&str) + Send)` as a `&dyn Fn(&str)`: we still have the first one, when somebody calls it.
        for c in self.coerced.iter().filter(|c| c.0.contains("dyn ") && c.1.contains("dyn ")) { if let Some(t) = clean(&c.0, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).map(pointed).filter(|t| dyn_fn(t).is_some()) { boxes.entry(fixed(&t)).or_insert(t); } }
        for c in &self.coerced { let t = if c.1 == "()" { &c.0 } else if c.1 != "*" && !c.1.contains("dyn ") { &c.1 } else { continue }; if let Some(t) = clean(t, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) { if dyn_fn(&t).is_some() { boxes.entry(fixed(&t)).or_insert(t); } else { add("", &t); } } }
        // `number.parse(text)`: a function that is the object of somebody's trait. rustc says which one it is.
        let mut objects: Vec<(String, String)> = vec![];
        for c in self.calls.iter().filter(|c| c.path.starts_with('<') && !c.path.contains(" as std::")) { if let Some((f, _)) = c.params.first().filter(|p| fn_item(behind(p)).is_some()).and_then(|p| behind(p).rsplit_once(" {")) { if let Some(t) = clean(f, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) { let k = c.params[0].rsplit_once('{').and_then(|x| self.own_key(x.1.trim_end_matches('}'))); if let Some(k) = k { objects.push((k, fn_norm(&self.qualify("", &self.unalias("", &t))))); } add("", &t); } } }
        let mut out: Vec<(String, Line)> = boxes.values().flat_map(|t| boxed_calls(t, self.shares())).map(|l| (String::new(), l)).collect();
        if all.is_empty() { return out; }
        // Functions named somewhere without being called.
        struct U(Vec<Vec<String>>);
        impl<'a> syn::visit::Visit<'a> for U {
            fn visit_expr_call(&mut self, c: &'a syn::ExprCall) { if !matches!(&*c.func, syn::Expr::Path(_)) { syn::visit::Visit::visit_expr(self, &c.func); } for a in &c.args { syn::visit::Visit::visit_expr(self, a); } }
            fn visit_expr_path(&mut self, p: &'a syn::ExprPath) { self.0.push(p.path.segments.iter().map(|s| s.ident.to_string()).collect()); }
        }
        let mut used = BTreeSet::new();
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { let mut u = U(vec![]); syn::visit::Visit::visit_block(&mut u, &f.body); for s in u.0 { let n = s.len(); let of = || { let of = &s[..n.checked_sub(1).filter(|n| *n > 0)?]; let t = if of == ["Self"] { f.self_ty.clone()? } else { self.p.types[self.p.type_at(&f.scope, of)? as usize].key.clone() }; self.p.method(&t, &s[n - 1]) }; if let Some(i) = self.p.resolve_fn(&f.scope, &s).or_else(of) { used.insert(i); } } }
        for (n, t) in &all {
            let Type::BareFn(b) = t else { continue };
            let ret = if let ReturnType::Type(_, t) = &b.output { (**t).clone() } else { syn::parse_quote!(()) };
            // If what comes out borrows from the arguments, they have to stay.
            let given = b.inputs.iter().map(|a| a.ty.clone()).collect::<Vec<_>>();
            let line = |how: For, id: String| { let (pre, e, fit) = args_of(&given, how)?; let x = fixed(t); Some(Line { id, code: format!("r.method(Shim {{ name: \"call!\", args: {n:?}, ret: \"\", full: \"\", n: {}, loose: false, fits: &[rt::Fit::Is(<{x} as ::rustlive::any::Shape>::TABLE, false){fit}], call: |a| {{ {}let a0 = ::rustlive::or_no!(c.get::<{x}>()); {pre}Some({}) }} }});", b.inputs.len() + 1, begin(false), out_v(&ret, &format!("a0({e})"))), alt: None }) };
            if let Some(mut l) = line(For::Call, format!("call {n}")) { l.alt = line(For::Ever, format!("call {n} +ever")).map(Box::new); out.push((String::new(), l)); }
            for f in used.iter().map(|i| &self.p.fns[*i as usize]).filter(|f| f.of_trait.is_none() && f.imp.as_ref().map_or(true, |i| i.1.is_none() && only_lifetimes(&i.2)) && self.p.mods.contains(&f.module) && only_lifetimes(&f.sig.generics)) {
                let Some(ps) = self.params(f) else { continue };
                let as_ptr: Type = { let i = ps.iter().map(|p| &p.1); let r = self.unalias_in(f, &Self::this(f, &Self::ret(&f.sig))); if matches!(&f.sig.output, ReturnType::Default) { syn::parse_quote!(fn(#(#i),*)) } else { syn::parse_quote!(fn(#(#i),*) -> #r) } };
                if fn_norm(&as_ptr) == *n || objects.iter().any(|o| o.0 == f.key && o.1 == *n) { out.push((f.module.clone(), Line { id: format!("pointer {} {n}", f.key), code: format!("r.ptrs.push(({:?}, {n:?}, || ::rustlive::own!({}::{} as {})));", f.key, f.imp.as_ref().map_or("super".into(), |i| format!("<{}>", fixed(&i.0))), f.sig.ident, fixed(t)), alt: None })); }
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
            if of == "Self" || self.p.resolve_ty(&f.scope, of).map_or(false, |i| self.p.types[i as usize].src.is_some() || i < 6) || self.p.alias_of(&f.scope, of).is_some() || self.p.global_of(&f.scope, &s).is_some() { return None; }
            let id = self.p.outside(&f.scope, &s);
            Some(Line { id: format!("value {} {}", f.module, id.replace('\n', " ")), code: format!("r.value({id:?}, {});", value_of(&format!("::rustlive::own!({})", txt(p)))), alt: None })
        }).collect()
    }
    /// Why a function cannot be edited live, in words.
    fn why(&self, f: &FnE, bad: &HashSet<String>) -> String {
        let s = &f.sig;
        if s.ident == "main" || f.is_test { return "main or a test".into(); }
        if s.constness.is_some() || s.unsafety.is_some() || s.abi.is_some() { return "const or unsafe fn".into(); }
        if s.generics.params.iter().any(|g| !matches!(g, GenericParam::Lifetime(_))) || txt(s).contains("impl ") { return if !self.known(f) { "generic function that returns an iterator or trait object".into() } else { "generic function: rejected by rustc or a trait object".into() }; }
        let Some(imp) = f.imp.as_ref().map_or(Some(None), |i| Some(Some(i))) else { return String::new() };
        if imp.map_or(false, |i| !only_lifetimes(&i.2)) { return if !self.known(f) { "method of a generic type that returns an iterator or trait object".into() } else { "method of a generic type: rejected by rustc or a trait object".into() }; }
        if f.self_ty.is_some() && f.imp.is_none() { return "default method of a trait".into(); }
        let Some(p) = self.params(f) else { return "parameter pattern".into() };
        let _ = &p;
        if !self.known(f) {
            return "returns an iterator or trait object".into();
        }
        if bad.contains(&format!("entry {}", f.key)) { return "rejected by rustc".into(); }
        "signature has no conversion".into()
    }
    /// One of the app's own types, or of another crate that can be edited.
    fn named(&self, module: &str, n: &str) -> bool { self.p.resolve_ty(module, n).map_or(false, |i| self.p.types[i as usize].src.is_some()) || self.kin.kin_at(module, &[n.to_string()]).is_some() }
    /// Every type in the signature is one we can hand over. Iterators of `std` have no counterpart here.
    fn known(&self, f: &FnE) -> bool {
        fn names(t: TokenStream, out: &mut Vec<String>) { let mut tick = false; for t in t { let was = tick; tick = matches!(&t, TokenTree::Punct(p) if p.as_char() == '\''); match t { TokenTree::Ident(i) if !was => out.push(i.to_string()), TokenTree::Group(g) => names(g.stream(), out), _ => {} } } }
        if self.params(f).is_none() { return false; }
        let mut r = vec![];
        let ret = self.unalias_in(f, &Self::this(f, &Self::ret(&f.sig)));
        let ret = match &ret { t if goes_over(t).is_some() => { if f.sig.asyncness.is_some() { return false; } goes_over(t).unwrap() } t if ty_name(t) == "Box" => match args(t).first() { Some(Type::TraitObject(o)) => iter_item(&o.bounds).unwrap_or(ret), _ => ret }, _ => ret };
        if txt(&ret).contains("impl ") && txt(&ret).contains("Iterator") { return false; }
        names(ret.to_token_stream(), &mut r);
        if r.iter().any(|n| matches!(n.as_str(), "Iter" | "IterMut" | "IntoIter" | "Keys" | "Values" | "Chars" | "Lines" | "Split" | "Map" | "Filter" | "Item") && !self.named(&f.scope, n)) { return false; }
        true
    }

    /// What rustc knows about every place in the functions of the app, for `sure`: what is
    /// called there, who runs that, and the types. And of which type the variables are.
    /// Whatever is turned into a `dyn Trait` here cannot be once the interpreter has made it.
    fn no_way(&self, f: &FnE, from: &str, to: &str, bad: &HashSet<String>) -> Option<String> {
        if to == "*" { return Some(format!("use of a `{from}`")); }
        // `&dyn Fn(&str) + Send` is how rustc writes a `&(dyn Fn(&str) + Send)`.
        let vague = || syn::parse_str::<Type>(&no_lifetimes(from)).or_else(|e| { let s = no_lifetimes(from); let Some(i) = s.find("dyn ").filter(|i| !s[..*i].contains(['<', '('])) else { return Err(e) }; syn::parse_str::<Type>(&format!("{}({})", &s[..i], &s[i..])) }).map_or(true, |t| mentions(&t, &crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect()));
        // It has its own way for that.
        if to.contains("dyn ") && vague() { if let Some(l) = self.widened(f, from, to) { if self.has_locals(f, bad) && self.locals.borrow().get(&f.key).map_or(false, |x| x.iter().any(|x| x.id == l.id)) && !bad.contains(&format!("local {} {}", f.key, l.id)) { return None; } } }
        if to == "()" {
            let n = self.names(HashSet::new());
            let known = || clean(from.trim_start_matches("&'").split_once(' ').filter(|_| from.starts_with("&'")).map_or(from.trim_start_matches('&'), |x| x.1), &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).map_or(false, |t| match dyn_fn(&t) { Some(_) => self.ways.borrow().contains(&format!("call {}", fixed(&t))), None => !matches!(t, Type::BareFn(_)) || self.ways.borrow().contains(&format!("call {}", fn_norm(&t))) });
            if from.contains("impl ") { return Some(format!("a call of whatever `{from}` is")); }
            let named = || { let _open = Open::new(crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).map(|g| ours(&g)).collect()); from.contains("dyn ") && self.has_locals(f, bad) && self.boxed_at(f, from).map_or(false, |t| { let id = format!("call {}", fixed(&t)); self.locals.borrow()[&f.key].iter().any(|l| l.id == id) && !bad.contains(&format!("local {} {id}", f.key)) }) };
            return (if vague() { !named() } else { !known() }).then(|| format!("a call of whatever a `{from}` is"));
        }
        if !to.contains("dyn ") { return if self.own_key(from).map_or(true, |k| self.p.fnames.get(&k).map_or(true, |i| !crate::prog::type_params(&self.p.fns[*i as usize]).is_empty())) { Some(format!("a `{to}` out of {from}")) } else { None }; }
        let b = to.split_once("dyn ")?.1; let b = b.strip_prefix("for<").and_then(|r| r.split_once("> ")).map_or(b, |r| r.1);
        let tr = last_seg(b.split(['<', '(', ' ', ')', '>', '+', ',']).next()?).to_string();
        let kind = |t: &str| ["std::boxed::Box<", "std::rc::Rc<", "std::sync::Arc<"].iter().any(|p| t.starts_with(p));
        let no = Some(format!("a `dyn {tr}` out of {}", if from.contains("{closure") { "a closure" } else { from }));
        // It was one already, which only says how long it lives.
        if from.split_once("dyn ").map_or(false, |x| no_lifetimes(x.1).starts_with(b.split([' ', ')', '>', '+']).next().unwrap())) { return None; }
        // Interpreters stay where they are.
        // An `F` may be one of our closures as well.
        if to.contains("std::marker::Send") && matches!(tr.as_str(), "Fn" | "FnMut" | "FnOnce") && vague() { return no; }
        if from.contains("{closure") || from.contains("fn(") && from.contains(" {") && matches!(tr.as_str(), "Fn" | "FnMut" | "FnOnce") { return if to.contains("std::marker::Send") && matches!(tr.as_str(), "Fn" | "FnMut" | "FnOnce") { no } else { None }; }
        if to.starts_with("&mut ") || to.contains(" mut (dyn") || matches!(tr.as_str(), "Fn" | "FnMut" | "FnOnce" | "Future" | "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator") && !(vague() && !from.contains("{closure")) || !(kind(to) || to.starts_with('&')) { return None; }
        if to.starts_with('&') && matches!(tr.as_str(), "Debug" | "Display") { return None; }
        let n = self.names(HashSet::new());
        let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok());
        let (Some(a), Some(b)) = (t(from), t(to)) else { return no };
        let of: HashSet<String> = crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1)).collect();
        if mentions(&a, &of) { return no; }
        let ways = self.ways.borrow(); let bare = |t: &Type| { let t = txt(t); t.replace(' ', "").split('<').next().unwrap().trim_start_matches("crate::").to_string() };
        if let (Type::Reference(x), Type::Reference(_)) = (&a, &b) { return if tr == "Error" || ways.contains(&format!("coerce & {tr} {}", fixed(&x.elem))) || ways.contains(&format!("dyn {tr} {}", bare(&x.elem))) { None } else { no }; }
        let w = args(&a).into_iter().next()?; let key = box_key(&b);
        if tr == "Error" || ways.contains(&format!("coerce {key} {}", fixed(&w))) || ways.contains(&format!("box {key} {}", bare(&w))) { None } else { no }
    }
    fn sites(&self, calls: &[Line], bad: &HashSet<String>) -> String {
        // Without the function that makes them, none of these is there.
        let mut all = bad.clone();
        for (k, l) in self.locals.borrow().iter() { if bad.contains(&format!("locals {k}")) { for l in l { let mut x = Some(l); while let Some(l) = x { all.insert(format!("local {k} {}", l.id)); x = l.alt.as_deref(); } } } }
        let bad = &all;
        let by_id: HashMap<&str, &Line> = calls.iter().map(|l| (l.id.as_str(), l)).collect();
        let found = |id: &str| { let mut l = by_id.get(id).copied(); while let Some(x) = l { if !bad.contains(&x.id) { return Some(x); } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } None };
        let some = |id: &str| found(id).is_some();
        let mut fns: HashMap<&Path, Vec<(At, At, &str)>> = HashMap::new();
        for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { fns.entry(&f.file).or_default().push((extent(f).0, extent(f).1, &f.key)); }
        let mut out: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        let mut put = |file: &str, line: At, text: String| { let file = self.file(file); if let Some(f) = fns.get(&*file).and_then(|l| l.iter().filter(|f| f.0 <= line && line <= f.1).max_by_key(|f| f.0)) { out.entry(f.2).or_default().insert(text); } };
        let one = |s: &str| s.replace(['\n', '\t'], " ");
        for (c, n) in self.calls.iter().zip(self.notes.borrow().iter()) {
            if Self::of_fn(c) { if n.local.as_ref().map_or(true, |l| taken(self, l, bad).is_none()) { put(&c.file, (c.line, c.col), format!("o\ta call of whatever a `{}` is", one(behind(&c.params[0]).trim_start_matches("mut ")))); } continue; }
            // `l.sort_by(f)`: we do that, and call the `f`.
            if n.kind == 'i' && c.params.iter().any(|p| !p.contains([':', '{', '<', ' '])) {
                let of = self.generics(&c.file, (c.line, c.col));
                if let Some(f) = Some(()).filter(|_| !of.is_empty()).and_then(|_| self.around(&self.file(&c.file), (c.line, c.col))) { for p in c.params.iter().filter(|p| of.contains(*p)) {
                    if crate::prog::bounds(f).iter().any(|b| b.0 == *p && b.1.iter().any(|b| matches!(&**b, "Fn" | "FnMut" | "FnOnce"))) && !self.locals.borrow().get(&f.key).map_or(false, |l| l.iter().any(|l| l.id.starts_with("method call! ") && l.id.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == p || w == ours(p)) && !bad.contains(&format!("local {} {}", f.key, l.id)))) { put(&c.file, (c.line, c.col), format!("o\ta call of whatever a `{p}` is")); }
                } }
            }
            let in_generic = |l: &str| l.strip_prefix("local ").filter(|l| l.split_once(' ').map_or(false, |l| l.1.starts_with("gen "))).map(String::from);
            let framed = || n.frame.as_ref().filter(|f| !bad.contains(&f.0)).map(|f| f.1.clone());
            // It has to run in here if it gives something of ours with a closure of this function in it: nobody could look into what compiled code makes of that. Or if it keeps a `&mut` to a number.
            let alone = n.kind == 'f' && (c.keeps || n.local.is_some() && self.holds_closure(&c.ret));
            let compiled = || n.local.as_ref().filter(|_| !alone).and_then(|l| if in_generic(l).is_some() { taken(self, l, bad).map(|l| version(&in_generic(&l).unwrap())) } else if l.starts_with("gen ") { found(l).map(|x| version(&x.id)) } else { None });
            let theirs = || { let p = c.params.first().map_or("", |p| behind(p)); p.contains("::") && !p.starts_with(['{', '[', '(', '<']) && !p.starts_with("std::") && !p.starts_with("core::") && !p.starts_with("impl ") && !self.is_app(p) && !p.contains("rustlive") && !matches!(last_seg(&c.path), "deref" | "deref_mut" | "as_ref" | "as_mut" | "borrow" | "borrow_mut" | "clone" | "to_owned" | "to_string" | "eq" | "ne" | "cmp" | "partial_cmp" | "fmt" | "next" | "into_iter" | "poll" | "into") && c.path.starts_with(p.split('<').next().unwrap().rsplit_once("::").map_or("", |x| x.0)) };
            // Only compiled code knows what is behind a `dyn Trait` that was not made right here.
            let hidden = || c.path.starts_with("<dyn ") && { let tr = c.path[5..].split([' ', '<', '>']).next().unwrap(); let f = |at: At| fns.get(&*self.file(&c.file)).and_then(|l| l.iter().filter(|f| f.0 <= at && at <= f.1).max_by_key(|f| f.0)).map(|f| f.2); let me = f((c.line, c.col)); !self.coerced.iter().any(|x| x.2 == c.file && x.1.contains(&format!("dyn {tr}")) && f(x.3) == me) };
            let kind = if n.kind == 'w' && !some(&n.id) { if n.soft && !theirs() && !hidden() { '?' } else { 'g' } } else { n.kind };
            // One of ours for types that it was not compiled for: the interpreter has to do that itself.
            let kind = if c.keeps && matches!(kind, 'w' | '?') { 'g' } else { kind };
            let kind = if n.kind == 'f' && (alone || n.local.as_ref().map_or(false, |l| !some(l))) { 'F' } else { kind };
            // What the language calls by itself, like `next` in a loop, may be ours as well.
            // `.collect()` into a type of ours is a call of its `from_iter`.
            if c.path.contains(" as std::iter::Iterator>::collect::<") { if let Some(k) = self.own_key(&format!("<{} as std::iter::FromIterator>::from_iter", c.ret)) { put(&c.file, (c.line, c.col), format!("c\t{}\t{}\t{}\t{}\tf\t{}\t{}\t{}", c.line, c.col, c.end.0, c.end.1, one(&k), one(&c.params.join(" ; ")), one(&c.ret))); } }
            // `.collect::<Value>()`, with a `FromIterator<T>` and one for pairs: rustc does not say here which one it took.
            let several = c.path.contains(" as std::iter::Iterator>::collect::<") && syn::parse_str::<Type>(&c.ret).ok().and_then(|t| self.p.said(&t)).map_or(false, |t| self.p.every(&self.p.types[t as usize].key, "from_iter").len() > 1) && self.own_key(&format!("<{} as std::iter::FromIterator>::from_iter", c.ret)).is_none();
            if several { put(&c.file, (c.line, c.col), format!("d\ta `{}` out of an iterator, which has several ways to do that", one(&c.ret))); }
            // A generic one is interpreted even if there is a wrapper for the types at hand.
            // Unless there is one for the `T` at hand: `self.ser.serialize_str(v)` with a `S: Serializer`. In there, nobody knows that `T`.
            let at_hand = n.local.as_ref().map_or(false, |l| l.contains(" method ") && !bad.contains(l));
            let abroad = if matches!(kind, 'w' | 'g') { self.own_abroad(&c.path) } else { None };
            let own = if abroad.is_some() { abroad } else if !at_hand && matches!(kind, '?' | 'i' | 'w') && (c.path.starts_with('<') || c.path.contains("::<impl ")) { self.own_into(c).or_else(|| self.own_key(&c.path)).filter(|k| kind != 'w' || /* Its name alone does not say which one. */ self.p.one_of_several(k) || self.p.fnames.get(k).map_or(false, |i| !crate::prog::type_params(&self.p.fns[*i as usize]).is_empty())) } else { None };
            if kind == 'g' && c.path.starts_with("core::fmt::rt::Argument::") { put(&c.file, (c.line, c.col), format!("d\ta text of a `{}` like `{}`", one(c.params.first().map_or("", |p| behind(p))), last_seg(&c.path).trim_start_matches("new_"))); continue; }
            if let Some(k) = own { let which = match (compiled(), framed()) { (None, None) => String::new(), (v, f) => format!("\t{}{}", v.unwrap_or_default(), f.map_or(String::new(), |f| format!("/{f}"))) }; put(&c.file, (c.line, c.col), format!("c\t{}\t{}\t{}\t{}\tf\t{}\t{}\t{}{which}", c.line, c.col, c.end.0, c.end.1, one(&k), one(&c.params.join(" ; ")), one(&c.ret))); continue; }
            let kind = if kind == 'i' && n.local.as_ref().map_or(false, |l| l.contains(" value site!") && bad.contains(l)) { 'g' } else { kind };
            // It has a wrapper of its own there. `=`: nothing else will do, as only that one knows what comes out of it.
            if let Some(l) = n.local.as_ref().filter(|l| l.starts_with("local ") && in_generic(l).is_none() && matches!(kind, '?' | 'g' | 'w')).and_then(|l| taken(self, l, bad)) {
                let open = self.generics(&c.file, (c.line, c.col)); let l = l.strip_prefix("local ").unwrap();
                let only = kind == 'g' || Self::asks(c, &open) || l.split(' ').nth(1) == Some("stat") && as_trait(&c.path).map_or(false, |t| t.0.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| open.contains(w)));
                put(&c.file, (c.line, c.col), format!("c\t{}\t{}\t{}\t{}\t?\t{}\t{}\t{}\t{}{}", c.line, c.col, c.end.0, c.end.1, one(&c.path), one(&c.params.join(" ; ")), one(&c.ret), if only { '=' } else { '~' }, version(l))); continue;
            }
            // In a generic function, its own wrapper is what counts.
            let kind = match &n.local { Some(l) if l.starts_with("next of ") && bad.contains(l) => 'g', Some(l) if kind == '?' && bad.contains(l) && !bad_alt(self, l, bad) => 'g', _ => kind };
            // `.map(Into::into)` of a `T`: by that name there is one for every type.
            let kind = if kind == '?' && c.path.starts_with('<') && c.end.0 == c.line && c.end.1.saturating_sub(c.col) != last_seg(&c.path).len() && ident_like(&c.path) && n.local.as_ref().map_or(true, |l| l.is_empty() || bad.contains(l)) && as_trait(&c.path).map_or(false, |t| !self.is_app(t.1) && { let of = self.generics(&c.file, (c.line, c.col)); t.0.starts_with("impl ") || t.0.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| of.contains(w)) }) { 'g' } else { kind };
            // `let x: T = 0.into()`, with a `T` that only the caller knows.
            let kind = if kind == '?' && last_seg(&c.path) == "into" && c.path.contains(" as std::convert::Into<") && self.generics(&c.file, (c.line, c.col)).contains(&c.ret) && !c.params.iter().any(|p| *p == c.ret) { 'g' } else { kind };
            // `value.into()` with a `T: Into<Value>`: the `From` for it may be in a macro. Only its own wrapper knows.
            let kind = if kind == '?' && last_seg(&c.path) == "into" && c.path.contains(" as std::convert::Into<") && n.local.as_ref().map_or(true, |l| l.is_empty() || bad.contains(l)) && { let of = self.generics(&c.file, (c.line, c.col)); c.params.first().map_or(false, |p| of.contains(p) || p.starts_with("impl ")) } && syn::parse_str::<Type>(&c.ret).ok().and_then(|t| self.p.said(&t)).map_or(false, |t| self.p.types[t as usize].src.is_some()) { 'g' } else { kind };
            // `impl From<A> for B` may be in a macro, and then only rustc has it.
            let kind = if kind == '?' && matches!(last_seg(&c.path), "into") && c.path.contains(" as std::convert::Into<") { let t = c.ret.split('<').next().unwrap(); if self.types.contains(t) && !self.p.froms.contains_key(t) && self.p.tnames.get(t).map_or(true, |i| !self.p.froms.contains_key(&self.p.types[*i as usize].name)) { 'g' } else { kind } } else { kind };
            let kind = if matches!(kind, '?' | 'i') && n.local.as_ref().map_or(true, |l| l.is_empty() || bad.contains(l)) && self.nowhere(c) { 'g' } else { kind };
            // One of ours that is not found by its name: a guess might be the one of another type.
            let kind = if kind == '?' && self.is_app(&c.path) && self.own_key(&c.path).is_none() { 'g' } else { kind };
            // Which of the versions that were compiled, for these very types. `!`: none of them. A generic
            // function has some of its own, for the `T` at hand.
            let which = match (kind, compiled(), framed()) { (_, Some(v), Some(f)) => format!("\t{v}/{f}"), (_, Some(v), None) => format!("\t{v}"), (_, None, Some(f)) => format!("\t/{f}"), ('F', ..) => "\t!".to_string(), _ => String::new() };
            put(&c.file, (c.line, c.col), format!("c\t{}\t{}\t{}\t{}\t{kind}\t{}\t{}\t{}{which}", c.line, c.col, c.end.0, c.end.1, one(if matches!(n.kind, 'f' | 'F') && !n.id.is_empty() { &n.id } else { &c.path }), one(&c.params.join(" ; ")), one(&c.ret)));
        }
        for (from, to, file, line) in &self.coerced {
            if !file.starts_with("src/") { continue; }
            let path = self.file(file); let Some(f) = self.p.fns.iter().filter(|f| *f.file == *path && extent(f).0 <= *line && *line <= extent(f).1).max_by_key(|f| extent(f).0) else { continue };
            if let Some(w) = self.no_way(f, from, to, bad) { put(file, *line, format!("d\t{}", one(&w))); }
            // `Box::new((object, f))` as a `Box<dyn Object>`: a closure of ours cannot be in there.
            // Nor can it be a `dyn Fn` for other threads.
            else if to.contains("dyn ") && (to.contains("std::marker::Send") || !["Fn(", "FnMut(", "FnOnce("].iter().any(|t| to.contains(t))) {
                let of: HashSet<String> = crate::prog::bounds(f).into_iter().filter(|b| b.1.iter().any(|b| matches!(&**b, "Fn" | "FnMut" | "FnOnce"))).map(|b| b.0).collect();
                if from.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| of.contains(w)) { put(file, *line, format!("k\ta `{}` out of {}", one(to), one(from))); }
            }
            // `&Keys(&self.map)` as a `&dyn Debug`: whoever prints that runs its `fmt`, and for a type with parameters that is ours.
            if let (Some(tr), Some(t)) = (["Debug", "Display"].iter().find(|t| to.starts_with('&') && to.contains(&format!("dyn std::fmt::{t}"))), syn::parse_str::<Type>(&no_lifetimes(behind(from)).replace("'{erased}", "'static")).ok().and_then(|t| self.p.said(&t))) {
                let k = format!("{}::fmt@{tr}", self.p.types[t as usize].key);
                if self.p.fnames.get(&k).map_or(false, |i| crate::prog::is_generic(&self.p.fns[*i as usize]) || !crate::prog::impl_params(&self.p.fns[*i as usize]).is_empty()) { put(file, *line, format!("c\t{}\t{}\t{}\t{}\tF\t{}\t\t()", line.0, line.1, line.0, line.1, one(&k))); }
            }
        }
        // `*at = &self.other`, with an `at: &mut &Code`: we have what it points to, and not the reference.
        for f in self.p.fns.iter().filter(|f| self.p.mods.contains(&f.module)) {
            for a in &f.sig.inputs { let FnArg::Typed(a) = a else { continue }; let (Type::Reference(r), syn::Pat::Ident(n)) = (&*a.ty, &*a.pat) else { continue };
                let Type::Reference(x) = &*r.elem else { continue }; if r.mutability.is_none() || x.mutability.is_some() || matches!(&*x.elem, Type::Slice(_) | Type::TraitObject(_)) || txt(&x.elem) == "str" { continue; }
                let (body, n) = (txt(&f.body), n.ident.to_string()); if !body.contains(&format!("* {n} = ")) && !["swap", "replace", "take"].iter().any(|m| body.contains(m)) { continue; }
                put(&format!("src/{}", f.file.strip_prefix(&self.root).unwrap_or(&f.file).display()).replace('\\', "/"), extent(f).0, format!("d\tanother reference out of `{n}`"));
            }
        }
        for v in &self.vars { put(&v.file, (v.line, v.col), format!("v\t{}\t{}\t{}\t{}", v.line, v.col, v.name, one(&v.ty))); }
        let open: HashSet<String> = self.p.fns.iter().flat_map(|f| crate::prog::type_params(f).into_iter().chain(crate::prog::impl_params(f).into_iter().map(|x| x.1))).collect();
        for (f, a, b, t) in &self.moves {
            if let Some(n) = t.strip_prefix('=') { put(f, *a, format!("m\t{n}")); continue; }
            if crate::wide::is(t) { put(f, *a, format!("n\t{}\t{}\t{}\t{}\t{t}", a.0, a.1, b.0, b.1)); continue; }
            if t.contains("mut ") || (!t.starts_with("std::") || t.starts_with("std::option::") || t.starts_with("std::result::")) && t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| open.contains(w)) { put(f, *a, format!("b\t{}\t{}\t{}\t{}", a.0, a.1, b.0, b.1)); }
        }
        let mut s = String::new();
        for (k, l) in out { let _ = writeln!(s, "#{k}"); for x in l { s += &x; s.push('\n'); } }
        // `pub use Colour as Color`: rustc has the one here, and the wrappers the other.
        let two: BTreeSet<(&str, &str)> = self.alias.iter().map(|((_, a), b)| (last_seg(a), last_seg(b))).filter(|(a, b)| a != b && *a != "*" && s.contains(&format!("::{a}"))).collect();
        let two: String = two.iter().map(|(a, b)| format!("=\t{a}\t{b}\n")).collect();
        two + &s
    }
    fn write(&mut self, ws: &Ws, u: &Unit, app: &Path, bad: &HashSet<String>) -> Res<Summary> {
        // They are those of this crate, whatever was written before.
        let masks = self.hidden_std.get_or_init(|| self.masks()).clone(); MASKS.with(|m| *m.borrow_mut() = masks);
        let app = &u.code_in(app);
        // What is left over from an earlier time would count as part of the app.
        let mut wrote: HashSet<PathBuf> = HashSet::new();
        let mut put = |p: &Path, s: &str| { wrote.insert(p.into()); if p.components().any(|c| c.as_os_str() == "__live") { put(p, &mangled(s)) } else { put(p, s) } };
        let dropped = bad.iter().filter(|b| b.starts_with("type ")).map(|b| strip(&b[5..])).collect::<Vec<_>>();
        for d in dropped { if self.types.remove(&d) { self.cache = None; } }
        // A type we cannot rebuild from its fields is not one we can take apart.
        let hopeless: Vec<String> = self.p.types.iter().filter(|t| t.src.is_some() && self.types.contains(&strip(&t.key)) && self.conv(t, None, false).is_none()).map(|t| strip(&t.key)).collect();
        if !hopeless.is_empty() { for h in hopeless { self.types.remove(&h); } self.cache = None; }
        let mark = |l: &Line| format!("/*L:{}*/ {}\n", l.id.replace("*/", "* /"), l.code.replace('\n', " "));
        let ok = |l: &Line| !bad.contains(&l.id);
        let mut sum = Summary { fns: 0, entry: 0, types: 0, calls: 0, consts: 0, dropped: bad.iter().filter(|b| !b.starts_with('!')).count() };
        let mut reg = String::new();
        if self.cache.is_none() { let mut l = vec![]; self.shims(&mut l); self.cache = Some(l); }
        let mut edits: BTreeMap<PathBuf, Vec<(usize, String)>> = BTreeMap::new();
        let mut tail: BTreeMap<String, (String, String)> = BTreeMap::new();
        for t in &self.p.types { if self.types.contains(&strip(&t.key)) { if let Some(l) = self.conv(t, None, false).filter(ok) { sum.types += 1; tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); }
            if let Some(l) = self.default(t).filter(ok) { tail.entry(t.module.clone()).or_default().1.push_str(&mark(&l)); } } }
        // Rustc may have refused some since the last time.
        self.ways.borrow_mut().clear();
        for (m, l) in self.pointers() { let l = if ok(&l) { l } else if let Some(a) = l.alt { if ok(&a) { self.ways.borrow_mut().insert(l.id); } *a } else { l }; if ok(&l) { self.ways.borrow_mut().insert(l.id.clone()); if m.is_empty() { reg += &mark(&l); } else { tail.entry(m).or_default().1.push_str(&mark(&l)); } } }
        // `&T` to `&dyn Trait`, for the traits of the app that are used that way.
        let used: BTreeSet<String> = { struct D(BTreeSet<String>); impl<'a> syn::visit::Visit<'a> for D { fn visit_type_trait_object(&mut self, t: &'a syn::TypeTraitObject) { self.0.insert(dyn_name(&Type::TraitObject(t.clone()))); } } let mut d = D(BTreeSet::new()); for t in &self.p.types { for v in &t.variants { for t in &v.ftypes { syn::visit::Visit::visit_type(&mut d, t); } } } for f in &self.p.fns { syn::visit::Visit::visit_signature(&mut d, &f.sig); } d.0 };
        let mut whole: Vec<(usize, String)> = self.p.types.iter().enumerate().filter(|t| self.types.contains(&strip(&t.1.key))).map(|(i, t)| { let g = match &t.src { Some(Item::Struct(s)) => s.generics.params.len(), Some(Item::Enum(s)) => s.generics.params.len(), _ => 0 }; (i, if g == 0 { t.name.clone() } else { format!("{}<{}>", t.name, vec!["'static"; g].join(", ")) }) }).collect();
        for (i, a) in self.insts() { let t = &self.p.types[*i]; let g = match &t.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => continue }; whole.push((*i, format!("{}<{}>", t.name, g.lifetimes().map(|_| "'static".to_string()).chain(a.iter().map(fixed)).collect::<Vec<_>>().join(", ")))); }
        for (i, w) in whole { let t = &self.p.types[i]; for tr in t.traits.iter().filter(|x| used.contains(*x)) {
            let l = Line { id: format!("dyn {tr} {w}"), code: format!("r.dyns.push(({tr:?}, |v| if ::rustlive::fits!({w}; &v, true) {{ ::rustlive::arg!({w}; v, false).map(|a| ::rustlive::own!(&*rt::Of::stay(a) as &'static dyn {tr})) }} else {{ None }}));"), alt: None };
            if ok(&l) { self.ways.borrow_mut().insert(format!("dyn {tr} {}", t.key)); tail.entry(t.module.clone()).or_default().1.push_str(&mark(&l)); }
        } }
        // There is only one of a `static`, and it is in the app.
        for g in self.p.globals.iter().filter(|g| g.fixed && self.p.mods.contains(&g.module) && !self.p.is_test(&g.module)) {
            let id = format!("static {}", g.key.replace("::", "."));
            let l = Line { id: id.clone(), code: format!("r.value({id:?}, {});", value_of(&see(&g.ty, &format!("(&{})", g.key.rsplit("::").next().unwrap()), "true"))), alt: None };
            if ok(&l) { tail.entry(g.module.clone()).or_default().1.push_str(&mark(&l)); }
        }
        // `Box<dyn Trait>`, wherever the app has one, out of a value of ours.
        let boxes: BTreeMap<String, (String, Type, String)> = {
            struct D(Vec<Type>); impl<'a> syn::visit::Visit<'a> for D { fn visit_type(&mut self, t: &'a Type) { if matches!(ty_name(t).as_str(), "Box" | "Rc" | "Arc") && args(t).first().map_or(false, dynamic) { self.0.push(t.clone()); } syn::visit::visit_type(self, t); } }
            let mut out = BTreeMap::new();
            let mut add = |m: &str, t: &Type| { let mut d = D(vec![]); syn::visit::Visit::visit_type(&mut d, &self.qualify(m, &self.unalias(m, t))); for t in d.0 { let o = args(&t).remove(0); if let Type::TraitObject(b) = &o { if iter_item(&b.bounds).is_none() { out.entry(box_key(&t)).or_insert((dyn_name(&o), t, m.to_string())); } } } };
            for t in &self.p.types { for v in &t.variants { for x in &v.ftypes { add(&t.module, x); } } }
            for f in self.p.fns.iter().filter(|f| !self.p.is_test(&f.module)) { for a in &f.sig.inputs { if let FnArg::Typed(a) = a { add(&f.scope, &a.ty); } } add(&f.scope, &Self::ret(&f.sig)); }
            // What other crates want: `hbs.register_helper("toc", Box::new(Toc))`.
            let n = self.names(HashSet::new());
            for p in self.calls.iter().flat_map(|c| &c.params).filter(|p| p.starts_with("std::boxed::Box<dyn ")) { if let Some(t) = clean(p, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()) { add("", &t); } }
            out
        };
        for (key, (tr, ty, at)) in boxes.iter().filter(|b| b.1.0 != "Error" && self.p.mods.contains(&b.1.2)) {
            let l = Line { id: format!("unbox {key}"), code: format!("r.unbox.push(({tr:?}, |v| ::rustlive::fits!({t}; v, true), |v| ::rustlive::arg!({t}; v, false).map(|a| ::rustlive::own!(&**rt::Of::stay(a) as &'static {}))));", fixed(&{ let mut o = args(ty).remove(0); if let Type::TraitObject(o) = &mut o { o.bounds = o.bounds.iter().filter(|b| matches!(b, syn::TypeParamBound::Trait(t) if t.path.segments.last().map_or(false, |s| s.ident == tr.as_str()))).cloned().collect(); } o }), t = fixed(ty)), alt: None };
            // Where the trait has a name.
            if ok(&l) { tail.entry(at.clone()).or_default().1.push_str(&mark(&l)); }
        }
        for t in self.p.types.iter().filter(|t| self.types.contains(&strip(&t.key)) && matches!(&t.src, Some(Item::Struct(s)) if only_lifetimes(&s.generics)) || self.types.contains(&strip(&t.key)) && matches!(&t.src, Some(Item::Enum(s)) if only_lifetimes(&s.generics))) { for (key, (tr, ty, at)) in boxes.iter().filter(|b| t.traits.contains(&b.1.0)) {
            let g = match &t.src { Some(Item::Struct(s)) => s.generics.params.len(), Some(Item::Enum(s)) => s.generics.params.len(), _ => 0 };
            let at = if self.p.mods.contains(at) { at } else { &t.module };
            let name = if *at == t.module { t.name.clone() } else { format!("crate::{}", strip(&t.key)) };
            let w = if g == 0 { name } else { format!("{name}<{}>", vec!["'static"; g].join(", ")) };
            let l = Line { id: format!("box {key} {w} {tr}"), code: format!("r.boxes.push(({key:?}, |v| if ::rustlive::fits!({w}; &v, false) {{ ::rustlive::take!({w}; v).map(|x| ::rustlive::own!({p}::new(x) as {t})) }} else if rt::is::<{p}<{w}>>(&v) {{ ::rustlive::take!({p}<{w}>; v).map(|x| ::rustlive::own!(x as {t})) }} else {{ None }}));", p = match ty_name(ty).as_str() { "Rc" => "::std::rc::Rc", "Arc" => "::std::sync::Arc", _ => "::std::boxed::Box" }, t = fixed(ty)), alt: None };
            if ok(&l) { self.ways.borrow_mut().insert(format!("box {key} {}", t.key)); tail.entry(at.clone()).or_default().1.push_str(&mark(&l)); }
        } }
        // And those that rustc saw, whichever way they come to the trait.
        let n = self.names(HashSet::new());
        // A closure of ours, or a function, in a box: `Box<dyn Fn(i32) -> i32>`. Whoever has it calls us back.
        for to in self.coerced.iter().filter(|c| (c.0.contains("{closure") || c.0.contains("fn(") && c.0.contains(" {")) && c.1.contains("Fn") && !c.1.contains("std::marker::Send")).map(|c| &c.1).collect::<BTreeSet<_>>() {
            let Some(b) = clean(to, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok()).filter(|b| matches!(ty_name(b).as_str(), "Box" | "Rc" | "Arc") || matches!(b, Type::Reference(r) if r.mutability.is_none() && dynamic(&r.elem))) else { continue };
            let Some((tr, ps, r, _)) = (if let Type::Reference(r) = &b { dyn_fn(&r.elem) } else { args(&b).first().and_then(dyn_fn) }) else { continue };
            let Some(back) = from_v(&r, "v") else { continue };
            let list = ps.iter().enumerate().map(|(k, p)| format!("x{k}: {}", txt(p).replace("'static", "'_"))).collect::<Vec<_>>().join(", ");
            // `&Token<'_>`: it is only lent, for as long as the closure runs.
            let vals = ps.iter().enumerate().map(|(k, p)| if txt(p).contains('\'') { let t = forever(p); to_v(&syn::parse_str(&t).unwrap_or(p.clone()), &format!("(unsafe {{ rt::Of::recast::<{t}>(x{k}) }})")) } else { to_v(p, &format!("x{k}")) }).collect::<Vec<_>>().join(", ");
            // `&|t| t == x`, for as long as the call takes.
            if let Type::Reference(_) = &b {
                let l = Line { id: format!("closure {}", fixed(&b)), code: format!("r.dyns.push(({tr:?}, |v| if matches!(&v, V::Clo(_) | V::FnP(_) | V::Ctor(..)) {{ let f = rt::Kept::new(v); Some(::rustlive::own!(rt::lent_fn(move |{list}| rt::callback(&crate::__live::ME, &f, || vec![{vals}], |v| {back})) as {})) }} else {{ None }}));", forever(&b)), alt: None };
                if ok(&l) { reg += &mark(&l); } continue;
            }
            let (key, p, b) = (box_key(&b), match ty_name(&b).as_str() { "Rc" => "::std::rc::Rc", "Arc" => "::std::sync::Arc", _ => "::std::boxed::Box" }, fixed(&b));
            let l = Line { id: format!("closure {b}"), code: format!("r.boxes.push(({key:?}, |v| if matches!(&v, V::Clo(_) | V::FnP(_) | V::Ctor(..)) {{ let f = rt::Kept::new(v); Some(::rustlive::own!({p}::new(move |{list}| rt::callback(&crate::__live::ME, &f, || vec![{vals}], |v| {back})) as {b})) }} else {{ None }}));"), alt: None };
            if ok(&l) { reg += &mark(&l); }
        }
        for (from, to) in self.coerced.iter().map(|c| (&c.0, &c.1)).collect::<BTreeSet<_>>() {
            if from.contains("{closure") || !to.contains("dyn ") { continue; }
            // `&dyn Fn(&str) + Send` is how rustc writes a `&(dyn Fn(&str) + Send)`.
            let t = |s: &str| clean(s, &n, false).and_then(|t| syn::parse_str::<Type>(&t).ok().or_else(|| { let i = t.find("dyn ").filter(|i| !t[..*i].contains(['<', '('])).unwrap_or(0); syn::parse_str::<Type>(&format!("{}({})", &t[..i], &t[i..])).ok() }));
            let (Some(a), Some(b)) = (t(from), t(to)) else { continue };
            // `&[&id, &name]`, each a `&dyn ToSql`.
            if let (Type::Reference(x), Type::Reference(y)) = (&a, &b) {
                // `&(dyn Fn(&str) + Send)` as a `&dyn Fn(&str)`. What we have may still be the `Arc` around it.
                if y.mutability.is_none() && dynamic(&x.elem) && dynamic(&y.elem) && txt(&x.elem) != txt(&y.elem) {
                    let (d, tr) = (fixed(&x.elem), dyn_name(&y.elem)); let d = if d.contains('+') && !d.starts_with('(') { format!("({d})") } else { d };
                    let mut of = vec![(format!("&'static {d}"), "&**"), (format!("::std::boxed::Box<{d}>"), "&**")]; for (n, p) in [("Rc", "::std::rc::Rc"), ("Arc", "::std::sync::Arc")] { if self.shares().contains(&n) { of.push((format!("{p}<{d}>"), "&**")); } }
                    for (w, get) in of { let l = Line { id: format!("coerce & {tr} {w}"), code: format!("r.dyns.push(({tr:?}, |v| if rt::is::<{w}>(&v) {{ ::rustlive::arg!({w}; v, false).map(|a| ::rustlive::own!({get}rt::Of::stay(a) as {})) }} else {{ None }}));", forever(&b)), alt: None }; if ok(&l) { reg += &mark(&l); } }
                    continue;
                }
                // `&mut out`, a list of ours, as a `&mut dyn Write`.
                if y.mutability.is_some() && dynamic(&y.elem) && !dynamic(&x.elem) {
                    let (Some(fit), Some((pre, e))) = (fits(&x.elem, "v", true), arg(&a, 0, For::Call)) else { continue }; let d = fixed(&y.elem); let (w, tr) = (fixed(&x.elem), dyn_name(&y.elem));
                    let l = Line { id: format!("coerce &mut {tr} {w}"), code: format!("r.muts.push((::core::any::TypeId::of::<{d}>(), |v| {fit}, |c, out| {{ {pre}let r: &mut ({d}) = {e}; unsafe {{ (out as *mut *mut ({d})).write(r) }}; Some(()) }}));"), alt: None };
                    if ok(&l) { self.ways.borrow_mut().insert(l.id.clone()); reg += &mark(&l); }
                    continue;
                }
                if y.mutability.is_some() || !dynamic(&y.elem) || dynamic(&x.elem) || matches!(dyn_name(&y.elem).as_str(), "Debug" | "Display") { continue; }
                let (w, tr) = (fixed(&x.elem), dyn_name(&y.elem));
                let l = Line { id: format!("coerce & {tr} {w}"), code: format!("r.dyns.push(({tr:?}, |v| if {} {{ ::rustlive::arg!({w}; v, false).map(|a| ::rustlive::own!(&*rt::Of::stay(a) as {})) }} else {{ None }}));", fits(&x.elem, "(&v)", true).unwrap_or("false".into()), forever(&b)), alt: None };
                if ok(&l) { self.ways.borrow_mut().insert(l.id.clone()); reg += &mark(&l); }
                continue;
            }
            if !matches!(ty_name(&a).as_str(), "Box" | "Rc" | "Arc") || ty_name(&a) != ty_name(&b) || txt(&a).contains("dyn ") { continue; }
            let Some(w) = args(&a).into_iter().next() else { continue };
            let (key, p) = (box_key(&b), match ty_name(&a).as_str() { "Rc" => "::std::rc::Rc", "Arc" => "::std::sync::Arc", _ => "::std::boxed::Box" });
            let (w, b) = (fixed(&w), fixed(&b));
            let l = Line { id: format!("coerce {key} {w}"), code: format!("r.boxes.push(({key:?}, |v| if ::rustlive::fits!({w}; &v, false) {{ ::rustlive::take!({w}; v).map(|x| ::rustlive::own!({p}::new(x) as {b})) }} else if rt::is::<{p}<{w}>>(&v) {{ ::rustlive::take!({p}<{w}>; v).map(|x| ::rustlive::own!(x as {b})) }} else {{ None }}));"), alt: None };
            if ok(&l) { self.ways.borrow_mut().insert(l.id.clone()); reg += &mark(&l); }
        }
        let mut whole_any: HashSet<&str> = HashSet::new();
        for t in self.p.types.iter().filter(|t| !self.p.is_test(&t.module) && self.p.mods.contains(&t.module)) {
            if !match &t.src { Some(Item::Struct(s)) => !only_lifetimes(&s.generics), Some(Item::Enum(s)) => !only_lifetimes(&s.generics), _ => false } { continue; }
            if let Some(l) = self.conv(t, None, true).filter(ok) { sum.types += 1; whole_any.insert(&t.key); tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); }
        }
        // Those that rustc did not let us open.
        for t in self.p.types.iter().filter(|t| matches!(t.src, Some(Item::Struct(_) | Item::Enum(_))) && !self.p.is_test(&t.module)) { if !whole_any.contains(&*t.key) && !(only_lifetimes(match &t.src { Some(Item::Struct(s)) => &s.generics, Some(Item::Enum(s)) => &s.generics, _ => unreachable!() }) && self.p.mods.contains(&t.module) && self.conv(t, None, false).filter(ok).is_some()) { let _ = write!(reg, "r.closed.insert({:?});", t.key); } }
        for (t, i) in self.unmade.borrow_mut().drain(..).collect::<BTreeSet<_>>() { let _ = write!(reg, "r.unmade.insert(({t:?}, {i}));"); }
        for (t, a) in self.insts() { let t = &self.p.types[*t]; if whole_any.contains(&*t.key) { continue; } if let Some(l) = self.conv(t, Some(a), false).filter(ok) { sum.types += 1; tail.entry(t.module.clone()).or_default().0.push_str(&mark(&l)); } }
        for f in &self.p.fns {
            if self.p.is_test(&f.module) || f.body.brace_token.span.open().byte_range().end == 0 { continue; }
            sum.fns += 1; self.alike(&f.scope, &crate::prog::type_params(f));
            if self.p.mods.contains(&f.module) { for l in self.pattern_values(f) { let t = &mut tail.entry(f.module.clone()).or_default().1; if ok(&l) && !t.contains(&mark(&l)) { t.push_str(&mark(&l)); } } }
            if self.verbose && self.entry(f, bad).filter(ok).is_none() { self.report.borrow_mut().insert(f.key.clone(), self.why(f, bad)); }
            if !self.plain(f) && self.loose(f).is_none() { continue; }
            if let Some(l) = if self.plain(f) { self.native(f) } else { None }.and_then(|l| if ok(&l) { Some(l) } else if bad.contains(&format!("!{}", l.id)) { None } else { l.alt.map(|l| *l).filter(ok) }).filter(|_| self.p.mods.contains(&f.module)) { tail.entry(f.module.clone()).or_default().1.push_str(&mark(&l)); }
            if let Some(home) = self.home(f).filter(|_| !self.plain(f)) { let s = self.local_fn(f, bad, &mut reg); if !s.is_empty() { tail.entry(home).or_default().0.push_str(&s); } }
            if let Some(l) = self.entry(f, bad).filter(ok) { sum.entry += 1;
                let _ = write!(reg, "r.entries.insert({:?});", f.key);
                for g in self.p.globals.iter().filter(|g| g.fixed && g.module == f.scope && f.scope != f.module) { let _ = write!(reg, "r.known.insert({:?});", format!("static {}", g.key.replace("::", "."))); } 
                // `State(db): State<Db>`: only compiled code can open a type of another crate.
                if crate::prog::type_params(f).is_empty() && !txt(&f.sig.inputs).contains("impl ") && self.p.mods.contains(&f.module) { if let Some(ps) = self.params(f) { for (k, a) in f.sig.inputs.iter().enumerate() {
                    let FnArg::Typed(a) = a else { continue };
                    if plain_name(&a.pat).is_some() || matches!(&*a.pat, syn::Pat::Wild(_)) { continue; }
                    let Some(v) = from_v(&Self::this(f, &ps[k].1), "v") else { continue };
                    let l = Line { id: format!("undo {}#{k}", f.key), code: format!("r.undo.insert(\"{}#{k}\", |v| {{ let {} = {v}?; Some(vec![{}]) }});", f.key, txt(&a.pat), crate::lower::names_in(&a.pat).iter().map(|n| format!("::rustlive::any::Shape::to_v({n})")).collect::<Vec<_>>().join(", ")), alt: None };
                    if ok(&l) { tail.entry(f.module.clone()).or_default().1.push_str(&mark(&l)); }
                } } }
                let (around, then) = self.hidden(f).unwrap_or_default();
                let lazy = goes_over(&self.unalias_in(f, &Self::ret(&f.sig))).is_some();
                let e = edits.entry((*f.file).clone()).or_default(); e.extend(around);
                e.push((after_inner(&self.src[&*f.file], f.body.brace_token.span.open().byte_range().end), format!("\n{}{then}{}", mangled_but(&mark(&l), &crate::prog::type_params(f)), if lazy { "::rustlive::rt::Either::A(::rustlive::rt::once(move || {" } else { "" })));
                if lazy { e.push((f.body.brace_token.span.close().byte_range().start, "}))".into())); } }
        }
        let way = NARROW.iter().filter(|n| bad.contains(**n)).count();
        for (file, l) in &self.wide { edits.entry(file.clone()).or_default().extend(l[way].iter().cloned()); }
        reg.push('\n');
        let calls = self.cache.as_ref().unwrap();
        // Many small modules, and every wrapper always in the same one: rustc compiles
        // a module again as soon as one line of it changes or moves.
        let small = |n: usize| (n / 8).next_power_of_two().clamp(8, 256);
        let place = |s: &str, n: usize| { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() as usize % n };
        let mut parts = vec![vec![]; small(calls.len())];
        for l in calls.iter().filter_map(|l| { let mut l = Some(l); while let Some(x) = l { if ok(x) { break; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } l }) { if l.id.starts_with("const") { sum.consts += 1 } else { sum.calls += 1 } let k = place(&l.id, parts.len()); parts[k].push(mark(l)); }
        io(std::fs::write(self.root.parent().unwrap().join("sites.txt"), self.sites(calls, bad)), &self.root)?;
        for (m, _) in &tail { let l = Line { id: format!("module {m}"), code: format!("crate::{}__live_here::register(r);", if matches!(m.as_str(), "lib" | "main") { String::new() } else { format!("{}::", m.trim_start_matches("lib::").trim_start_matches("main::")) }), alt: None }; if ok(&l) { reg += &mark(&l); } }
        // `mod shapes { .. }` in the middle of a file.
        let mut inline: BTreeMap<PathBuf, Vec<(String, usize)>> = BTreeMap::new();
        for (file, text) in &self.src {
            fn go(m: &str, l: &[Item], out: &mut Vec<(String, usize)>) { for i in l { if let Item::Mod(x) = i { if let Some((b, l)) = &x.content { let n = if matches!(m, "lib" | "main") { x.ident.to_string() } else { format!("{m}::{}", x.ident) }; out.push((n.clone(), b.span.close().byte_range().start)); go(&n, l, out); } } } }
            let mut l = vec![];
            if text.contains("mod ") { let mut x = syn::parse_file(text).map_err(|e| e.to_string())?; self.p.cfgs.prune(&mut x, false); go(&module(&self.root, file), &x.items, &mut l); }
            l.retain(|x| tail.contains_key(&x.0));
            if !l.is_empty() { inline.insert(file.clone(), l); }
        }
        let mut here = |m: &str| -> Res<Option<String>> {
            let Some((ty, f)) = tail.get(m) else { return Ok(None) };
            // In a file of its own, so that its lines stay where they are when yours move.
            let p = app.join("__live").join(format!("in_{}.rs", m.replace("::", "_")));
            put(&p, &format!("use super::*;\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::names::*}};\n{ty}pub(crate) fn register(r: &mut Reg) {{\n{f}}}\n"))?;
            Ok(Some(format!("\n#[allow(warnings, clippy::all)]\n#[path = {p:?}]\npub(crate) mod __live_here;\n")))
        };
        for (file, l) in &inline { for (m, at) in l { if let Some(t) = here(m)? { edits.entry(file.clone()).or_default().push((*at, t)); } } }
        let ends: BTreeMap<PathBuf, Option<String>> = edits.keys().map(|f| Ok((f.clone(), here(&module(&self.root, f))?))).collect::<Res<_>>()?;
        for (file, l) in &mut edits {
            let mut s = self.src[file].clone();
            l.sort_by(|a, b| b.0.cmp(&a.0));
            for (at, t) in l.iter() { s.insert_str(*at, t); }
            let m = module(&self.root, file);
            if let Some(Some(t)) = ends.get(file) { s += t; }
            if matches!(m.as_str(), "lib" | "main") { s += "\n// Public, or a patch could not share it with the app.\n#[allow(warnings, clippy::all)]\n#[doc(hidden)]\npub mod __live;\n"; if u.alone.is_some() { s += "#[doc(hidden)]\npub fn __live_main() -> impl ::std::process::Termination { main() }\n"; } }
            // This copy is full of generated code; warnings about it help nobody.
            if matches!(m.as_str(), "lib" | "main") && !s.starts_with("#!/") { s.insert_str(0, "#![allow(warnings)] "); }
            put(&app.join(file.strip_prefix(&self.root).unwrap()), &s)?;
        }
        let mut extra = String::new();
        let uses = |s: &str| self.src.values().any(|t| t.contains(s));
        let toml = ws.toml(u);
        // The settings may be in the workspace, but the crate has to use it.
        let own = std::fs::read_to_string(ws.root.join(&u.at).join("Cargo.toml")).unwrap_or_default();
        let has = |dep: &str| own.lines().map(|l| l.trim_start()).any(|l| l.strip_prefix(dep).map_or(false, |r| r.starts_with([' ', '=', '.'])) || l == format!("[dependencies.{dep}]"));
        if has("sqlx") && toml.contains("postgres") && (uses("query!") || uses("query_as!") || uses("query_scalar!")) {
            let mut a = include_str!("../adapters/sqlx_postgres.rs").to_string();
            for (dep, tag) in [("uuid", "//uuid "), ("chrono", "//chrono "), ("serde_json", "//json ")] { let on = has(dep) && (dep != "serde_json" || toml.contains("\"json\"") && toml.contains("sqlx/json")); if on { a = a.replace(tag, ""); } }
            put(&app.join("__live/sqlx_postgres.rs"), &a)?;
            extra += "mod sqlx_postgres;\n"; reg += "sqlx_postgres::register(r);\n";
        }
        let multi = has("tokio") && (toml.contains("rt-multi-thread") || toml.contains("\"full\""));
        // Another crate may be the one that switched that on, so rustc has to say whether it is there.
        if multi { let l = Line { id: "stay".into(), code: "r.stays(|f| if let Ok(h) = ::tokio::runtime::Handle::try_current() { if h.runtime_flavor() == ::tokio::runtime::RuntimeFlavor::MultiThread { ::tokio::task::block_in_place(|| h.block_on(f)); } });".into(), alt: None }; if ok(&l) { reg += &mark(&l); } }
        for (k, mut l) in parts.into_iter().enumerate() {
            l.sort();
            let l = l.concat();
            put(&app.join(format!("__live/calls_{k}.rs")), &format!("use super::*;\npub(super) fn register(r: &mut Reg) {{\n{l}}}\n"))?;
            let _ = write!(extra, "mod calls_{k};\n"); let _ = write!(reg, "calls_{k}::register(r);\n");
        }
        put(&app.join("__live/mod.rs"), &format!("//! Generated by rustlive. Do not edit.\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::names::*}};\n{extra}fn register(r: &mut Reg) {{\n{reg}}}\n#[inline]\npub fn on(k: &'static str) -> bool {{ static S: ::std::sync::Once = ::std::sync::Once::new(); S.call_once(|| rt::init(&ME, rt::Setup {{ ready: &READY, test: cfg!(test), name: {:?}, at: {:?}, src: {:?}, base: {:?}, kin: &{:?}, rust: {}, register }})); rt::live(&ME, k) }}\npub static ME: rt::Me = rt::Me::new({:?});\n{READY}", ws.title(u), u.at, self.root_src, ws.out.join("base"), u.kin, crate::wide::minor(&rustc_version()), u.name))?;
        let mut l = vec![]; files(&app.join("__live"), &mut l);
        for f in l { if !wrote.contains(&f) { let _ = std::fs::remove_file(f); } }
        Ok(sum)
    }
}
/// `x` and `mut x`, but not `Json(x)`.
fn plain_name(p: &syn::Pat) -> Option<String> { if let syn::Pat::Ident(i) = p { if i.subpat.is_none() { return Some(i.ident.to_string()); } } None }
/// The first place in a function where code may stand: `#![allow(..)]` and `//!` come first.
fn after_inner(s: &str, from: usize) -> usize {
    let (mut at, mut i) = (from, from);
    loop {
        i += s[i..].len() - s[i..].trim_start().len();
        let r = &s[i..];
        let (n, inner) = if r.starts_with("//") { (r.find('\n').unwrap_or(r.len()), r.starts_with("//!")) }
            else if r.starts_with("/*") { (r.find("*/").map_or(r.len(), |n| n + 2), r.starts_with("/*!")) }
            else if r.starts_with("#![") { let (mut deep, mut text, mut n) = (0, false, r.len()); let mut b = r.bytes().enumerate(); while let Some((k, c)) = b.next() { match c { b'\\' if text => { b.next(); } b'"' => text = !text, b'[' if !text => deep += 1, b']' if !text => { deep -= 1; if deep == 0 { n = k + 1; break; } } _ => {} } } (n, true) }
            else { return at };
        i += n; if inner { at = i; }
    }
}
fn only_lifetimes(g: &syn::Generics) -> bool { g.params.iter().all(|p| matches!(p, GenericParam::Lifetime(_))) }
fn strip(k: &str) -> String { k.trim_start_matches("lib::").trim_start_matches("main::").to_string() }
/// Private modules and types become visible to the generated module.
/// The wrappers are in other modules than the types they name. With a library, a
/// patch names them from another crate even.
/// Not if it `clashes`: `use parse::*` would bring a `Result` along that was private until now.
fn widen(l: &[Item], at: &str, top: bool, all: bool, uses: bool, clashes: &dyn Fn(&str, &str) -> bool, out: &mut Vec<(usize, String)>) {
    for i in l {
        if let Some((n, true)) = item_name(i) { if clashes(at, &n) { continue; } }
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
        let (v, s) = match i { Item::Mod(m) => { if let Some((_, l)) = &m.content { widen(l, &format!("{at}::{}", m.ident), false, all, uses, clashes, out); } (&m.vis, m.mod_token.span) } Item::Struct(s) => (&s.vis, s.struct_token.span), Item::Enum(s) => (&s.vis, s.enum_token.span), Item::Type(s) => (&s.vis, s.type_token.span), Item::Const(s) => (&s.vis, s.const_token.span), Item::Trait(s) if s.unsafety.is_none() => (&s.vis, s.trait_token.span), _ => continue };
        match v {
            Visibility::Inherited => out.push((s.byte_range().start, if all { "pub " } else { "pub(crate) " }.into())),
            Visibility::Restricted(r) if all => { out.push((r.pub_token.span.byte_range().start, "pub /*".into())); out.push((r.paren_token.span.close().byte_range().end, "*/".into())); }
            _ => {}
        }
    }
}
/// What it is called, and if only its own module sees it.
fn item_name(i: &Item) -> Option<(String, bool)> {
    let (n, v) = match i { Item::Mod(m) if m.content.is_none() => (&m.ident, &m.vis), Item::Struct(s) => (&s.ident, &s.vis), Item::Enum(s) => (&s.ident, &s.vis), Item::Type(s) => (&s.ident, &s.vis), Item::Const(s) => (&s.ident, &s.vis), Item::Static(s) => (&s.ident, &s.vis), Item::Trait(s) => (&s.ident, &s.vis), Item::Fn(s) => (&s.sig.ident, &s.vis), _ => return None };
    Some((n.to_string(), matches!(v, Visibility::Inherited)))
}
/// Names that are there without a `use`.
const PRELUDE: [&str; 40] = ["Result", "Option", "Some", "None", "Ok", "Err", "Vec", "String", "Box", "ToString", "ToOwned", "Clone", "Copy", "Send", "Sync", "Sized", "Drop", "Fn", "FnMut", "FnOnce", "drop", "AsRef", "AsMut", "Into", "From", "Default", "Iterator", "Extend", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator", "Eq", "PartialEq", "Ord", "PartialOrd", "TryFrom", "TryInto", "FromIterator", "str", "char"];
/// Our names in generated code get an ending that yours do not have: it sits next to your
/// code, and you may well have a `Store`, or a function `ok`, of your own.
/// The app may have an `Ext` of its own. Ours never stands there without what it has: `Ext::lend(..)`.
fn mangled(s: &str) -> String { mangled_but(s, &["Ext".to_string()]) }
/// `HashMap<K, V>` in a function with a `V`: that one is not ours.
fn mangled_but(s: &str, theirs: &[String]) -> String {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let (b, mut out, mut i, mut from) = (s.as_bytes(), String::with_capacity(s.len() + s.len() / 16), 0, 0);
    while i < b.len() {
        match b[i] {
            b'/' if b[i..].starts_with(b"/*") => i += s[i..].find("*/").map_or(b.len() - i, |e| e + 2),
            b'"' => { i += 1; while i < b.len() && b[i] != b'"' { i += if b[i] == b'\\' { 2 } else { 1 }; } i += 1; }
            c if word(c) => {
                let a = i; while i < b.len() && word(b[i]) { i += 1; }
                // A lifetime that is another one for each call, see `clean`.
                if &s[a..i] == "call__" { out.push_str(&s[from..a]); out.push('_'); from = i; continue; }
                let named = a > 0 && matches!(b[a - 1], b'.' | b':' | b'\'') || s[..a].trim_end().ends_with("::");
                let ours = !named && !(theirs.iter().any(|t| *t == s[a..i]) && !s[i..].strip_prefix("::").map_or(false, |r| s[a..i] != *"V" || ["Unit", "Bool", "Int", "F(", "Char", "Str", "S(", "A(", "D(", "Ext", "Clo", "FnP", "Ctor", "It", "Range"].iter().any(|v| r.starts_with(v)))) && match &s[a..i] { "V" | "Ext" | "Vt" | "ERROR" => true, "some" | "none" | "ok" | "err" | "sstr" | "text" | "arr" | "tuple" | "lend_to" | "string" | "error" | "ord" | "data" | "us" | "opt" => b.get(i) == Some(&b'('), _ => false };
                if ours { out.push_str(&s[from..i]); out.push_str("__l"); from = i; }
            }
            _ => i += 1,
        }
    }
    out.push_str(&s[from..]); out
}
pub fn put(p: &Path, s: &str) -> Res<()> { if std::fs::read_to_string(p).map_or(false, |o| o == s) { return Ok(()); } io(std::fs::create_dir_all(p.parent().unwrap()), p)?; io(std::fs::write(p, s), p) }

// ---- the whole thing ----

/// And if there is no need for a patch, or nothing it could have.
pub const NOTHING: &str = "nothing that could be added";
/// What the code uses now and the running app has no compiled code for, as a
/// library that the app can load, and the functions `whole` in their new version.
/// `maybe`: only those that use something that cannot have a wrapper. `before`: where
/// the earlier ones are in memory.
pub fn patch(ws: &Ws, u: &Unit, app: &Running, anchor: u64, before: &[u64], whole: &[&str], maybe: bool, verbose: bool) -> Res<PathBuf> {
    if !crate::patch::HERE { return Err("only on x86-64 Linux".into()); }
    let n = before.len();
    let t = std::time::Instant::now();
    let step = |what: &str| if verbose { eprintln!("[time] {what}: at {:.2} s", t.elapsed().as_secs_f64()) };
    let (out, exe) = (&ws.out, &app.exe);
    let dir = out.join("patch");
    let next = ws.look()?;
    let found = read_dump(&ws.memory(u).join("dump"), &u.code_in(&next))?;
    step("types");
    let mut g = Gen::new(&u.code_in(&next), ws.src(u), u, &std::fs::read_to_string(app.base.join(&u.at).join("cfg.txt")).unwrap_or_default(), found)?;
    g.alias = aliases(ws, u, &next.join(&u.at));
    g.kin = g.p.abroad(&outlines(u, &app.base.join("kin")));
    let base = &app.base.join(&u.at).join("src");
    // Building it again replaces the libraries. What fits those does not fit the app.
    if let Some((f, _)) = app.libs.iter().find(|(f, s)| crate::stamp(f) != *s) { return Err(format!("the app was built again since: {}", f.file_name().unwrap_or_default().to_string_lossy())); }
    let mut have = app.have.get(&u.name).cloned().unwrap_or_default();
    for i in 0..n { let f = dir.join(format!("{i}.rs")); if std::fs::read_to_string(&f).map_or(false, |t| t.starts_with(&format!("// {}\n", u.name))) { ids(&f, &mut have); } }
    let mut lines = vec![]; g.shims(&mut lines);
    let mut bad: HashSet<String> = std::fs::read_to_string(ws.memory(u).join("rejected.txt")).unwrap_or_default().lines().skip(1).map(String::from).collect();
    let args = Kept::read(ws, u, exe)?;
    // The app does not have the types that are new, so nothing outside can name them.
    let mut fresh: HashSet<String> = HashSet::new();
    for (f, now) in &g.src {
        let built = std::fs::read_to_string(base.join(f.strip_prefix(&g.root).unwrap_or(f))).unwrap_or_default();
        if built != *now { fresh.extend(crate::prog::added(&built, now, "").0.iter().filter_map(|i| match i { Item::Struct(x) => Some(x.ident.to_string()), Item::Enum(x) => Some(x.ident.to_string()), _ => None })); }
    }
    if !fresh.is_empty() { for l in &lines { let mut l = Some(l); while let Some(x) = l { if x.code.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| fresh.contains(w)) { bad.insert(x.id.clone()); } l = x.alt.as_deref(); } } }
    step("list of calls");
    let (src, obj) = (dir.join(format!("{n}.rs")), dir.join(format!("{n}.o")));
    let whole: Vec<&FnE> = whole.iter().filter_map(|k| Some(&g.p.fns[*g.p.fnames.get(*k)? as usize])).collect();
    let by_id: HashMap<&str, &Line> = lines.iter().map(|l| (l.id.as_str(), l)).collect();
    let some = |id: &str, bad: &HashSet<String>| { let mut l = by_id.get(id).copied(); while let Some(x) = l { if have.contains(&x.id) || !bad.contains(&x.id) { return true; } l = if bad.contains(&format!("!{}", x.id)) { None } else { x.alt.as_deref() }; } false };
    // Uses a call that rustc does not let us wrap: a new type of yours, say.
    let alone = |f: &FnE, bad: &HashSet<String>| { let (a, b) = extent(f); g.places.borrow().iter().any(|p| p.file == *f.file && a <= p.at && p.at <= b && !p.id.as_ref().map_or(false, |i| some(i, bad))) };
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
            // Interpreted code is only there for the time until this is done. `LIVE_INTERPRET`
            // is to see how far it gets without.
            if maybe && std::env::var_os("LIVE_INTERPRET").is_some() && !stuck(f, &bad) { continue; }
            let id = format!("over {}", f.key);
            // Written once, when it turns out that we need it.
            if overs[k].is_none() { overs[k] = Some(args.lib.as_ref().and_then(|l| g.over(f, l, &bad, base)).map(|t| put(&dir.join(format!("{n}_over_{k}.rs")), &format!("//L:{id}\n{t}")).map(|_| id.clone())).transpose()?); }
            if overs[k] == Some(Some(id.clone())) && !bad.contains(&id) { count += 1; let _ = write!(mods, "#[path = \"{n}_over_{k}.rs\"]\nmod over_{k};\n"); let _ = write!(text, "over_{k}::register(r);\n"); if stuck(f, &bad) { let _ = write!(text, "{{ let l = r.over.last().unwrap(); let s = (l.0, l.1); r.stuck.push(s); }}\n"); } } }
        if count == 0 { return Err(NOTHING.into()); }
        let mut all = format!("// {}\n#![allow(warnings)]\nuse ::rustlive::{{rt::{{self, Reg, Shim}}, value::names::*}};\nmod __live {{ pub static ME: ::rustlive::rt::Me = ::rustlive::rt::Me::new({:?}); }}\n{mods}#[unsafe(no_mangle)]\npub fn rustlive_patch(r: &mut Reg) {{\n__live::ME.set(r.me);\n{text}}}\n", u.name, u.name);
        if let Some(l) = &args.lib { all = outside(&all, l); }
        put(&src, &mangled(&all))?;
        let r = Command::new("rustc").envs(args.env.iter().cloned()).env("RUSTC_BOOTSTRAP", "1").args(["--crate-name", "rustlive_patch", "--crate-type", "lib", "--emit=obj", "--error-format=json", "-Ccodegen-units=1", "-Cdebuginfo=0", "-Zshare-generics=no"]).arg(format!("-Cmetadata=patch{n}")).args(&args.args).arg(&src).arg("-o").arg(&obj).output().map_err(|e| e.to_string())?;
        step("compiling");
        if r.status.success() {
            let so = dir.join(format!("{n}.so"));
            crate::patch::link(&obj, exe, &args.libs, anchor, &before.iter().enumerate().map(|(i, at)| (dir.join(format!("{i}.so")), *at)).collect::<Vec<_>>(), &so)?;
            step("linking");
            return Ok(so);
        }
        let before = bad.len();
        for (l, sum) in String::from_utf8_lossy(&r.stderr).lines().map(|l| (l, false)).chain(String::from_utf8_lossy(&r.stderr).lines().map(|l| (l, true))) {
            let Ok(m) = serde_json::from_str::<serde_json::Value>(l) else { continue };
            if m["level"] != "error" || sums_up(&m) != sum || sum && bad.len() != before { continue; }
            let mut ids = HashSet::new(); blame(&m, Path::new("/"), &mut ids);
            if verbose { for i in &ids { eprintln!("dropped {i}\n  {}", m["rendered"].as_str().unwrap_or("").lines().take(2).collect::<Vec<_>>().join(" ")); } }
            if !about_lifetimes(&m) { bad.extend(ids.iter().filter(|i| !i.starts_with("method next ")).map(|i| format!("!{i}"))); }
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
pub fn warm(ws: &Ws, exe: &Path) { if crate::patch::HERE { if let Ok(k) = Kept::read(ws, ws.main(), exe) { crate::patch::index(exe, &k.libs); } } }
/// The app as it was built and started.
pub struct Running { exe: PathBuf, /** The source as it was built. */ base: PathBuf, /** The wrappers that each crate has. */ have: HashMap<String, HashSet<String>>, /** What we compile against. */ libs: Vec<(PathBuf, Option<crate::Stamp>)> }
impl Running {
    pub fn new(ws: &Ws, base: &str, exe: &Path) -> Running {
        let have = ws.units.iter().map(|u| { let (mut have, mut l) = (HashSet::new(), vec![]); files(&u.code_in(&ws.out.join("app")).join("__live"), &mut l); for f in l { ids(&f, &mut have); } (u.name.clone(), have) }).collect();
        // Only the app's own libraries can change under us.
        let libs = ws.units.iter().filter_map(|u| Kept::read(ws, u, exe).ok()).flat_map(|k| k.args).filter_map(|a| Some(PathBuf::from(a.split_once('=')?.1))).filter(|p| p.starts_with(&ws.out) && p.is_file()).map(|p| { let s = crate::stamp(&p); (p, s) }).filter(|x| x.1.is_some()).collect();
        Running { exe: exe.into(), base: ws.out.join(base), have, libs }
    }
}
fn ids(f: &Path, out: &mut HashSet<String>) { for l in std::fs::read_to_string(f).unwrap_or_default().lines() { if let Some((id, _)) = l.strip_prefix("/*L:").and_then(|l| l.split_once("*/")) { out.insert(id.into()); } } }
/// How the app was compiled: options for rustc, and the libraries it consists of.
/// Which build of each crate this program was made from: `zero2prod` to `-2bef89d49a43a4cb`.
fn built(ws: &Ws, exe: &Path) -> HashMap<String, String> {
    // The same file under two names.
    #[cfg(unix)] fn id(m: &std::fs::Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (m.dev(), m.ino()) }
    #[cfg(not(unix))] fn id(m: &std::fs::Metadata) -> (u64, u64) { (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)) }
    let (args, debug) = (ws.out.join("args"), ws.out.join("target/debug"));
    let main = exe.file_name().and_then(|n| n.to_str()).unwrap_or("").replace('-', "_");
    let names = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok()?))).collect::<Vec<_>>();
    // Cargo gives it a plain name with a hard link.
    let same = std::fs::metadata(exe).ok().map(|m| id(&m));
    let linked = names(&debug.join("deps")).into_iter().find(|(n, m)| n.starts_with(&format!("{main}-")) && !n.contains('.') && Some(id(m)) == same).map(|x| x.0[main.len()..].to_string());
    // Since cargo 1.100, in `build/<package>/<hash>/out`.
    let linked = linked.or_else(|| names(&debug.join("build")).iter().flat_map(|p| names(&debug.join("build").join(&p.0)).into_iter().map(|u| (debug.join("build").join(&p.0).join(&u.0).join("out"), u.0))).find(|(d, _)| names(d).iter().any(|(_, m)| Some(id(m)) == same)).map(|x| format!("-{}", x.1)));
    let Some(x) = linked.filter(|x| args.join(format!("bin-{main}{x}")).exists()).or_else(|| names(&args).into_iter().filter(|x| x.0.starts_with(&format!("bin-{main}-"))).max_by_key(|x| x.1.modified().ok()).map(|x| x.0[4 + main.len()..].to_string())) else { return HashMap::new() };
    let mut todo = vec![args.join(format!("bin-{main}{x}"))];
    let mut out = HashMap::from([(format!("bin {main}"), x)]);
    while let Some(f) = todo.pop() {
        for l in std::fs::read_to_string(f).unwrap_or_default().lines() {
            let Some((_, p)) = l.split_once('=') else { continue };
            let Some((n, id)) = Path::new(p).file_stem().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("lib")).and_then(|n| n.rsplit_once('-')) else { continue };
            let f = args.join(format!("lib-{n}-{id}"));
            if !out.contains_key(n) && f.exists() { out.insert(n.to_string(), format!("-{id}")); todo.push(f); }
        }
    }
    out
}
struct Kept { args: Vec<String>, env: Vec<(String, String)>, lib: Option<String>, libs: Vec<PathBuf> }
impl Kept {
    fn read(ws: &Ws, u: &Unit, exe: &Path) -> Res<Kept> {
        let dir = ws.out.join("args");
        let load = |f: &str| { let f = dir.join(f); io(std::fs::read_to_string(&f), &f).map(|s| s.lines().map(String::from).collect::<Vec<_>>()) };
        // `cargo test` may build other versions of the same crates, with other libraries.
        let which = built(ws, exe);
        let main = exe.file_name().and_then(|n| n.to_str()).unwrap_or("").replace('-', "_");
        let x = which.get(&if u.lib { u.name.clone() } else { format!("bin {main}") }).ok_or_else(|| format!("no record of how {} was compiled", u.name))?;
        let mut all = if u.lib { load(&format!("lib-{}{x}", u.name))? } else { load(&format!("bin-{main}{x}"))? };
        // The crate itself, which is a library to the patch.
        let after = |what: &str| all.windows(2).filter(|w| w[0] == what).map(|w| w[1].clone()).collect::<Vec<_>>();
        let id = after("-C").iter().find_map(|a| a.strip_prefix("extra-filename=").map(String::from)).unwrap_or_default();
        if let (true, Some(d)) = (u.lib, after("--out-dir").first()) { all.extend(["--extern".into(), format!("{0}={d}/lib{0}{id}.rlib", u.name)]); }
        let lib = u.lib.then(|| u.name.clone());
        let (mut args, mut seen, mut dirs) = (vec![], HashSet::new(), vec![]);
        let mut it = all.iter();
        while let Some(a) = it.next() {
            if a.starts_with("--edition") { if seen.insert("--edition") { args.push(a.clone()); } }
            else if a == "--extern" || a == "-L" { if let Some(v) = it.next() { if seen.insert(if a == "-L" { v } else { v.split('=').next().unwrap() }) { args.extend([a.clone(), v.clone()]); if let Some(d) = v.strip_prefix("dependency=") { dirs.push(PathBuf::from(d)); } } } }
        }
        // What the crate uses itself, the patch uses through the crate. Rust looks for that
        // in folders only, and newer versions of cargo do not name these.
        let near: Vec<String> = args.windows(2).filter(|w| w[0] == "--extern").filter_map(|w| Some(format!("dependency={}", Path::new(w[1].split_once('=')?.1).parent()?.display()))).collect();
        for d in near { if !args.contains(&d) { dirs.push(PathBuf::from(&d["dependency=".len()..])); args.extend(["-L".into(), d]); } }
        // Every library that the app could have been built from. Names are unique
        // to a build, so one that was not used does no harm.
        let mut libs = vec![];
        let std = Command::new("rustc").args(["--print", "target-libdir"]).output().map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())).map_err(|e| e.to_string())?;
        dirs.push(std);
        // Since cargo 1.100, every library has a folder, and `-L` does not name them all.
        let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        for p in list(&ws.out.join("target/debug/build")) { for u in list(&p) { let d = u.join("out"); if d.is_dir() && !dirs.contains(&d) { dirs.push(d); } } }
        for d in dirs { for e in std::fs::read_dir(&d).into_iter().flatten().flatten() { let p = e.path(); if p.extension().map_or(false, |x| x == "rlib") { libs.push(p); } } }
        let env = std::fs::read_to_string(dir.join(format!("env-{}{x}", if u.lib { &u.name } else { &main }))).unwrap_or_default().lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Ok(Kept { args, env, lib, libs })
    }
}
/// Generated code for inside of the app, as seen from another crate.
/// The label of a line stays as it is, or its errors would not be recognized.
fn outside(s: &str, lib: &str) -> String {
    let to = format!("::{lib}::");
    s.split_inclusive('\n').map(|l| { let (id, code) = if l.starts_with("/*L:") { l.split_at(l.find("*/").map_or(0, |i| i + 2)) } else { ("", l) }; format!("{id}{}", code.replace("crate ::", "crate::").replace("crate::", &to).replace(&format!("{to}__live::ME"), "crate::__live::ME")) }).collect()
}
const NARROW: [&str; 3] = ["!public imports", "!everything public", "!anything more visible"];
/// Runs before `main`, for tests that were built before the last edit: see `quick.rs`.
/// Somebody has to ask for it, or the linker leaves it out.
const READY: &str = "#[used]\n#[cfg_attr(target_vendor = \"apple\", unsafe(link_section = \"__DATA,__mod_init_func\"))]\n#[cfg_attr(windows, unsafe(link_section = \".CRT$XCU\"))]\n#[cfg_attr(not(any(windows, target_vendor = \"apple\")), unsafe(link_section = \".init_array\"))]\nstatic READY: extern \"C\" fn() = { extern \"C\" fn ready() { rt::ready(on) } ready };\n";
/// This very rustlive, with this rustc.
pub fn who() -> String {
    let me = std::env::current_exe().and_then(|p| p.metadata()).ok().and_then(|m| Some((m.len(), m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos())));
    format!("{} {:x} {}", env!("CARGO_PKG_VERSION"), crate::ws::hash(&me), rustc_version())
}
/// What there is now and was not there when we last asked rustc: a module, a type, a function, or something that a type can do.
/// What it said about that then was without it. A module may have been out for a moment only.
fn appeared(old: &Path, new: &Path) -> HashSet<String> {
    fn facts(l: &[Item], out: &mut HashMap<String, String>) {
        let mut add = |kind: &str, name: String, more: String| { out.insert(format!("{kind} {name} {more}"), name); };
        for i in l { match i {
            Item::Mod(m) => { add("mod", m.ident.to_string(), String::new()); if let Some((_, l)) = &m.content { let mut inner = HashMap::new(); facts(l, &mut inner); for (k, n) in inner { add(&k, n, m.ident.to_string()); } } }
            Item::Struct(syn::ItemStruct { ident, attrs, vis, .. }) | Item::Enum(syn::ItemEnum { ident, attrs, vis, .. }) => { add("type", ident.to_string(), txt(vis)); for a in attrs.iter().filter(|a| a.path().is_ident("derive")) { add("is", ident.to_string(), txt(a)); } }
            Item::Fn(f) => add("fn", f.sig.ident.to_string(), txt(&f.vis)), Item::Trait(t) => add("trait", t.ident.to_string(), txt(&t.vis)), Item::Type(t) => add("type", t.ident.to_string(), txt(&t.vis)),
            Item::Const(c) => add("const", c.ident.to_string(), txt(&c.vis)), Item::Static(c) => add("static", c.ident.to_string(), txt(&c.vis)),
            Item::Impl(i) => { let of = crate::prog::ty_name(&i.self_ty); add("impl", of.clone(), i.trait_.as_ref().map_or_else(String::new, |t| txt(&t.1))); for f in &i.items { if let syn::ImplItem::Fn(f) = f { add("fn", f.sig.ident.to_string(), format!("{} {of}", txt(&f.vis))); } } }
            _ => {}
        } }
    }
    let mut l = vec![]; files(new, &mut l); let mut came = HashSet::new();
    for f in l {
        let Ok(rel) = f.strip_prefix(new) else { continue }; let (Ok(now), was) = (std::fs::read_to_string(&f), std::fs::read_to_string(old.join(rel)).unwrap_or_default()) else { continue }; if now == was { continue; }
        let of = |t: &str| { let mut m = HashMap::new(); if let Ok(f) = syn::parse_file(t) { facts(&f.items, &mut m); } m };
        let was = of(&was); came.extend(of(&now).into_iter().filter(|x| !was.contains_key(&x.0)).map(|x| x.1));
    }
    came
}
/// With `build`, the app is built as well.
/// `base` is the name of the folder for a copy of the source as it was built.
pub fn generate(ws: &Ws, base: &str, build: bool, verbose: bool) -> Res<Summary> {
    let clock = std::cell::Cell::new(std::time::Instant::now());
    let step = |what: &str| { if verbose { eprintln!("[time] {what}: {:.2} s", clock.get().elapsed().as_secs_f64()); } clock.set(std::time::Instant::now()); };
    // What another rustlive generated and rustc rejected says nothing about ours.
    let stamp = who();
    // Another rustlive may be at work here.
    let turn = crate::quick::turn(ws)?;
    crate::quick::forget(ws);
    // Taken before the copy: what changes after this moment counts as an edit.
    let made = crate::quick::now(ws, &stamp, base);
    let stamps: Vec<String> = ws.units.iter().map(|u| { let src = ws.src(u); let mut l = vec![]; files(&src, &mut l); l.iter().filter_map(|f| Some(format!("{}\t{}\n", f.strip_prefix(&src).ok()?.display(), crate::stamp_line(f)?))).collect() }).collect();
    let (base, app) = (ws.out.join(base), ws.out.join("app"));
    // 1. Ask rustc for types.
    let next = ws.look()?;
    step("asking rustc for types");
    ws.tree(&app)?;
    // Without a lock file of your own, both copies still have to agree.
    if !ws.root.join("Cargo.lock").exists() { let _ = std::fs::copy(next.join("Cargo.lock"), app.join("Cargo.lock")); }
    /// What is known of a crate here. All else is with the thread that writes it, for good: its syntax tree cannot be shared.
    struct Part { /** What rustc does not take. What it rejected last time it will reject again: start from there. */ bad: HashSet<String>, sum: Option<Summary>, report: BTreeMap<String, String>, /** Something was rejected since we last wrote it. */ stale: bool }
    let (mut parts, mut cfgs, kin) = (vec![], vec![], base.join("kin"));
    for (u, stamps) in ws.units.iter().zip(&stamps) {
        let base = base.join(&u.at);
        let came = appeared(&base.join("src"), &u.code_in(&next));
        crate::ws::follow(&u.code_in(&next), &base.join("src"), |_| true)?;
        put(&base.join("stamps.txt"), stamps)?;
        put(&base.join("macros.txt"), &ws.not_out(u))?; put(&base.join("own.macros"), &crate::macros::Macros::in_folder(&base.join("src"), "").list())?;
        let c = ws.cfgs(u); put(&base.join("cfg.txt"), &c)?;
        if u.lib { put(&kin.join(format!("{}.macros", u.name)), &crate::macros::Macros::exports(&ws.src(u)))?; put(&kin.join(format!("{}.rs", u.name)), &crate::prog::outline(&base.join("src"), &crate::cfgs::Cfgs::read(&c, Some(false))))?; }
        cfgs.push(c);
        let old = std::fs::read_to_string(ws.memory(u).join("rejected.txt")).unwrap_or_default();
        let bad = old.strip_prefix(&stamp).map(|r| r.lines().filter(|l| !l.is_empty() && !(!came.is_empty() && l.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| came.contains(w)))).map(String::from).collect()).unwrap_or_default();
        parts.push(Part { bad, sum: None, report: BTreeMap::new(), stale: true });
    }
    step("parsing and names");
    let alias = ws.units.first().map_or_else(HashMap::new, |u| aliases(ws, u, &next));
    let writer = Writer { ws, base: &base, app: &app, next: &next, kin: &kin, cfgs: &cfgs, alias: &alias, stamp: &stamp, verbose };
    let mut most: Vec<(u64, usize)> = ws.units.iter().enumerate().map(|(k, u)| (std::fs::read_dir(ws.memory(u).join("dump")).map_or(0, |l| l.flatten().map(|f| f.metadata().map_or(0, |m| m.len())).sum()), k)).collect();
    most.sort(); let first = std::sync::Mutex::new(most);
    let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(ws.units.len()).max(1);
    std::thread::scope(|scope| {
    let (say, said) = std::sync::mpsc::channel::<(usize, usize, Res<(Summary, BTreeMap<String, String>)>)>();
    let mut to = vec![];
    for me in 0..n {
        let (tx, rx) = std::sync::mpsc::channel::<(usize, HashSet<String>)>(); to.push(tx);
        let (say, first, writer) = (say.clone(), &first, &writer); let bads: Vec<HashSet<String>> = parts.iter().map(|p: &Part| p.bad.clone()).collect();
        let write = move |k: usize, mine: &mut HashMap<usize, Gen>, bad: &HashSet<String>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| writer.write(k, mine, bad))).unwrap_or_else(|_| Err(format!("writing wrappers for {} went wrong", ws.units[k].name)));
        std::thread::Builder::new().stack_size(1 << 30).spawn_scoped(scope, move || {
            let mut mine: HashMap<usize, Gen> = HashMap::new();
            // The largest first, and each thread keeps those that it took.
            loop { let Some((_, k)) = first.lock().unwrap().pop() else { break }; if say.send((me, k, write(k, &mut mine, &bads[k]))).is_err() { return; } }
            for (k, bad) in rx { if say.send((me, k, write(k, &mut mine, &bad))).is_err() { return; } }
        }).map_err(|e| e.to_string())?;
    }
    drop(say); let mut whose = vec![0; ws.units.len()];
    // 2 and 3. Write, check, drop what rustc rejects, repeat.
    for round in 0..60 {
        let t = std::time::Instant::now();
        let mut wait = 0;
        for (k, p) in parts.iter_mut().enumerate() { if p.stale { p.stale = false; wait += 1; if round > 0 { let _ = to[whose[k]].send((k, p.bad.clone())); } } }
        for _ in 0..wait { let (who, k, r) = said.recv().map_err(|_| "a thread that writes wrappers is gone")?; whose[k] = who; let (sum, report) = r?; parts[k].sum = Some(sum); parts[k].report = report; }
        let wrote = t.elapsed();
        step("writing wrappers");
        let mut c = Command::new("cargo");
        // With an error, rustc stops before it compiles anything. So this costs no more
        // than a check, and the last round is the build.
        c.args(["build", "--keep-going", "--message-format=json"]).env("RUSTC_WORKSPACE_WRAPPER", ws.keeper(!build)?);
        if !build { c.arg(if ws.main().lib { "--lib" } else { "--bins" }); }
        let r = c.current_dir(app.join(&ws.main().at)).env("CARGO_TARGET_DIR", ws.out.join("target")).output().map_err(|e| e.to_string())?;
        step("checking wrappers");
        if r.status.success() {
            let mut sum = Summary { fns: 0, entry: 0, types: 0, calls: 0, consts: 0, dropped: 0 };
            for (u, p) in ws.units.iter().zip(&parts) {
                for (k, w) in &p.report { eprintln!("not live: {}{k}: {w}", match ws.title(u) { t if t.is_empty() => t, t => t + "::" }); }
                let mut l: Vec<&str> = p.bad.iter().map(|s| s.as_str()).collect(); l.sort();
                put(&ws.memory(u).join("rejected.txt"), &format!("{stamp}\n{}\n", l.join("\n")))?;
                let s = p.sum.as_ref().unwrap();
                sum.fns += s.fns; sum.entry += s.entry; sum.types += s.types; sum.calls += s.calls; sum.consts += s.consts; sum.dropped += s.dropped;
            }
            crate::quick::made(ws, &made); drop(turn);
            return Ok(sum);
        }
        // Errors in lines that are not ours, by crate.
        let mut first: BTreeMap<usize, String> = BTreeMap::new();
        let mut news = false;
        for (l, sum) in String::from_utf8_lossy(&r.stdout).lines().map(|l| (l, false)).chain(String::from_utf8_lossy(&r.stdout).lines().map(|l| (l, true))) {
            let Ok(j) = serde_json::from_str::<serde_json::Value>(l) else { continue };
            let m = &j["message"];
            if m["level"] != "error" || sums_up(m) != sum || sum && news { continue; }
            let dir = Path::new(j["manifest_path"].as_str().unwrap_or("")).parent().and_then(|d| d.strip_prefix(&app).ok().map(|d| d.to_path_buf())).unwrap_or_default();
            let k = ws.units.iter().position(|u| u.at == dir).unwrap_or(ws.units.len() - 1);
            let bad = &mut parts[k].bad;
            let mut ids = HashSet::new();
            blame(m, &app, &mut ids);
            let text = m["rendered"].as_str().unwrap_or("");
            if ids.is_empty() { if !text.contains("aborting due to") { first.entry(k).or_insert_with(|| text.into()); } continue; }
            if verbose { for i in &ids { if !bad.contains(i) { eprintln!("dropped {i}\n  {}", text.lines().take(if std::env::var("LIVE_LOG").map_or(false, |v| v == "2") { 40 } else { 2 }).map(|l| l.chars().take(400).collect::<String>()).collect::<Vec<_>>().join(" ")); } } }
            let n = bad.len();
            // Other ways to write the call only help against these.
            if !about_lifetimes(&m) { bad.extend(ids.iter().filter(|i| !i.starts_with("method next ")).map(|i| format!("!{i}"))); }
            bad.extend(ids);
            if bad.len() != n { parts[k].stale = true; news = true; }
        }
        if verbose { eprintln!("round {round}: {} dropped so far (writing {:.1} s, rustc {:.1} s)", parts.iter().map(|p| p.bad.len()).sum::<usize>(), wrote.as_secs_f64(), (t.elapsed() - wrote).as_secs_f64()); }
        if news { continue; }
        // Making everything public can give errors of its own, also in crates that use
        // this one. Patches can do less without.
        if let Some((k, text)) = first.iter().next() {
            for i in (0..=*k).rev(){ if let Some(x) = NARROW.iter().find(|x| !parts[i].bad.contains(**x)) { if verbose { eprintln!("{x} does not work in {}: {text}", ws.units[i].name); } parts[i].bad.insert(x.to_string()); parts[i].stale = true; news = true; break; } }
        }
        if !news { return Err(format!("generated code does not compile:\n{}", first.into_values().next().unwrap_or_else(|| String::from_utf8_lossy(&r.stderr).into_owned()))); }
    }
    Err("gave up after 60 rounds".into())
    })
}
/// Reads what rustc said of a crate, and writes the copy with the wrappers.
struct Writer<'a> { ws: &'a Ws, base: &'a Path, app: &'a Path, next: &'a Path, kin: &'a Path, cfgs: &'a [String], alias: &'a HashMap<(String, String), String>, stamp: &'a str, verbose: bool }
impl Writer<'_> {
    fn write(&self, k: usize, mine: &mut HashMap<usize, Gen>, bad: &HashSet<String>) -> Res<(Summary, BTreeMap<String, String>)> {
        let u = &self.ws.units[k]; let (from, to, base) = (u.code_in(self.next), u.code_in(self.app), self.base.join(&u.at));
        // With the same to start from, the same comes out. It says so in two places: next to what the
        // interpreter reads, and in the copy, which may have been written for another base since.
        let (here, there) = (base.join("wrote.txt"), self.ws.out.join("wrote").join(&u.name)); let id = self.id(k, bad);
        if !mine.contains_key(&k) { if let (Ok(a), Ok(b)) = (std::fs::read_to_string(&here), std::fs::read_to_string(&there)) { if a == b { let mut l = a.lines(); if l.next() == Some(&id) { if let Some(sum) = l.next().and_then(Summary::read) {
            let ours: HashSet<PathBuf> = l.map(|f| from.join(f)).collect();
            crate::ws::follow(&from, &to, |f| !ours.contains(f))?;
            return Ok((sum, BTreeMap::new()));
        } } } } }
        let _ = (std::fs::remove_file(&here), std::fs::remove_file(&there));
        let g = match mine.entry(k) { std::collections::hash_map::Entry::Occupied(g) => g.into_mut(), std::collections::hash_map::Entry::Vacant(e) => {
            let mut g = Gen::new(&base.join("src"), self.ws.src(u), u, &self.cfgs[k], read_dump(&self.ws.memory(u).join("dump"), &base.join("src"))?)?;
            g.alias = self.alias.clone();
            g.kin = g.p.abroad(&outlines(u, self.kin));
            g.verbose = self.verbose;
            // Files that get something added are written later.
            let ours: HashSet<PathBuf> = g.src.keys().map(|f| from.join(f.strip_prefix(&g.root).unwrap())).collect();
            crate::ws::follow(&from, &to, |f| !ours.contains(f))?;
            e.insert(g)
        } };
        g.report.borrow_mut().clear();
        let sum = g.write(self.ws, u, self.app, bad)?;
        let text = format!("{id}\n{}\n{}", sum.line(), g.src.keys().map(|f| format!("{}\n", f.strip_prefix(&g.root).unwrap().display())).collect::<String>());
        put(&here, &text)?; put(&there, &text)?;
        let report = g.report.borrow().clone(); Ok((sum, report))
    }
    /// All that it depends on.
    fn id(&self, k: usize, bad: &HashSet<String>) -> String {
        let u = &self.ws.units[k]; let base = self.base.join(&u.at);
        let mut src = vec![]; files(&base.join("src"), &mut src); src.sort();
        let src: Vec<(PathBuf, Vec<u8>)> = src.into_iter().map(|f| { let t = std::fs::read(&f).unwrap_or_default(); (f, t) }).collect();
        let mut dump: Vec<(std::ffi::OsString, u64, u128)> = std::fs::read_dir(self.ws.memory(u).join("dump")).into_iter().flatten().flatten().filter_map(|f| { let m = f.metadata().ok()?; Some((f.file_name(), m.len(), m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos())) }).collect(); dump.sort();
        let mut alias: Vec<_> = self.alias.iter().collect(); alias.sort(); let mut bad: Vec<&String> = bad.iter().collect(); bad.sort();
        let own = std::fs::read(self.ws.root.join(&u.at).join("Cargo.toml")).unwrap_or_default();
        format!("{:x} {}", crate::ws::hash(&(src, dump, alias, bad, outlines(u, self.kin), &self.cfgs[k], self.ws.toml(u), own)), crate::ws::hash(&(self.stamp, self.app, self.ws.src(u), self.verbose, (&u.name, &u.at, &u.code, &u.top, u.lib, &u.alone, &u.kin))))
    }
}
/// What the crates that `u` uses have, as far as `u` can know.
fn outlines(u: &Unit, kin: &Path) -> Vec<(String, String)> { u.kin.iter().map(|n| (n.clone(), std::fs::read_to_string(kin.join(format!("{n}.rs"))).unwrap_or_default())).collect() }
/// `pub use sqlx_postgres::{self as postgres}` in crate `sqlx`: rustc prints the
/// private name, we need the public one.
fn aliases(ws: &Ws, u: &Unit, app: &Path) -> HashMap<(String, String), String> {
    // Only the choice of dependencies changes this, and it takes a while.
    let (memory, id) = (ws.out.join("names.txt"), format!("2 {:x} {}", crate::ws::hash(&(ws.units.iter().map(|u| ws.toml(u)).collect::<Vec<_>>(), std::fs::read(ws.root.join("Cargo.lock")).unwrap_or_default())), env!("CARGO_PKG_VERSION")));
    let _ = u;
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
        // What is in a private module and has a public name.
        let hidden: HashSet<String> = t.items.iter().filter_map(|i| if let Item::Mod(m) = i { (!matches!(m.vis, Visibility::Public(_))).then(|| m.ident.to_string()) } else { None }).collect();
        fn names(t: &syn::UseTree, at: &str, hidden: &HashSet<String>, krate: &str, out: &mut HashMap<(String, String), String>) {
            let known = |at: &str| hidden.contains(at.split("::").next().unwrap());
            match t {
                syn::UseTree::Path(p) => { let i = p.ident.to_string(); if at.is_empty() && (i == "self" || i == "crate") { return names(&p.tree, "", hidden, krate, out); } names(&p.tree, &if at.is_empty() { i } else { format!("{at}::{i}") }, hidden, krate, out) }
                syn::UseTree::Group(g) => g.items.iter().for_each(|t| names(t, at, hidden, krate, out)),
                syn::UseTree::Name(i) if known(at) => { out.insert((krate.into(), format!("{at}::{}", i.ident)), i.ident.to_string()); }
                syn::UseTree::Rename(r) if known(at) => { out.insert((krate.into(), format!("{at}::{}", r.ident)), r.rename.to_string()); }
                syn::UseTree::Glob(_) if known(at) && !at.contains("::") => { out.insert((krate.into(), format!("{at}::*")), "*".into()); }
                _ => {}
            }
        }
        for i in t.items { if let Item::Use(u) = i { if matches!(u.vis, Visibility::Public(_)) { let k = n.replace('-', "_"); go(&u.tree, &k, None, &mut out); names(&u.tree, "", &hidden, &k, &mut out); } } }
    }
    out
}
/// Which generated lines does this compiler message point at?
fn blame(m: &serde_json::Value, app: &Path, out: &mut HashSet<String>) {
    fn at(s: &serde_json::Value, app: &Path, out: &mut HashSet<String>) {
        if let (Some(f), Some(n)) = (s["file_name"].as_str(), s["line_start"].as_u64()) {
            if f.contains("/patch/") && f.contains("_over_") { if let Some(id) = std::fs::read_to_string(f).unwrap_or_default().lines().next().and_then(|l| l.strip_prefix("//L:")) { out.insert(id.to_string()); } }
            else if !f.starts_with('/') || f.contains("/target/rustlive/") { if let Some(l) = std::fs::read_to_string(app.join(f)).unwrap_or_default().lines().nth(n as usize - 1) { if let Some((id, _)) = l.strip_prefix("/*L:").and_then(|r| r.split_once("*/")) { out.insert(id.to_string()); } } }
        }
        if s["expansion"].is_object() { at(&s["expansion"]["span"], app, out); }
    }
    let spans: Vec<_> = m["spans"].as_array().into_iter().flatten().collect();
    for s in spans.iter().filter(|s| s["is_primary"] == true) { at(s, app, out); }
    if out.is_empty() { for s in spans { at(s, app, out); } }
}
