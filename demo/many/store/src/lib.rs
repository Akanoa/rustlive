//! Between the two others. What it has from `goods` is also found in here.
pub use goods::item as thing;
pub use goods::item::{Items, Missing};
use goods::prelude::*;

/// Not the `Config` of `goods`: the same names mean something else.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config { pub digits: String, pub currency: u8 }

#[derive(Debug, PartialEq)]
pub enum Error { Missing(String), Empty }
impl From<Missing> for Error { fn from(m: Missing) -> Error { Error::Missing(m.0) } }

pub trait Label { fn label(&self) -> String; fn twice(&self) -> String { format!("{0} {0}", self.label()) } }
impl Label for Item { fn label(&self) -> String { format!("<{}>", self.name) } }

#[derive(Default)]
pub struct Shop { items: Items, pub config: Config }
impl Shop {
    pub fn open(names: &[&str]) -> Shop {
        let kinds = [Kind::Plain, Kind::Sale(25), Kind::Gift { to: "Ann".into() }];
        Shop { items: names.iter().enumerate().map(|(i, n)| Item::new(n, 100 * (i as u32 + 1), kinds[i % 3].clone())).collect(), config: Config::default() }
    }
    pub fn iter(&self) -> impl Iterator<Item = &Item> { self.items.iter() }
    pub fn each(&mut self, mut f: impl FnMut(&mut Item)) { for i in &mut self.items { f(i) } }
    pub fn find(&self, name: &str) -> Result<&Item, Missing> { self.items.iter().find(|i| i.name == name).ok_or_else(|| Missing(name.to_string())) }
    pub fn pay(&self, name: &str) -> Result<u32, Error> { if self.items.is_empty() { return Err(Error::Empty); } Ok(self.find(name)?.pay()) }
    pub fn sum(&self) -> u32 { self.items.iter().map(Item::pay).sum() }
}
