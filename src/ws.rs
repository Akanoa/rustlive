//! What to build: the crate you name, and the crates of its workspace that it uses.
//! All of them can be edited. rustlive works on copies of the whole workspace, so
//! that settings, versions and libraries are the same as for plain cargo.
use crate::gen::{io, put, Res};
use crate::{files, macros::Macros, BROKEN};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use crate::wrap::Job;
use std::process::Command;

/// A crate that can be edited.
pub struct Unit { /** As rustc calls it. */ pub name: String, /** Its folder, from the workspace. */ pub at: PathBuf, /** The folder of its source, from there: mostly `src`. */ pub code: PathBuf, /** The file it starts with in there. */ pub top: String, /** For rustc, it is a library. If not, it is a program. */ pub lib: bool, /** Only for us: it is this program, which has no library. */ pub alone: Option<String>, /** Other crates like this whose types it can know. */ pub kin: Vec<String> }
/// The program, if its `main.rs` became a library.
const MAIN: &str = "__live_main.rs";
impl Unit {
    /// Its source in a copy of the workspace.
    pub fn code_in(&self, copy: &Path) -> PathBuf { copy.join(&self.at).join(&self.code) }
    /// `Cargo.toml`, if its `main.rs` became a library.
    fn as_library(&self, toml: String) -> String {
        let Some(bin) = &self.alone else { return toml };
        let l: Vec<&str> = toml.lines().collect();
        let head = |l: &str| l.trim_start().starts_with('[');
        let of = |l: &str, k: &str| l.split_once('=').filter(|x| x.0.trim() == k).map(|x| x.1.trim().trim_matches(['"', '\'']).to_string());
        let mut out: Vec<String> = vec![]; let (mut i, mut found) = (0, false);
        while i < l.len() {
            let e = (i + 1..l.len()).find(|k| head(l[*k])).unwrap_or(l.len());
            let ours = l[i].replace(' ', "").starts_with("[[bin]]") && l[i..e].iter().any(|x| of(x, "name").as_ref() == Some(bin));
            for x in &l[i..e] { if !(ours && of(x, "path").is_some()) { out.push(x.to_string()); } if ours && *x == l[i] { out.push(format!("path = {MAIN:?}")); found = true; } }
            i = e;
        }
        if !found { out.push(format!("\n[[bin]]\nname = {bin:?}\npath = {MAIN:?}")); }
        out.push(format!("\n[lib]\nname = {:?}\npath = {:?}\n", self.name, self.code.join(&self.top)));
        out.join("\n")
    }
}
pub struct Ws {
    pub root: PathBuf,
    /// Everything of ours is in here.
    pub out: PathBuf,
    /// Those that others use come first. The last one is what you want to run.
    pub units: Vec<Unit>,
    /// Folders of other crates in the workspace that it uses, and why they are not live.
    pub others: Vec<(PathBuf, String)>,
    /// Names of packages and targets of the workspace itself.
    mine: Vec<String>,
    target: PathBuf,
}
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }
fn read(p: &Path) -> String { std::fs::read_to_string(p).unwrap_or_default() }
pub fn hash(x: &impl std::hash::Hash) -> u64 { use std::hash::Hasher; let mut h = std::collections::hash_map::DefaultHasher::new(); x.hash(&mut h); h.finish() }

impl Ws {
    pub fn find(dir: &Path) -> Res<Ws> {
        let dir = io(real(dir), dir)?;
        let r = Command::new("cargo").current_dir(&dir).args(["metadata", "--no-deps", "--format-version=1"]).output().map_err(|e| e.to_string())?;
        if !r.status.success() { return Err(text(&r.stderr)); }
        let j: serde_json::Value = serde_json::from_slice(&r.stdout).map_err(|e| e.to_string())?;
        let root = PathBuf::from(j["workspace_root"].as_str().ok_or("cargo metadata has no workspace")?);
        struct P { name: String, dir: PathBuf, targets: Vec<(String, Vec<String>, PathBuf)>, deps: Vec<(PathBuf, bool)> }
        let l = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
        let s = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
        let all: Vec<P> = l(&j["packages"]).iter().map(|p| P {
            name: s(&p["name"]), dir: PathBuf::from(s(&p["manifest_path"])).parent().unwrap().into(),
            targets: l(&p["targets"]).iter().map(|t| (s(&t["name"]), l(&t["kind"]).iter().map(|k| s(k)).collect(), PathBuf::from(s(&t["src_path"])))).collect(),
            // What only tests need is not part of the program.
            deps: l(&p["dependencies"]).iter().filter(|d| d["kind"] != "dev").filter_map(|d| Some((PathBuf::from(d["path"].as_str()?), d["kind"] == "build"))).collect(),
        }).collect();
        let bin = |p: &P| p.targets.iter().any(|t| t.1.iter().any(|k| k == "bin"));
        let main = match all.iter().position(|p| p.dir == dir) { Some(i) => i, None => {
            let l: Vec<usize> = (0..all.len()).filter(|i| bin(&all[*i])).collect();
            match l[..] { [i] => i, _ => return Err(format!("this is a workspace with {} programs. Say which one you want, by its folder:\n{}", l.len(), l.iter().map(|i| format!("  {}\n", all[*i].dir.display())).collect::<String>())) }
        } };
        let by_dir: HashMap<&Path, usize> = all.iter().enumerate().map(|(i, p)| (&*p.dir, i)).collect();
        // Crates that run while others are compiled have to be the real thing.
        let macros = |p: &P| p.targets.iter().any(|t| t.1.iter().any(|k| k == "proc-macro"));
        fn walk(i: usize, next: &dyn Fn(usize) -> Vec<usize>, seen: &mut Vec<usize>) { if !seen.contains(&i) { seen.push(i); for k in next(i) { walk(k, next, seen); } } }
        let normal = |i: usize| all[i].deps.iter().filter(|d| !d.1).filter_map(|d| by_dir.get(&*d.0).copied()).collect::<Vec<_>>();
        let mut used = vec![]; walk(main, &normal, &mut used);
        let mut host = vec![];
        for i in used.clone() { for d in all[i].deps.iter().filter(|d| d.1) { if let Some(k) = by_dir.get(&*d.0) { walk(*k, &normal, &mut host); } } if macros(&all[i]) { walk(i, &normal, &mut host); } }
        // Those without dependencies first.
        let (mut order, mut left) = (vec![], used);
        while !left.is_empty() { let Some(k) = left.iter().position(|i| normal(*i).iter().all(|d| !left.contains(d) || d == i)) else { return Err("crates that depend on each other".into()) }; order.push(left.remove(k)); }
        let (mut units, mut others) = (vec![], vec![]);
        for i in order {
            let p = &all[i];
            let at = p.dir.strip_prefix(&root).map(|p| p.to_path_buf());
            // `src/lib.rs`, or the same in another folder.
            let has = |kinds: &[&str], f: &str| { let mut l: Vec<_> = p.targets.iter().filter(|t| t.2.file_name().map_or(false, |n| n == f) && t.1.iter().any(|k| kinds.contains(&&**k))).filter_map(|t| Some((t.0.clone(), t.2.parent()?.strip_prefix(&p.dir).ok().filter(|d| !d.as_os_str().is_empty())?.to_path_buf()))).collect(); l.sort_by_key(|x| (x.1 != Path::new("src"), x.0 != p.name)); (!l.is_empty()).then(|| l.remove(0)) };
            let lib = has(&["lib", "rlib"], "lib.rs");
            let any_lib = p.targets.iter().any(|t| !t.1.iter().any(|k| matches!(&**k, "bin" | "test" | "example" | "bench" | "custom-build")));
            let no = if macros(p) { "it is a macro" } else if host.contains(&i) { "macros or build scripts use it" } else if at.is_err() { "it is outside of the workspace" } else if lib.is_none() && (i != main || has(&["bin"], "main.rs").is_none()) { "its source starts neither with a lib.rs nor with a main.rs, in a folder of their own" } else { "" };
            if !no.is_empty() { if i == main { return Err(format!("{}: {no}", p.dir.display())); } others.push((p.dir.clone(), no.into())); continue; }
            let mut below = vec![]; walk(i, &normal, &mut below);
            let kin = units.iter().filter(|u: &&Unit| below.iter().any(|k| *k != i && all[*k].dir == root.join(&u.at))).map(|u| u.name.clone()).collect();
            let (is_lib, top) = (lib.is_some(), if lib.is_some() { "lib.rs" } else { "main.rs" });
            let (name, code) = lib.or_else(|| has(&["bin"], "main.rs")).unwrap();
            // A patch can share the types and functions of a library, but not of a program.
            // So `main.rs` becomes one, and the program only calls its `main`.
            let alone = (!any_lib && syn::parse_file(&read(&p.dir.join(&code).join(top))).map_or(false, |f| f.items.iter().any(|i| matches!(i, syn::Item::Fn(f) if f.sig.ident == "main")))).then(|| name.clone());
            units.push(Unit { lib: is_lib || alone.is_some(), name: name.replace('-', "_"), at: at.unwrap(), code, top: top.into(), alone, kin });
        }
        let mine = all.iter().flat_map(|p| std::iter::once(&p.name).chain(p.targets.iter().map(|t| &t.0))).flat_map(|n| [n.clone(), n.replace('-', "_"), format!("lib{}", n.replace('-', "_"))]).collect();
        Ok(Ws { out: root.join("target/rustlive"), target: PathBuf::from(s(&j["target_directory"])), root, units, others, mine })
    }
    /// Is this file or folder in `target` about a crate of the workspace?
    fn is_mine(&self, n: &str) -> bool { self.mine.iter().any(|m| n.strip_prefix(m.as_str()).map_or(false, |r| r.starts_with('-') && r[1..].bytes().take_while(|b| b.is_ascii_hexdigit()).count() == 16 && r.as_bytes().get(17).map_or(true, |c| *c == b'.'))) }
    pub fn main(&self) -> &Unit { self.units.last().unwrap() }
    /// Has plain cargo built tests of this project before? Then it has what it needs for the next ones.
    pub fn tested(&self) -> bool {
        let from = self.target.join("debug"); let dirs = |d: PathBuf| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        let test = |d: &Path| dirs(d.into()).iter().any(|f| f.file_name().map_or(false, |n| n.to_string_lossy().starts_with("test-")));
        dirs(from.join(".fingerprint")).iter().any(|d| d.file_name().map_or(false, |n| self.is_mine(&n.to_string_lossy())) && test(d)) || self.mine.iter().any(|m| dirs(from.join("build").join(m)).iter().any(|u| test(&u.join("fingerprint"))))
    }
    /// For messages: nothing if there is only one.
    pub fn title(&self, u: &Unit) -> String { if self.units.len() > 1 { u.name.clone() } else { String::new() } }
    pub fn unit(&self, name: &str) -> Option<&Unit> { self.units.iter().find(|u| u.name == name || self.units.len() == 1) }
    pub fn src(&self, u: &Unit) -> PathBuf { u.code_in(&self.root) }
    /// What we remember about this crate.
    /// The `cfg`s of the last look at the crate, as rustc got them, and those of the machine.
    pub fn cfgs(&self, u: &Unit) -> String {
        static HERE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let given = read(&self.out.join("types").join(format!("{}.args", u.name)));
        let mut l: Vec<&str> = HERE.get_or_init(|| Command::new("rustc").current_dir(&self.root).args(["--print", "cfg"]).output().map(|o| text(&o.stdout).to_string()).unwrap_or_default()).lines().collect();
        if l.is_empty() || given.is_empty() { return String::new(); }
        let mut a = given.lines(); while let Some(x) = a.next() { if x == "--cfg" { l.extend(a.next()); } else if let Some(x) = x.strip_prefix("--cfg=") { l.push(x); } }
        l.iter().map(|x| format!("{x}\n")).collect()
    }
    pub fn memory(&self, u: &Unit) -> PathBuf { self.out.join("crates").join(&u.name) }
    /// The settings that count for this crate.
    pub fn toml(&self, u: &Unit) -> String { let a = read(&self.root.join(&u.at).join("Cargo.toml")); if u.at.as_os_str().is_empty() { a } else { a + "\n" + &read(&self.root.join("Cargo.toml")) } }

    /// A copy of the workspace, without the source of the crates that can be edited.
    /// Everything else is a link.
    pub fn tree(&self, to: &Path) -> Res<()> {
        // Same manifest. Only what is outside of the workspace has to be found from here.
        let manifest = |from: &Path| -> Res<String> {
            let mut s = io(std::fs::read_to_string(from.join("Cargo.toml")), from)?;
            let mut k = 0;
            while let Some(i) = s[k..].find("path = \"") {
                let i = k + i + 8; let e = i + s[i..].find('"').ok_or("Cargo.toml: a path without an end")?;
                if let Ok(abs) = real(&from.join(&s[i..e])) { if !abs.starts_with(&self.root) { s.replace_range(i..e, &abs.to_string_lossy().replace('\\', "/")); } }
                k = i;
            }
            if from == self.root && !s.lines().any(|l| l.trim_start().starts_with("[workspace")) { s += "\n[workspace]\n"; }
            Ok(s)
        };
        let ours: HashMap<PathBuf, &Unit> = self.units.iter().map(|u| (self.root.join(&u.at), u)).collect();
        let code: HashSet<PathBuf> = self.units.iter().map(|u| self.src(u)).collect();
        let above: HashSet<PathBuf> = ours.keys().chain(&code).flat_map(|d| d.ancestors().skip(1)).filter(|d| d.starts_with(&self.root)).map(|d| d.into()).collect();
        let mut todo = vec![(self.root.clone(), to.to_path_buf())];
        while let Some((from, to)) = todo.pop() {
            if to.is_symlink() { unlink(&to); }
            io(std::fs::create_dir_all(&to), &to)?;
            for e in io(std::fs::read_dir(&to), &to)?.flatten() { if e.path().is_symlink() && !e.path().exists() { unlink(&e.path()); } }
            let top = from == self.root;
            for e in io(std::fs::read_dir(&from), &from)?.flatten() {
                let (n, d) = (e.file_name(), to.join(e.file_name()));
                // Cargo finds the settings of the project, which is around the copy. Twice the
                // same flags would be other flags, and all libraries would be built again.
                if top && n == ".cargo" { unlink(&d); continue; }
                if top && matches!(n.to_str(), Some("target" | ".git" | "Cargo.lock")) { continue; }
                if code.contains(&e.path()) { continue; }
                if n == "Cargo.toml" && (top || ours.contains_key(&from)) { let s = manifest(&from)?; put(&d, &match ours.get(&from) { Some(u) => u.as_library(s), None => s })?; continue; }
                // `include!("src/cli.rs")` in a build script: ours has things in it that it cannot have.
                if let (true, Some(u)) = (n == "build.rs", ours.get(&from)) {
                    let (old, next) = (read(&e.path()), self.out.join("next"));
                    let new: String = old.split_inclusive('"').scan(false, |quoted, s| { let was = *quoted; *quoted = !was; Some(if was && s.starts_with(&format!("{}/", u.code.display())) && s.ends_with(".rs\"") { format!("{}/{s}", next.join(&u.at).display()).replace('\\', "/") } else { s.to_string() }) }).collect();
                    if new != old && !to.starts_with(&next) { if d.is_symlink() || read(&d) != new { let _ = std::fs::remove_file(&d); } put(&d, &new)?; continue; }
                }
                if ours.contains_key(&e.path()) || above.contains(&e.path()) { todo.push((e.path(), d)); continue; }
                same_as(&e.path(), &d)?;
            }
        }
        for u in self.units.iter().filter(|u| u.alone.is_some()) { put(&to.join(&u.at).join(MAIN), &format!("// Generated by rustlive.\nextern crate {0};\nfn main() -> impl ::std::process::Termination {{ ::{0}::__live_main() }}\n", u.name))?; }
        let lock = self.root.join("Cargo.lock");
        if lock.exists() { put(&to.join("Cargo.lock"), &io(std::fs::read_to_string(&lock), &lock)?)?; }
        Ok(())
    }

    /// The libraries that plain cargo already built for this project are the ones we
    /// need. Hard links to them take neither time nor space.
    pub fn share(&self) -> Res<()> {
        let to = self.out.join("target");
        let (mark, id) = (to.join("shared.txt"), format!("2 {:x}\n", hash(&(read(&self.root.join("Cargo.lock")), rustc_version()))));
        let old = read(&mark);
        if old == id { return Ok(()); }
        // Made by a version that did it in another way.
        if !old.starts_with("2 ") && to.exists() { eprintln!("[rustlive] starting over, with the libraries of plain cargo"); io(std::fs::remove_dir_all(&self.out), &self.out)?; }
        io(std::fs::create_dir_all(&to), &to)?;
        let from = self.target.join("debug");
        // Not the app itself: ours is another, and the link would keep the old one alive.
        let theirs = |n: &str| !self.is_mine(n);
        // The list of what is done comes first. If cargo is at work right now, what is
        // on the list was there before.
        // Since cargo 1.100 there is a folder for each library, and the list is in there:
        // `build/serde/1f0c.../{fingerprint,out}`.
        for e in std::fs::read_dir(from.join("build")).into_iter().flatten().flatten() {
            let n = e.file_name(); if n.to_str().map_or(true, |n| self.mine.iter().any(|m| m == n)) { continue; }
            for u in std::fs::read_dir(e.path()).into_iter().flatten().flatten().filter(|u| u.path().join("fingerprint").is_dir()) { for d in ["fingerprint", ""] { link(&u.path().join(d), &to.join("debug/build").join(&n).join(u.file_name()).join(d)); } }
        }
        for d in [".fingerprint", "build", "deps"] { for e in std::fs::read_dir(from.join(d)).into_iter().flatten().flatten() { if e.file_name().to_str().map_or(false, theirs) { link(&e.path(), &to.join("debug").join(d).join(e.file_name())); } } }
        put(&mark, &id)
    }

    /// Asks rustc about every type in the current source. It compiles a copy of the app
    /// just far enough to know, and tells us only about functions that changed since the
    /// last time. The answers for each crate are in `memory/dump`.
    ///
    /// The macros of the project are written out in that copy. If rustc does not like one of them that way, it stays a macro.
    pub fn look(&self) -> Res<PathBuf> {
        let mut last = None;
        for _ in 0..5 {
            let mut had = vec![];
            let e = match self.look_at(&mut had) { Ok(p) => { return Ok(p); } Err(e) => e };
            let had = had.iter().map(|(u, f, l)| (*u, f.as_str(), l)).collect::<Vec<_>>();
            // Those in a line that rustc has something to say about.
            let mut to = vec![];
            for l in e.lines().filter_map(|l| l.trim_start().strip_prefix("--> ").or_else(|| l.trim_start().strip_prefix("::: "))) {
                let mut p = l.rsplitn(3, ':'); let (Some(_), Some(n), Some(f)) = (p.next(), p.next().and_then(|n| n.parse::<usize>().ok()), p.next()) else { continue }; let f = f.replace('\\', "/");
                for (u, file, l) in &had { if f.ends_with(*file) { for (m, a, b) in l.iter() { if (*a..=*b).contains(&n) && !to.contains(&(*u, m.clone())) { to.push((*u, m.clone())); } } } }
            }
            if !e.starts_with(BROKEN) || to.is_empty() { if let Some(l) = last { self.keep_macros(l)?; } return Err(e); }
            if std::env::var_os("LIVE_LOG").is_some() { eprintln!("not written out: {}\n{e}", to.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(", ")); }
            let old: Vec<String> = self.units.iter().map(|u| read(&self.memory(u).join("macros.txt"))).collect();
            // It may be an error of yours in what the macro is given. Then it is one without us as well, and that is the one to show.
            if last.is_none() { last = Some(old.clone()); }
            self.keep_macros(old.into_iter().enumerate().map(|(k, s)| to.iter().filter(|x| x.0 == k).fold(s, |s, x| s + &x.1 + "\n")).collect())?;
        }
        if let Some(l) = last { self.keep_macros(l)?; }
        Err("too many macros of the project do not compile when they are written out".into())
    }
    fn keep_macros(&self, l: Vec<String>) -> Res<()> { for (u, s) in self.units.iter().zip(l) { put(&self.memory(u).join("macros.txt"), &s)?; } Ok(()) }
    /// Those of a crate, and those that the crates it uses have for others. `src`: where the source of each is.
    pub fn macros(&self, u: &Unit, src: &dyn Fn(&Unit) -> PathBuf) -> Macros {
        let mut m = Macros::in_folder(&src(u), &self.not_out(u));
        for k in self.units.iter().filter(|k| u.kin.contains(&k.name)) { m.import(&k.name, &Macros::exports(&src(k))); }
        m
    }
    /// What is not to be written out in this crate.
    pub fn not_out(&self, u: &Unit) -> String { read(&self.memory(u).join("macros.txt")) }
    /// `had`: which macros were written out in which lines, for each crate and file.
    fn look_at(&self, had: &mut Vec<(usize, String, Vec<(String, usize, usize)>)>) -> Res<PathBuf> {
        let (next, new) = (self.out.join("next"), self.out.join("dump-new"));
        // One at a time. If we get killed, rustc may go on for a while, and what it finds out
        // then is lost: it only tells once. So it has the lock too, as its input.
        io(std::fs::create_dir_all(&self.out), &self.out)?;
        let lock = io(std::fs::File::create(self.out.join("lock")), &self.out)?;
        io(lock.lock(), &self.out)?;
        let held = || lock.try_clone().map_or(std::process::Stdio::null(), std::process::Stdio::from);
        self.share()?;
        self.tree(&next)?;
        let _ = std::fs::remove_dir_all(&new);
        io(std::fs::create_dir_all(&new), &new)?;
        let wrap = self.job("types", self.out.join("types")).ready(&self.out, "rustc-dump")?;
        let texts = |src: &Path| { let mut l = vec![]; if src.exists() { files(src, &mut l); } l.into_iter().map(|f| (format!("src/{}", f.strip_prefix(src).unwrap().display()).replace('\\', "/"), read(&f))).collect::<HashMap<String, String>>() };
        // Says that `dump` is complete and belongs to what rustc remembers.
        let id = format!("{} {}", env!("CARGO_PKG_VERSION"), rustc_version());
        let id = |u: &Unit| if self.built(u) { format!("{id} after") } else { id.clone() };
        for u in self.units.iter().filter(|u| self.built(u)) { io(std::fs::create_dir_all(new.join(&u.name)), &new)?; put(&new.join(&u.name).join(crate::wrap::AFTER), "")?; }
        let mark = |u: &Unit| self.memory(u).join("dump.txt");
        let whole = self.units.iter().any(|u| read(&mark(u)) != id(u));
        if whole { for u in &self.units { let _ = std::fs::remove_dir_all(self.memory(u).join("dump")); let _ = std::fs::remove_dir_all(u.code_in(&next)); } let _ = std::fs::remove_dir_all(self.out.join("target/debug/incremental")); }
        let old: Vec<HashMap<String, String>> = self.units.iter().map(|u| texts(&u.code_in(&next))).collect();
        for (k, u) in self.units.iter().enumerate() {
            let _ = std::fs::remove_file(mark(u)); let src = self.src(u); let m = self.macros(u, &|u| self.src(u)); let l = std::cell::RefCell::new(vec![]);
            follow_as(&src, &u.code_in(&next), |_| true, &|p, s| { let f = Macros::file(&src, p); match std::str::from_utf8(&s).ok().and_then(|t| m.write_out(&f, t)) { Some((t, h)) => { l.borrow_mut().push((k, format!("{}/{f}", u.at.join(&u.code).display()).trim_start_matches('/').replace('\\', "/"), h)); t.into_bytes() } None => s } })?;
            had.extend(l.into_inner());
        }
        let now: Vec<HashMap<String, String>> = self.units.iter().map(|u| texts(&u.code_in(&next))).collect();
        let changed: Vec<usize> = (0..self.units.len()).filter(|i| old[*i] != now[*i]).collect();
        // Cargo needs as long as rustc, only to find out that it has to call rustc. If
        // nothing changed but the source, the command is the same as the last time. With an
        // error, cargo has the last word.
        let mut same = vec![read(&wrap.with_extension("txt")), VERSION.into(), read(&next.join("Cargo.toml")), read(&next.join("Cargo.lock"))];
        for u in &self.units { same.push(read(&next.join(&u.at).join("Cargo.toml"))); }
        for (d, _) in &self.others { let mut l = vec![]; files(d, &mut l); for f in l { same.push(crate::stamp(&f).map(crate::stamp_text).unwrap_or_default()); } }
        let (same, same_mark) = (format!("{:x}", hash(&same)), self.out.join("types.txt"));
        let lines = |f: String| read(&self.out.join("types").join(f)).lines().map(String::from).collect::<Vec<_>>();
        // A crate that did not change, between two that did: it has to be looked at again before the second one can be.
        let on = |a: usize, b: usize| self.units[a].kin.contains(&self.units[b].name);
        let between = (0..self.units.len()).any(|x| !changed.contains(&x) && changed.iter().any(|a| on(x, *a)) && changed.iter().any(|b| on(*b, x)));
        let quick = !whole && !between && read(&same_mark) == same && changed.iter().all(|i| { let u = &self.units[*i];
            !self.root.join(&u.at).join("build.rs").exists() && Command::new(&wrap).args(lines(format!("{}.args", u.name))).envs(lines(format!("{}.env", u.name)).iter().filter_map(|l| l.split_once('='))).env("RUSTLIVE_DUMP", &new).current_dir(&next).stdin(held()).output().map_or(false, |r| r.status.success()) });
        let mut error = None;
        if !quick {
            let _ = std::fs::remove_file(&same_mark);
            let m = self.main();
            let r = Command::new("cargo").current_dir(next.join(&m.at)).args(["build", if m.lib { "--lib" } else { "--bins" }]).env("RUSTC_WORKSPACE_WRAPPER", &wrap).env("RUSTLIVE_DUMP", &new).env("CARGO_INCREMENTAL", "1").env("CARGO_TARGET_DIR", self.out.join("target")).stdin(held()).output().map_err(|e| e.to_string())?;
            if r.status.success() { put(&same_mark, &same)?; } else { error = Some(format!("{BROKEN}:\n{}", text(&r.stderr))); }
        }
        let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        for (i, u) in self.units.iter().enumerate() {
            let (dump, new, src) = (self.memory(u).join("dump"), new.join(&u.name), u.code_in(&next));
            if error.is_some() && !new.join("ok").exists() {
                // rustc still remembers what last compiled, so we do too.
                if whole { continue; }
                for (f, t) in &now[i] { match old[i].get(f) { Some(o) if o == t => {} Some(o) => put(&src.join(&f[4..]), o)?, None => { let _ = std::fs::remove_file(src.join(&f[4..])); } } }
                for (f, t) in &old[i] { if !now[i].contains_key(f) { put(&src.join(&f[4..]), t)?; } }
                put(&mark(u), &id(u))?;
                continue;
            }
            // Functions that are gone, or stand somewhere else now.
            let changed: HashMap<&str, (Vec<&str>, Vec<&str>)> = old[i].iter().filter(|(f, t)| now[i].get(*f) != Some(t)).map(|(f, t)| (f.as_str(), (t.lines().collect(), now[i].get(f).map_or(vec![], |t| t.lines().collect())))).collect();
            if !changed.is_empty() { for f in list(&dump) {
                let t = read(&f);
                let moved = t.match_indices("src/").filter_map(|(i, _)| { let mut p = t[i..].split(':'); let file = p.next()?; let (a, b) = changed.get(file)?; let (l, _, m) = (p.next()?.trim().parse::<usize>().ok()?, p.next()?, p.next()?.trim().parse::<usize>().ok()?); Some((l..=m.max(l)).any(|l| a.get(l - 1) != b.get(l - 1))) }).any(|x| x);
                if moved { let _ = std::fs::remove_file(f); }
            } }
            io(std::fs::create_dir_all(&dump), &dump)?;
            let at = format!("{}/", u.at.join(&u.code).display()).replace('\\', "/");
            for f in list(&new) {
                if !f.file_name().and_then(|f| f.to_str()).map_or(false, crate::wrap::is_dump) { continue; }
                let to = dump.join(f.file_name().unwrap());
                // Paths from the crate, not from the workspace.
                if at == "src/" && !cfg!(windows) { io(std::fs::rename(&f, to), &f)?; } else { io(std::fs::write(&to, plain_paths(&read(&f), &at)), &to)?; }
            }
            put(&mark(u), &id(u))?;
        }
        match error { Some(e) => Err(e), None => Ok(next) }
    }

    /// Has it a module or function with a name like `builtin`? See `wrap::AFTER`.
    fn built(&self, u: &Unit) -> bool {
        const PASS: &str = "built";
        let src = self.src(u); let mut l = vec![]; files(&src, &mut l);
        u.name.contains(PASS) || l.iter().any(|f| f.strip_prefix(&src).map_or(false, |f| f.to_string_lossy().contains(PASS)) || { let t = read(f); t.match_indices(PASS).any(|(i, _)| { let b = t[..i].trim_end_matches(|c: char| c.is_alphanumeric() || c == '_'); ["fn ", "mod ", "const ", "static ", "trait "].iter().any(|k| b.ends_with(k)) }) })
    }
    /// Cargo builds the generated copy through this script. It adds our part, which is
    /// not in any `Cargo.toml`, and remembers how the app was compiled, so that `patch`
    /// can add to it. With `check`, only to see what rustc says. The debug information
    /// of the app is only what a backtrace needs: all of it would be most of the size.
    fn job(&self, mode: &str, dir: PathBuf) -> Job { Job { mode: mode.into(), own: self.units.iter().map(|u| u.name.clone()).collect(), bin: self.units.iter().filter_map(|u| Some((u.name.clone(), u.alone.clone()?))).collect(), dir, ..Job::default() } }
    pub fn keeper(&self, check: bool) -> Res<PathBuf> {
        let (lib, deps, id) = self.runtime()?;
        // Cargo builds the app again if the name of the wrapper changes, and only then.
        let id = format!("{:08x}", hash(&(id, VERSION)) as u32);
        let dir = self.out.join("args");
        io(std::fs::create_dir_all(&dir), &dir)?;
        // Those of versions before this one.
        let mut old = false;
        for e in std::fs::read_dir(&self.out).into_iter().flatten().flatten() { if e.file_name().to_str().map_or(false, |n| n.starts_with("rustc-") && !n.starts_with("rustc-dump") && !n.contains(&id)) { let _ = std::fs::remove_file(e.path()); old = true; } }
        // Nothing they built is of any use, and cargo never cleans up.
        if old { let _ = std::fs::remove_dir_all(&dir); io(std::fs::create_dir_all(&dir), &dir)?; let d = self.out.join("target/debug"); let _ = std::fs::remove_dir_all(d.join("incremental")); for m in &self.mine { let _ = std::fs::remove_dir_all(d.join("build").join(m)); } for e in std::fs::read_dir(d.join("deps")).into_iter().flatten().flatten() { if e.file_name().to_str().map_or(false, |n| self.is_mine(n)) { let _ = std::fs::remove_file(e.path()); } } }
        let mut job = self.job(if check { "check" } else { "keep" }, dir);
        // Our part is not in any `Cargo.toml`.
        job.add = vec!["--extern".into(), format!("rustlive={}", lib.display())];
        for d in deps { job.add.extend(["-L".into(), d]); }
        // A patch may need what the app does not use, but not a second copy of the data that goes with it.
        job.whole = crate::patch::HERE;
        job.ready(&self.out, &format!("rustc-{}-{id}", job.mode))
    }
    /// The part of rustlive that runs inside of your app: the library, the folders with
    /// what it depends on, and a name for this version of it. Built once for every
    /// version of Rust, not for every project.
    fn runtime(&self) -> Res<(PathBuf, Vec<String>, String)> {
        static DONE: std::sync::Mutex<Option<(PathBuf, Vec<String>, String)>> = std::sync::Mutex::new(None);
        let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(d) = &*done { return Ok(d.clone()); }
        let ask = |a: &[&str]| Command::new("rustc").current_dir(&self.root).args(a).output().map(|o| text(&o.stdout).trim().to_string()).map_err(|e| format!("rustc: {e}"));
        let me = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = me.join("target/runtime").join(format!("{:08x}", hash(&ask(&["-vV"])?) as u32));
        if !dir.exists() { eprintln!("[rustlive] building the part that goes into apps, once for this version of Rust"); }
        // Your project may use another version than the one that is the default here.
        let rustc = PathBuf::from(ask(&["--print", "sysroot"])?).join("bin").join(exe("rustc"));
        let mut c = Command::new("cargo");
        c.current_dir(me).args(["build", "--lib", "--no-default-features", "--features", "live", "--profile", "live", "--message-format=json-render-diagnostics", "--quiet"]).env("CARGO_TARGET_DIR", &dir).env("RUSTC_BOOTSTRAP", "rustlive"); // for this crate only
        for v in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET", "RUSTC_WORKSPACE_WRAPPER"] { c.env_remove(v); }
        if rustc.exists() { c.env("RUSTC", rustc); }
        let r = c.output().map_err(|e| e.to_string())?;
        let (mut lib, mut deps) = (None, vec![]);
        for l in text(&r.stdout).lines() {
            let Ok(j) = serde_json::from_str::<serde_json::Value>(l) else { continue };
            let l: Vec<PathBuf> = j["filenames"].as_array().into_iter().flatten().filter_map(|f| f.as_str().filter(|f| f.ends_with(".rlib") || f.ends_with(".rmeta")).map(PathBuf::from)).collect();
            if j["target"]["name"] == "rustlive" { lib = l.iter().find(|f| f.extension().map_or(false, |e| e == "rlib")).cloned(); }
            // Where that is depends on the version of cargo.
            for d in l.iter().filter_map(|f| Some(format!("dependency={}", f.parent()?.display()))) { if !deps.contains(&d) { deps.push(d); } }
            // Libraries that are not Rust, for the linker: on Windows there is one.
            for d in j["linked_paths"].as_array().into_iter().flatten().filter_map(|d| d.as_str()) { if !deps.iter().any(|x| x == d) { deps.push(d.into()); } }
        }
        let Some(lib) = lib else { return Err(format!("rustlive itself does not compile:\n{}", text(&r.stderr))) };
        let id = format!("{:08x}", hash(&crate::stamp_text(crate::stamp(&lib).unwrap())) as u32);
        let d = (lib, deps, id);
        *done = Some(d.clone());
        Ok(d)
    }
}

/// The version of what is between cargo and rustc: with another one, all is built again.
const VERSION: &str = concat!(include_str!("ws.rs"), include_str!("wrap.rs"));
pub fn exe(name: &str) -> String { format!("{name}{}", std::env::consts::EXE_SUFFIX) }
/// An absolute path that also works in a `Cargo.toml` and for rustc: without `\\?\`.
pub fn real(p: &Path) -> std::io::Result<PathBuf> { let p = p.canonicalize()?; Ok(match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) { Some(s) if s.as_bytes().get(1) == Some(&b':') => s.into(), _ => p }) }
/// The same file at another place, as it is now.
pub fn put_new(from: &Path, to: &Path) -> Res<()> {
    if crate::stamp(to).is_some() && crate::stamp(to) == crate::stamp(from) { return Ok(()); }
    let _ = std::fs::remove_file(to);
    if std::fs::hard_link(from, to).is_ok() { return Ok(()); }
    io(std::fs::copy(from, to), to)?;
    if let (Some(s), Ok(f)) = (crate::stamp(from), std::fs::File::options().write(true).open(to)) { let _ = f.set_modified(s.0); }
    Ok(())
}
/// `to` is what `from` is, also when that changes.
#[cfg(unix)]
fn same_as(from: &Path, to: &Path) -> Res<()> { if to.symlink_metadata().is_err() { io(std::os::unix::fs::symlink(from, to), to)?; } Ok(()) }
/// Symbolic links are not for everybody on Windows. A folder can have a junction instead, and
/// a file a hard link. That one stays behind if an editor replaces the file, so look again.
#[cfg(windows)]
fn same_as(from: &Path, to: &Path) -> Res<()> {
    if from.is_file() { return put_new(from, to); }
    if to.symlink_metadata().is_ok() { return Ok(()); }
    // To `cmd`, what comes after a `/` is a switch.
    let plain = |p: &Path| p.to_string_lossy().replace('/', "\\");
    let r = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(plain(to)).arg(plain(from)).output().map_err(|e| e.to_string())?;
    if r.status.success() { Ok(()) } else { Err(format!("{}: {}", to.display(), text(&r.stderr))) }
}
/// Takes a link away, not what it leads to.
fn unlink(p: &Path) { if std::fs::remove_file(p).is_err() { let _ = std::fs::remove_dir(p); } }
/// rustc writes `src\a\b.rs` on Windows. Here all paths of the crate start with `src/`.
fn plain_paths(t: &str, at: &str) -> String {
    let at = if cfg!(windows) { at.replace('/', "\\") } else { at.to_string() };
    if at == "src/" { return t.into(); }
    let mut out = String::with_capacity(t.len()); let mut rest = t;
    while let Some(i) = rest.find(&at) {
        out.push_str(&rest[..i]); out.push_str("src/"); rest = &rest[i + at.len()..];
        if cfg!(windows) { let n = rest.find(".rs").unwrap_or(0); out.push_str(&rest[..n].replace('\\', "/")); rest = &rest[n..]; }
    }
    out + rest
}
pub fn rustc_version() -> String { Command::new("rustc").arg("-V").output().map(|o| text(&o.stdout).trim().to_string()).unwrap_or_default() }
/// Generated code sits in the crate and uses `std`, so `#![no_std]` says something else in the copy.
/// It is just as long, so everything stays where it was.
fn with_std(mut s: Vec<u8>, p: &Path) -> Vec<u8> {
    if p.extension().map_or(true, |x| x != "rs") { return s; }
    let (what, find) = (b"no_std", |s: &[u8], from: usize| s[from..].windows(6).position(|w| w == b"no_std").map(|i| i + from));
    let mut from = 0;
    while let Some(i) = find(&s, from) {
        let own = s[..i].windows(3).rposition(|w| w == b"#![").map_or(false, |b| !s[b..i].contains(&b']') && !s[..b].iter().rev().take_while(|c| **c != b'\n').any(|c| *c == b'/'));
        if own && !s.get(i + 6).map_or(false, |c| c.is_ascii_alphanumeric() || *c == b'_') { s[i..i + 6].copy_from_slice(b"warn()"); }
        from = i + what.len();
    }
    s
}
/// Makes `to` the same as `from`, and leaves alone what is the same already: cargo
/// goes by the time of a file. Only files that `which` wants.
pub fn follow(from: &Path, to: &Path, which: impl Fn(&Path) -> bool + Copy) -> Res<()> { follow_as(from, to, which, &|_, s| s) }
/// The same, but `how` has something to change in the text.
pub fn follow_as(from: &Path, to: &Path, which: impl Fn(&Path) -> bool + Copy, how: &dyn Fn(&Path, Vec<u8>) -> Vec<u8>) -> Res<()> {
    io(std::fs::create_dir_all(to), to)?;
    for e in io(std::fs::read_dir(from), from)?.flatten() {
        let (p, q) = (e.path(), to.join(e.file_name()));
        if p.is_dir() { follow_as(&p, &q, which, how)?; } else if which(&p) { let new = how(&p, with_std(io(std::fs::read(&p), &p)?, &p)); if std::fs::read(&q).ok().as_ref() != Some(&new) { io(std::fs::write(&q, new), &q)?; } }
    }
    for e in io(std::fs::read_dir(to), to)?.flatten() { if e.file_name() != "__live" && !from.join(e.file_name()).exists() { let p = e.path(); let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; } }
    Ok(())
}
/// Small files are copied, because cargo writes into some of them. One that cannot be
/// linked is left out: cargo then builds that library again.
fn link(from: &Path, to: &Path) {
    let Ok(m) = std::fs::symlink_metadata(from) else { return };
    if m.is_dir() { let _ = std::fs::create_dir_all(to); for e in std::fs::read_dir(from).into_iter().flatten().flatten() { link(&e.path(), &to.join(e.file_name())); } return; }
    if to.symlink_metadata().is_ok() { return; }
    if let Some(p) = to.parent() { let _ = std::fs::create_dir_all(p); }
    if m.len() > 1 << 16 || m.is_symlink() { let _ = std::fs::hard_link(from, to); return; }
    // With its time: cargo compares them.
    if std::fs::copy(from, to).is_ok() { if let (Ok(t), Ok(f)) = (m.modified(), std::fs::File::options().write(true).open(to)) { let _ = f.set_modified(t); } }
}
