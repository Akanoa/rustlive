use std::collections::HashMap;
fn fib(n: u32) -> u64 { if n < 2 { n as u64 } else { fib(n - 1) + fib(n - 2) } }
fn sieve(n: usize) -> usize {
    let mut s = vec![true; n + 1];
    s[0] = false;
    s[1] = false;
    let mut i = 2;
    while i * i <= n {
        if s[i] { let mut j = i * i; while j <= n { s[j] = false; j += i; } }
        i += 1;
    }
    s.iter().filter(|x| **x).count()
}
#[derive(Clone, Copy, Debug)]
struct Body { x: f64, y: f64, vx: f64, vy: f64, m: f64 }
fn nbody(steps: usize) -> f64 {
    let mut b = [
        Body { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, m: 1000.0 },
        Body { x: 100.0, y: 0.0, vx: 0.0, vy: 3.0, m: 1.0 },
        Body { x: 0.0, y: 150.0, vx: -2.5, vy: 0.0, m: 2.0 },
    ];
    for _ in 0..steps {
        for i in 0..3 {
            for j in 0..3 {
                if i == j { continue; }
                let (dx, dy) = (b[j].x - b[i].x, b[j].y - b[i].y);
                let d2 = dx * dx + dy * dy + 0.01;
                let f = b[j].m / (d2 * d2.sqrt());
                b[i].vx += dx * f * 0.01;
                b[i].vy += dy * f * 0.01;
            }
        }
        for p in b.iter_mut() { p.x += p.vx * 0.01; p.y += p.vy * 0.01; }
    }
    b.iter().map(|p| 0.5 * p.m * (p.vx * p.vx + p.vy * p.vy)).sum()
}
fn words(n: usize) -> Vec<(String, usize)> {
    let mut seed: u32 = 12345;
    let mut m: HashMap<String, usize> = HashMap::new();
    for _ in 0..n {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let k = (seed >> 16) % 50;
        *m.entry(format!("w{k}")).or_insert(0) += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(3);
    v
}
fn time<T: std::fmt::Debug>(name: &str, f: impl Fn() -> T) {
    let t = std::time::Instant::now();
    let r = f();
    eprintln!("{name} {:.3}", t.elapsed().as_secs_f64() * 1000.0);
    println!("{name}: {r:?}");
}
fn main() {
    time("fib", || fib(27));
    time("sieve", || sieve(1_000_000));
    time("nbody", || nbody(20_000));
    time("words", || words(100_000));
}
