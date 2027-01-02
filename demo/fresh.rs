// Functions that come in as an edit, and nobody compiled anything for them: `check.sh` builds this with `unimplemented!()` in
// each `pub fn` of one line. What may be changed through a reference has to be, and what was copied must not.
type L = Vec<Option<(i32, String)>>;
fn l() -> L { vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))] }
pub fn by_map_here(_n: i32) -> (bool, L) { let mut a: Vec<Option<(i32, String)>> = vec![Some((3, "c".to_string())), None, Some((1, "a".to_string()))]; let r = { a[2].as_mut().map(|x| *x = (9, "z".to_string())).is_some() }; (r, a) }
pub fn by_map(_n: i32) -> (bool, L) { let mut a = l(); let r = a[2].as_mut().map(|x| *x = (9, "z".to_string())).is_some(); (r, a) }
pub fn by_map_part(_n: i32) -> (bool, L) { let mut a = l(); let r = a[2].as_mut().map(|x| x.1 = "z".to_string()).is_some(); (r, a) }
pub fn by_let(_n: i32) -> (bool, L) { let mut a = vec![Some((3, "c".to_string()))]; if let Some(x) = a[0].as_mut() { *x = (9, "z".to_string()); } (true, a) }
pub fn by_pattern(_n: i32) -> (bool, L) { let mut a = vec![Some((3, "c".to_string()))]; if let Some(x) = &mut a[0] { *x = (9, "z".to_string()); } (true, a) }
pub fn of_a_variable(_n: i32) -> (bool, L) { let mut a = Some((3, "c".to_string())); a.as_mut().map(|x| *x = (9, "z".to_string())); (true, vec![a]) }
pub fn for_each(_n: i32) -> (bool, L) { let mut a = vec![(3, "c".to_string())]; a.iter_mut().for_each(|x| *x = (9, "z".to_string())); let n = a.iter_mut().map(|x| { *x = (x.0 + 1, x.1.clone()); 1 }).sum::<i32>(); (n == 1, a.into_iter().map(Some).collect()) }
pub fn first_and_get(_n: i32) -> (bool, L) { let mut a = vec![(3, "c".to_string()), (4, "d".to_string())]; a.first_mut().map(|x| *x = (9, "z".to_string())); a.get_mut(1).map(|x| *x = (8, "y".to_string())); (true, a.into_iter().map(Some).collect()) }
pub fn in_a_tuple(_n: i32) -> (bool, L) { let mut a = (Some((3, "c".to_string())), 1); a.0.as_mut().map(|x| *x = (9, "z".to_string())); let (b, _) = a; (true, vec![b]) }
pub fn in_a_map(_n: i32) -> (bool, L) { let mut m = std::collections::BTreeMap::new(); m.insert(1, (3, "c".to_string())); m.get_mut(&1).map(|x| *x = (9, "z".to_string())); m.values_mut().for_each(|x| *x = (x.0 - 1, "y".to_string())); (true, m.into_values().map(Some).collect()) }
pub fn in_a_result(_n: i32) -> (bool, L) { let mut a: Result<(i32, String), String> = Ok((3, "c".to_string())); let _ = a.as_mut().map(|x| *x = (9, "z".to_string())); let mut b: Result<i32, String> = Err("e".to_string()); let _ = b.as_mut().map_err(|x| *x = "f".to_string()); (true, vec![a.ok(), b.err().map(|e| (1, e))]) }
pub fn by_function(_n: i32) -> (bool, L) { fn set(x: &mut (i32, String)) { *x = (9, "z".to_string()); } let mut a = l(); a[2].as_mut().map(set); let f = |x: &mut (i32, String)| *x = (8, "y".to_string()); a[0].as_mut().map(f); (true, a) }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Pair(i32, i32);
#[derive(Debug)] pub struct Hold { id: i32, x: Vec<Pair>, t: (Pair, i32) }
fn p() -> Vec<Pair> { vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)] }
pub fn pairs(_n: i32) -> String { let mut a = vec![("x".to_string(), Pair(3, 1)), ("y".to_string(), Pair(1, 2))]; for (s, x) in a.iter_mut() { s.push('-'); *x = Pair(1, 2); } format!("{a:?}") }
pub fn of_a_field(_n: i32) -> String { let mut h = Hold { id: 1, x: p(), t: (Pair(0, 0), 1) }; for x in &mut h.x { *x = Pair(3, 1); } for x in h.x.iter_mut() { x.0 += h.id; } format!("{h:?}") }
pub fn taken_apart(_n: i32) -> String { let mut h = Hold { id: 1, x: p(), t: (Pair(0, 0), 1) }; let (a, b) = &mut h.t; *a = Pair(7, 7); *b += 1; let Hold { x, .. } = &mut h; x[0] = Pair(9, 9); format!("{h:?}") }
pub fn map_values(_n: i32) -> String { let mut m = std::collections::HashMap::from([(1, Pair(1, 1))]); for (_, v) in m.iter_mut() { *v = Pair(2, 2); } for (k, v) in &mut m { v.0 += *k; } for v in m.values_mut() { *v = Pair(v.0, 5); } if let Some(v) = m.get_mut(&1) { *v = Pair(v.0, 6); } format!("{m:?}") }
pub fn arrays(_n: i32) -> String { let mut a = [Pair(1, 1), Pair(2, 2)]; for x in &mut a { *x = Pair(x.1, 0); } for x in a[1..].iter_mut() { *x = Pair(x.0, 9); } for x in &mut a[..1] { *x = Pair(x.0, 8); } format!("{a:?}") }
pub fn options(_n: i32) -> String { let mut a = Some(Pair(1, 1)); if let Some(x) = &mut a { *x = Pair(2, 2); } if let Some(ref mut x) = a { x.0 = 5; } for x in &mut a { *x = Pair(x.0, 7); } match a.as_mut() { Some(x) => *x = Pair(x.1, x.0), None => {} } format!("{a:?}") }
pub fn zipped(_n: i32) -> String { let mut a = p(); let first = &mut a[0]; *first = Pair(8, 8); let mut b = a.clone(); for (x, y) in a.iter_mut().zip(b.iter_mut()) { let t = *x; *x = Pair(y.1, y.0); *y = t; } for (i, x) in a.iter_mut().enumerate() { *x = Pair(i as i32, x.1); } format!("{a:?} {b:?}") }
pub fn copies(_n: i32) -> String { let a = p(); let mut c = vec![]; for x in &a { let mut y = *x; y.0 = 100; c.push(y); } for mut x in a.clone() { x.1 = 50; c.push(x); } let mut z = a[0]; z.0 = 77; let w = &a[1]; let mut v = *w; v.1 = 66; format!("{a:?} {c:?} {z:?} {v:?}") }
pub fn nested(_n: i32) -> String { let mut a = vec![[Pair(1, 1); 2]; 2]; for r in a.iter_mut() { for x in r.iter_mut() { *x = Pair(x.0 + 1, 0); } r[0] = Pair(4, 4); } let mut b = a[0]; b[1] = Pair(6, 6); if let Some(l) = a.last_mut() { *l = [Pair(0, 0); 2]; } format!("{a:?} {b:?}") }
pub fn boxed(_n: i32) -> String { let mut a = Box::new(Pair(1, 2)); *a = Pair(3, 4); let mut b = *a; b.0 = 9; let c = &mut a; **c = Pair(5, c.0); let mut t = (Pair(1, 1), "s".to_string()); let u = &mut t.0; *u = Pair(2, 2); format!("{a:?} {b:?} {t:?}") }
pub fn kept(_n: i32) -> String { let mut a = p(); a.retain_mut(|x| { x.0 += 1; x.0 > 2 }); a.iter_mut().filter(|x| x.0 > 3).for_each(|x| *x = Pair(0, x.1)); let b = a.iter().map(|x| { let mut y = *x; y.1 = 3; y }).fold(0, |s, y| s * 10 + y.0 + y.1); a.sort_by_key(|x| x.0); format!("{a:?} {b}") }
use std::collections::VecDeque;
pub fn deque(_n: i32) -> String { let mut a: VecDeque<Option<String>> = VecDeque::from(vec![Some("c".to_string()), None, Some("a".to_string())]); let x = a.remove(1); let y = a.remove(9); format!("{x:?} {y:?} {a:?}") }
pub fn deque_of_numbers(_n: i32) -> String { let mut a: VecDeque<i32> = VecDeque::new(); a.push_back(3); a.push_back(4); let x = a.remove(0); let mut v = vec![1, 2, 3]; let y = v.remove(0); format!("{x:?} {y:?} {a:?} {v:?}") }
pub fn flat(_n: i32) -> String { let mut a = vec![vec![1, 2], vec![3]]; for x in a.iter_mut().flatten() { *x += 1; } let b = &mut a; for x in b.into_iter() { x.push(0); } format!("{a:?}") }
pub fn seen(a: &mut VecDeque<i32>, v: &mut Vec<Vec<i32>>) -> String {
    let n = a.iter().sum::<i32>() + v.iter().flatten().sum::<i32>(); a.push_back(n); let d: VecDeque<i32> = VecDeque::from(vec![1]); format!("{a:?} {v:?} {d:?} {:?}", VecDeque::from(vec![Some("x".to_string())]))
}
macro_rules! all { ($($n:ident)*) => { fn main() { std::panic::set_hook(Box::new(|_| {})); $(println!("{} {:?}", stringify!($n), std::panic::catch_unwind(|| $n(1)).map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_else(|| e.downcast_ref::<&str>().unwrap_or(&"?").to_string())));)* } } }
all!(by_map_here by_map by_map_part by_let by_pattern of_a_variable for_each first_and_get in_a_tuple in_a_map in_a_result by_function pairs of_a_field taken_apart map_values arrays options zipped copies nested boxed kept deque deque_of_numbers flat);
