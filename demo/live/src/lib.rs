pub struct Known { pub a: u32 }
fn secret(k: &Known) -> u32 { k.a * 2 }

pub fn text(n: u32) -> String {
    format!("start {}", secret(&Known { a: n }))
}
