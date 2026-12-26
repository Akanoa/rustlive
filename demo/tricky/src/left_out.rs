//! What `#[cfg(..)]` leaves out is not there: not an element, not a statement, not a function.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Color { #[cfg(feature = "red")] Red, #[cfg(feature = "blue")] Blue, Green }
const COLORS: &[Color] = &[#[cfg(feature = "red")] Color::Red, #[cfg(feature = "blue")] Color::Blue, Color::Green];
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "blue", derive(Default))]
struct Paint { #[cfg(feature = "red")] red: u8, #[cfg(feature = "blue")] blue: u8, name: String }

#[cfg(feature = "blue")] fn name() -> &'static str { "blue" }
#[cfg(not(feature = "blue"))] fn name() -> &'static str { "none" }
#[cfg(feature = "red")] fn depth() -> u8 { 1 }
#[cfg(not(feature = "red"))] fn depth() -> u8 { 2 }

fn first() -> Color { *COLORS.first().unwrap() }
fn paint(#[cfg(feature = "red")] red: u8, blue: u8) -> Paint { Paint { #[cfg(feature = "red")] red, #[cfg(feature = "blue")] blue, name: name().into() } }
fn code(c: Color) -> u32 { match c { #[cfg(feature = "red")] Color::Red => 1, #[cfg(feature = "blue")] Color::Blue => 2, _ => 3 } }
fn steps() -> Vec<u8> {
    let mut l = vec![depth()];
    #[cfg(feature = "red")] l.push(10);
    #[cfg(feature = "blue")] { l.push(20); }
    #[cfg(feature = "red")] let more = 5;
    #[cfg(not(feature = "red"))] let more = 6;
    l.push(more); if cfg!(feature = "red") { l.push(30); } if cfg!(all(feature = "blue", not(feature = "red"))) { l.push(40); }
    l
}
fn system() -> &'static str {
    #[cfg(any(unix, windows))] { "known" }
    #[cfg(not(any(unix, windows)))] { "other" }
}

fn about() -> String { format!("{} {} {:?} {}", env!("CARGO_PKG_NAME"), concat!("v", 1), option_env!("NOBODY_SETS_THIS"), concat!(env!("CARGO_PKG_NAME"), "/", 2, '!')) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn what_is_not_there() {
        assert_eq!(first(), Color::Blue); assert_eq!(paint(7), Paint { blue: 7, name: "blue".into() }); assert_eq!(Paint::default().blue, 0);
        assert_eq!([Color::Blue, Color::Green].map(code), [2, 3]); assert_eq!(steps(), [2, 20, 6, 40]); assert_eq!(system(), "known"); assert!(Color::Blue < Color::Green);
    }
    #[test] fn known_while_compiling() { assert_eq!(about(), "tricky v1 None tricky/2!"); }
}
