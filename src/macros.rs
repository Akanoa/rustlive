//! The macros of your project, `macro_rules!`, are written out before anybody looks at a function: rustc
//! in our copy of the app, and the interpreter after an edit. So what is in them is code like any other,
//! and everything in there has a place of its own that rustc can say something about.
//!
//! All of it stays in the lines where it was. A name that a macro brings along gets another one if it
//! could be mistaken for one of yours. What cannot be written out that way stays a macro.
use proc_macro2::{Delimiter, LineColumn, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{HashMap, HashSet};
use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, Item, Macro, Pat, Stmt, Type};

type At = (usize, usize);
fn at(l: LineColumn) -> At { (l.line, l.column) }

/// `macro_rules! ok { ($e:expr) => { .. } }`
struct Def { name: String, file: String, /** Another crate of the workspace that it is from. */ of: Option<String>, /** For other crates as well. */ export: bool, from: At, to: At, /** The end of the block that it is in, if that is not a module. */ until: Option<At>, /** Only read when somebody uses it. */ arms: std::cell::OnceCell<Vec<(Vec<TokenTree>, Vec<TokenTree>)>>, text: String }
impl Def { fn arms(&self) -> &[(Vec<TokenTree>, Vec<TokenTree>)] { self.arms.get_or_init(|| self.text.parse().ok().and_then(arms).unwrap_or_default()) } }
/// All of them in a crate.
#[derive(Default)]
pub struct Macros { defs: Vec<Def>, names: HashSet<String>, /** Those that rustc did not like the way we write them. */ pub skip: HashSet<String>, /** Files and folders that are only there for tests, as their `mod` says: nobody checks those before the app is built. */ tests: Vec<String> }

/// Somebody else has one of that name, and most code means that one.
const STD: &[&str] = &["assert", "assert_eq", "assert_ne", "cfg", "column", "compile_error", "concat", "dbg", "debug_assert", "debug_assert_eq", "debug_assert_ne", "env", "eprint", "eprintln", "file", "format", "format_args", "include", "include_bytes", "include_str", "is_x86_feature_detected", "line", "matches", "module_path", "option_env", "panic", "print", "println", "stringify", "thread_local", "todo", "try", "unimplemented", "unreachable", "vec", "write", "writeln"];
/// What is in the brackets of these are expressions, and nobody looks at how they are written.
const PLAIN: &[&str] = &["assert_eq", "assert_ne", "dbg", "debug_assert_eq", "debug_assert_ne", "eprint", "eprintln", "format", "matches", "panic", "print", "println", "todo", "unimplemented", "unreachable", "vec", "write", "writeln", "bail", "anyhow", "trace", "debug", "info", "warn", "error"];
/// As deep as rustc goes, and more text than anybody wants to read.
const DEEP: usize = 64;
const LONG: usize = 1 << 18;

/// Where a piece of code is, and what it is read as.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort { Expr, /** Has it a `;`? Is it what the block gives? */ Stmt(bool, bool), Pat, Type, /** Functions and the like. */ Items, /** Those of an `impl`. */ Members }

/// A text, and where its lines begin.
struct Text<'a> { s: &'a str, lines: Vec<usize> }
impl<'a> Text<'a> {
    fn new(s: &'a str) -> Self { Text { s, lines: std::iter::once(0).chain(s.bytes().enumerate().filter(|b| b.1 == b'\n').map(|b| b.0 + 1)).collect() } }
    fn byte(&self, (line, col): At) -> Option<usize> { let b = *self.lines.get(line.checked_sub(1)?)?; let l = &self.s[b..]; if l.is_ascii() || l.as_bytes().get(..col).map_or(false, |l| l.is_ascii()) { return (b + col <= self.s.len()).then_some(b + col); } l.char_indices().map(|c| c.0).chain([l.len()]).nth(col).map(|c| b + c) }
    fn cut(&self, a: At, b: At) -> Option<(usize, usize)> { let (a, b) = (self.byte(a)?, self.byte(b)?); (a <= b && self.s.is_char_boundary(a) && self.s.is_char_boundary(b)).then_some((a, b)) }
}

/// One use of a macro.
struct Use<'a> { mac: &'a Macro, sort: Sort, /** With its `;`. */ end: At }
struct Finder<'a, 'm> { m: &'m Macros, foreign: &'m Foreign, out: Vec<Use<'a>>, /** In a function, or in something that was in one. */ on: bool, /** Parsed out of the brackets of others. */ more: Vec<More> }
enum More { Expr(Expr), Pat(Pat) }
fn test(a: &[syn::Attribute]) -> bool { a.iter().any(|a| a.path().segments.last().map_or(false, |s| s.ident.to_string().contains("test")) || a.path().is_ident("cfg") && crate::prog::idents(a.meta.to_token_stream()).iter().any(|i| i == "test")) }
impl<'a> Finder<'a, '_> {
    /// Is it one that we know? Otherwise, what is in it may be.
    fn one(&mut self, mac: &'a Macro, sort: Sort) {
        if !self.on { return; }
        self.any(mac, sort, None);
    }
    fn any(&mut self, mac: &'a Macro, sort: Sort, semi: Option<proc_macro2::Span>) {
        if self.m.whose(mac, self.foreign).is_some() { self.out.push(Use { mac, sort, end: at(semi.unwrap_or(mac.delimiter.span().close()).end()) }); return; }
        let n = name_of(mac);
        if PLAIN.contains(&n.as_str()) { for e in crate::sure::inside(mac) { self.more.push(More::Expr(e)); } }
        if n == "matches" { if let Ok(p) = mac.parse_body_with(|i: ParseStream| { i.parse::<Expr>()?; i.parse::<syn::Token![,]>()?; let p = Pat::parse_multi_with_leading_vert(i)?; i.parse::<TokenStream>()?; Ok(p) }) { self.more.push(More::Pat(p)); } }
    }
}
impl<'a> Visit<'a> for Finder<'a, '_> {
    fn visit_item(&mut self, i: &'a Item) {
        match i { Item::Fn(f) if test(&f.attrs) => return, Item::Mod(m) if test(&m.attrs) || m.ident == "tests" => return, Item::Impl(x) if test(&x.attrs) => return, Item::Macro(m) => { if m.ident.is_none() && m.attrs.is_empty() { self.any(&m.mac, Sort::Items, m.semi_token.map(|s| s.span)); } return } _ => {} }
        // What is in a constant or a type is not run by anybody.
        let was = std::mem::replace(&mut self.on, false); visit::visit_item(self, i); self.on = was;
    }
    fn visit_impl_item(&mut self, i: &'a syn::ImplItem) { match i { syn::ImplItem::Macro(m) => if m.attrs.is_empty() { self.any(&m.mac, Sort::Members, m.semi_token.map(|s| s.span)); }, syn::ImplItem::Fn(f) if test(&f.attrs) => {} i => visit::visit_impl_item(self, i) } }
    fn visit_block(&mut self, b: &'a Block) {
        let was = std::mem::replace(&mut self.on, true);
        for (i, s) in b.stmts.iter().enumerate() { match s {
            Stmt::Macro(m) if m.attrs.is_empty() => self.one(&m.mac, Sort::Stmt(m.semi_token.is_some(), i + 1 == b.stmts.len())),
            Stmt::Expr(Expr::Macro(m), semi) if m.attrs.is_empty() => self.one(&m.mac, Sort::Stmt(semi.is_some(), i + 1 == b.stmts.len())),
            s => self.visit_stmt(s),
        } }
        self.on = was;
    }
    fn visit_expr(&mut self, e: &'a Expr) { match e { Expr::Macro(m) if m.attrs.is_empty() => self.one(&m.mac, Sort::Expr), Expr::Macro(_) => {} e => visit::visit_expr(self, e) } }
    fn visit_pat(&mut self, p: &'a Pat) { match p { Pat::Macro(m) if m.attrs.is_empty() => self.one(&m.mac, Sort::Pat), Pat::Macro(_) => {} p => visit::visit_pat(self, p) } }
    fn visit_type(&mut self, t: &'a Type) { match t { Type::Macro(m) => self.one(&m.mac, Sort::Type), t => visit::visit_type(self, t) } }
    fn visit_stmt(&mut self, s: &'a Stmt) { match s { Stmt::Macro(_) => {} s => visit::visit_stmt(self, s) } }
}

impl Macros {
    /// Reads those of a file. `file` is a name for it.
    pub fn read(&mut self, file: &str, text: &str) { self.read_of(None, file, text) }
    /// `of`: a crate that this one uses. Only what it gives to others.
    pub fn read_of(&mut self, of: Option<&str>, file: &str, text: &str) {
        self.defs.retain(|d| d.file != file || d.of.as_deref() != of);
        if text.contains("macro_rules!") { if let Ok(f) = syn::parse_file(text) {
            struct F<'x>(&'x mut Vec<Def>, &'x str, Option<At>, Option<&'x str>);
            impl<'a> Visit<'a> for F<'_> {
                fn visit_block(&mut self, b: &'a Block) { let was = self.2.replace(at(b.brace_token.span.close().end())); visit::visit_block(self, b); self.2 = was; }
                fn visit_item_macro(&mut self, m: &'a syn::ItemMacro) {
                    let (Some(n), true) = (&m.ident, m.mac.path.is_ident("macro_rules")) else { return };
                    let export = m.attrs.iter().any(|a| a.path().is_ident("macro_export")); if self.3.is_some() && !export { return; }
                    let Some(arms) = arms(m.mac.tokens.clone()) else { return };
                    self.0.push(Def { name: n.to_string(), file: self.1.into(), of: self.3.map(String::from), export, from: at(m.span().start()), to: at(m.span().end()), until: self.2, arms: arms.into(), text: m.mac.tokens.to_string() });
                }
            }
            F(&mut self.defs, file, None, of).visit_file(&f);
        } }
        self.names = self.defs.iter().map(|d| d.name.clone()).collect();
    }
    pub fn of<'a>(l: impl IntoIterator<Item = (String, &'a str)>, skip: HashSet<String>) -> Macros { let mut m = Macros { skip, ..Macros::default() }; for (f, t) in l { m.read(&f, t); } m }
    /// All that is known, so that nobody has to go through the sources for it: see `known`.
    pub fn list(&self) -> String {
        let mut out: String = self.tests.iter().map(|t| format!("test\t{t}\n")).collect();
        for d in self.defs.iter().filter(|d| d.of.is_none()) { let u = d.until.unwrap_or((0, 0)); out += &format!("{}\t{}\t{}\t{} {} {} {} {} {}\t{}\n{}\n", d.file, d.name, d.export, d.from.0, d.from.1, d.to.0, d.to.1, u.0, u.1, d.text.len(), d.text); }
        out
    }
    pub fn known(mut t: &str, skip: HashSet<String>) -> Macros {
        let mut m = Macros { skip, ..Macros::default() };
        while let Some((h, rest)) = t.split_once('\n') {
            let l: Vec<&str> = h.split('\t').collect(); if let ["test", f] = l[..] { m.tests.push(f.into()); t = rest; continue; } let [file, name, export, at, n] = l[..] else { break };
            let a: Vec<usize> = at.split(' ').filter_map(|n| n.parse().ok()).collect(); let (Ok(n), &[a, b, c, d, e, f]) = (n.parse::<usize>(), &a[..]) else { break };
            let Some(text) = rest.get(..n) else { break }; t = rest.get(n + 1..).unwrap_or("");
            m.defs.push(Def { name: name.into(), file: file.into(), of: None, export: export == "true", from: (a, b), to: (c, d), until: (e != 0).then_some((e, f)), arms: Default::default(), text: text.into() });
        }
        m.names = m.defs.iter().map(|d| d.name.clone()).collect(); m
    }
    /// How a file is called here.
    pub fn file(src: &std::path::Path, f: &std::path::Path) -> String { f.strip_prefix(src).unwrap_or(f).to_string_lossy().replace('\\', "/") }
    /// All of a folder. `skip`: a name in each line.
    pub fn in_folder(src: &std::path::Path, skip: &str) -> Macros {
        let mut l = vec![]; if src.exists() { crate::files(src, &mut l); }
        let l: Vec<(String, String)> = l.iter().filter_map(|f| Some((Self::file(src, f), std::fs::read_to_string(f).ok()?))).collect();
        let tests = l.iter().filter(|x| x.1.contains("test") && x.1.contains("mod ")).flat_map(|(f, t)| for_tests(f, t)).collect();
        let l: Vec<(String, String)> = l.into_iter().filter(|x| x.1.contains("macro_rules!")).collect();
        let mut m = Self::of(l.iter().map(|(f, t)| (f.clone(), t.as_str())), skip.lines().map(String::from).collect()); m.tests = tests; m
    }
    /// Those of a crate that others can use: from which file, when that was, and what they are.
    pub fn exports(src: &std::path::Path) -> String {
        let mut l = vec![]; if src.exists() { crate::files(src, &mut l); } let mut out = String::new();
        for f in l { let Ok(t) = std::fs::read_to_string(&f) else { continue }; if !t.contains("macro_export") { continue; } let mut m = Macros::default(); m.read("", &t); let l: Vec<&Def> = m.defs.iter().filter(|d| d.export).collect(); if l.is_empty() { continue; }
            out += &format!("\u{1}{}\t{}\n", f.display(), crate::stamp(&f).map_or(String::new(), crate::stamp_text)); for d in l { out += &format!("#[macro_export] macro_rules! {} {{ {} }}\n", d.name, d.text.replace('\n', " ")); } }
        out
    }
    /// What `exports` said. Gives the files, to look at them again.
    pub fn import(&mut self, of: &str, text: &str) -> Vec<(String, std::path::PathBuf, String)> {
        text.split('\u{1}').skip(1).filter_map(|p| { let (h, t) = p.split_once('\n')?; let (f, s) = h.split_once('\t')?; self.read_of(Some(of), f, t); Some((of.to_string(), f.into(), s.to_string())) }).collect()
    }
    pub fn is_empty(&self) -> bool { self.defs.is_empty() }
    /// What they are, to see whether one of them has changed.
    pub fn says(&self) -> Vec<(&str, &str, &str)> { let mut l: Vec<_> = self.defs.iter().map(|d| (d.of.as_deref().unwrap_or(&d.file), d.name.as_str(), d.text.as_str())).collect(); l.sort(); l }
    /// Those that are still used somewhere, so that an edit of one of them is nothing for the interpreter. `l`: the files, written out.
    pub fn left<'a>(&self, l: impl IntoIterator<Item = (String, &'a str)>) -> HashSet<String> {
        // Not in a comment, and not where another one is made: what that one uses only counts if it is used itself.
        fn go(t: TokenStream, names: &HashSet<String>, out: &mut HashSet<String>) {
            let l: Vec<TokenTree> = t.into_iter().collect(); let mut i = 0;
            while i < l.len() {
                match &l[i] {
                    TokenTree::Ident(n) if is_punct(l.get(i + 1), '!') && !is_punct(l.get(i + 2), '=') => { let n = n.to_string(); if n == "macro_rules" { i += 4; continue; } if names.contains(&n) { out.insert(n); } }
                    TokenTree::Group(g) => go(g.stream(), names, out),
                    _ => {}
                }
                i += 1;
            }
        }
        let mut out = HashSet::new();
        for (_, s) in l { if self.names.iter().any(|n| !out.contains(n) && used(s, n)) { if let Ok(t) = s.parse() { go(t, &self.names, &mut out); } } }
        loop { let n = out.len(); for d in &self.defs { if out.contains(&d.name) { let more: Vec<String> = self.names.iter().filter(|m| used(&d.text, m)).cloned().collect(); out.extend(more); } } if out.len() == n { return out; } }
    }
    /// The crate that a macro is from, if that is not this one, and its name. `None`: nothing of the project.
    fn whose(&self, mac: &Macro, foreign: &Foreign) -> Option<(Option<String>, String)> {
        let l = &mac.path.segments; let (f, n) = (l[0].ident.to_string(), name_of(mac));
        let (of, n) = if l.len() == 1 { match foreign.get(&n) { Some((f, n)) => (Some(f.clone()), n.clone()), None => (None, n) } } else if matches!(f.as_str(), "crate" | "self" | "super") { (None, n) } else { (Some(f), n) };
        (self.names.contains(&n) && self.defs.iter().any(|d| d.of == of && d.name == n)).then_some((of, n))
    }
    /// The one that is meant there.
    fn find(&self, file: &str, of: Option<&str>, name: &str, here: At) -> Option<&Def> {
        if self.skip.contains(name) { return None; }
        if of.is_some() { let mut l = self.defs.iter().filter(|d| d.of.as_deref() == of && d.name == name); let d = l.next(); return if l.next().is_some() { None } else { d }; }
        let l: Vec<&Def> = self.defs.iter().filter(|d| d.name == name && d.of.is_none() && (d.until.is_none() || d.file == file && d.from < here && d.until.map_or(true, |e| here < e))).collect();
        // The last one before it. One in the same function comes before those around it.
        let near = l.iter().filter(|d| d.file == file && d.from < here).max_by_key(|d| (d.until.is_some(), d.from)).copied();
        if near.is_some() { return near; }
        match l[..] { [d] if !STD.contains(&name) => Some(d), _ => None }
    }
    /// This file with everything written out that can be, and in which lines that is which macro. `None`: there is nothing.
    pub fn write_out(&self, file: &str, text: &str) -> Option<(String, Vec<(String, usize, usize)>)> {
        if self.defs.is_empty() || !self.names.iter().any(|n| used(text, n)) || self.tests.iter().any(|t| if t.ends_with('/') { file.starts_with(t.as_str()) } else { file == t }) { return None; }
        let f = syn::parse_file(text).ok()?;
        let foreign = foreign(&f.items); let mut m = Written { m: self, file, all: &f, foreign: &foreign, had: vec![], names: Default::default() };
        let mut l = vec![];
        let mut v = Finder { m: self, foreign: &foreign, out: vec![], on: false, more: vec![] }; v.visit_file(&f);
        let t = Text::new(text); m.all(&v.out, &v.more, &t, None, 0, &mut l);
        if l.is_empty() { return None; }
        Some((put(text, l)?, m.had))
    }
}
/// `tests.rs` and `tests/`, if this file says `#[cfg(test)] mod tests;`.
fn for_tests(file: &str, text: &str) -> Vec<String> {
    let Ok(f) = syn::parse_file(text) else { return vec![] };
    let (dir, name) = file.rsplit_once('/').map_or(("", file), |x| x); let dir = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let dir = if matches!(name, "lib.rs" | "main.rs" | "mod.rs") { dir } else { format!("{dir}{}/", name.trim_end_matches(".rs")) };
    f.items.iter().filter_map(|i| if let Item::Mod(m) = i { Some(m) } else { None }).filter(|m| m.content.is_none() && (test(&m.attrs) || m.ident == "tests")).flat_map(|m| [format!("{dir}{}.rs", m.ident), format!("{dir}{}/", m.ident)]).collect()
}
fn name_of(m: &Macro) -> String { m.path.segments.last().map_or_else(String::new, |s| s.ident.to_string()) }
/// Is `name!` somewhere in there, other than where it is made?
fn used(text: &str, name: &str) -> bool { uses(text, name).next().is_some() }
fn uses<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = usize> + 'a { text.match_indices(name).map(|x| x.0).filter(move |i| { let r = text[i + name.len()..].trim_start(); r.starts_with('!') && !r.starts_with("!=") && !text[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_') }) }
/// Macros of other crates that this file has a name for: from which one, and what it is called there.
type Foreign = HashMap<String, (String, String)>;
fn foreign(l: &[Item]) -> Foreign {
    fn go(t: &syn::UseTree, from: Option<&str>, out: &mut Foreign) {
        let theirs = from.filter(|f| !matches!(*f, "crate" | "self" | "super"));
        match t {
            syn::UseTree::Path(p) => { let n = p.ident.to_string(); go(&p.tree, Some(from.unwrap_or(&n)), out) }
            syn::UseTree::Name(n) => if let Some(f) = theirs { out.insert(n.ident.to_string(), (f.into(), n.ident.to_string())); },
            syn::UseTree::Rename(n) => if let Some(f) = theirs { out.insert(n.rename.to_string(), (f.into(), n.ident.to_string())); },
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| go(t, from, out)),
            syn::UseTree::Glob(_) => {}
        }
    }
    let mut out = Foreign::new(); for i in l { match i { Item::Use(u) => go(&u.tree, None, &mut out), Item::Mod(syn::ItemMod { content: Some((_, l)), .. }) => out.extend(foreign(l)), _ => {} } } out
}
/// Puts the new pieces where the old ones were.
fn put(text: &str, mut l: Vec<(usize, usize, String)>) -> Option<String> {
    l.sort_by_key(|x| x.0);
    let mut out = String::with_capacity(text.len() * 2); let mut end = 0;
    for (a, b, s) in l { if a < end { return None; } out.push_str(&text[end..a]); out.push_str(&s); end = b; if out.len() > text.len() + LONG * 8 { return None; } }
    out.push_str(&text[end..]); Some(out)
}

/// `(what it takes) => { what that is }; ..`
fn arms(t: TokenStream) -> Option<Vec<(Vec<TokenTree>, Vec<TokenTree>)>> {
    let mut t = t.into_iter().peekable(); let mut out = vec![];
    while let Some(a) = t.next() {
        let TokenTree::Group(a) = a else { return None };
        for c in ['=', '>'] { match t.next()? { TokenTree::Punct(p) if p.as_char() == c => {} _ => return None } }
        let TokenTree::Group(b) = t.next()? else { return None };
        out.push((a.stream().into_iter().collect(), b.stream().into_iter().collect()));
        match t.next() { None => break, Some(TokenTree::Punct(p)) if p.as_char() == ';' => {} _ => return None }
    }
    Some(out)
}

/// What a `$x` got: one, or one for each time around.
#[derive(Clone, Debug)]
enum Got { One(Given), Many(Vec<Got>) }
#[derive(Clone, Debug)]
struct Given { kind: String, tokens: Vec<TokenTree> }
type Had = HashMap<String, Got>;

fn is_punct(t: Option<&TokenTree>, c: char) -> bool { matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c) }
/// How many tokens of ours the first one of rustc is: to it, `=>` is one, and so is `'a`.
fn first(t: &[TokenTree]) -> usize {
    let mut s = String::new();
    for t in t.iter().take(3) { let TokenTree::Punct(p) = t else { break }; s.push(p.as_char()); if p.spacing() == Spacing::Alone { break; } }
    if s.starts_with('\'') { return 2; }
    for n in [3, 2] { if s.len() >= n && matches!(&s[..n], "<<=" | ">>=" | "..=" | "..." | "=>" | "->" | "::" | "==" | "!=" | "<=" | ">=" | "&&" | "||" | "+=" | "-=" | "*=" | "/=" | "%=" | "^=" | "&=" | "|=" | "<<" | ">>" | "..") { return n; } }
    1
}
/// How much of this is a type, an expression, and so on. `None`: it is not one.
fn piece(kind: &str, t: &[TokenTree]) -> Option<usize> {
    let of = |f: &dyn Fn(ParseStream) -> syn::Result<()>| {
        let s: TokenStream = t.iter().cloned().collect();
        let rest = (|i: ParseStream| { f(i)?; i.parse::<TokenStream>() }).parse2(s).ok()?;
        let n = rest.into_iter().count(); (n < t.len()).then(|| t.len() - n)
    };
    match kind {
        "tt" => (!t.is_empty()).then(|| first(t)).filter(|n| *n <= t.len()),
        "ident" => matches!(t.first()?, TokenTree::Ident(i) if i != "_").then_some(1),
        "lifetime" => (is_punct(t.first(), '\'') && t.len() > 1).then_some(2),
        "literal" => match t.first()? { TokenTree::Literal(_) => Some(1), TokenTree::Ident(i) if i == "true" || i == "false" => Some(1), p if is_punct(Some(p), '-') && matches!(t.get(1), Some(TokenTree::Literal(_))) => Some(2), _ => None },
        "expr" | "expr_2021" => of(&|i| i.parse::<Expr>().map(|_| ())),
        "ty" => of(&|i| i.parse::<Type>().map(|_| ())),
        "pat" => of(&|i| Pat::parse_multi_with_leading_vert(i).map(|_| ())),
        "pat_param" => of(&|i| Pat::parse_single(i).map(|_| ())),
        "path" => of(&|i| i.parse::<syn::Path>().map(|_| ())),
        "block" => matches!(t.first()?, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace).then_some(1),
        "meta" => of(&|i| i.parse::<syn::Meta>().map(|_| ())),
        "item" => of(&|i| i.parse::<Item>().map(|_| ())),
        "vis" => if t.is_empty() { Some(0) } else { let s: TokenStream = t.iter().cloned().collect(); let r = (|i: ParseStream| { i.parse::<syn::Visibility>()?; i.parse::<TokenStream>() }).parse2(s).ok()?; Some(t.len() - r.into_iter().count()) },
        // Without its `;`
        "stmt" => { let n = t.iter().position(|t| is_punct(Some(t), ';')).unwrap_or(t.len()); let s: TokenStream = t[..n].iter().cloned().chain([proc_macro2::Punct::new(';', Spacing::Alone).into()]).collect(); (n > 0 && matches!(Block::parse_within.parse2(s).ok()?[..], [_])).then_some(n) }
        _ => None,
    }
}
/// A part of what a macro takes.
enum Want<'a> { Token(&'a TokenTree), In(Delimiter, &'a proc_macro2::Group), Var(String, String), Again(Vec<TokenTree>, Vec<TokenTree>, char) }
fn wants(p: &[TokenTree]) -> Option<Vec<Want<'_>>> {
    let (mut i, mut out) = (0, vec![]);
    while i < p.len() {
        if is_punct(Some(&p[i]), '$') {
            match p.get(i + 1)? {
                TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => { let (sep, op, n) = again(&p[i + 2..])?; out.push(Want::Again(g.stream().into_iter().collect(), sep, op)); i += 2 + n; }
                TokenTree::Ident(n) => { if n == "crate" { return None; } let (true, Some(TokenTree::Ident(k))) = (is_punct(p.get(i + 2), ':'), p.get(i + 3)) else { return None }; out.push(Want::Var(n.to_string(), k.to_string())); i += 4; }
                _ => return None,
            }
            continue;
        }
        out.push(match &p[i] { TokenTree::Group(g) => Want::In(g.delimiter(), g), t => Want::Token(t) }); i += 1;
    }
    Some(out)
}
/// What comes after `$( .. )`: a separator, and `*`, `+` or `?`. And how many tokens that is.
fn again(t: &[TokenTree]) -> Option<(Vec<TokenTree>, char, usize)> {
    let op = |t: Option<&TokenTree>| match t { Some(TokenTree::Punct(p)) if matches!(p.as_char(), '*' | '+' | '?') => Some(p.as_char()), _ => None };
    if let Some(c) = op(t.first()) { return Some((vec![], c, 1)); }
    let n = first(t); let c = op(t.get(n))?; Some((t[..n].to_vec(), c, n + 1))
}
/// `a` is as written in the macro, `b` as given to it.
fn same(a: &TokenTree, b: &TokenTree) -> bool { match (a, b) { (TokenTree::Punct(a), TokenTree::Punct(b)) => a.as_char() == b.as_char(), (TokenTree::Ident(a), TokenTree::Ident(b)) => a == b, (TokenTree::Literal(a), TokenTree::Literal(b)) => a.to_string() == b.to_string(), _ => false } }
fn vars(p: &[TokenTree], out: &mut Vec<String>) { for (i, t) in p.iter().enumerate() { match t { TokenTree::Group(g) => vars(&g.stream().into_iter().collect::<Vec<_>>(), out), TokenTree::Ident(n) if i > 0 && is_punct(p.get(i - 1), '$') && is_punct(p.get(i + 1), ':') => out.push(n.to_string()), _ => {} } } }
/// Is all of `t` what `p` wants? `then` has what comes after this part.
fn fits(p: &[Want<'_>], t: &[TokenTree], had: &Had, steps: &mut usize, then: &mut dyn FnMut(&[TokenTree], &Had, &mut usize) -> Option<Had>) -> Option<Had> {
    *steps += 1; if *steps > 20_000 { return None; }
    let Some(w) = p.first() else { return then(t, had, steps) };
    match w {
        Want::Token(x) => if t.first().map_or(false, |t| same(x, t)) { fits(&p[1..], &t[1..], had, steps, then) } else { None },
        Want::In(d, g) => {
            let Some(TokenTree::Group(h)) = t.first() else { return None }; if h.delimiter() != *d { return None; }
            let (inner, given): (Vec<_>, Vec<_>) = (g.stream().into_iter().collect(), h.stream().into_iter().collect());
            fits(&wants(&inner)?, &given, had, steps, &mut |rest, had, steps| if rest.is_empty() { fits(&p[1..], &t[1..], had, steps, then) } else { None })
        }
        Want::Var(n, k) => { let e = piece(k, t)?; let mut had = had.clone(); had.insert(n.clone(), Got::One(Given { kind: k.clone(), tokens: t[..e].to_vec() })); fits(&p[1..], &t[e..], &had, steps, then) }
        Want::Again(q, sep, op) => {
            let want = wants(q)?; let mut names = vec![]; vars(q, &mut names);
            // Each time around on its own, and then all of them together.
            struct Way<'w> { want: Vec<Want<'w>>, sep: &'w [TokenTree], op: char, names: Vec<String> }
            fn go(w: &Way<'_>, l: &mut Vec<Had>, t: &[TokenTree], had: &Had, steps: &mut usize, end: &mut dyn FnMut(&[TokenTree], &Had, &mut usize) -> Option<Had>) -> Option<Had> {
                let more = w.op != '?' || l.is_empty();
                let from = if l.is_empty() { Some(t) } else if t.len() >= w.sep.len() && w.sep.iter().zip(t).all(|(a, b)| same(a, b)) { Some(&t[w.sep.len()..]) } else { None };
                if let (true, Some(u)) = (more, from.filter(|u| !u.is_empty())) {
                    let mut one = None; let mut at = 0;
                    // The first way in which it fits, with what comes after that.
                    let r = fits(&w.want, u, &Had::new(), steps, &mut |rest, got, steps| {
                        if rest.len() == u.len() { return None; }
                        l.push(got.clone()); let r = go(w, l, rest, had, steps, end); l.pop(); if r.is_some() { one = Some(()); at = rest.len(); } r
                    });
                    let _ = (one, at); if r.is_some() { return r; }
                }
                if w.op == '+' && l.is_empty() { return None; }
                let mut had = had.clone();
                for n in &w.names { had.insert(n.clone(), Got::Many(l.iter().filter_map(|h| h.get(n).cloned()).collect())); }
                end(t, &had, steps)
            }
            go(&Way { want, sep, op: *op, names }, &mut vec![], t, had, steps, &mut |t, had, steps| fits(&p[1..], t, had, steps, then))
        }
    }
}

/// A token of the result: what is written in the macro, or what it was given.
#[derive(Clone, Debug)]
enum Bit { Own(TokenTree), Open(Delimiter), Close(Delimiter), Given(Given) }
/// `of`: what `$crate` is, if not this one.
fn write_in(body: &[TokenTree], had: &Had, of: Option<&str>, out: &mut Vec<Bit>) -> Option<()> {
    let mut i = 0;
    while i < body.len() {
        // `{ #![allow(non_snake_case)] .. }`: an expression may only have that in a macro, and it is about warnings.
        if is_punct(Some(&body[i]), '#') {
            let n = if is_punct(body.get(i + 1), '!') { 2 } else { 1 };
            if let Some(TokenTree::Group(g)) = body.get(i + n).filter(|g| matches!(g, TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket)) { if matches!(g.stream().into_iter().next(), Some(TokenTree::Ident(l)) if l == "allow" || l == "warn" || l == "expect") { i += n + 1; continue; } }
        }
        if is_punct(Some(&body[i]), '$') {
            match body.get(i + 1)? {
                TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => {
                    let (sep, op, n) = again(&body[i + 2..])?; i += 2 + n;
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    fn names(t: &[TokenTree], out: &mut Vec<String>) { for (i, x) in t.iter().enumerate() { match x { TokenTree::Group(g) => names(&g.stream().into_iter().collect::<Vec<_>>(), out), TokenTree::Ident(n) if i > 0 && is_punct(t.get(i - 1), '$') => out.push(n.to_string()), _ => {} } } }
                    let mut l = vec![]; names(&inner, &mut l);
                    let many: Vec<usize> = l.iter().filter_map(|n| if let Some(Got::Many(l)) = had.get(n) { Some(l.len()) } else { None }).collect();
                    let times = *many.first()?; if many.iter().any(|n| *n != times) || op == '?' && times > 1 { return None; }
                    for k in 0..times {
                        if k > 0 { out.extend(sep.iter().cloned().map(Bit::Own)); }
                        let one: Had = had.iter().map(|(n, g)| (n.clone(), match g { Got::Many(m) if l.contains(n) => m[k].clone(), g => g.clone() })).collect();
                        write_in(&inner, &one, of, out)?;
                    }
                }
                TokenTree::Ident(n) if n == "crate" => { if let Some(c) = of { for s in [Spacing::Joint, Spacing::Alone] { out.push(Bit::Own(proc_macro2::Punct::new(':', s).into())); } out.push(Bit::Own(proc_macro2::Ident::new(c, n.span()).into())); i += 2; continue; } out.push(Bit::Own(TokenTree::Ident(proc_macro2::Ident::new("crate", n.span())))); i += 2; }
                TokenTree::Ident(n) => match had.get(&n.to_string()) { Some(Got::One(g)) => { out.push(Bit::Given(g.clone())); i += 2; } Some(Got::Many(_)) => return None, None => { out.push(Bit::Own(body[i].clone())); i += 1; } },
                // `$$`, `${count(x)}`
                _ => return None,
            }
            continue;
        }
        match &body[i] {
            TokenTree::Group(g) => { out.push(Bit::Open(g.delimiter())); write_in(&g.stream().into_iter().collect::<Vec<_>>(), had, of, out)?; out.push(Bit::Close(g.delimiter())); }
            t => out.push(Bit::Own(t.clone())),
        }
        i += 1;
    }
    Some(())
}

/// Does it stay together wherever it is put?
fn close(e: &Expr) -> bool { match e { Expr::Lit(_) | Expr::Path(_) | Expr::Call(_) | Expr::MethodCall(_) | Expr::Paren(_) | Expr::Macro(_) | Expr::Index(_) | Expr::Tuple(_) | Expr::Array(_) => true, Expr::Field(_) => true, _ => false } }
fn expr(t: &[TokenTree]) -> Option<Expr> { syn::parse2(t.iter().cloned().collect()).ok() }

/// The result as text, in the lines from which it came.
struct Page { s: String, /** How many lines down it is by now. */ line: usize, /** Names that the macro itself wrote, and where. */ own: Vec<(usize, usize)>, /** Its texts. */ says: Vec<(usize, usize)>, glue: bool }
impl Page {
    fn word(&mut self, w: &str, glue: bool) -> (usize, usize) { if !self.glue && !self.s.is_empty() && !self.s.ends_with(|c: char| c.is_whitespace()) { self.s.push(' '); } let a = self.s.len(); self.s.push_str(w); self.line += w.matches('\n').count(); self.glue = glue; (a, self.s.len()) }
    /// `Some(None)`: cannot be done.
    fn given(&mut self, g: &Given, src: &Text<'_>, top: usize, paren: Option<(&str, &str)>) -> Option<()> {
        let (Some(a), Some(b)) = (g.tokens.first(), g.tokens.last()) else { return Some(()) };
        let (a, b) = (at(a.span().start()), at(b.span().end()));
        let (i, e) = src.cut(a, b)?; let s = &src.s[i..e]; let down = a.0.checked_sub(top)?;
        // `'a` and `=>` belong together, so what is before it has to be apart.
        self.glue = false;
        if let Some(p) = paren { self.word(p.0, true); }
        if down >= self.line { while self.line < down { self.s.push('\n'); self.line += 1; } self.word(s, false); }
        else if s.contains('\n') { let s = g.tokens.iter().cloned().collect::<TokenStream>().to_string(); if s.contains('\n') { return None; } self.word(&s, false); }
        else { self.word(s, false); }
        if let Some(p) = paren { self.glue = true; self.word(p.1, false); }
        Some(())
    }
}

/// Every variable of a file: its name, where it is made, and from where to where it can be seen.
struct Scopes { l: Vec<(String, At, At, At)>, end: At }
impl Scopes {
    fn pat(&mut self, p: &Pat, from: At, to: At) { struct N<'x>(&'x mut Vec<(String, At, At, At)>, At, At); impl<'a> Visit<'a> for N<'_> { fn visit_pat_ident(&mut self, i: &'a syn::PatIdent) { self.0.push((i.ident.to_string(), at(i.ident.span().start()), self.1, self.2)); visit::visit_pat_ident(self, i); } } N(&mut self.l, from, to).visit_pat(p); }
    fn seen(&self, n: &str, here: At) -> Option<At> { self.l.iter().filter(|x| x.0 == n && x.2 <= here && here < x.3).map(|x| x.1).max() }
}
impl<'a> Visit<'a> for Scopes {
    fn visit_block(&mut self, b: &'a Block) { let was = std::mem::replace(&mut self.end, at(b.brace_token.span.close().end())); visit::visit_block(self, b); self.end = was; }
    fn visit_local(&mut self, l: &'a syn::Local) { let to = self.end; self.pat(&l.pat, at(l.semi_token.span.end()), to); visit::visit_local(self, l); }
    fn visit_arm(&mut self, a: &'a syn::Arm) { self.pat(&a.pat, at(a.pat.span().end()), at(a.body.span().end())); visit::visit_arm(self, a); }
    fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) { for p in &c.inputs { self.pat(p, at(c.or2_token.span().end()), at(c.body.span().end())); } visit::visit_expr_closure(self, c); }
    fn visit_expr_for_loop(&mut self, f: &'a syn::ExprForLoop) { self.pat(&f.pat, at(f.body.brace_token.span.open().start()), at(f.body.brace_token.span.close().end())); visit::visit_expr_for_loop(self, f); }
    fn visit_expr_if(&mut self, i: &'a syn::ExprIf) { let was = std::mem::replace(&mut self.end, at(i.then_branch.brace_token.span.close().end())); self.visit_expr(&i.cond); self.end = was; self.visit_block(&i.then_branch); if let Some((_, e)) = &i.else_branch { self.visit_expr(e); } }
    fn visit_expr_while(&mut self, i: &'a syn::ExprWhile) { let was = std::mem::replace(&mut self.end, at(i.body.brace_token.span.close().end())); self.visit_expr(&i.cond); self.end = was; self.visit_block(&i.body); }
    fn visit_expr_let(&mut self, l: &'a syn::ExprLet) { let to = self.end; self.pat(&l.pat, at(l.expr.span().end()), to); visit::visit_expr_let(self, l); }
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) { self.of(&f.sig, &f.block); visit::visit_item_fn(self, f); }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) { self.of(&f.sig, &f.block); visit::visit_impl_item_fn(self, f); }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) { if let Some(b) = &f.default { self.of(&f.sig, b); } visit::visit_trait_item_fn(self, f); }
}
impl Scopes { fn of(&mut self, s: &syn::Signature, b: &Block) { for a in &s.inputs { if let syn::FnArg::Typed(t) = a { self.pat(&t.pat, at(b.brace_token.span.open().start()), at(b.brace_token.span.close().end())); } } } }

struct Written<'m> { m: &'m Macros, file: &'m str, all: &'m syn::File, foreign: &'m Foreign, had: Vec<(String, usize, usize)>, names: std::cell::OnceCell<Scopes> }
impl Written<'_> {
    /// Each of these, and what is in the brackets of others. `around`: where all of this comes from, if not from the file itself.
    fn all(&mut self, l: &[Use<'_>], more: &[More], t: &Text<'_>, around: Option<At>, deep: usize, out: &mut Vec<(usize, usize, String)>) {
        for u in l {
            let (a, b) = (at(u.mac.path.span().start()), u.end);
            let Some((i, e)) = t.cut(a, b) else { continue };
            let n = name_of(u.mac);
            let s = self.one(u, t, around.unwrap_or(a), deep);
            match s { Some(s) => { if around.is_none() { self.had.push((n, a.0, b.0)); } out.push((i, e, s)); } None => {} }
        }
        for e in more { let mut v = Finder { m: self.m, foreign: self.foreign, out: vec![], on: true, more: vec![] }; match e { More::Expr(e) => v.visit_expr(e), More::Pat(p) => v.visit_pat(p) } let (o, m) = (v.out, v.more); self.all(&o, &m, t, around, deep, out); }
    }
    fn one(&mut self, u: &Use<'_>, t: &Text<'_>, here: At, deep: usize) -> Option<String> {
        let name = name_of(u.mac);
        if deep > DEEP { return None; }
        let (of, n) = self.m.whose(u.mac, self.foreign)?; let d = self.m.find(self.file, of.as_deref(), &n, here)?;
        let given: Vec<TokenTree> = u.mac.tokens.clone().into_iter().collect();
        let (had, body) = d.arms().iter().find_map(|(p, b)| { let mut steps = 0; Some((fits(&wants(p)?, &given, &Had::new(), &mut steps, &mut |rest, had, _| rest.is_empty().then(|| had.clone()))?, b)) })?;
        let mut l = vec![]; write_in(body, &had, d.of.as_deref(), &mut l)?;
        // What belongs to the expression, and not to what is around it.
        if u.sort == Sort::Expr || matches!(u.sort, Sort::Stmt(false, true)) { while matches!(l.last(), Some(Bit::Own(t)) if is_punct(Some(t), ';')) && !l[..l.len() - 1].iter().scan(0, |d, b| { match b { Bit::Open(_) => *d += 1, Bit::Close(_) => *d -= 1, _ => {} } Some((*d, b)) }).any(|(d, b)| d == 0 && matches!(b, Bit::Own(t) if is_punct(Some(t), ';'))) { l.pop(); } }
        let top = u.mac.path.span().start().line; let lines = u.end.0 - top;
        // Where that is, would be another answer in what is written out.
        if l.windows(2).any(|w| matches!(w, [Bit::Own(TokenTree::Ident(n)), Bit::Own(t)] if is_punct(Some(t), '!') && (n == "column" || n == "line" && lines > 0))) { return None; }
        let mut p = Page { s: String::new(), line: 0, own: vec![], says: vec![], glue: false };
        // Names that you gave it.
        let mut yours = HashSet::new();
        for (i, b) in l.iter().enumerate() {
            match b {
                Bit::Own(t) => { let (s, glue) = (t.to_string(), matches!(t, TokenTree::Punct(p) if p.spacing() == Spacing::Joint)); let w = p.word(&s, glue); match t { TokenTree::Ident(_) => p.own.push(w), TokenTree::Literal(_) => p.says.push(w), _ => {} } }
                Bit::Open(d) => { p.word(match d { Delimiter::Parenthesis => "(", Delimiter::Brace => "{", Delimiter::Bracket => "[", Delimiter::None => "" }, false); }
                Bit::Close(d) => { p.word(match d { Delimiter::Parenthesis => ")", Delimiter::Brace => "}", Delimiter::Bracket => "]", Delimiter::None => "" }, false); }
                Bit::Given(g) => {
                    yours.extend(crate::prog::idents(g.tokens.iter().cloned().collect()));
                    let (before, after) = (i.checked_sub(1).map(|i| &l[i]), l.get(i + 1));
                    let comma = |b: Option<&Bit>| matches!(b, Some(Bit::Own(t)) if is_punct(Some(t), ','));
                    let own_call = |b: Option<&Bit>| matches!(b, Some(Bit::Open(_))); let end = matches!(after, Some(Bit::Close(_)));
                    let alone = (comma(before) || own_call(before)) && (comma(after) || end);
                    let next = |c: char| matches!(after, Some(Bit::Own(t)) if is_punct(Some(t), c));
                    let paren = match g.kind.as_str() {
                        "expr" | "expr_2021" => { let e = expr(&g.tokens)?; let call = matches!(after, Some(Bit::Open(Delimiter::Parenthesis))); let field = matches!(e, Expr::Field(_)) && call; if close(&e) && !field || alone && !self.to_own(&l, i) { None } else { Some(("(", ")")) } }
                        "ty" if next(':') && matches!(l.get(i + 2), Some(Bit::Own(t)) if is_punct(Some(t), ':')) && matches!(after, Some(Bit::Own(TokenTree::Punct(p))) if p.spacing() == Spacing::Joint) => Some(("<", ">")),
                        "ty" if g.tokens.iter().any(|t| is_punct(Some(t), '+')) && !alone => Some(("(", ")")),
                        "literal" if g.tokens.len() > 1 && !alone => Some(("(", ")")),
                        "pat" if g.tokens.iter().any(|t| is_punct(Some(t), '|')) => Some(("(", ")")),
                        _ => None,
                    };
                    p.given(g, t, top, paren)?;
                }
            }
            if p.s.len() > LONG { return None; }
        }
        if p.line > lines { return None; }
        // A name in there that nobody makes there is what it was where the macro was made. To code that stands here it may be another one.
        let s = rename(&p, u.sort, &yours, &name, &|n| { let l = self.names.get_or_init(|| { let mut s = Scopes { l: vec![], end: (usize::MAX, 0) }; s.visit_file(self.all); s }); l.seen(n, here) == d.until.and_then(|_| l.seen(n, d.from)) })?;
        // Those that are in there now.
        let s = self.inner(&s, u.sort, here, deep)?;
        let has = s.matches('\n').count(); if has > lines { return None; }
        let s = match u.sort {
            Sort::Expr | Sort::Stmt(false, true) if s.trim().is_empty() => if u.sort == Sort::Expr { return None } else { s },
            Sort::Expr => { let e = syn::parse_str::<Expr>(&s).ok()?; if close(&e) { s } else { format!("({s})") } }
            Sort::Stmt(false, true) => match syn::parse_str::<Expr>(&s) { Ok(e) if close(&e) => s, Ok(_) => format!("({s})"), Err(_) => { Block::parse_within.parse_str(&s).ok()?; s } },
            Sort::Stmt(semi, _) => { Block::parse_within.parse_str(&format!("{s};")).ok()?; match s.rfind(';').filter(|_| semi && s.trim_end().ends_with(';')) { Some(i) => format!("{}{}", &s[..i], &s[i + 1..]), None => s } }
            Sort::Pat => { let p = Pat::parse_multi_with_leading_vert.parse_str(&s).ok()?; if matches!(p, Pat::Or(_)) { format!("({s})") } else { s } }
            Sort::Type => { syn::parse_str::<Type>(&s).ok()?; s }
            Sort::Items => { syn::parse_file(&s).ok()?; s }
            Sort::Members => { members(&s)?; s }
        };
        Some(s + &"\n".repeat(lines - has))
    }
    /// Does it go on to another macro of yours? To that, an expression is one thing, whatever is in it.
    fn to_own(&self, l: &[Bit], i: usize) -> bool {
        let mut d = 0;
        for k in (0..i).rev() { match &l[k] { Bit::Close(_) => d += 1, Bit::Open(_) if d > 0 => d -= 1, Bit::Open(_) => { if k >= 2 && matches!(&l[k - 1], Bit::Own(t) if is_punct(Some(t), '!')) { return matches!(&l[k - 2], Bit::Own(TokenTree::Ident(n)) if self.m.names.contains(&n.to_string())); } } _ => {} } }
        false
    }
    fn inner(&mut self, s: &str, sort: Sort, here: At, deep: usize) -> Option<String> {
        if !self.m.names.iter().any(|n| used(s, n)) { return Some(s.into()); }
        let mut v = Finder { m: self.m, foreign: self.foreign, out: vec![], on: true, more: vec![] };
        // It lives as long as what was found in it.
        let (e, b, p, t, i, m);
        match sort {
            Sort::Expr => { e = syn::parse_str::<Expr>(s).ok()?; v.visit_expr(&e); }
            Sort::Stmt(semi, last) => { let stmts = Block::parse_within.parse_str(s).ok()?; b = Block { brace_token: Default::default(), stmts }; v.visit_block(&b); if !last || semi { if let Some(Use { sort: x @ Sort::Stmt(false, true), .. }) = v.out.last_mut() { if matches!(b.stmts.last(), Some(Stmt::Macro(_) | Stmt::Expr(Expr::Macro(_), _))) { *x = Sort::Stmt(false, false); } } } }
            Sort::Pat => { p = Pat::parse_multi_with_leading_vert.parse_str(s).ok()?; v.visit_pat(&p); }
            Sort::Type => { t = syn::parse_str::<Type>(s).ok()?; v.visit_type(&t); }
            Sort::Items => { i = syn::parse_file(s).ok()?; v.on = false; v.visit_file(&i); }
            Sort::Members => { m = members(s)?; v.on = false; for i in &m { v.visit_impl_item(i); } }
        }
        let mut l = vec![]; let (o, m) = (v.out, v.more); self.all(&o, &m, &Text::new(s), Some(here), deep + 1, &mut l);
        put(s, l)
    }
}

fn members(s: &str) -> Option<Vec<syn::ImplItem>> { (|i: ParseStream| { let mut l = vec![]; while !i.is_empty() { l.push(i.parse()?); } Ok(l) }).parse_str(s).ok() }
/// Variables that the macro makes for itself are not yours, also if they have the same name. `same`: this one, which it does not make, is what it is around the macro.
fn rename(p: &Page, sort: Sort, yours: &HashSet<String>, name: &str, same: &dyn Fn(&str) -> bool) -> Option<String> {
    if p.own.is_empty() || matches!(sort, Sort::Pat | Sort::Type) { return Some(p.s.clone()); }
    #[derive(Default)]
    struct V { /** Made here. */ made: Vec<(At, String)>, /** `x` in `Point { x }`. */ short: Vec<At>, /** `x` in `Point { x: 1 }`, or in `x = 1` for a format. */ label: Vec<At>, marks: Vec<(At, String)>, /** Texts for a `format!`. */ says: Vec<At> }
    impl<'a> Visit<'a> for V {
        fn visit_pat_ident(&mut self, i: &'a syn::PatIdent) { let n = i.ident.to_string(); if !n.starts_with(|c: char| c.is_uppercase()) || i.by_ref.is_some() || i.mutability.is_some() { self.made.push((at(i.ident.span().start()), n)); } visit::visit_pat_ident(self, i); }
        fn visit_field_value(&mut self, f: &'a syn::FieldValue) { if let syn::Member::Named(n) = &f.member { if f.colon_token.is_none() { self.short.push(at(n.span().start())); } else { self.label.push(at(n.span().start())); } } self.visit_expr(&f.expr); }
        fn visit_field_pat(&mut self, f: &'a syn::FieldPat) { if let syn::Member::Named(n) = &f.member { if f.colon_token.is_none() { self.short.push(at(n.span().start())); } else { self.label.push(at(n.span().start())); } } self.visit_pat(&f.pat); }
        fn visit_lifetime(&mut self, l: &'a syn::Lifetime) { self.marks.push((at(l.apostrophe.start()), l.ident.to_string())); }
        fn visit_macro(&mut self, m: &'a Macro) { for e in &crate::sure::inside(m) { let mut v = V::default(); v.visit_expr(e); self.made.extend(v.made); self.short.extend(v.short); self.label.extend(v.label); self.says.extend(v.says); }
            // `format!("{x}", x = 1)`
            let l: Vec<TokenTree> = m.tokens.clone().into_iter().collect(); for (i, t) in l.iter().enumerate() { if let TokenTree::Ident(n) = t { if i > 0 && is_punct(l.get(i - 1), ',') && is_punct(l.get(i + 1), '=') && !is_punct(l.get(i + 2), '=') { self.label.push(at(n.span().start())); } } }
            if m.path.segments.last().map_or(false, |s| { let n = s.ident.to_string(); PLAIN.contains(&n.as_str()) || STD.contains(&n.as_str()) }) { self.says.extend(l.iter().filter_map(|t| if let TokenTree::Literal(l) = t { Some(at(l.span().start())) } else { None })); } }
    }
    let t = Text::new(&p.s); let mut v = V::default();
    let stmts = matches!(sort, Sort::Stmt(..)) && syn::parse_str::<Expr>(&p.s).is_err(); let items = matches!(sort, Sort::Items | Sort::Members);
    if sort == Sort::Items { v.visit_file(&syn::parse_file(&p.s).ok()?); }
    else if sort == Sort::Members { for i in &members(&p.s)? { v.visit_impl_item(i); } }
    else if stmts { for s in &Block::parse_within.parse_str(&p.s).or_else(|_| Block::parse_within.parse_str(&format!("{};", p.s))).ok()? { v.visit_stmt(s); } }
    else { v.visit_expr(&syn::parse_str::<Expr>(&p.s).ok()?); }
    let own: HashMap<usize, usize> = p.own.iter().copied().collect();
    let spot = |a: At| t.byte(a);
    // A label of the macro, and one of yours that is called the same.
    if v.marks.iter().any(|(a, n)| spot(*a).map_or(false, |i| own.contains_key(&(i + 1))) && yours.contains(n)) { return None; }
    let made: HashSet<String> = v.made.into_iter().filter(|(a, _)| spot(*a).map_or(false, |i| own.contains_key(&i))).map(|x| x.1).filter(|n| !items || yours.contains(n)).collect();
    // A function is never called like one of its variables.
    if items && p.own.iter().any(|(a, b)| made.contains(&p.s[*a..*b]) && p.s[..*a].trim_end().ends_with("fn")) { return None; }
    let (short, label, says): (HashSet<usize>, HashSet<usize>, HashSet<usize>) = (v.short.into_iter().filter_map(spot).collect(), v.label.into_iter().filter_map(spot).collect(), v.says.into_iter().filter_map(spot).collect());
    let new = |n: &str| { let mut s = format!("{}__{name}", n.trim_start_matches("r#")); while yours.contains(&s) { s.push('_'); } s };
    let mut l = vec![];
    for (a, b) in &p.own {
        let n = &p.s[*a..*b]; if label.contains(a) || n.starts_with(|c: char| c.is_uppercase()) || matches!(n, "self" | "crate" | "super") { continue; }
        let (before, after) = (p.s[..*a].trim_end(), p.s[*b..].trim_start());
        if before.ends_with('.') && !before.ends_with("..") || before.ends_with("::") || after.starts_with("::") || after.starts_with('!') && !after.starts_with("!=") || before.ends_with('\'') { continue; }
        if !made.contains(n) { if !items && !same(n) { return None; } continue; }
        l.push((*a, *b, if short.contains(a) { format!("{n}: {}", new(n)) } else { new(n) }));
    }
    // `{x}` in a text of the macro is its own `x`, too.
    for (a, b) in &p.says {
        let s = &p.s[*a..*b]; let mut out = String::new(); let mut end = 0;
        for (i, _) in s.match_indices('{') { if i < end || s[..i].ends_with('{') { continue; } let r = &s[i + 1..]; let n = &r[..r.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(0)]; if made.contains(n) && r[n.len()..].starts_with(['}', ':']) { out += &s[end..=i]; out += &new(n); end = i + 1 + n.len(); } }
        if end > 0 { if !says.contains(a) { return None; } l.push((*a, *b, out + &s[end..])); }
    }
    put(&p.s, l)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn out(t: &str) -> String { let m = Macros::of([("a.rs".to_string(), t)], HashSet::new()); let m = Macros::known(&m.list(), HashSet::new()); assert_eq!(m.list(), Macros::of([("a.rs".to_string(), t)], HashSet::new()).list()); let s = m.write_out("a.rs", t).map_or(t.to_string(), |s| s.0); assert_eq!(s.lines().count(), t.lines().count()); syn::parse_file(&s).unwrap(); s }
    /// The text of `f` afterwards, without spaces.
    fn f(t: &str) -> String { let s = out(t); let i = s.rfind("fn f").unwrap(); s[i..].split_whitespace().collect::<String>() }
    #[test] fn simple() {
        let ok = "macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Err(e.into()), } }; }\n";
        assert_eq!(f(&format!("{ok}fn f() {{ let a = ok!(g(1)); ok!(h(a)); ok!(a.b).c() }}")), "fnf(){leta=(matchg(1){Ok(v__ok)=>v__ok,Err(e__ok)=>returnErr(e__ok.into()),});matchh(a){Ok(v__ok)=>v__ok,Err(e__ok)=>returnErr(e__ok.into()),};(matcha.b{Ok(v__ok)=>v__ok,Err(e__ok)=>returnErr(e__ok.into()),}).c()}");
        // `v` here is mine, and that in the macro is its own.
        assert!(f(&format!("{ok}fn f() {{ let v = ok!(v + 1); }}")).contains("match(v+1){Ok(v__ok)=>v__ok,Err(e__ok)=>"));
        assert!(f(&format!("{ok}fn f() {{ vec![ok!(a), format!(\"{{}}\", ok!(b))] }}")).contains("(matcha{"));
        assert!(f(&format!("{ok}fn f() {{ assert!(ok!(a)); json!(ok!(b)) }}")).contains("assert!(ok!(a));json!(ok!(b))"));
    }
    #[test] fn lines_stay() {
        let t = "macro_rules! both { ($a:expr, $b:expr $(,)?) => { ($a, $b) }; }\nfn f() {\n    both!(\n        one(1), // first\n        two(\n            2),\n    );\n    three()\n}";
        let s = out(t); let line = |w: &str| s.lines().position(|l| l.contains(w)).unwrap(); assert_eq!((line("one(1)"), line("two("), line("2)"), line("three()")), (3, 4, 5, 7));
        // Twice what is in two lines.
        let s = out("macro_rules! twice { ($a:expr) => { $a + $a }; }\nfn f() -> u8 {\n    twice!(g(\n        1))\n}"); assert_eq!(s.split_whitespace().collect::<String>().matches("g(1)").count(), 2);
    }
    #[test] fn again_and_again() {
        assert_eq!(f("macro_rules! max { ($x:expr) => { $x }; ($x:expr, $($y:expr),+) => {{ let a = $x; let b = max!($($y),+); if a > b { a } else { b } }}; }\nfn f(a: u8) -> u8 { max!(a, 2, 3) }"), "fnf(a:u8)->u8{({leta__max=a;letb__max=({leta__max=2;letb__max=3;ifa__max>b__max{a__max}else{b__max}});ifa__max>b__max{a__max}else{b__max}})}");
        assert_eq!(f("macro_rules! map { ($($k:expr => $v:expr),* $(,)?) => {{ let mut m = Map::new(); $(m.insert($k, $v);)* m }}; }\nfn f(m: u8) { let x = map! { 1 => m, 2 => 3 + 4, }; }"), "fnf(m:u8){letx=({letmutm__map=Map::new();m__map.insert(1,m);m__map.insert(2,3+4);m__map});}");
        assert_eq!(f("macro_rules! set { ($o:ident { $($f:ident: $v:expr),* }) => { $( $o.$f = $v; )* }; }\nfn f() { set!(a { b: 1, c: 2 }); }"), "fnf(){a.b=1;a.c=2;}");
        assert_eq!(f("macro_rules! n { () => { 0 }; ($h:tt $($t:tt)*) => { 1 + n!($($t)*) }; }\nfn f() -> u8 { n!(a (b c) =>) * 2 }"), "fnf()->u8{(1+(1+(1+0)))*2}");
        assert_eq!(f("macro_rules! m { ($($a:ident => [$($b:expr),*]);*) => { vec![$(($a, vec![$($b),*])),*] }; }\nfn f() { m!(a => [1, 2]; b => []) }"), "fnf(){vec![(a,vec![1,2]),(b,vec![])]}");
    }
    #[test] fn names() {
        // What a macro puts next to your code is not in the way of it.
        assert_eq!(f("macro_rules! add { ($a:ident, $e:expr) => { let n = $e; $a += n; }; }\nfn f(n: u8) { let mut a = n; add!(a, 1 + 1); a + n }"), "fnf(n:u8){letmuta=n;letn__add=(1+1);a+=n__add;a+n}");
        // But a name that you gave it is yours.
        assert_eq!(f("macro_rules! var { ($a:ident = $e:expr) => { let $a = $e; }; }\nfn f() { var!(x = 1); x }"), "fnf(){letx=1;x}");
        assert_eq!(f("macro_rules! p { ($x:expr) => {{ let y = $x; P { x: 1, y } .y }}; }\nfn f(y: u8) { p!(y) }"), "fnf(y:u8){({lety__p=y;P{x:1,y:y__p}.y})}");
        // `{y}` in a text changes as well, if that is what it is.
        assert_eq!(f("macro_rules! p { ($x:expr) => {{ let y = $x; format!(\"{y} {{y}} {y:?} {}\", 1) }}; }\nfn f(y: u8) { p!(y) }"), "fnf(y:u8){({lety__p=y;format!(\"{y__p}{{y}}{y__p:?}{}\",1)})}");
        assert!(f("macro_rules! p { ($x:expr) => {{ let y = $x; g(\"{y}\", y) }}; }\nfn f(y: u8) { p!(y) }").contains("p!(y)"));
        // `err` in `bail` is the one of the function, also where another one is closer. If that is one of yours, it stays a macro.
        let bail = "let mut err; macro_rules! bail { ($e:expr) => {{ err = $e; return err; }}; } macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(err) => bail!(err) } }; }";
        assert!(f(&format!("fn f() {{ {bail} ok!(g()) }}")).ends_with("(matchg(){Ok(v__ok)=>v__ok,Err(err__ok)=>({err=err__ok;returnerr;})})}"));
        assert!(f(&format!("fn f() {{ {bail} match g() {{ Err(err) => bail!(1), _ => bail!(2) }} }}")).ends_with("matchg(){Err(err)=>bail!(1),_=>({err=2;returnerr;})}}"));
        // A function that the macro calls, and a variable of yours.
        assert!(f("fn g() {}\nmacro_rules! c { () => { g() }; }\nfn f(g: fn()) { c!() }").contains("c!()"));
        // Something of the function around it.
        assert_eq!(f("fn f() { let mut n = 0; macro_rules! up { ($x:expr) => { n += $x }; } up!(2); up!(n) }").matches("n+=").count(), 3);
    }
    #[test] fn types_and_patterns() {
        assert_eq!(f("macro_rules! new { ($t:ty) => { $t::new() }; }\nfn f() { new!(Vec<u8>) }"), "fnf(){<Vec<u8>>::new()}");
        assert_eq!(f("macro_rules! small { () => { 1 | 2 }; }\nfn f(x: u8) { match x { small!() => 1, _ => 0 } }"), "fnf(x:u8){matchx{(1|2)=>1,_=>0}}");
        assert_eq!(f("macro_rules! small { () => { 1 | 2 }; }\nfn f(x: u8) { matches!(x, small!() if x > 1) }"), "fnf(x:u8){matches!(x,(1|2)ifx>1)}");
        assert_eq!(f("macro_rules! is { ($e:expr, $p:pat) => { match $e { $p => true, _ => false } }; }\nfn f(x: u8) { is!(x, Some(1) | None) }"), "fnf(x:u8){(matchx{(Some(1)|None)=>true,_=>false})}");
        assert_eq!(f("macro_rules! go { ($f:expr, $x:expr) => { $f($x) }; }\nfn f() { go!(self.f, 1 as u8) }"), "fnf(){(self.f)(1asu8)}");
        assert_eq!(f("macro_rules! one { ($n:ident) => {{ #![allow(non_snake_case)] #[allow(unused)] let $n = 1; $n }}; }\nfn f() { let A = one!(A); }"), "fnf(){letA=({letA=1;A});}");
        let left = |t: &str| { let m = Macros::of([("a.rs".to_string(), t)], HashSet::new()); let mut l: Vec<String> = m.left([("a.rs".to_string(), t)]).into_iter().collect(); l.sort(); l.join(" ") };
        assert_eq!(left("//! `ok!(1)`\nmacro_rules! ok { () => { 1 }; } macro_rules! token { () => { ok!() }; } /// ok!()\nfn f() { \"token!()\"; }"), "");
        assert_eq!(left("macro_rules! ok { () => { 1 }; } macro_rules! token { () => { ok!() }; } macro_rules! no { () => { tok!() }; }\nfn f() { [token!()] }"), "ok token");
        assert_eq!(f("macro_rules! at { () => { (line!(), column!()) }; }\nfn f() { at!() }"), "fnf(){at!()}");
        assert_eq!(f("macro_rules! at { ($($t:tt)*) => { (line!(), $($t)*) }; }\nfn f() { at!(1); at!(\n1) }"), "fnf(){(line!(),1);at!(1)}");
        assert_eq!(f("macro_rules! say { ($e:expr) => { stringify!($e) }; }\nfn f() { say!(a+b) }"), "fnf(){stringify!(a+b)}");
    }
    #[test] fn whole_functions() {
        assert_eq!(out("macro_rules! get { ($($n:ident: $t:ty),*) => { $(pub fn $n(&self) -> &$t { &self.$n })* }; }\nimpl X { get!(a: u8, b: Vec<u8>); fn c(&self) { } }").split_whitespace().skip(14).collect::<String>(), "})*};}implX{pubfna(&self)->&u8{&self.a}pubfnb(&self)->&Vec<u8>{&self.b}fnc(&self){}}");
        let s = out("macro_rules! op { ($n:ident, $($t:ty)*, $e:expr) => { $(impl Op for $t { fn $n(self, a: $t) -> $t { let b = $e; b(a) } })* }; }\n\nop!(add, u8 u16, |x| {\n    let b = 1;\n    x + b\n});\nfn last() {}");
        assert_eq!((s.matches("impl Op for").count(), s.lines().position(|l| l.contains("fn last")), s.contains("let b__op = (|x| {")), (3, Some(6), true));
        assert_eq!(f("macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Err(e) } }; }\nmacro_rules! def { ($n:ident) => { fn $n() -> R { ok!(g()) } }; }\ndef! { f }"), "fnf()->R{(matchg(){Ok(v__ok)=>v__ok,Err(e__ok)=>returnErr(e__ok)})}");
    }
    #[test] fn whose() {
        // One of `std` with that name is meant, unless it is made just before.
        assert!(Macros::of([("b.rs".into(), "macro_rules! vec { () => { 1 }; }")], HashSet::new()).write_out("a.rs", "fn f() { vec!() }").is_none());
        assert_eq!(for_tests("a/b.rs", "#[cfg(test)] mod tests;\n#[cfg(test)]\nmod x { mod y; }\nmod z;"), ["a/b/tests.rs", "a/b/tests/"]); assert_eq!(for_tests("lib.rs", "#[cfg(test)] mod of;"), ["of.rs", "of/"]);
        assert!(Macros::of([("b.rs".into(), "macro_rules! ensure { () => { 1 }; }")], HashSet::new()).write_out("a.rs", "use anyhow::ensure;\nfn f() { ensure!() }").is_none());
        assert!(Macros::of([("b.rs".into(), "macro_rules! x { () => { 1 }; }"), ("c.rs".into(), "macro_rules! x { () => { 2 }; }")], HashSet::new()).write_out("a.rs", "fn f() { x!() }").is_none());
        assert_eq!(Macros::of([("b.rs".into(), "macro_rules! x { () => { $crate::y() }; }")], HashSet::new()).write_out("a.rs", "fn f() { crate::x!() }").unwrap().0.replace(' ', ""), "fnf(){crate::y()}");
        // One of another crate of the workspace.
        let mut m = Macros::default(); m.read_of(Some("core"), "c.rs", "#[macro_export] macro_rules! re { ($n:ident) => { let $n = $crate::new!(1); }; }\n#[macro_export] macro_rules! new { ($e:expr) => { $crate::Re($e) }; }\nmacro_rules! hid { () => { 1 }; }");
        assert_eq!(m.write_out("a.rs", "use core::{re as r, hid};\nfn f() { r!(a); core::re!(b); re!(c); hid!() }").unwrap().0.split_whitespace().skip(5).collect::<String>(), "fnf(){leta=::core::Re(1);letb=::core::Re(1);re!(c);hid!()}");
        assert!(out("macro_rules! x { () => { 1 }; }\n#[test]\nfn f() { x!(); }").contains("x!()"));
    }
}
