use size::*;
use std::{hint::black_box, time::Instant};

/// Nanoseconds for one call. As many of them as fit into a few milliseconds.
fn time(mut f: impl FnMut()) -> f64 {
    f();
    let (mut n, mut best) = (1u32, f64::MAX);
    loop { let t = Instant::now(); for _ in 0..n { f(); } let d = t.elapsed().as_secs_f64(); if d > 0.004 || n > 1 << 22 { best = best.min(d * 1e9 / n as f64); break; } n *= 4; }
    for _ in 0..2 { let t = Instant::now(); for _ in 0..n { f(); } best = best.min(t.elapsed().as_secs_f64() * 1e9 / n as f64); }
    best
}
fn all(n: usize) -> Vec<(&'static str, f64)> {
    let s: String = "abcdefgh".chars().cycle().take(n).collect(); let i = n / 16 * 8;
    let mut l: Vec<u32> = (0..n as u32).collect();
    let mut o: Vec<Own> = (0..n as i64).map(|n| Own { n, s: n.to_string() }).collect();
    let (mut src, mut text) = (Src { src: &s, at: i }, Text { buf: s.clone(), n: 0 });
    let (mut nums, mut owns) = (Nums { v: l.clone(), n: 0 }, Owns { v: o.clone(), n: 0 });
    let mut maps = Maps { h: (0..n as u32).map(|k| (format!("k{k}"), k)).collect(), b: (0..n as u32).map(|k| (k, Own { n: k as i64, s: String::new() })).collect(), n: 0 };
    let mut out = vec![];
    macro_rules! t { ($($name:ident $e:expr;)*) => { $(out.push((stringify!($name), time(|| { black_box($e); })));)* } }
    t! {
        text_len text_len(&s); text_byte text_byte(&s, i); text_part text_part(&s, i); text_rest text_rest(&s, i); text_starts text_starts(&s, i); text_pass text_pass(&s); text_find text_find(&s, i); text_split text_split(&s, i); string_len string_len(&s);
        src_peek src.peek(); src_next src.next(); src_bump src.bump();
        text_count text.count(); text_push { let k = text.push('x'); text.buf.pop(); k }; text_last text.last(); text_both text.both("xy");
        list_get list_get(&l, i); list_set list_set(&mut l, i); list_pass list_pass(&l); owns_get owns_get(&o, i); owns_pass owns_pass(&o);
        nums_count nums.count(); nums_get nums.get(i); nums_set nums.set(i); nums_push nums.push();
        owns_count owns.count(); owns_get_self owns.get(i); owns_set owns.set(i); owns_push owns.push();
        maps_count maps.count(); maps_get maps.get("k5"); maps_put maps.put("k5"); maps_ord maps.ord(5);
    }
    o.clear(); out
}
/// `size SMALL LARGE`: the time of a call with that many bytes or elements, and how many times longer the second takes.
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect(); let (a, b) = (*a.first().unwrap_or(&100), *a.get(1).unwrap_or(&10_000));
    for ((n, x), (_, y)) in all(a).into_iter().zip(all(b)) { println!("{n:14} {x:12.0} ns {y:12.0} ns {:8.1}", y / x); }
}
