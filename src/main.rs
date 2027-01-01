//! rustlive: a small Rust interpreter that stays running and swaps in only the
//! functions that changed. Proof of concept, see README.md for the limits.
#![allow(clippy::possible_missing_else)]
#![allow(clippy::unnecessary_map_or)]
#![allow(clippy::needless_borrow)]
#![allow(clippy::type_complexity)]
// unwrap/expect allowed at crate level — tracked in CI "Unwrap report" step.
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
use rustlive::eval::{self, Ctl, In};
use rustlive::prog::Prog;
use rustlive::ws::Ws;
use rustlive::{files, module, parse, stamp, t0, value};
use std::rc::Rc;
use std::sync::Arc;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1e3 }

enum Goal { Main, Test, Call(String) }

fn unsupported(s: String, testing: bool) -> String { let hint = if s.contains("(not in this crate)") { format!("; bare mode cannot call other crates, use `rustlive hybrid <crate dir> {}` instead", if testing { "test" } else { "run" }) } else { String::new() }; format!("NOT SUPPORTED BY RUSTLIVE: {s}{hint}") }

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
        let msg = match r { Ok(value::V::D(d)) if d.tid == value::RESULT && d.var.get() == 1 => Some(format!("Error: {:?}", eval::Dbg(&d.f.borrow()[0], &i.p))), Ok(_) => None, Err(e) => match *e { Ctl::Exit(0) => None, Ctl::Exit(c) => Some(format!("exit code {c}")), Ctl::Panic(s) => Some(format!("panicked: {s}")), Ctl::Unsupported(s) => Some(unsupported(s, testing)), _ => Some("stray control flow".into()) } };
        if let Some(m) = msg { fails += 1; if testing { println!("test {} ... FAILED\n  {}", i.p.fns[t as usize].key, m.replace('\n', "\n  ")); } else { let _ = std::io::stdout().flush(); eprintln!("{m}"); } }
    }
    if testing { println!("test result: {}. {} passed; {fails} failed", if fails == 0 { "ok" } else { "FAILED" }, tests.len() - fails); }
    let _ = std::io::stdout().flush();
    fails == 0
}

/// A copy of the program in a folder of its own, after taking away those that no longer run.
fn beside(out: &Path, exe: &Path) -> PathBuf {
    let all = out.join("run");
    let _ = std::fs::create_dir_all(&all);
    for e in std::fs::read_dir(&all).into_iter().flatten().flatten() { let _ = std::fs::remove_dir_all(e.path()); }
    let dir = (0..).map(|i| all.join(i.to_string())).find(|d| !d.exists()).unwrap();
    let to = dir.join(exe.file_name().unwrap_or_default());
    if std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(exe, &to)).is_ok() { to } else { exe.into() }
}
/// Runs the app, and rebuilds and restarts it when an edit needs new compiled code.
fn supervise(mut ws: Arc<Ws>, dir: &Path, args: &[String]) -> i32 {
    let out = &ws.out.clone();
    let (flag, patches, log) = (out.join("rebuild"), out.join("patch"), std::env::var_os("LIVE_LOG").is_some());
    let keep = match ws.keeper(false) { Ok(k) => k, Err(e) => { eprintln!("[rustlive] {e}"); return 1; } };
    let (mut bin, mut rest) = (None, vec![]);
    let mut it = args.iter();
    while let Some(a) = it.next() { match a.as_str() { "--bin" => bin = it.next().cloned(), "--" => rest.extend(it.by_ref().cloned()), _ => rest.push(a.clone()) } }
    let build = |ws: &Ws| -> Option<(String, PathBuf)> {
        let r = std::process::Command::new("cargo").current_dir(out.join("app").join(&ws.main().at)).args(["build", "--message-format=json-render-diagnostics", "--quiet"]).env("CARGO_TARGET_DIR", out.join("target")).env("RUSTC_WORKSPACE_WRAPPER", &keep).stderr(std::process::Stdio::inherit()).output().ok()?;
        if !r.status.success() { return None; }
        let exes = String::from_utf8_lossy(&r.stdout).lines().filter_map(|l| { let j: serde_json::Value = serde_json::from_str(l).ok()?; Some((j["target"]["name"].as_str()?.to_string(), PathBuf::from(j["executable"].as_str()?))) }).collect::<Vec<_>>();
        let e = exes.into_iter().find(|e| bin.as_ref().map_or(true, |b| *b == e.0));
        if e.is_none() { eprintln!("[rustlive] no such binary"); }
        e
    };
    let start = |ws: &Arc<Ws>, (name, exe): (String, PathBuf), base: &str| -> Option<(std::process::Child, rustlive::gen::Running)> {
        let _ = std::fs::remove_file(&flag);
        let _ = std::fs::remove_dir_all(&patches);
        let _ = std::fs::create_dir_all(&patches);
        // Cargo replaces the program whenever it likes. Patches need this very one.
        let own = patches.join(exe.file_name().unwrap_or_default());
        let own = if std::fs::hard_link(&exe, &own).is_ok() { own } else { exe.clone() };
        // Windows keeps the file of a running program as it is, and cargo could not replace it.
        // So there, a copy of it runs.
        let (exe, own) = if cfg!(windows) { let c = beside(out, &exe); (c.clone(), c) } else { (exe, own) };
        let info = rustlive::gen::Running::new(ws, base, &own);
        // In the app's own folder, so that it finds its files.
        let app = match std::process::Command::new(&exe).current_dir(dir).args(&rest).env("LIVE_REBUILD", &flag).env("LIVE_PATCH", &patches).env("LIVE_BASE", out.join(base)).spawn() { Ok(a) => a, Err(e) => { eprintln!("[rustlive] {}: {e}", exe.display()); return None; } };
        eprintln!("[rustlive] running {name}");
        let ws = ws.clone();
        std::thread::spawn(move || rustlive::gen::warm(&ws, &own));
        Some((app, info))
    };
    // What no running app can take in: crates that are not live, and what they are built with.
    let aside = |ws: &Ws| { let mut l = vec![ws.root.join("Cargo.toml")]; for u in &ws.units { l.push(ws.root.join(&u.at).join("Cargo.toml")); } for (d, _) in &ws.others { l.push(d.join("Cargo.toml")); files(&d.join("src"), &mut l); } l };
    let stamps = |l: Vec<PathBuf>| l.iter().map(|f| stamp(f)).collect::<Vec<_>>();
    let look = |ws: &Ws| { let mut l = aside(ws); for u in &ws.units { files(&ws.src(u), &mut l); } stamps(l) };
    let mut base = BASE;
    let mut around = stamps(aside(&ws));
    let Some((mut app, mut info)) = build(&ws).and_then(|e| start(&ws, e, base)) else { return 1 };
    let mut round = 0;
    // A rebuild is due. If it failed, for this source.
    let mut due: Option<Option<Vec<_>>> = None;
    loop {
        if let Ok(Some(s)) = app.try_wait() { return s.code().unwrap_or(1); }
        let ask = patches.join("ask");
        let text = std::fs::read_to_string(&ask).unwrap_or_default();
        let mut l = text.lines();
        if let Some((u, at, maybe, before)) = l.next().and_then(|s| { let mut p = s.split(' '); Some((ws.unit(p.next()?)?, p.next()?.parse().ok()?, p.next()? == "maybe", p.map(|a| a.parse().unwrap_or(0)).collect::<Vec<u64>>())) }) {
            let _ = std::fs::remove_file(&ask);
            let r = match rustlive::gen::patch(&ws, u, &info, at, &before, &l.collect::<Vec<_>>(), maybe, log) { Ok(f) => format!("ok {}", f.display()), Err(e) => e };
            let new = patches.join("answer.new");
            let _ = std::fs::write(&new, r).and_then(|_| std::fs::rename(&new, patches.join("answer")));
        }
        if flag.exists() { let _ = std::fs::remove_file(&flag); if due.is_none() { due = Some(None); } }
        round += 1;
        if round % 50 == 0 { let n = stamps(aside(&ws)); if n != around { around = n; if due.is_none() { eprintln!("[rustlive] needs a rebuild: a Cargo.toml or a crate that is not live changed"); due = Some(None); } } }
        if due.as_ref().map_or(false, |d| d.as_ref().map_or(true, |d| *d != look(&ws))) {
            // The app that runs keeps its own copy of the source until it is replaced.
            let (t, now, next) = (Instant::now(), look(&ws), if base == BASE { "base2" } else { BASE });
            eprintln!("[rustlive] building the new version, the old one keeps running");
            // Until then, no patches for the old one.
            let busy = patches.join("busy");
            let _ = std::fs::write(&busy, "");
            match Ws::find(dir).and_then(|w| { ws = Arc::new(w); around = stamps(aside(&ws)); rustlive::gen::generate(&ws, next, true, log) }) {
                Ok(_) => {
                    let Some(e) = build(&ws) else { let _ = std::fs::remove_file(&busy); due = Some(Some(now)); continue };
                    let _ = app.kill();
                    let _ = app.wait();
                    eprintln!("[rustlive] new version after {:.1} s", t.elapsed().as_secs_f64());
                    base = next; due = None;
                    match start(&ws, e, base) { Some(x) => (app, info) = x, None => return 1 }
                }
                Err(e) => { eprintln!("[rustlive] the old version keeps running until this is fixed: {e}"); let _ = std::fs::remove_file(&busy); due = Some(Some(now)); }
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
/// The folder with the source as it was built.
const BASE: &str = "base";

/// What cargo gets for `rustlive hybrid <dir> test ...`.
fn told(a: &[String]) -> Vec<String> {
    let mut args = a.to_vec();
    // Examples in comments are compiled by rustdoc, which does not know about us.
    if args[0] == "test" && !args.iter().take_while(|a| *a != "--").any(|a| ["--lib", "--bin", "--test", "--example", "--doc", "--all-targets"].iter().any(|x| a.starts_with(x))) { args.insert(1, "--tests".into()); }
    args
}
/// Cargo for the copy, which builds where we do. What it starts may call cargo as well: `cargo run --example ..` in a test.
/// For the copy, where tests start, that has to be the same. For the project itself it is as always, so nothing of ours is
/// in the environment.
fn cargo(ws: &Ws, a: &[String], keep: &Path) -> std::process::Command {
    let (app, target) = (ws.out.join("app"), ws.out.join("target")); let text = |p: &Path| format!("{:?}", p.display().to_string());
    let (f, says) = (app.join(".cargo/config.toml"), format!("[build]\ntarget-dir = {}\nrustc-workspace-wrapper = {}\n", text(&target), text(keep)));
    if std::fs::read_to_string(&f).ok().as_ref() != Some(&says) { let _ = std::fs::create_dir_all(app.join(".cargo")).and_then(|_| std::fs::write(&f, &says)); }
    let mut args = told(a); args.splice(1..1, ["--target-dir".into(), target.display().to_string()]);
    let mut c = std::process::Command::new("cargo");
    c.current_dir(app.join(&ws.main().at)).env_remove("RUSTC_WORKSPACE_WRAPPER").args(args); c
}
/// What this thread starts gets the time that others leave. Everywhere else, that would be the whole program.
fn behind() { #[cfg(target_os = "linux")] { extern "C" { fn nice(n: i32) -> i32; } unsafe { nice(10); } } }
/// Tests that are there already, with what was edited since. An error is why that is not enough.
fn tests(ws: &Arc<Ws>, a: &[String], keep: &Path) -> Result<i32, String> {
    let (base, same) = rustlive::quick::only_functions(ws, &rustlive::gen::who())?;
    let flag = ws.out.join("untested");
    let ran = flag.with_extension("ran");
    for f in [&flag, &ran] { let _ = std::fs::remove_file(f); }
    // The interpreter does not check types. rustc does, at the same time.
    let look = { let ws = ws.clone(); std::thread::spawn(move || if same { Ok(()) } else { behind(); ws.look().map(|_| ()) }) };
    let mut c = cargo(ws, a, keep);
    c.env("LIVE_TEST", &flag).env("LIVE_BASE", &base).stderr(std::process::Stdio::piped());
    if std::io::IsTerminal::is_terminal(&std::io::stderr()) && std::env::var_os("CARGO_TERM_COLOR").is_none() { c.env("CARGO_TERM_COLOR", "always"); }
    let mut c = c.spawn().map_err(|e| e.to_string())?;
    // What cargo has to say about tests that ended for a build is of no interest.
    if let Some(mut said) = c.stderr.take() { let mut b = [0; 4096]; while let Ok(n) = std::io::Read::read(&mut said, &mut b) { if n == 0 { break; } if !flag.exists() { let _ = std::io::stderr().write_all(&b[..n]); } } }
    let r = c.wait().map_or(1, |s| s.code().unwrap_or(1));
    if let Ok(why) = std::fs::read_to_string(&flag) { return Err(why); }
    if let Err(e) = look.join().unwrap_or_else(|_| Err("checking the source went wrong".into())) { eprintln!("[rustlive] {e}"); return Ok(101); }
    let ran = std::fs::read_to_string(&ran).unwrap_or_default(); let ran: std::collections::BTreeSet<&str> = ran.lines().collect();
    if !ran.is_empty() { eprintln!("[rustlive] nothing was built, interpreted: {}", ran.into_iter().collect::<Vec<_>>().join(", ")); }
    Ok(r)
}
/// What cannot be interpreted is as fast with plain cargo as without rustlive. Our own build, which takes longer, comes
/// after that and behind everything else, for the edit after this one.
fn plain(ws: &Arc<Ws>, dir: &Path, a: &[String], why: &str) -> Option<i32> {
    if !ws.tested() || !ws.out.join(BASE).exists() || std::env::var_os("CI").is_some_and(|v| !v.is_empty()) { return None; }
    eprintln!("[rustlive] with plain cargo this time: {why}");
    let r = std::process::Command::new("cargo").current_dir(dir).args(told(a)).status().ok()?;
    if rustlive::quick::later(ws).is_some() {
        let mut c = std::process::Command::new(std::env::current_exe().ok()?);
        c.arg("hybrid").arg(dir).args(a.iter().take_while(|a| *a != "--")).arg("--no-run").env(LATER, "1").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        #[cfg(unix)] std::os::unix::process::CommandExt::process_group(&mut c, 0);
        let _ = c.spawn();
    }
    Some(r.code().unwrap_or(1))
}
/// This is the build after that.
const LATER: &str = "RUSTLIVE_LATER";

/// `rustlive hybrid <crate dir> [cargo command...]`: generate, then run cargo on the result.
fn hybrid(a: &[String]) -> i32 {
    let Some(dir) = a.first() else { eprintln!("usage: rustlive hybrid <crate dir> [run|build|test ...]"); return 2; };
    let dir = PathBuf::from(dir);
    let t = Instant::now();
    let ws = match Ws::find(&dir) { Ok(w) => Arc::new(w), Err(e) => { eprintln!("[rustlive] {e}"); return 1; } };
    let _later = if std::env::var_os(LATER).is_some() { behind(); let Some(l) = rustlive::quick::later(&ws) else { return 0 }; Some(l) } else { None };
    // Somebody who sets one of these wants to know what the interpreter does.
    let asks = ["LIVE", "LIVE_TRACE", "LIVE_ERRORS"].iter().any(|v| std::env::var_os(v).is_some());
    if a.get(1).map_or(false, |c| c == "test") && !asks && !a.iter().take_while(|a| *a != "--").any(|a| a == "--no-run" || a == "--doc") {
        let r = if rustlive::quick::later(&ws).is_none() { Err("the build after the last edit is not done".into()) } else { ws.keeper(false).and_then(|k| tests(&ws, &a[1..], &k)) };
        match r { Ok(r) => return r, Err(why) => { if let Some(r) = plain(&ws, &dir, &a[1..], &why) { return r; } if ws.out.join(BASE).exists() { eprintln!("[rustlive] building the tests: {why}"); } } }
    }
    match rustlive::gen::generate(&ws, BASE, a.get(1).map_or(false, |c| c == "run" || c == "build"), std::env::var_os("LIVE_LOG").is_some()) {
        Ok(s) => eprintln!("[rustlive] {} of {} functions{} can be edited live. Generated {} calls, {} constants, {} types; {} rejected by rustc. {:.1} s", s.entry, s.fns, if ws.units.len() > 1 { format!(" in {} crates", ws.units.len()) } else { String::new() }, s.calls, s.consts, s.types, s.dropped, t.elapsed().as_secs_f64()),
        Err(e) => { eprintln!("[rustlive] {e}"); return 1; }
    }
    if a.len() < 2 { return 0; }
    for (d, why) in &ws.others { eprintln!("[rustlive] {} is not live: {why}", d.strip_prefix(&ws.root).unwrap_or(d).display()); }
    if a[1] == "run" { return supervise(ws, &dir, &a[2..]); }
    let keep = match ws.keeper(false) { Ok(k) => k, Err(e) => { eprintln!("[rustlive] {e}"); return 1; } };
    cargo(&ws, &a[1..], &keep).status().map_or(1, |s| s.code().unwrap_or(1))
}

fn watch_hybrid(a: &[String]) -> Option<Vec<String>> {
    if a.first()?.as_str() != "watch" || a.get(1)?.as_str() != "hybrid" { return None; }
    let mut h = vec![a.get(2)?.clone(), "run".into()];
    h.extend(a.iter().skip(3).cloned());
    Some(h)
}

fn real() -> i32 {
    let _ = t0();
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().map(|s| s.as_str()) == Some("hybrid") { return hybrid(&a[1..]); }
    if a.first().map(|s| s.as_str()) == Some("watch") && a.get(1).map(|s| s.as_str()) == Some("hybrid") {
        let Some(h) = watch_hybrid(&a) else { eprintln!("usage: rustlive watch hybrid <crate dir> [args...]"); return 2; };
        return hybrid(&h);
    }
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
fn main() { if let Some(r) = rustlive::wrap::called() { std::process::exit(r); } std::process::exit(std::thread::Builder::new().stack_size(4 << 30).spawn(real).unwrap().join().unwrap_or(101)); }

#[cfg(test)]
mod tests {
    use super::{unsupported, watch_hybrid};
    fn args(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn external_call_points_to_hybrid() {
        assert_eq!(unsupported("`env_logger::Env::default` (not in this crate)".into(), false), "NOT SUPPORTED BY RUSTLIVE: `env_logger::Env::default` (not in this crate); bare mode cannot call other crates, use `rustlive hybrid <crate dir> run` instead");
        assert!(unsupported("`env_logger::Env::default` (not in this crate)".into(), true).ends_with("`rustlive hybrid <crate dir> test` instead"));
        assert_eq!(unsupported("raw pointer".into(), false), "NOT SUPPORTED BY RUSTLIVE: raw pointer");
    }

    #[test]
    fn watch_hybrid_adds_run() {
        assert_eq!(watch_hybrid(&args(&["watch", "hybrid", "."])), Some(args(&[".", "run"])));
        assert_eq!(watch_hybrid(&args(&["watch", "hybrid", ".", "--", "once"])), Some(args(&[".", "run", "--", "once"])));
        assert_eq!(watch_hybrid(&args(&["watch", "hybrid"])), None);
        assert_eq!(watch_hybrid(&args(&["watch", "."])), None);
    }
}
