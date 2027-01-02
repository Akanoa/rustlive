// A function kept in an `Arc<dyn Fn>` that other threads may have: one with a name, and a closure that comes in through a generic function.
use std::sync::Arc;
pub type EscapeFn = Arc<dyn Fn(&str) -> String + Send + Sync>;
pub struct Registry { pub names: Vec<String>, escape_fn: EscapeFn }
pub fn html_escape(s: &str) -> String { let mut o = String::new(); for c in s.chars() { if c == '<' { o.push_str("&lt;"); } else { o.push(c); } } o }
impl Registry {
    pub fn new() -> Registry { Registry { names: vec![], escape_fn: Arc::new(html_escape) } }
    pub fn get_escape_fn(&self) -> &dyn Fn(&str) -> String { self.escape_fn.as_ref() }
    pub fn register<F: 'static + Fn(&str) -> String + Send + Sync>(&mut self, f: F) { self.escape_fn = Arc::new(f); }
    pub fn upper(&mut self) { self.escape_fn = Arc::new(|s: &str| s.to_uppercase()); }
    pub fn count(&self) -> usize { self.names.len() }
}
pub struct Ctx { off: bool }
pub fn do_escape(r: &Registry, rc: &Ctx, content: String) -> String { if !rc.off { r.get_escape_fn()(&content) } else { content } }
pub fn all() -> String { let mut r = Registry::new(); let a = do_escape(&r, &Ctx { off: false }, "a<b".into()); let n = r.count(); r.register(|s| s.to_uppercase()); let b = do_escape(&r, &Ctx { off: false }, "a<b".into()); r.upper(); format!("{a} {b} {n} {}", do_escape(&r, &Ctx { off: true }, "x".into())) }
#[test]
fn all_of_it() { assert_eq!(all(), "a&lt;b A<B 0 x"); }
