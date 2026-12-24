//! rustlive: a small Rust interpreter that stays running and swaps in only the
//! functions that changed. Proof of concept, see README.md for the limits.
use rustlive::eval::{self, Ctl, In};
use rustlive::prog::Prog;
use rustlive::{files, module, parse, stamp, t0, value};
use std::rc::Rc;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1e3 }

enum Goal { Main, Test, Call(String) }

/// Runs the goal; returns true when everything passed.
fn go(i: &mut In, goal: &Goal) -> bool {
    let tests: Vec<u32> = match goal {
        Goal::Main | Goal::Call(_) => { let n = if matches!(goal, Goal::Main) { "main" } else { "__call" }; match i.p.fsimple.get(n) { Some(f) => vec![f[0]], None => { println!("no `{n}` function"); return false } } }
        Goal::Test => i.p.fns.iter().enumerate().filter(|f| f.1.is_test).map(|f| f.0 as u32).collect(),
    };
    let testing = matches!(goal, Goal::Test);
    i.capture = testing;
    let mut fails = 0;
    for &t in &tests {
        i.stack.clear(); i.base = 0; i.depth = 0;
        let r = i.call(t, vec![]);
        let out = std::mem::take(&mut i.out);
        if !testing { print!("{out}"); }
        let msg = match r { Ok(value::V::D(d)) if d.tid == value::RESULT && d.var.get() == 1 => Some(format!("Error: {:?}", eval::Dbg(&d.f.borrow()[0], &i.p))), Ok(_) => None, Err(e) => match *e { Ctl::Exit(0) => None, Ctl::Exit(c) => Some(format!("exit code {c}")), Ctl::Panic(s) => Some(format!("panicked: {s}")), Ctl::Unsupported(s) => Some(format!("NOT SUPPORTED BY RUSTLIVE: {s}")), _ => Some("stray control flow".into()) } };
        if let Some(m) = msg { fails += 1; if testing { println!("test {} ... FAILED\n  {}", i.p.fns[t as usize].key, m.replace('\n', "\n  ")); } else { let _ = std::io::stdout().flush(); eprintln!("{m}"); } }
    }
    if testing { println!("test result: {}. {} passed; {fails} failed", if fails == 0 { "ok" } else { "FAILED" }, tests.len() - fails); }
    let _ = std::io::stdout().flush();
    fails == 0
}

fn real() -> i32 {
    let _ = t0();
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let mut goal = Goal::Main;
    if let Some(k) = a.iter().position(|x| x == "--call") { goal = Goal::Call(a[k + 1].clone()); a.drain(k..k + 2); }
    if a.len() < 2 || !matches!(a[0].as_str(), "run" | "test" | "watch" | "watch-test") { eprintln!("usage: rustlive run|test|watch|watch-test <file or src dir>... [--call EXPR]"); return 2; }
    if a[0].ends_with("test") { goal = Goal::Test; }
    let watch = a[0].starts_with("watch");
    let mut list = vec![];
    let root = PathBuf::from(&a[1]);
    for p in &a[1..] { files(Path::new(p), &mut list); }
    let start = Instant::now();
    let mut p = Prog::new();
    let mut seen: HashMap<PathBuf, rustlive::Stamp> = HashMap::new();
    for f in &list {
        if let Some(s) = stamp(f) { seen.insert(f.clone(), s); }
        match parse(f) { Ok(Some(t)) => p.load(&module(&root, f), t), Ok(None) => {} Err(e) => { eprintln!("{e}"); return 1; } }
    }
    if let Goal::Call(e) = &goal { p.load("__call", syn::parse_file(&format!("fn __call() {{ println!(\"{{:?}}\", {e}); }}")).expect("bad --call")); }
    p.finish();
    let load = start.elapsed();
    let mut i = In::new(Rc::new(p), Rc::new(eval::NoHost));
    let r = Instant::now();
    let ok = go(&mut i, &goal);
    if std::env::var_os("RUSTLIVE_TIMES").is_some() || watch { eprintln!("[rustlive] loaded {} functions from {} files in {:.1} ms, ran in {:.2} ms ({} lowered)", i.p.fns.len(), list.len(), ms(load), ms(r.elapsed()), i.lowered); }
    if !watch { return !ok as i32; }
    loop {
        std::thread::sleep(Duration::from_millis(1));
        let dirty: Vec<PathBuf> = list.iter().filter(|f| stamp(f).map_or(false, |s| seen.get(*f) != Some(&s))).cloned().collect();
        if dirty.is_empty() { continue; }
        let t = Instant::now();
        let mut bad = false;
        for f in &dirty {
            if let Some(s) = stamp(f) { seen.insert(f.clone(), s); }
            match parse(f) { Ok(Some(t)) => Rc::get_mut(&mut i.p).unwrap().load(&module(&root, f), t), Ok(None) => {} Err(e) => { eprintln!("{e}"); bad = true; } }
        }
        if bad { continue; }
        let changed = Rc::get_mut(&mut i.p).unwrap().finish();
        if changed.is_empty() { continue; }
        let swap = t.elapsed();
        i.lowered = 0;
        let r = Instant::now();
        go(&mut i, &goal);
        eprintln!("[rustlive] changed {:?}: swapped in {:.2} ms, ran in {:.2} ms ({} lowered)", changed, ms(swap), ms(r.elapsed()), i.lowered);
    }
}
fn main() { std::process::exit(std::thread::Builder::new().stack_size(4 << 30).spawn(real).unwrap().join().unwrap_or(101)); }
