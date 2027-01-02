// A tree that the interpreter made, and a map of references into it. Part of what goes over it is compiled, so the tree
// goes into memory for some calls, and the references have to find what they point to after that.
#[derive(Debug)] pub enum Expr { Lit(String), Concat(Vec<Expr>), Group(Box<Expr>) }
#[derive(Debug, Clone, Copy)] pub struct Range(usize, usize);
impl Range { fn start(&self) -> usize { self.0 } }
#[derive(Debug)] pub struct Info<'a> { pub(crate) groups: Range, pub hard: bool, pub expr: &'a Expr, pub children: Vec<Info<'a>> }
impl<'a> Info<'a> { pub fn start(&self) -> usize { self.groups.start() } pub fn end(&self) -> usize { self.groups.1 } }
pub fn analyze<'a>(e: &'a Expr, n: usize) -> Info<'a> {
    let mut children = vec![]; let mut at = n;
    match e { Expr::Lit(_) => {} Expr::Concat(l) => for e in l { let c = analyze(e, at); at = c.end(); children.push(c); }, Expr::Group(e) => { let c = analyze(e, at + 1); at = c.end(); children.push(c); } }
    Info { groups: Range(n, at), hard: children.iter().any(|c| c.hard), expr: e, children }
}
pub struct Nodes<'b> { pub of: Vec<&'b Info<'b>> }
impl<'b> Nodes<'b> { pub fn push(&mut self, i: &'b Info<'b>) { self.of.push(i); } pub fn text(&self) -> String { self.of.iter().map(|i| i.children.len().to_string()).collect::<Vec<_>>().join("*") } }
pub struct Comp<'a> { pub out: Vec<String>, pub map: std::collections::HashMap<usize, String>, pub by: std::collections::BTreeMap<usize, &'a Info<'a>> }
pub fn fill<'a>(m: &mut std::collections::BTreeMap<usize, &'a Info<'a>>, info: &'a Info<'a>) { match info.expr { Expr::Group(_) => { m.insert(info.start(), info); } _ => {} } for c in &info.children { fill(m, c); } }
impl<'a> Comp<'a> {
    pub fn visit(&mut self, info: &Info<'_>, hard: bool) -> Result<(), String> {
        match *info.expr {
            Expr::Lit(ref s) => self.out.push(s.clone()),
            Expr::Concat(_) => self.concat(info, hard)?,
            Expr::Group(_) => { let g = info.start(); self.out.push(format!("({g}")); self.group(info, g, hard)?; self.out.push(")".into()); }
        }
        Ok(())
    }
    pub fn concat(&mut self, info: &Info<'_>, hard: bool) -> Result<(), String> { let n = info.start(); for c in &info.children { self.visit(c, hard)?; } self.out.push(format!("{n}-{}", info.end())); Ok(()) }
    pub fn many(&mut self, l: &[&Info<'_>]) { self.out.push(l.iter().map(|i| i.end().to_string()).collect::<Vec<_>>().join("+")); }
    pub fn whole(&mut self, i: &Info<'_>) { self.out.push(format!("{}{}", i.children.len(), i.children.iter().map(|c| c.children.len()).sum::<usize>())); }
    pub fn behind(&mut self, i: &Info<'_>) { let mut l = vec![]; for c in &i.children { if !c.children.is_empty() { l.push(c); } } self.many(&l); let mut n = Nodes { of: vec![] }; for c in i.children.iter().rev() { n.push(c); } self.out.push(n.text()); self.whole(i); for c in l { self.behind(c); self.whole(c); } }
    pub fn calls(&mut self) -> Result<(), String> { let l: Vec<usize> = self.by.keys().copied().collect(); for k in l { let i = self.by[&k]; self.out.push(format!("call {k}")); self.concat(i, true)?; if let Some(j) = self.by.get(&(k + 1)).copied() { self.visit(j, false)?; } } Ok(()) }
    pub fn group(&mut self, info: &Info<'_>, g: usize, hard: bool) -> Result<(), String> { if let Some(c) = info.children.first() { self.map.insert(g, format!("{:?}", c.expr)); self.visit(c, hard)?; } Ok(()) }
}
pub fn all(e: &Expr) -> (Vec<String>, usize) { let i = analyze(e, 0); let mut c = Comp { out: vec![], map: Default::default(), by: Default::default() }; fill(&mut c.by, &i); let n = i.start(); for c in &i.children { std::hint::black_box(c.end()); } let n = n + i.start(); c.visit(&i, false).unwrap(); c.calls().unwrap(); c.behind(&i); (c.out, c.map.len() + n) }
#[test]
fn all_of_it() {
    let e = Expr::Concat(vec![Expr::Lit("a".into()), Expr::Group(Box::new(Expr::Concat(vec![Expr::Lit("b".into()), Expr::Group(Box::new(Expr::Lit("c".into())))]))), Expr::Lit("d".into())]);
    let (l, n) = all(&e);
    assert_eq!(l.join(" "), "a (0 b (1 c ) 1-2 ) d 0-2 call 0 b (1 c ) 1-2 0-2 (1 c ) call 1 c 1-2 2 0*1*0 31 2 2 12 2 1*0 21  0 10 10 21 12"); assert_eq!(n, 2);
}
