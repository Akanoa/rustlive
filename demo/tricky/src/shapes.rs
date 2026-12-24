//! Generic types as they are used, function pointers and trait objects.
use std::fmt::{self, Display, Formatter};

pub struct Pair<T> { left: T, right: T }
pub struct Row<'a> { cells: Pair<&'a str>, width: usize }
impl<'a> Row<'a> { pub fn show(&self) -> String { format!("{:>w$}|{}", self.cells.left, self.cells.right, w = self.width) } }
pub fn row<'a>(l: &'a str, r: &'a str) -> Row<'a> { Row { cells: Pair { left: l, right: r }, width: 4 } }

pub type Op = fn(i32, i32) -> Result<i32, String>;
pub enum Function { One(fn(i32) -> i32), Two(Op) }
fn double(a: i32) -> i32 { a * 2 }
fn div(a: i32, b: i32) -> Result<i32, String> { if b == 0 { Err("division by zero".into()) } else { Ok(a / b) } }
pub fn find(name: &str) -> Option<Function> { Some(match name { "double" => Function::One(double), "div" => Function::Two(div), _ => return None }) }
pub fn call(f: &Function, a: i32, b: i32) -> Result<i32, String> { match f { Function::One(f) => Ok(f(a)), Function::Two(f) => f(a, b) } }

pub trait Paint { fn paint(&self, f: &mut Formatter, color: bool) -> fmt::Result; }
pub struct Wrapper<'a>(&'a dyn Paint, bool);
impl Display for Wrapper<'_> { fn fmt(&self, f: &mut Formatter) -> fmt::Result { self.0.paint(f, self.1) } }
pub struct Name(String);
pub struct Number { value: i32 }
impl Paint for Name { fn paint(&self, f: &mut Formatter, color: bool) -> fmt::Result { if color { write!(f, "*{}*", self.0) } else { write!(f, "{}", self.0) } } }
impl Paint for Number { fn paint(&self, f: &mut Formatter, _: bool) -> fmt::Result { write!(f, "#")?; Display::fmt(&self.value, f) } }
pub fn painted(n: &Name, v: &Number) -> String { format!("{} {} {}", Wrapper(n, true), Wrapper(n, false), Wrapper(v, true)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_generic_type_with_lifetimes() { assert_eq!(row("ab", "c").show(), "  ab|c"); }
    #[test]
    fn a_table_of_functions() {
        assert_eq!(call(&find("double").unwrap(), 4, 0), Ok(8));
        assert_eq!(call(&find("div").unwrap(), 9, 2), Ok(4));
        assert_eq!(call(&find("div").unwrap(), 9, 0), Err("division by zero".to_string()));
        assert!(find("x").is_none());
    }
    #[test] fn trait_objects() { assert_eq!(painted(&Name("n".into()), &Number { value: 5 }), "*n* n #5"); }
}
