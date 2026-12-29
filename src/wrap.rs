//! What stands between cargo and rustc. Cargo calls `rustc-....` in our folder, which is this
//! very program under another name, with rustc's command line. What it has to do is in a
//! text file next to it.
use crate::ws::{exe, put_new};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One line for each: `key value`.
#[derive(Default)]
pub struct Job {
    /// `types`: only check, and tell all types. `check`: only check. `keep`: compile, and
    /// remember how.
    pub mode: String,
    /// The crates that can be edited.
    pub own: Vec<String>,
    /// Those that are a library only for us, and the name of the program.
    pub bin: Vec<(String, String)>,
    /// More options for rustc.
    pub add: Vec<String>,
    /// Where to remember.
    pub dir: PathBuf,
    /// Nothing may be left out of the program: a patch may need it.
    pub whole: bool,
}
impl Job {
    fn text(&self) -> String {
        let mut s = format!("mode {}\ndir {}\n", self.mode, self.dir.display());
        for x in &self.own { s += &format!("own {x}\n"); }
        for (a, b) in &self.bin { s += &format!("bin {a} {b}\n"); }
        for x in &self.add { s += &format!("add {x}\n"); }
        if self.whole { s += "whole yes\n"; }
        s
    }
    fn read(s: &str) -> Job {
        let mut j = Job::default();
        for (k, v) in s.lines().filter_map(|l| l.split_once(' ')) { match k {
            "mode" => j.mode = v.into(), "dir" => j.dir = v.into(), "own" => j.own.push(v.into()), "add" => j.add.push(v.into()), "whole" => j.whole = true,
            "bin" => if let Some((a, b)) = v.split_once(' ') { j.bin.push((a.into(), b.into())); },
            _ => {}
        } }
        j
    }
    /// Makes the program that cargo has to call.
    pub fn ready(&self, dir: &Path, name: &str) -> Result<PathBuf, String> {
        let p = dir.join(exe(name));
        put_new(&std::env::current_exe().map_err(|e| e.to_string())?, &p)?;
        crate::gen::put(&dir.join(format!("{name}.txt")), &self.text())?;
        Ok(p)
    }
}

/// Were we called by cargo? Then this is all there is to do.
pub fn called() -> Option<i32> {
    let me = std::env::args_os().next()?;
    let me = Path::new(&me);
    if !me.file_name()?.to_str()?.starts_with("rustc-") { return None; }
    let j = Job::read(&std::fs::read_to_string(me.with_extension("txt")).ok()?);
    Some(run(&j, std::env::args_os().skip(1).collect()).unwrap_or_else(|e| { eprintln!("rustlive: {e}"); 1 }))
}
/// In the folder for the dump: rustc is asked for what it has before the first pass that runs, not for what it built.
/// That is the same, but `-Zdump-mir=built` also gives every pass of a function in a `mod builtin`.
pub const AFTER: &str = "after";
/// What we read of a dump.
pub fn is_dump(name: &str) -> bool { name.ends_with(".built.after.mir") || name.ends_with(".SimplifyCfg-initial.before.mir") }
fn run(j: &Job, a: Vec<OsString>) -> Result<i32, String> {
    let mut a: Vec<String> = a.into_iter().map(|x| x.into_string().map_err(|x| format!("not Unicode: {x:?}"))).collect::<Result<_, _>>()?;
    let after = |k: &str| a.windows(2).filter(|w| w[0] == k).map(|w| w[1].clone()).collect::<Vec<_>>();
    let one = |k: &str| after(k).pop().unwrap_or_default();
    let (name, kind, out) = (one("--crate-name"), one("--crate-type"), PathBuf::from(one("--out-dir")));
    let extra = after("-C").iter().filter_map(|x| x.strip_prefix("extra-filename=").map(String::from)).last().unwrap_or_default();
    if kind == "proc-macro" || name.starts_with("build_script_") { return exec(&a, &[]); }
    let mut env: Vec<(&str, String)> = vec![];
    // Code of a program may ask for its name while it is compiled.
    if let Some(b) = j.bin.iter().find(|b| b.0 == name) { env.push(("CARGO_BIN_NAME", b.1.clone())); }
    a.extend(j.add.iter().cloned());
    // This copy is full of generated code, and a `#![deny(missing_docs)]` is not about that.
    if !a.iter().any(|x| x.contains("cap-lints")) { a.push("--cap-lints=allow".into()); }
    let own = j.own.contains(&name);
    if j.mode == "keep" {
        if a.iter().any(|x| x == "debuginfo=2") { a.extend(["-Cdebuginfo=line-tables-only", "-Ccodegen-units=4096", "-Zshare-generics=no"].map(String::from)); env.push(("RUSTC_BOOTSTRAP", "1".into())); }
        if matches!(&*kind, "lib" | "rlib" | "bin") && a.iter().any(|x| x.starts_with("--emit=") && x.contains("link")) {
            // Since cargo 1.100 the name of the folder tells builds apart, not that of the file.
            let x = if extra.is_empty() { format!("-{}", out.parent().and_then(|p| p.file_name()).map_or(String::new(), |n| n.to_string_lossy().into())) } else { extra };
            let kind = if kind == "bin" { "bin" } else { "lib" };
            save(&j.dir, &format!("{kind}-{name}{x}"), &a, &format!("env-{name}{x}"), &env)?;
        }
        if kind == "bin" && j.whole { a.push("-Clink-arg=-Wl,--no-gc-sections".into()); }
        return exec(&a, &env);
    }
    // `cargo check` would check every library, and `cargo build` build them after that. So we
    // always say `build`, and here rustc stops after the types when it comes to a crate that
    // can be edited. Cargo gets an empty file for what it expects to find.
    let emit = if own { "metadata" } else { "metadata,link" };
    for i in 0..a.len() {
        if a[i].starts_with("--emit=") && a[i].contains("link") { a[i] = format!("--emit=dep-info,{emit}"); }
        // Of a crate that is only checked, there is no more than its types.
        if i > 0 && a[i - 1] == "--extern" { if let Some((n, f)) = a[i].split_once('=') { if f.ends_with(".rlib") && std::fs::metadata(f).map_or(true, |m| m.len() == 0) { a[i] = format!("{n}={}.rmeta", &f[..f.len() - 5]); } } }
    }
    if !own { return exec(&a, &env); }
    let told = std::env::var_os("RUSTLIVE_DUMP").map(|d| Path::new(&d).join(&name));
    if j.mode == "types" {
        let d = told.as_ref().ok_or("no RUSTLIVE_DUMP")?;
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        save(&j.dir, &format!("{name}.args"), &a, &format!("{name}.env"), &env)?;
        env.push(("RUSTC_BOOTSTRAP", "1".into()));
        a.push(format!("-Zdump-mir={}", if d.join(AFTER).exists() { "SimplifyCfg-initial" } else { "built" }));
        a.extend(["-Zmir-include-spans=yes", "-Ztrim-diagnostic-paths=no", "-Zdump-mir-exclude-pass-number=yes"].map(String::from));
        a.push(format!("-Zdump-mir-dir={}", d.display()));
    }
    let r = command(&a, &env).status().map_err(|e| format!("{}: {e}", a[0]))?;
    if !r.success() { return Ok(r.code().unwrap_or(1)); }
    // Cargo looks for these files.
    let f = out.join(if kind == "bin" { exe(&format!("{name}{extra}")) } else { format!("lib{name}{extra}.rlib") });
    let _ = std::fs::remove_file(&f);
    std::fs::write(&f, "").map_err(|e| format!("{}: {e}", f.display()))?;
    if j.mode == "types" { std::fs::write(told.unwrap().join("ok"), "").map_err(|e| e.to_string())?; }
    Ok(0)
}
/// The command and what cargo said about it, so that the same can be done without cargo.
fn save(dir: &Path, args: &str, a: &[String], env: &str, more: &[(&str, String)]) -> Result<(), String> {
    let io = |r: std::io::Result<()>| r.map_err(|e| format!("{}: {e}", dir.display()));
    io(std::fs::create_dir_all(dir))?;
    io(std::fs::write(dir.join(args), a.iter().map(|x| format!("{x}\n")).collect::<String>()))?;
    let mut e: Vec<String> = std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?))).filter(|(k, v)| (k.starts_with("CARGO") && k != "CARGO_MAKEFLAGS" || k == "OUT_DIR") && !v.contains('\n')).map(|(k, v)| format!("{k}={v}\n")).collect();
    e.extend(more.iter().filter(|x| x.0.starts_with("CARGO")).map(|(k, v)| format!("{k}={v}\n")));
    io(std::fs::write(dir.join(env), e.concat()))
}
fn command(a: &[String], env: &[(&str, String)]) -> Command { let mut c = Command::new(&a[0]); c.args(&a[1..]).envs(env.iter().map(|x| (x.0, &x.1))); c }
#[cfg(unix)]
fn exec(a: &[String], env: &[(&str, String)]) -> Result<i32, String> { use std::os::unix::process::CommandExt; Err(format!("{}: {}", a[0], command(a, env).exec())) }
#[cfg(not(unix))]
fn exec(a: &[String], env: &[(&str, String)]) -> Result<i32, String> { command(a, env).status().map(|s| s.code().unwrap_or(1)).map_err(|e| format!("{}: {e}", a[0])) }
