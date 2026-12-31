//! Numbers: an `f32` is not an `f64` that is printed shorter.
#[derive(Debug, Clone, Copy, PartialEq, Default)] pub struct Dot { x: f32, y: f32 }
fn half(x: f32) -> f32 { x / 3.0 + 0.1 }
fn all() -> String {
    let (a, b) = (0.1f32, 0.2_f32); let c = a + b; let third: f32 = 1.0 / 3.0; let mut s = 0.0; for _ in 0..10 { s += a; }
    let d = Dot { x: 16777216.0, y: 0.7 }; let e = Dot { x: d.x + 1.0, ..d }; let l = [1.1, 2.2, 3.3f32]; let sum: f32 = l.iter().sum(); let top = l.iter().cloned().fold(f32::MIN, f32::max);
    format!("{c} {third} {s} {e:?} {sum} {top} {} {:.3} {} {} {}", half(1.0), third * 2.0, c as f64, (0.1f64 + 0.2) as f32, "0.3".parse::<f32>().unwrap() * 3.0)
}
fn functions(x: f32) -> Vec<String> { vec![x.sin(), x.exp(), x.ln(), x.powf(0.3), x.sqrt().mul_add(x, 0.1), x.max(1.5), x.to_radians(), (x * 100.0).round() / 100.0, std::f32::consts::PI * x].iter().map(|x| x.to_string()).collect() }
fn both(x: f32, y: f64) -> (f64, f32, i32, bool) { (f64::from(x) * y, x * y as f32, (x * 1e10) as i32, x as f64 == 0.1) }
fn sorted(mut l: Vec<f32>) -> Vec<f32> { l.sort_by(|a, b| b.partial_cmp(a).unwrap()); l.dedup(); l }

/// Its `V` is not the struct `V` of another module.
pub type NumMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<crate::bound::PlainHash>>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn small_floats() {
        assert_eq!(all(), "0.3 0.33333334 1.0000001 Dot { x: 16777216.0, y: 0.7 } 6.6000004 3.3 0.43333334 0.667 0.30000001192092896 0.3 0.90000004");
        // What these give is not the same everywhere.
        let x = 0.7f32; assert_eq!(functions(x), [x.sin(), x.exp(), x.ln(), x.powf(0.3), x.sqrt().mul_add(x, 0.1), 1.5, x.to_radians(), 0.7, std::f32::consts::PI * x].map(|x| x.to_string()));
        assert_eq!(both(0.1, 3.0), (0.30000000447034836, 0.3, 1000000000, false)); assert_eq!(sorted(vec![0.5, 1.5, 0.5, 2.5]), [2.5, 1.5, 0.5, 0.5].iter().copied().take(3).collect::<Vec<f32>>());
    }
}
