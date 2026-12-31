use goods::{money, Code, Config, Item, Section, Sort, Tag, Watched};
use store::thing::{self, Kind};
use store::{Error, Label, Shop};

/// Has another meaning than in both crates it uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Missing { pub times: u32 }

pub fn shop() -> Shop { Shop::open(&["tea", "cup", "pot", "jar"]) }
pub fn names(s: &Shop) -> String { s.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(",") }
pub fn kinds(s: &Shop) -> String {
    let mut out = String::new();
    for i in s.iter() {
        match &i.kind {
            Kind::Plain => out.push('p'),
            Kind::Sale(n) if *n > 20 => out.push_str(&format!("s{n}")),
            Kind::Sale(_) => out.push('-'),
            Kind::Gift { to } => out.push_str(to),
        }
    }
    out
}
pub fn sorted(i: &Item) -> u32 { if let Sort::Sale(n) = i.kind { n } else if i.kind == thing::Kind::Plain { 1 } else { 0 } }
pub fn dearer(s: &mut Shop) -> u32 { s.each(|i| { i.price += 1; if let Kind::Gift { to } = &mut i.kind { to.push('!'); } i.sell(); }); s.sum() }
pub fn make(n: u32) -> Item { Item::new("new", n, Kind::Sale(n)) }
pub fn both() -> (Config, store::Config) { (Config { currency: "$".into(), digits: 3 }, store::Config { digits: "many".into(), currency: 7 }) }
pub fn paid(s: &Shop, name: &str) -> Result<String, Error> { let n = s.pay(name)?; let c = Config::default(); Ok(money(&c, n)) }
pub fn missing(s: &Shop, name: &str) -> Missing { match s.find(name) { Ok(_) => Missing { times: 0 }, Err(store::Missing(n)) => Missing { times: n.len() as u32 } } }
pub fn same(a: &str, b: &str) -> bool { Code(a.into()) == Code(b.into()) }
pub fn code(a: &str) -> String { format!("{:?}", Code(a.into())) }
pub fn labels(s: &Shop) -> String { s.iter().map(|i| i.twice()).collect::<Vec<_>>().join(" ") }
pub fn shown(s: &Shop) -> String { s.iter().map(|i| format!("{i}; ")).collect() }
pub fn changed(mut c: Config) -> Config { c.digits += 1; c.currency.push('x'); c }

pub struct Chapter { pub number: Section, pub inside: Vec<Chapter> }
/// The next ones get other numbers, and what is in them.
pub fn renumber(l: &mut [Chapter], level: usize, by: u32) { for c in l { c.number[level] += by; renumber(&mut c.inside, level, by); } }
pub fn deepest(l: &[Chapter]) -> u32 { l.iter().map(|c| c.number[c.number.len() - 1].max(deepest(&c.inside))).max().unwrap_or(0) }
fn closes(open: &str, name: &str) -> bool { open == name || matches!(open, "li") && name == "ul" }
/// How many are still open after this one.
pub fn close(open: &mut Vec<Tag>, name: &str) -> usize { while let Some(t) = open.pop() { if closes(&t, name) { break; } } open.len() }
pub fn total(s: &Section) -> u32 { let mut n = 0; for x in s.iter() { n += x; } for x in &**s { n += x; } n + s.iter().copied().max().unwrap_or(0) + if s.is_empty() { 100 } else { s.first().map_or(0, |x| *x) } }
pub fn deeper(s: &mut Section, by: u32) -> usize { s.push(by); if let Some(x) = s.last_mut() { *x += 1; } for x in s.iter_mut() { *x *= 2; } s.retain(|x| *x != 4); s.len() }
pub fn spelled(t: &Tag) -> String { let mut out = String::new(); out.push_str(t); if t.starts_with('u') && t.len() == 2 { out += &t.to_uppercase(); } for c in t.chars().rev() { out.push(c); } if &**t == "li" { out.push('!'); } format!("{}{out}", &t[1..]) }
pub fn watched(w: &mut Watched) -> u32 { let n = w.len() as u32; w.push(n); w[0] += 7; let m = w[0] + w.iter().sum::<u32>(); w.sort(); if w.contains(&8) { w.clear(); } m }
pub fn halved(s: &Section) -> (usize, u32) { let n = s.halves().count(); let mut l: Vec<u32> = s.halves().map(|x| x + 1).collect(); for (i, x) in s.halves().enumerate() { if i > 0 { l.push(*x); } } (n, l.iter().sum()) }
pub struct Under(pub u32);
impl goods::Judge for Under { fn good(&self, n: u32) -> bool { n < self.0 } }
pub fn judge(n: u32) -> (usize, usize) { (goods::judged(Under(n), &[1, 5, 9]), goods::judged(&&Under(n), &[1, 2])) }
/// With a macro of another crate, and an `n` of its own.
pub fn worth(s: &Shop) -> String { let n = 7; format!("{} {}", goods::add_up!(s.iter(), i => i.pay() + n), n) }

pub fn text(n: u32) -> String {
    let s = shop();
    format!("start {} {}", n + 7, names(&s))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_others_deref_to() {
        let c = |n: &[u32], inside| Chapter { number: Section(n.to_vec()), inside };
        let mut l = vec![c(&[1], vec![c(&[1, 1], vec![])]), c(&[2], vec![])];
        renumber(&mut l, 0, 3); assert_eq!((l[0].number.clone(), l[0].inside[0].number.clone(), l[1].number.clone()), (Section(vec![4]), Section(vec![4, 1]), Section(vec![5])));
        assert_eq!(deepest(&l), 5);
        assert_eq!((total(&Section(vec![])), total(&Section(vec![2, 5]))), (100, 14 + 5 + 2));
        let mut s = Section(vec![2, 5]); assert_eq!((deeper(&mut s, 3), &s), (2, &Section(vec![10, 8])));
        assert_eq!((spelled(&Tag::new("ul")), spelled(&Tag::new("li"))), ("lulULlu".into(), "iliil!".into()));
        assert_eq!(halved(&Section(vec![1, 2, 3])), (2, 2 + 4 + 3)); assert_eq!((judge(6), judge(2)), ((2, 102), (1, 1)));
        assert_eq!(worth(&shop()), "670 7");
        let mut w = Watched::default(); w.push(1); w.push(2); assert_eq!((watched(&mut w), w.times, w.len()), (8 + 8 + 2 + 2, 6, 0));
        let mut open = ["ul", "li", "p"].map(Tag::new).to_vec();
        assert_eq!((close(&mut open, "p"), close(&mut open, "ul"), close(&mut open, "b")), (2, 1, 0));
    }
    #[test]
    fn all_of_it() {
        let mut s = shop();
        assert_eq!(names(&s), "tea,cup,pot,jar");
        assert_eq!(kinds(&s), "ps25Annp");
        assert_eq!(s.iter().map(sorted).collect::<Vec<_>>(), [1, 25, 0, 1]);
        assert_eq!(dearer(&mut s), 101 + 151 + 401);
        assert_eq!(kinds(&s), "ps25Ann!p");
        assert_eq!(make(10).pay(), 9);
        assert_eq!(both().0.currency, "$");
        assert_eq!(both().1, store::Config { digits: "many".into(), currency: 7 });
        assert_eq!(paid(&s, "cup"), Ok("1.51 EUR".into()));
        assert_eq!(paid(&s, "car"), Err(Error::Missing("car".into())));
        assert_eq!(paid(&Shop::default(), "car"), Err(Error::Empty));
        assert_eq!(missing(&s, "spoon"), Missing { times: 5 });
        assert_eq!(missing(&s, "tea"), Missing { times: 0 });
        assert!(same("a1", "A1") && !same("a1", "a2"));
        assert_eq!(code("a1"), "#A1");
        assert_eq!(labels(&s), "<tea> <tea> <cup> <cup> <pot> <pot> <jar> <jar>");
        assert_eq!(shown(&shop()), "tea for 100; cup for 150; pot for 0; jar for 400; ");
        assert_eq!(changed(Config::default()), Config { digits: 3, currency: "EURx".into() });
        println!("hello from all of it");
    }
}
