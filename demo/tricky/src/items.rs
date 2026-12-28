//! A visitor that changes what it gets, next to things made of its parts, as mdBook does it.
use std::path::{Path, PathBuf}; use std::cell::RefCell; use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq)] pub struct Chapter { pub name: String, pub content: String, pub sub: Vec<Item>, pub path: Option<PathBuf> }
#[derive(Debug, Clone, PartialEq)] pub enum Item { Chapter(Chapter), Sep, Part(String) }
#[derive(Debug, Clone, PartialEq)] pub struct Book { pub items: Vec<Item> }
impl Book { pub fn each<F: FnMut(&mut Item)>(&mut self, mut f: F) { each(&mut f, &mut self.items); } }
fn each<'a, F: FnMut(&mut Item), I: IntoIterator<Item = &'a mut Item>>(f: &mut F, items: I) { for i in items { if let Item::Chapter(ch) = i { each(f, &mut ch.sub); } f(i); } }
pub struct Fail { pub content: String }
fn replaced(s: &str, base: PathBuf, p: &Path, depth: usize, title: &mut String, warn: bool) -> Result<String, Fail> { if s == "bad" { return Err(Fail { content: "was bad".into() }); } if s == "title" { *title = "new".into(); } Ok(format!("{s}|{}|{}|{depth}{warn}", base.display(), p.display())) }
pub struct Ctx { pub titles: RefCell<HashMap<PathBuf, String>> }
pub fn run(ctx: &Ctx, mut book: Book) -> Result<Book, String> {
    let dir = PathBuf::from("src"); let mut failed = false; let warn = true;
    book.each(|section: &mut Item| {
        if let Item::Chapter(ref mut ch) = *section {
            if let Some(ref chapter_path) = ch.path {
                let base = chapter_path.parent().map(|d| dir.join(d)).expect("a parent");
                let mut title = ch.name.clone();
                ch.content = replaced(&ch.content, base, chapter_path, 0, &mut title, warn).unwrap_or_else(|e| { failed = true; e.content });
                if title != ch.name { ctx.titles.borrow_mut().insert(chapter_path.clone(), title); }
            }
        }
    });
    if failed && !warn { return Err("failed".into()); }
    Ok(book)
}
#[cfg(test)] mod tests { use super::*;
    fn ch(n: &str, c: &str, sub: Vec<Item>) -> Item { Item::Chapter(Chapter { name: n.into(), content: c.into(), sub, path: Some(format!("a/{n}.md").into()) }) }
    #[test] fn runs() { let ctx = Ctx { titles: Default::default() }; let b = Book { items: vec![ch("one", "x", vec![ch("two", "y", vec![]), ch("three", "bad", vec![])]), Item::Sep, ch("four", "title", vec![])] }; let b = run(&ctx, b).unwrap();
        let mut l = vec![]; b.clone().each(|i| if let Item::Chapter(c) = i { l.push(c.content.clone()); }); let l: Vec<String> = l.iter().map(|s| s.replace('\\', "/")).collect(); assert_eq!(l, ["y|src/a|a/two.md|0true", "was bad", "x|src/a|a/one.md|0true", "title|src/a|a/four.md|0true"]); assert_eq!(ctx.titles.borrow().len(), 1); }
}
