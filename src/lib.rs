//! rustlive: a small Rust interpreter that swaps in only the functions that
//! changed, and can call into compiled code through `Host`. See README.md.
#![cfg_attr(feature = "live", feature(specialization), allow(incomplete_features))]
// The program itself needs only a part of what the apps use.
#![cfg_attr(not(feature = "live"), allow(dead_code))]
// Prevent unwrap/expect in non-test code (warn-level: visible in CI, not blocking).
// Test code is exempt via clippy.toml (allow-unwrap-in-tests = true).
#![warn(clippy::unwrap_used)]
#![warn(clippy::expect_used)]
// Dense code style: many clippy lints conflict with intentional patterns.
#![allow(clippy::unnecessary_map_or)]
#![allow(clippy::possible_missing_else)]
#![allow(clippy::collapsible_else_if)]
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::type_complexity)]
#![allow(clippy::mutable_key_type)]
#![allow(clippy::needless_borrow)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::writeln_empty_string)]
#![allow(clippy::manual_map)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::macro_metavars_in_unsafe)]
#![allow(clippy::manual_repeat_n)]
#![allow(clippy::needless_borrows_for_generic_args)]
#![allow(clippy::explicit_auto_deref)]
#![allow(clippy::manual_contains)]
#![allow(clippy::question_mark)]
#![allow(clippy::wrong_self_convention)]
#![allow(clippy::inherent_to_string)]
#![allow(clippy::format_in_format_args)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::unused_unit)]
#![allow(clippy::let_and_return)]
#![allow(clippy::needless_return)]
#![allow(clippy::single_match)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::err_expect)]
#![allow(clippy::unnecessary_lazy_evaluations)]
#![allow(clippy::unnecessary_filter_map)]
#![allow(clippy::bind_instead_of_map)]
#![allow(clippy::option_map_or_none)]
#![allow(clippy::iter_next_slice)]
#![allow(clippy::iter_nth_zero)]
#![allow(clippy::get_first)]
#![allow(clippy::len_zero)]
#![allow(clippy::comparison_chain)]
#![allow(clippy::manual_range_contains)]
#![allow(clippy::manual_strip)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::needless_bool)]
#![allow(clippy::bool_comparison)]
#![allow(clippy::neg_multiply)]
#![allow(clippy::double_parens)]
#![allow(clippy::clone_on_copy)]
#![allow(clippy::suspicious_double_ref_op)]
#![allow(clippy::redundant_clone)]
#![allow(clippy::redundant_pattern_matching)]
#![allow(clippy::redundant_guards)]
#![allow(clippy::redundant_field_names)]
#![allow(clippy::redundant_static_lifetimes)]
#![allow(clippy::redundant_closure_call)]
#![allow(clippy::used_underscore_binding)]
#![allow(clippy::unused_io_amount)]
#![allow(clippy::for_loops_over_fallibles)]
#![allow(clippy::never_loop)]
#![allow(clippy::while_let_loop)]
#![allow(clippy::while_let_on_iterator)]
#![allow(clippy::explicit_counter_loop)]
#![allow(clippy::explicit_into_iter_loop)]
#![allow(clippy::explicit_iter_loop)]
#![allow(clippy::for_kv_map)]
#![allow(clippy::for_loop_over_option)]
#![allow(clippy::iter_cloned_collect)]
#![allow(clippy::iter_next_loop)]
#![allow(clippy::iter_skip_next)]
#![allow(clippy::manual_flatten)]
#![allow(clippy::manual_memcpy)]
#![allow(clippy::manual_non_exhaustive)]
#![allow(clippy::manual_ok_or)]
#![allow(clippy::manual_unwrap_or)]
#![allow(clippy::map_clone)]
#![allow(clippy::map_entry)]
#![allow(clippy::map_flatten)]
#![allow(clippy::match_like_matches_macro)]
#![allow(clippy::match_ref_pats)]
#![allow(clippy::match_wild_err_arm)]
#![allow(clippy::mem_replace_with_default)]
#![allow(clippy::new_without_default)]
#![allow(clippy::no_effect)]
#![allow(clippy::nonminimal_bool)]
#![allow(clippy::op_ref)]
#![allow(clippy::option_and_then_some)]
#![allow(clippy::option_as_ref_deref)]
#![allow(clippy::option_map_unit_fn)]
#![allow(clippy::or_fun_call)]
#![allow(clippy::ptr_arg)]
#![allow(clippy::search_is_some)]
#![allow(clippy::should_implement_trait)]
#![allow(clippy::single_char_pattern)]
#![allow(clippy::single_component_path_imports)]
#![allow(clippy::stable_sort_primitive)]
#![allow(clippy::to_string_in_format_args)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::unnecessary_fold)]
#![allow(clippy::unnecessary_mut_passed)]
#![allow(clippy::unnecessary_operation)]
#![allow(clippy::unnecessary_sort_by)]
#![allow(clippy::unnecessary_unwrap)]
#![allow(clippy::unusual_byte_groupings)]
#![allow(clippy::useless_asref)]
#![allow(clippy::useless_conversion)]
#![allow(clippy::useless_format)]
#![allow(clippy::useless_let_if_seq)]
#![allow(clippy::useless_vec)]
#![allow(clippy::vec_box)]
#![allow(clippy::vec_init_then_push)]
#![allow(clippy::zero_prefixed_literal)]
#[cfg(feature = "live")] pub mod any;
#[cfg(feature = "live")] mod ask;
mod hand;
pub mod again; pub mod cfgs; pub mod eval; #[cfg(feature = "cli")] pub mod gen; #[cfg(feature = "cli")] pub mod quick; #[macro_use] pub mod list; pub mod lower; pub mod macros; pub mod of; #[cfg(feature = "cli")] pub mod patch; pub mod prog; #[macro_use] pub mod rt; mod stacks; pub mod sure; pub mod text; pub mod value; #[cfg(feature = "cli")] pub mod wrap; #[cfg(feature = "cli")] pub mod ws;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// How the message starts if the reason is in your code, not in ours.
pub const BROKEN: &str = "the crate does not compile";

thread_local!(static T0: Instant = Instant::now());
pub fn t0() -> Instant { T0.with(|t| *t) }

pub fn files(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(p).unwrap().map(|e| e.unwrap().path()).collect(); v.sort(); for q in v { files(&q, out); } } else if p.extension().map_or(false, |e| e == "rs") { out.push(p.into()); }
}
/// `core.rs`, of a `#[path = "core.rs"] mod imp;`.
pub fn given_path(a: &[syn::Attribute]) -> Option<String> { a.iter().find_map(|a| if a.path().is_ident("path") { if let syn::Meta::NameValue(v) = &a.meta { if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = &v.value { return Some(s.value()); } } None } else { None }) }
/// The files that a crate consists of, from its top file down.
fn reach(top: &Path, out: &mut std::collections::HashSet<PathBuf>) {
    fn go(l: &[syn::Item], dir: &Path, out: &mut std::collections::HashSet<PathBuf>) {
        for i in l { if let syn::Item::Mod(m) = i {
            let n = m.ident.to_string(); let n = n.trim_start_matches("r#");
            if let Some((_, l)) = &m.content { go(l, &dir.join(n), out); continue; }
            let l = match given_path(&m.attrs) { Some(p) => vec![dir.join(p)], None => vec![dir.join(format!("{n}.rs")), dir.join(n).join("mod.rs")] };
            for f in l { if f.is_file() { reach(&f, out); } }
        } }
    }
    if !out.insert(top.into()) { return; }
    let t = std::fs::read_to_string(top).unwrap_or_default();
    // Most have no `mod name;`, and reading all of an app properly takes a while.
    if !t.match_indices("mod").any(|(i, _)| { let r = t[i + 3..].trim_start(); let r = r.strip_prefix("r#").unwrap_or(r); let n = r.find(|c: char| c != '_' && !c.is_alphanumeric()).unwrap_or(0); n > 0 && r[n..].trim_start().starts_with(';') }) { return; }
    let Ok(f) = syn::parse_file(&t) else { return };
    let (dir, name) = (top.parent().unwrap(), top.file_stem().unwrap_or_default());
    let dir = if out.len() == 1 || name == "mod" || name == "lib" || name == "main" { dir.to_path_buf() } else { dir.join(name) };
    go(&f.items, &dir, out);
}
/// Other programs among the sources, `src/cli/main.rs` say, are crates of their own, and so are the modules that only they have.
pub fn of_others(root: &Path) -> std::collections::HashSet<PathBuf> {
    let Some(own) = ["lib.rs", "main.rs"].iter().map(|n| root.join(n)).find(|f| f.is_file()) else { return Default::default() };
    type Set = std::collections::HashSet<PathBuf>; let (mut all, mut l, mut m): (Vec<PathBuf>, Set, Set) = Default::default(); files(root, &mut all);
    let starts = |t: &str| t.lines().any(|l| { let l = l.strip_prefix("pub ").unwrap_or(l); l.strip_prefix("async ").unwrap_or(l).starts_with("fn main(") });
    for f in all.iter().filter(|f| **f != own && std::fs::read_to_string(f).map_or(false, |t| starts(&t))) { let mut one = std::collections::HashSet::new(); reach(f, &mut one); m.extend(one); }
    if !m.is_empty() { reach(&own, &mut l); m.retain(|f| !l.contains(f)); }
    m
}
/// `src/routes/login/post.rs` is module `routes::login::post`.
pub fn module(root: &Path, p: &Path) -> String {
    let rel = p.strip_prefix(root).ok().filter(|r| !r.as_os_str().is_empty()).map(|r| r.to_path_buf()).unwrap_or_else(|| p.file_name().unwrap().into());
    let mut v: Vec<String> = rel.with_extension("").iter().map(|s| s.to_string_lossy().into()).collect();
    if v.len() > 1 && v.last().map_or(false, |l| l == "mod") { v.pop(); }
    v.join("::")
}
pub type Stamp = (SystemTime, u64);
pub fn stamp_text(s: Stamp) -> String { format!("{} {}", s.0.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()), s.1) }
/// A line of `stamps.txt`, behind the name: when the file was changed, and what was in it.
pub fn stamp_line(f: &Path) -> Option<String> { let s = stamp_text(stamp(f)?); Some(format!("{s}\t{:x}", text_id(&std::fs::read_to_string(f).unwrap_or_default()))) }
pub fn text_id(t: &str) -> u64 { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }
/// Is it as it was when that line was written?
pub fn untouched(line: &str, f: &Path, now: Option<Stamp>) -> bool { let (s, t) = line.split_once('\t').unwrap_or((line, "")); now.is_some_and(|n| s == stamp_text(n)) || std::fs::read_to_string(f).is_ok_and(|x| format!("{:x}", text_id(&x)) == t) }
pub fn stamp(f: &Path) -> Option<Stamp> { let m = std::fs::metadata(f).ok()?; Some((m.modified().ok()?, m.len())) }
pub fn parse(f: &Path) -> Result<Option<syn::File>, String> {
    let src = std::fs::read_to_string(f).unwrap_or_default();
    if src.is_empty() { return Ok(None); } // caught mid-write: the next pass sees the rest
    parse_text(f, &src).map(Some)
}
pub fn parse_text(f: &Path, src: &str) -> Result<syn::File, String> { said(f, syn::parse_file(src)) }
/// With the place of the error.
pub fn said(f: &Path, r: syn::Result<syn::File>) -> Result<syn::File, String> { r.map_err(|e| { let s = e.span().start(); format!("{}:{}:{}: {e}", f.display(), s.line, s.column + 1) }) }
/// The file without the `#[cfg(test)] mod tests { ... }` at its end, which a
/// running program has no use for and which is often half of the text.
pub fn without_tests(src: &str) -> &str {
    let Some(i) = src.rfind("\n#[cfg(test)]\nmod ") else { return src };
    let rest = src[i + 1..].trim_end();
    // Its closing brace is the last line, and the only one that starts a line.
    let whole = rest.lines().nth(1).map_or(false, |m| m.trim_end().ends_with('{')) && rest.lines().skip(2).filter(|x| x.starts_with('}')).count() == 1 && rest.lines().last() == Some("}");
    if whole { &src[..i + 1] } else { src }
}
