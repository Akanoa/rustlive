mod parts;
use parts::Part;
use std::process::ExitCode;

struct Known { a: u32 }
fn secret(k: &Known) -> u32 { k.a * 2 }

fn line(n: u32) -> String { format!("start {}", secret(&Known { a: n })) }

fn main() -> ExitCode {
    let part = Part::new(env!("CARGO_BIN_NAME"));
    if std::env::args().any(|a| a == "once") { println!("{} {}", line(7), part.name()); println!("{}", module_path!()); return ExitCode::from(3); }
    loop { println!("{} {}", line(7), part.name()); std::thread::sleep(std::time::Duration::from_millis(20)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn doubles() { assert_eq!(line(4), "start 8"); assert_eq!(Part::new("x").name(), "<x>"); }
}
