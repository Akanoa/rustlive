use goods::{money, Code, Config, Item, Sort};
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

pub fn text(n: u32) -> String {
    let s = shop();
    format!("start {} {}", n + 7, names(&s))
}

#[cfg(test)]
mod tests {
    use super::*;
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
