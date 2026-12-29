//! What a thread has read of the source is worth keeping when it ends. Every test runs in a thread of
//! its own, and to read all of a program takes most of the time that a small test needs.
//!
//! None of it may be in use any more: it counts its owners without looking at other threads. And
//! `proc_macro2` has a table per thread that says in which line a token is. So the next thread gets
//! the same table: with a text for each file that has its lines, and nothing in them.
use std::cell::RefCell;
use std::str::FromStr;
use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};

/// A file, from which number on its characters are counted, and where its first token is.
struct File { at: u32, blank: String, first: Option<(Span, LineColumn)> }
/// The files that this thread knows the places of, and where the last of them ends.
#[derive(Default)]
pub struct Files { l: Vec<File>, end: u32 }
thread_local!(static FILES: RefCell<Files> = const { RefCell::new(Files { l: vec![], end: 0 }) });
/// Other texts may come before the first file, but not more than this.
const FIRST: u32 = 1 << 14;

/// The number that the next text begins with.
fn next() -> Option<u32> {
    let t = TokenStream::from_str("x").ok()?.into_iter().next()?;
    let TokenTree::Ident(i) = t else { return None };
    // `bytes(17..18)`
    let s = format!("{:?}", i.span()); s.strip_prefix("bytes(")?.strip_suffix(')')?.split_once("..")?.1.parse::<u32>().ok().map(|n| n + 1)
}
/// As long as `text`, with the same lines. A text is counted before somebody looks into it, and that ends at the first `\``.
fn blank(text: impl Iterator<Item = char>) -> String { let mut first = true; text.map(|c| if c == '\n' { c } else if std::mem::take(&mut first) { '`' } else { ' ' }).collect() }
/// Goes on from `at` to `to`.
fn skip(at: u32, to: u32) -> Option<()> { if at < to { let _ = TokenStream::from_str(&blank(std::iter::repeat(' ').take((to - at - 1) as usize))); } (at <= to).then_some(()) }

/// `syn` leaves out a first line like `#!/usr/bin/env run`.
fn begins(text: &str) -> &str { let t = text.strip_prefix('\u{feff}').unwrap_or(text); match t.strip_prefix("#!") { Some(r) if !r.trim_start().starts_with('[') => &t[t.find('\n').unwrap_or(t.len())..], _ => t } }
/// Reads a file whose places somebody may ask for.
pub fn read(text: &str) -> syn::Result<syn::File> {
    let at = next().and_then(|n| if n < FIRST && FILES.with(|f| f.borrow().l.is_empty()) { skip(n, FIRST)?; Some(FIRST) } else { Some(n) });
    let r = syn::parse_file(text);
    if let Some(at) = at {
        let first = r.as_ref().ok().and_then(|f| f.items.first()).and_then(|i| quote::ToTokens::to_token_stream(i).into_iter().next()).map(|t| (t.span(), t.span().start()));
        FILES.with(|f| f.borrow_mut().l.push(File { at, blank: blank(begins(text).chars()), first }));
    }
    r
}
/// That was all of them. What comes now are types and the like, and nobody asks where they are.
pub fn done() { let n = next().unwrap_or(0); FILES.with(|f| f.borrow_mut().end = n); }
/// All of them, for another thread. `None` if they cannot be told apart.
pub fn leave() -> Option<Files> { FILES.try_with(|f| std::mem::take(&mut *f.borrow_mut())).ok().filter(|f| !f.l.is_empty() && f.end > 0) }
/// From now on this thread knows them.
pub fn enter(f: Files) -> bool {
    let go = || {
        let mut at = next()?;
        for x in &f.l { skip(at, x.at)?; let _ = TokenStream::from_str(&x.blank); at = x.at + x.blank.len() as u32 + 1; }
        skip(at, f.end)?;
        f.l.iter().filter_map(|x| x.first).all(|(s, p)| s.start() == p).then_some(())
    };
    if go().is_none() { return false; }
    FILES.with(|l| *l.borrow_mut() = f); true
}
