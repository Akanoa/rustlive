use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind { Plain, Sale(u32), Gift { to: String } }

#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub name: String, pub price: u32, pub kind: Kind, sold: u32 }

pub type Items = Vec<Item>;

impl Item {
    pub fn new(name: &str, price: u32, kind: Kind) -> Item { Item { name: name.to_string(), price, kind, sold: 0 } }
    pub fn pay(&self) -> u32 { match &self.kind { Kind::Plain => self.price, Kind::Sale(off) => self.price - self.price * off / 100, Kind::Gift { .. } => 0 } }
    pub fn sell(&mut self) -> u32 { self.sold += 1; self.sold }
}
impl fmt::Display for Item { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{} for {}", self.name, self.pay()) } }
#[derive(Debug, PartialEq)]
pub struct Missing(pub String);
/// Other crates use this one.
#[macro_export]
macro_rules! add_up { ($l:expr, $i:ident => $e:expr) => {{ let mut n = 0; for $i in $l { n += $e; } $crate::item::rounded(n) }}; }
pub fn rounded(n: u32) -> u32 { n / 10 * 10 }
