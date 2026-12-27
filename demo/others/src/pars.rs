//! `IResult` is a `Result`, whatever it is called. Parsers are functions that give functions.
use nom::{IResult, Parser, character::complete::digit1, number::complete::double, combinator::opt, bytes::complete::tag};
pub fn num(s: &str) -> IResult<&str, f64> { let (s, x) = double(s)?; Ok((s, x * 2.0)) } pub fn dig(s: &str) -> IResult<&str, &str> { digit1(s) } pub fn may(s: &str) -> IResult<&str, Option<f64>> { opt(double).parse(s) }
pub fn two(s: &str) -> IResult<&str, (f64, Option<f64>)> { let (s, a) = num(s)?; let (s, b) = may(s)?; Ok((s, (a, b))) } pub fn len(s: &str) -> IResult<&str, usize> { let (rest, d) = dig(s)?; match d.len() { 1 | 2 => Ok((rest, d.len())), _ => Err(nom::Err::Error(nom::error::Error::new(s, nom::error::ErrorKind::Digit))) } }
pub fn unit(s: &str) -> IResult<&str, f64> { let (s, x) = num(s)?; let (s, _) = tag("deg")(s)?; Ok((s, x)) }
#[test] fn pars() { assert_eq!(two("1.5"), Ok(("", (3.0, None)))); assert_eq!(two("1.5-2"), Ok(("", (3.0, Some(-2.0))))); assert!(two("x").is_err()); assert_eq!(unit("2deg"), Ok(("", 4.0))); assert!(unit("2").is_err()); assert_eq!(len("12a"), Ok(("a", 2))); assert!(len("1234").is_err()); assert!(len("a").is_err()); }
