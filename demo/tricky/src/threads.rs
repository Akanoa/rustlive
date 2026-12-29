//! What a thread has read is for the next one when it ends. So nothing of it may be left anywhere.
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::Display;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

pub struct Rule { name: &'static str, when: fn(u32) -> bool, words: &'static [&'static str] }
pub const RULES: &[Rule] = &[Rule { name: "even", when: even, words: &["two", "four"] }, Rule { name: "big", when: |n| n > 100, words: &[] }];
static NAMES: OnceLock<BTreeMap<String, usize>> = OnceLock::new();
static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
type Call = Box<dyn Fn(&str) -> String>;
thread_local! {
    static HOOKS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    static SHOWN: RefCell<Vec<Rc<dyn Display>>> = const { RefCell::new(Vec::new()) };
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static LAST: RefCell<Option<Last>> = const { RefCell::new(None) };
}
/// Dropped when its thread ends, after everything else.
pub struct Last { name: String, n: Rc<Cell<u32>> }
impl Drop for Last { fn drop(&mut self) { self.n.set(self.n.get() + 1); SEEN.lock().unwrap().push(format!("last {} {}", self.name, self.n.get())); } }
fn even(n: u32) -> bool { n % 2 == 0 }
fn rules(n: u32) -> Vec<&'static str> { RULES.iter().filter(|r| (r.when)(n)).flat_map(|r| std::iter::once(r.name).chain(r.words.iter().copied())).collect() }
fn number(s: &str) -> Option<usize> { NAMES.get_or_init(|| ["zero", "one", "two"].iter().enumerate().map(|(i, s)| (s.to_string(), i)).collect()).get(s).copied() }
fn hook(id: u32) { let words = vec!["a", "b"]; let text = format!("#{id}"); HOOKS.with(|h| h.borrow_mut().push(Box::new(move |s| format!("{s}{text}{}", words.len())))); }
fn ask(s: &str) -> Vec<String> { HOOKS.with(|h| h.borrow().iter().map(|f| f(s)).collect()) }
struct Tag<T>(T);
impl<T: Display> Display for Tag<T> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "<{}>", self.0) } }
fn shown<T: Display + 'static>(x: T) -> String { SHOWN.with(|s| { let mut s = s.borrow_mut(); s.push(Rc::new(x)); s.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ") }) }
fn deeper() -> u32 { DEPTH.with(|d| { d.set(d.get() + 1); d.get() }) }
fn last(name: &str) { LAST.with(|l| *l.borrow_mut() = Some(Last { name: name.into(), n: Rc::new(Cell::new(0)) })); }
fn fails(n: u32) -> u32 { let l = vec![n; 3]; if n > 1 { panic!("no {}", l.len()) } l.len() as u32 }
fn work(id: u32) -> String { hook(id); hook(id + 1); format!("{:?} {:?} {:?} {} {} {}", rules(id), number("two"), ask("x"), shown(Tag(id)), shown(Tag("t")), deeper() + deeper()) }
fn right(id: u32) -> String { format!("{:?} Some(2) [\"x#{id}2\", \"x#{}2\"] <{id}> <{id}> <t> 3", if id % 2 == 0 { if id > 100 { vec!["even", "two", "four", "big"] } else { vec!["even", "two", "four"] } } else if id > 100 { vec!["big"] } else { vec![] }, id + 1) }

#[cfg(test)]
mod tests {
    use super::*;
    fn alone<X: Send + 'static>(f: impl FnOnce() -> X + Send + 'static) -> std::thread::Result<X> { std::thread::spawn(f).join() }
    #[test] fn t_one_by_one() { for id in 0..30 { assert_eq!(alone(move || work(id)).unwrap(), right(id)); } }
    #[test] fn t_at_once() { for k in 0..5 { let l: Vec<_> = (0..12).map(|i| std::thread::spawn(move || (i, work(95 + k * i)))).collect(); for t in l { let (i, s) = t.join().unwrap(); assert_eq!(s, right(95 + k * i)); } } }
    #[test] fn t_dropped_last() { alone(|| { last("a"); rules(3) }).unwrap(); alone(|| { rules(3); last("b") }).unwrap(); assert_eq!(alone(|| rules(4)).unwrap(), ["even", "two", "four"]); let l = SEEN.lock().unwrap(); assert!(l.contains(&"last a 1".to_string()) && l.contains(&"last b 1".to_string()), "{l:?}"); }
    #[test] fn t_after_a_panic() { for _ in 0..3 { assert!(alone(|| fails(2)).is_err()); assert_eq!(alone(|| fails(1)).unwrap(), 3); assert_eq!(alone(|| work(7)).unwrap(), right(7)); } }
}
