// Functions that come in as an edit, like in `fresh.rs`, and make use of what else is in the crate, or bring something along:
// constants, types, traits and functions, of the crate and of their own.
use std::collections::HashMap;
#[derive(Debug, Clone, Copy, PartialEq)] pub enum Delim { Brace, Paren, Bracket(u8) }
pub const LIMIT: usize = 4;
const SCALE: f64 = std::f64::consts::PI / 180.0;
static NAMES: [&str; 3] = ["a", "b", "c"];
pub struct Table { pub rows: Vec<u32> }
impl Table { const WIDTH: usize = 3; pub const NAME: &'static str = "table"; fn cell(&self, i: usize) -> u32 { self.rows[i] * 2 } fn make(n: u32) -> Table { Table { rows: (0..n).collect() } } }
fn helper(x: u32) -> u32 { x + 100 }
fn twice<T: Clone>(x: T) -> Vec<T> { vec![x.clone(), x] }
trait Named { fn name(&self) -> String; fn all() -> Vec<Self> where Self: Sized; const TAG: &'static str; }
impl Named for Delim { fn name(&self) -> String { format!("{}{:?}", Self::TAG, self) } fn all() -> Vec<Self> { vec![Delim::Brace, Delim::Paren] } const TAG: &'static str = "d-"; }
pub fn inner_const(n: i32) -> i32 { const STEP: i32 = 3; const TWO: i32 = STEP * 2; n + STEP + TWO }
pub fn inner_static(n: i32) -> usize { static WORDS: [&str; 2] = ["x", "yy"]; WORDS[n as usize].len() }
pub fn inner_fn(n: i32) -> i32 { fn add(a: i32, b: i32) -> i32 { a + b } fn deep(a: i32) -> i32 { if a > 3 { a } else { deep(a + 1) } } add(n, 4) + deep(n) }
pub fn inner_use(n: i32) -> &'static str { use Delim::*; match if n == 1 { Brace } else { Bracket(2) } { Brace => "brace", Paren => "paren", Bracket(_) => "bracket" } }
pub fn inner_type(n: i32) -> String { #[derive(Debug, Clone)] struct P { x: i32, y: i32 } impl P { fn sum(&self) -> i32 { self.x + self.y } } let p = P { x: n, y: 2 }; format!("{:?} {}", p, p.clone().sum()) }
pub fn outer_const(n: i32) -> usize { LIMIT + n as usize }
pub fn outer_float(n: i32) -> f64 { n as f64 * SCALE }
pub fn outer_static(n: i32) -> &'static str { NAMES[n as usize] }
pub fn own_new(n: i32) -> u32 { let t = Table::make(n as u32 + 5); t.cell(2) + t.rows.len() as u32 + Table::WIDTH as u32 }
pub fn own_name(_n: i32) -> &'static str { Table::NAME }
pub fn own_helper(n: i32) -> u32 { helper(n as u32) }
pub fn own_generic(n: i32) -> usize { twice(n).len() + twice("a".to_string()).len() }
pub fn own_trait(_n: i32) -> String { Delim::all().iter().map(|d| d.name()).collect::<Vec<_>>().join(",") + Delim::TAG }
pub fn own_trait_path(_n: i32) -> String { <Delim as Named>::name(&Delim::Paren) + &Named::name(&Delim::Brace) }
pub fn own_map(n: i32) -> usize { let mut m: HashMap<String, Vec<i32>> = HashMap::new(); m.entry("a".into()).or_default().push(n); m.len() }
pub fn inner_count(_n: i32) -> usize { use std::sync::atomic::{AtomicUsize, Ordering}; static COUNT: AtomicUsize = AtomicUsize::new(5); COUNT.fetch_add(1, Ordering::SeqCst); COUNT.fetch_add(1, Ordering::SeqCst); COUNT.load(Ordering::SeqCst) }
pub fn inner_enum(n: i32) -> i32 { enum Op { Add(i32), Neg } fn run(o: &Op, x: i32) -> i32 { match o { Op::Add(y) => x + y, Op::Neg => -x } } [Op::Add(n), Op::Neg, Op::Add(10)].iter().fold(1, |x, o| run(o, x)) }
pub fn inner_trait(n: i32) -> String { struct Dog(i32); impl std::fmt::Display for Dog { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "dog {}", self.0) } } format!("{} {}", Dog(n), Dog(2).to_string().len()) }
pub fn inner_shadow(n: i32) -> usize { const LIMIT: usize = 100; LIMIT + n as usize }
fn old(m: &HashMap<String, Vec<i32>>) -> usize {
    m.len()
}
pub fn inner_self(n: i32) -> i32 { use self::Delim::*; let d = if n == 1 { Bracket(4) } else { Paren }; match d { Bracket(k) => k as i32, Paren => 1, _ => 0 } }
macro_rules! all { ($($n:ident)*) => { fn main() { println!("{}", old(&HashMap::new())); std::panic::set_hook(Box::new(|_| {})); $(println!("{} {:?}", stringify!($n), std::panic::catch_unwind(|| $n(1)).map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_else(|| e.downcast_ref::<&str>().unwrap_or(&"?").to_string())));)* } } }
all!(inner_const inner_static inner_fn inner_use inner_type outer_const outer_float outer_static own_new own_name own_helper own_generic own_trait own_trait_path own_map inner_count inner_enum inner_trait inner_shadow inner_self);
