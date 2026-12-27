use crate::tree::{Kind, Store, Tree};
use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ops::Range;

type Result<T> = core::result::Result<T, Error>;

/// What can go wrong.
#[derive(Debug, PartialEq)]
pub enum Error { /** Nothing there. */ Empty, /** The wrong end. */ End(String, usize) }

enum Token<'a> { Open(&'a str, Range<usize>), Text(&'a str, Range<usize>), Close(&'a str, Range<usize>) }
fn tokens<'a>(s: &'a str, f: &mut dyn FnMut(Token<'a>) -> Result<()>) -> Result<()> {
    let mut at = 0;
    for w in s.split(' ') {
        let r = at..at + w.len(); at = r.end + 1;
        if let Some(n) = w.strip_prefix('<') { f(Token::Open(n, r))? } else if let Some(n) = w.strip_suffix('>') { f(Token::Close(n, r))? } else { f(Token::Text(w, r))? }
    }
    Ok(())
}
struct Context<'a> { tree: Tree<'a>, open: Vec<&'a str>, after: Vec<Cow<'a, str>>, spans: Vec<Range<usize>> }
impl<'a> Context<'a> {
    fn token(&mut self, t: Token<'a>) -> Result<()> {
        match t {
            Token::Open(n, r) => { self.end_text(); self.open.push(n); self.tree.nodes.push(crate::tree::Node { kind: Kind::Part(n), range: r.start..r.start, depth: self.open.len() as _ }); }
            Token::Text(t, r) => { if self.after.is_empty() { self.tree.nodes.push(crate::tree::Node { kind: Kind::Text(Store::Borrowed(t)), range: r.clone(), depth: self.open.len() as _ }); } self.after.push(Cow::Borrowed(t)); self.spans.push(r); }
            Token::Close(n, r) => close(n, r, self)?,
        }
        Ok(())
    }
    fn merge(&mut self) {
        let node = &mut self.tree.nodes.last_mut().unwrap();
        let text = match &mut node.kind { Kind::Text(text) => text, _ => unreachable!() };
        *text = Store::new_owned(&self.after.join("+"));
    }
    fn end_text(&mut self) { if self.after.is_empty() { return; } if self.after.len() > 1 { self.merge(); } self.after.clear(); }
}
fn close<'a>(n: &'a str, r: Range<usize>, c: &mut Context<'a>) -> Result<()> {
    c.end_text();
    if c.open.last().map_or(true, |o| *o != n) { return Err(Error::End(n.to_string(), r.start)); }
    c.open.pop();
    let i = c.tree.nodes.iter().rposition(|x| matches!(x.kind, Kind::Part(p) if p == n)).unwrap();
    let part = &mut c.tree.nodes[i];
    part.range.end = r.end;
    Ok(())
}
/// `<a text more a>`
pub fn parse(s: &str) -> core::result::Result<Tree<'_>, Error> {
    if s.is_empty() { return Err(Error::Empty); }
    let mut c = Context { tree: Tree { nodes: Vec::new() }, open: Vec::new(), after: Vec::new(), spans: Vec::with_capacity(s.len() / 2) };
    tokens(s, &mut |t| c.token(t))?;
    c.end_text();
    Ok(c.tree)
}
