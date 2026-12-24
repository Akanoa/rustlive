// Exercises semantics that an interpreter easily gets wrong.
use std::collections::{BTreeMap, HashSet, VecDeque};
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct P { x: i32, y: i32 }
impl std::ops::Add for P { type Output = P; fn add(self, o: P) -> P { P { x: self.x + o.x, y: self.y + o.y } } }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Light { Red, Green, Yellow }
impl Light {
    const ALL: [Light; 3] = [Light::Red, Light::Green, Light::Yellow];
    fn step(&mut self) { *self = match self { Light::Red => Light::Green, Light::Green => Light::Yellow, Light::Yellow => Light::Red }; }
}
#[derive(Debug)]
struct Node { v: i32, next: Option<Box<Node>> }
#[derive(Debug, Default)]
struct List { head: Option<Box<Node>>, len: usize }
impl List {
    fn push_front(&mut self, v: i32) { let old = self.head.take(); self.head = Some(Box::new(Node { v, next: old })); self.len += 1; }
    fn push_back(&mut self, v: i32) {
        let mut cur = &mut self.head;
        while let Some(n) = cur { cur = &mut n.next; }
        *cur = Some(Box::new(Node { v, next: None }));
        self.len += 1;
    }
    fn reverse(&mut self) {
        let mut prev = None;
        let mut cur = self.head.take();
        while let Some(mut n) = cur { cur = n.next.take(); n.next = prev; prev = Some(n); }
        self.head = prev;
    }
    fn items(&self) -> Vec<i32> { let mut v = vec![]; let mut c = &self.head; while let Some(n) = c { v.push(n.v); c = &n.next; } v }
}
struct Count { n: u32 }
impl Iterator for Count { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n < 5 { self.n += 1; Some(self.n) } else { None } } }
#[derive(Debug)]
struct ParseErr(String);
impl From<std::num::ParseIntError> for ParseErr { fn from(e: std::num::ParseIntError) -> Self { ParseErr(e.to_string()) } }
fn parse_sum(s: &str) -> Result<i32, ParseErr> { let mut t = 0; for p in s.split(',') { t += p.trim().parse::<i32>()?; } Ok(t) }
fn bump(x: &mut i32) { *x += 1; }
fn swap_ends(v: &mut Vec<i32>) { let n = v.len(); v.swap(0, n - 1); }
fn make_adder(k: i32) -> impl Fn(i32) -> i32 { move |x| x + k }
fn make_counter() -> impl FnMut() -> i32 { let mut c = 0; move || { c += 1; c } }
fn classify(n: i32) -> &'static str { match n { i32::MIN..=-1 => "neg", 0 => "zero", x if x % 2 == 0 => "even", 1 | 3 | 5 => "small odd", _ => "odd" } }
const LIMIT: usize = 3;
fn main() {
    let a = P { x: 1, y: 2 };
    let mut b = a;
    b.x = 10;
    println!("{a:?} {b:?} {:?} {}", a + b, a < b);
    let mut arr = [[0u8; 3]; 2];
    let copy = arr;
    arr[1][2] = 7;
    println!("{arr:?} {copy:?}");
    let mut l = Light::Red;
    let before = l;
    l.step(); l.step();
    println!("{before:?} {l:?} {:?} {}", Light::ALL, Light::Green as i32);
    let mut li = List::default();
    for i in 1..=3 { li.push_front(i); li.push_back(i * 10); }
    println!("{:?} len {}", li.items(), li.len);
    li.reverse();
    println!("{:?}", li.items());
    println!("{:?}", Count { n: 0 }.zip(Count { n: 2 }).map(|(a, b)| a * b).filter(|x| x % 3 == 0).collect::<Vec<_>>());
    println!("{:?} {:?}", parse_sum("1, 2,3").unwrap(), parse_sum("1,x"));
    let mut n = 5;
    bump(&mut n);
    let mut v = vec![1, 2, 3];
    for x in v.iter_mut() { *x *= n; }
    bump(&mut v[1]);
    swap_ends(&mut v);
    println!("{n} {v:?}");
    let add = make_adder(3);
    let mut c = make_counter();
    c(); c();
    println!("{} {}", add(4), c());
    let mut total = 0;
    (1..=4).for_each(|x| total += x);
    println!("{total}");
    for k in [-5, 0, 3, 8, 9] { print!("{} ", classify(k)); }
    println!();
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut m: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, w) in text.split_whitespace().enumerate() { m.entry(w).or_insert_with(Vec::new).push(i); }
    println!("{:?}", m.iter().filter(|(_, v)| v.len() > 1).collect::<Vec<_>>());
    let uniq: HashSet<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    println!("{} {}", uniq.len(), text.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<String>>().join("_"));
    let mut q = VecDeque::new();
    q.push_back(1); q.push_back(2); q.push_front(0);
    while let Some(x) = q.pop_front() { if x == 1 { q.push_back(9); } print!("{x} "); }
    println!();
    let r = 'outer: loop { for i in 0.. { if i * i > 50 { break 'outer i; } } };
    println!("{r} {:05.1}|{:<6}|{:^7}|{:>+4}|{:#x}|{:08b}", 3.14159, "ab", "mid", 5, 255, 10u8);
    let nested: Vec<Vec<i32>> = (1..LIMIT as i32 + 1).map(|i| (0..i).collect()).collect();
    println!("{nested:?} {}", nested.iter().flatten().sum::<i32>());
    println!("{} {:?} {:?}", 250u8.wrapping_add(10), 250u8.checked_add(10), (-7i32).rem_euclid(3));
    println!("{:?} {:?}", std::mem::replace(&mut n, 1), n);
    let o: Option<&str> = Some("x");
    println!("{} {:?}", o.map_or(0, |s| s.len()), o.and_then(|s| s.parse::<i32>().ok()));
    println!("{:#?}", P { x: 1, y: 2 });
}
