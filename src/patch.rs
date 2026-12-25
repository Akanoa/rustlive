//! Adds compiled code to an app that is running. A call that the app never made
//! has no compiled code yet. We compile it alone, as a small library in which
//! everything the app already has is replaced by its address in the app. What the
//! app does not have comes from the libraries it was built from.
//!
//! Only x86-64 Linux so far. Elsewhere, and whenever something here is not
//! certain to be right, the answer is an error and the app is rebuilt instead.
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;

type Res<X> = Result<X, String>;
pub const HERE: bool = cfg!(all(target_os = "linux", target_arch = "x86_64"));

fn io<X>(r: std::io::Result<X>, what: &Path) -> Res<X> { r.map_err(|e| format!("{}: {e}", what.display())) }
fn num(b: &[u8], at: usize, n: usize) -> u64 { b.get(at..at + n).map_or(0, |b| b.iter().rev().fold(0, |x, b| x << 8 | *b as u64)) }
/// Part of a file.
struct Part { f: std::fs::File, at: u64, path: PathBuf }
impl Part {
    fn open(p: &Path, at: u64) -> Res<Part> { Ok(Part { f: io(std::fs::File::open(p), p)?, at, path: p.into() }) }
    fn read(&mut self, at: u64, n: u64) -> Res<Vec<u8>> { let mut b = vec![0; n as usize]; io(self.f.seek(SeekFrom::Start(self.at + at)), &self.path)?; io(self.f.read_exact(&mut b), &self.path)?; Ok(b) }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { /** Used here, defined elsewhere. */ Missing, Code, Data, /** Data that can change. */ State, Thread }
#[derive(Clone, Copy)]
struct Sym { name: usize, at: u64, kind: Kind, /** The section it is in. */ sec: usize, /** Not known outside its file. */ local: bool }
/// The symbols of an executable or an object file, and what refers to them.
struct Elf { names: Vec<u8>, syms: Vec<Sym>, /** Where the file lists them. */ at: u64, titles: Vec<u8>, /** Where the list of sections is. */ heads: u64, secs: Vec<u8>, /** Where the thread data of an executable starts, from the thread's own address. */ thread: u64 }
fn upto(b: &[u8]) -> &[u8] { &b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())] }
impl Elf {
    fn read(p: &mut Part) -> Res<Elf> {
        let bad = format!("{}: no symbols", p.path.display());
        let h = p.read(0, 64)?;
        if h[..6] != *b"\x7fELF\x02\x01" { return Err(bad); }
        let at = num(&h, 0x28, 8);
        let mut n = num(&h, 0x3c, 2);
        if n == 0 { n = num(&p.read(at, 64)?, 0x20, 8); }
        let secs = p.read(at, n * 64)?;
        let l = p.read(num(&h, 0x20, 8), num(&h, 0x38, 2) * 56)?;
        // The way every linker for x86-64 computes it.
        let thread = l.chunks_exact(56).find(|l| num(l, 0, 4) == 7).map_or(0, |l| { let (at, size, align) = (num(l, 16, 8), num(l, 40, 8), num(l, 48, 8).max(1)); 0u64.wrapping_sub(size).wrapping_sub(0u64.wrapping_sub(at).wrapping_sub(size) & (align - 1)) });
        let mut e = Elf { names: vec![], syms: vec![], at: 0, titles: vec![], heads: at, secs, thread };
        let i = num(&h, 0x3e, 2) as usize;
        e.titles = e.section(p, if i == 0xffff { e.sec(0, 0x28, 4) as usize } else { i })?;
        let tab = (0..e.count()).find(|i| e.sec(*i, 4, 4) == 2).ok_or(bad)?;
        // Section numbers that do not fit in 16 bits are in a table of their own.
        let wide = match (0..e.count()).find(|i| e.sec(*i, 4, 4) == 18) { Some(i) => e.section(p, i)?, None => vec![] };
        e.at = e.sec(tab, 0x18, 8);
        e.names = e.section(p, e.sec(tab, 0x28, 4) as usize)?;
        let t = e.section(p, tab)?;
        e.syms = t.chunks_exact(24).enumerate().map(|(i, s)| {
            let mut x = num(s, 6, 2) as usize;
            if x == 0xffff { x = num(&wide, i * 4, 4) as usize; }
            let flags = if x < e.count() && !e.fixed(x) { e.sec(x, 8, 8) } else { 0 };
            let kind = if x == 0 { Kind::Missing } else if s[4] & 15 == 6 { Kind::Thread } else if flags & 4 != 0 { Kind::Code } else if flags & 1 != 0 { Kind::State } else { Kind::Data };
            // Sections and files have no name that anyone could ask for.
            Sym { name: if matches!(s[4] & 15, 3 | 4) { 0 } else { num(s, 0, 4) as usize }, at: num(s, 8, 8), kind, sec: x, local: s[4] >> 4 == 0 }
        }).collect();
        Ok(e)
    }
    fn count(&self) -> usize { self.secs.len() / 64 }
    fn sec(&self, i: usize, at: usize, n: usize) -> u64 { num(&self.secs, i * 64 + at, n) }
    fn section(&self, p: &mut Part, i: usize) -> Res<Vec<u8>> { if self.sec(i, 4, 4) == 8 { return Ok(vec![]); } p.read(self.sec(i, 0x18, 8), self.sec(i, 0x20, 8)) }
    fn title(&self, i: usize) -> &[u8] { upto(&self.titles[self.sec(i, 0, 4) as usize..]) }
    /// Written once, when the file is loaded, and never again.
    fn fixed(&self, i: usize) -> bool { self.title(i).starts_with(b".data.rel.ro") }
    fn name(&self, s: &Sym) -> &[u8] { upto(&self.names[s.name..]) }
    fn iter(&self) -> impl Iterator<Item = (&[u8], &Sym)> { self.syms.iter().filter(|s| s.name != 0).map(|s| (self.name(s), s)) }
}
/// An object file that becomes part of the patch.
struct Obj { path: PathBuf, elf: Elf, /** By section: the symbols it refers to, and whether they have to be close by. */ uses: HashMap<usize, Vec<(usize, bool)>> }
/// Every object that handles panics has this, and shares it with the others.
const PANIC: &[u8] = b"DW.ref.";
impl Obj {
    fn read(path: PathBuf) -> Res<Obj> {
        let mut p = Part::open(&path, 0)?;
        let elf = Elf::read(&mut p)?;
        let mut uses: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
        for i in 0..elf.count() { if elf.sec(i, 4, 4) == 4 { let l = elf.section(&mut p, i)?; uses.entry(elf.sec(i, 0x2c, 4) as usize).or_default().extend(l.chunks_exact(24).map(|r| (num(r, 12, 4) as usize, num(r, 8, 4) == 2))); } }
        Ok(Obj { path, elf, uses })
    }
}
fn hash(b: &[u8]) -> u64 { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); b.hash(&mut h); h.finish() }
/// What the members of this library define: names, and where the member is.
fn members(lib: &Path, k: u32, out: &mut Vec<(u64, u32, u64)>) -> Res<()> {
    let mut p = Part::open(lib, 0)?;
    let h = p.read(0, 68)?;
    let wide = match &h[8..24] { b"/               " => 4, b"/SYM64/         " => 8, _ => return Ok(()) };
    let size: u64 = std::str::from_utf8(&h[56..66]).ok().and_then(|s| s.trim().parse().ok()).ok_or("bad archive")?;
    let t = p.read(68, size)?;
    let big = |at: usize| t[at..at + wide].iter().fold(0u64, |x, b| x << 8 | *b as u64);
    let n = big(0) as usize;
    for (i, name) in t[wide * (n + 1)..].split(|c| *c == 0).take(n).enumerate() { out.push((hash(name), k, big(wide * (i + 1)))); }
    Ok(())
}
type Index = std::sync::Arc<(Vec<(u64, u32, u64)>, Vec<PathBuf>)>;
/// The same for all libraries that this app was built from, sorted, and those libraries.
/// Made once: files that turn up later are not for this app.
pub fn index(exe: &Path, libs: &[PathBuf]) -> Index {
    static LAST: std::sync::Mutex<Option<(Option<crate::Stamp>, Index)>> = std::sync::Mutex::new(None);
    let (mut last, this) = (LAST.lock().unwrap_or_else(|e| e.into_inner()), crate::stamp(exe));
    if let Some((s, l)) = &*last { if *s == this { return l.clone(); } }
    let mut l = vec![];
    for (k, f) in libs.iter().enumerate() { let _ = members(f, k as u32, &mut l); }
    l.sort_unstable();
    let l = Index::new((l, libs.to_vec()));
    *last = Some((this, l.clone()));
    l
}
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// Code asks this for the address of thread data. Thread data of the app gets a
/// stand-in in the patch, and this function gives the real address instead.
const THREAD: &str = "__own_get_addr";
fn own(o: &Path) -> Res<()> {
    let (old, mut b) = (b"__tls_get_addr\0", io(std::fs::read(o), o)?);
    let l: Vec<usize> = b.windows(old.len()).enumerate().filter(|w| w.1 == old).map(|w| w.0).collect();
    if l.is_empty() { return Ok(()); }
    for i in l { b[i..i + THREAD.len()].copy_from_slice(THREAD.as_bytes()); }
    io(std::fs::write(o, b), o)
}
/// Every library has these for itself.
const OURS: [&[u8]; 5] = [b"_DYNAMIC", b"_GLOBAL_OFFSET_TABLE_", b"_TLS_MODULE_BASE_", b"rustlive_patch", THREAD.as_bytes()];
/// Turns `obj` into a library for the app that runs `exe`, which has the symbol
/// `__rustlive_anchor` at address `anchor`. What the app has is used, always: two
/// copies of a counter or a setting would be a bug that nobody finds. The same goes
/// for `before`: earlier patches, and where their `rustlive_patch` is.
pub fn link(obj: &Path, exe: &Path, libs: &[PathBuf], anchor: u64, before: &[(PathBuf, u64)], out: &Path) -> Res<()> {
    let elf = Elf::read(&mut Part::open(exe, 0)?)?;
    let mut app: HashMap<&[u8], (Sym, u64)> = HashMap::with_capacity(elf.syms.len());
    let base = anchor.wrapping_sub(elf.iter().find(|s| s.0 == b"__rustlive_anchor" && s.1.kind != Kind::Missing).ok_or("the app has no symbol table")?.1.at);
    for (n, s) in elf.iter() {
        // Imported by the app, say from libc: the loader finds these for us too.
        let n = if s.kind == Kind::Missing { n.split(|c| *c == b'@').next().unwrap() } else { n };
        let e = app.entry(n).or_insert((*s, base)); if e.0.kind == Kind::Missing { *e = (*s, base); }
    }
    let older = before.iter().map(|(f, at)| Ok((Elf::read(&mut Part::open(f, 0)?)?, *at))).collect::<Res<Vec<_>>>()?;
    for (e, at) in &older {
        let base = at.wrapping_sub(e.iter().find(|s| s.0 == b"rustlive_patch").ok_or("an earlier patch has no symbol table")?.1.at);
        // Not its stand-ins for what the app has: those are in the app already.
        for (n, s) in e.iter() { if s.kind != Kind::Missing && !OURS.contains(&n) && !n.starts_with(b".L") { app.entry(n).and_modify(|e| if e.0.kind == Kind::Missing { *e = (*s, base) }).or_insert((*s, base)); } }
    }
    let has = |n: &[u8]| app.get(n).map(|s| s.0).filter(|s| s.kind != Kind::Missing);
    let (mut stubs, mut keep): (Vec<Vec<u8>>, std::collections::BTreeSet<Vec<u8>>) = Default::default();
    own(obj)?;
    let mut objs = vec![Obj::read(obj.into())?];
    let first = objs[0].elf.iter().find(|s| s.0 == b"rustlive_patch").ok_or("no code")?.1.sec;
    let (mut todo, mut seen) = (vec![(0, first)], HashSet::new());
    let (mut want, mut asked, mut stand, mut copies): (HashSet<Vec<u8>>, HashSet<Vec<u8>>, HashSet<Vec<u8>>, HashSet<Vec<u8>>) = Default::default();
    // Members by where they are, and what the objects so far define for others.
    let (mut taken, mut defs): (HashMap<(PathBuf, u64), usize>, HashMap<Vec<u8>, (usize, usize)>) = Default::default();
    // How panics pass through a function is said in a place that nothing refers to.
    let panics = |k: usize, o: &Obj, todo: &mut Vec<(usize, usize)>| for i in 0..o.elf.count() { if o.elf.title(i) == b".eh_frame" { for s in o.uses.get(&i).into_iter().flatten() { let s = &o.elf.syms[s.0]; if !matches!(s.kind, Kind::Code | Kind::Missing) { todo.push((k, s.sec)); } } } };
    panics(0, &objs[0], &mut todo);
    loop {
        while let Some((k, sec)) = todo.pop() {
            if !seen.insert((k, sec)) { continue; }
            // Data that can change, which only its own file can reach: the next patch may
            // need any of the functions that do.
            let (e, o) = (&objs[k].elf, &objs[k]);
            if k > 0 && e.sec(sec, 8, 8) & 1 != 0 && !e.fixed(sec) && !e.title(sec).starts_with(b".data.DW.ref") {
                for (c, _) in o.uses.iter().filter(|(c, l)| e.sec(**c, 8, 8) & 4 != 0 && l.iter().any(|s| e.syms[s.0].sec == sec && e.syms[s.0].kind != Kind::Missing)) {
                    for s in e.syms.iter().filter(|s| s.sec == *c && s.name != 0 && !s.local) { keep.insert(e.name(s).to_vec()); }
                    todo.push((k, *c));
                }
            }
            for (s, near) in objs[k].uses.get(&sec).into_iter().flatten() {
                let s = &objs[k].elf.syms[*s];
                if s.kind != Kind::Missing { todo.push((k, s.sec)); continue; }
                let n = objs[k].elf.name(s);
                if n.is_empty() || n == THREAD.as_bytes() { continue; }
                if let Some(d) = defs.get(n) { todo.push(*d); continue; }
                // The app is too far away for this. A constant can just as well be a copy.
                if *near && app.get(n).map_or(false, |s| s.0.kind == Kind::Data) && copies.insert(n.to_vec()) { want.insert(n.to_vec()); }
                if !asked.insert(n.to_vec()) { continue; }
                match app.get(n) { None => { want.insert(n.to_vec()); } Some(s) => if s.0.kind != Kind::Missing { stubs.push(n.to_vec()); } }
            }
        }
        if want.is_empty() { break; }
        let index = index(exe, libs); let (index, libs) = (&index.0, &index.1);
        let mut found = vec![];
        for n in &want { let h = hash(n); let i = index.partition_point(|x| x.0 < h); if let Some((x, k, at)) = index.get(i) { if *x == h { found.push((n.clone(), libs[*k as usize].clone(), *at)); } } }
        // What is not found may be in libc. If not, loading the patch fails.
        want.clear();
        for (n, lib, at) in found {
            // The member of a name before this one may have it too.
            if let Some(d) = defs.get(&n) { todo.push(*d); continue; }
            let k = match taken.get(&(lib.clone(), at)) { Some(k) => *k, None => {
                let mut p = Part::open(&lib, at)?;
                let size: u64 = std::str::from_utf8(&p.read(0, 60)?[48..58]).ok().and_then(|s| s.trim().parse().ok()).ok_or("bad archive")?;
                let mut b = p.read(60, size)?;
                let k = objs.len();
                let o = out.with_extension(format!("{k}.o"));
                io(std::fs::write(&o, &b), &o)?;
                // A definition of something the app has becomes a mention of the app's.
                { let e = Elf::read(&mut Part::open(&o, 0)?)?; for (i, s) in e.syms.iter().enumerate() { if s.name != 0 && !s.local && !matches!(s.kind, Kind::Missing | Kind::Data) && !e.name(s).starts_with(PANIC) && has(e.name(s)).is_some() { let i = e.at as usize + i * 24; b[i + 5..i + 16].fill(0); } }
                    // Code that runs at the start of a program: if the app has it, it did.
                    for x in 0..e.count() { if e.title(x).starts_with(b".init_array") && e.iter().any(|(n, s)| s.sec == x && has(n).is_some()) { for y in (0..e.count()).filter(|y| *y == x || e.sec(*y, 4, 4) == 4 && e.sec(*y, 0x2c, 4) as usize == x) { let i = e.heads as usize + y * 64; b[i + 4..i + 8].fill(0); } } }
                }
                io(std::fs::write(&o, b), &o)?;
                own(&o)?;
                let o = Obj::read(o)?;
                for (n, s) in o.elf.iter() { if !s.local && s.kind != Kind::Missing { defs.entry(n.to_vec()).or_insert((k, s.sec)); if asked.contains(n) { todo.push((k, s.sec)); } } }
                panics(k, &o, &mut todo);
                objs.push(o); taken.insert((lib, at), k); k
            } };
            if let Some(d) = defs.get(&n).filter(|d| d.0 == k) { todo.push(*d); }
        }
    }
    use std::fmt::Write;
    let (mut code, mut data, mut local, mut real) = (String::from(".text\n"), String::new(), String::new(), String::new());
    for n in stubs {
        // A copy of something that never changes, from a member that came later.
        if defs.contains_key(&n) { continue; }
        let (s, base) = app[&n[..]];
        let (n, at) = (text(&n), base.wrapping_add(s.at));
        match s.kind {
            Kind::Missing => {}
            Kind::Code => { let _ = writeln!(code, ".globl \"{n}\"\n.hidden \"{n}\"\n.type \"{n}\",@function\n\"{n}\": movabsq ${at:#x}, %r11\njmpq *%r11"); }
            Kind::Data | Kind::State => { let _ = writeln!(data, ".globl \"{n}\"\n.hidden \"{n}\"\n.set \"{n}\", {at:#x}"); }
            // Only that of the app itself is in a place that we can tell.
            Kind::Thread if !elf.iter().any(|x| x.0 == n.as_bytes()) => return Err(format!("`{n}` belongs to a thread, and came with an earlier patch")),
            Kind::Thread => { stand.insert(n.clone().into_bytes()); let _ = writeln!(local, ".globl \"{n}\"\n.hidden \"{n}\"\n.type \"{n}\",@object\n.size \"{n}\",8\n\"{n}\": .zero 8"); let _ = writeln!(real, ".quad {:#x}", elf.thread.wrapping_add(s.at)); }
        }
    }
    let size = real.lines().count() * 8;
    code += &format!(".globl {THREAD}\n.hidden {THREAD}\n.type {THREAD},@function\n{THREAD}: movq 8(%rdi), %rax\nsubq .Lfirst(%rip), %rax\ncmpq ${size}, %rax\njae 1f\nleaq .Lreal(%rip), %rcx\nmovq (%rcx,%rax), %rax\naddq %fs:0, %rax\nret\n1: jmpq *__tls_get_addr@GOTPCREL(%rip)\n");
    data += &format!(".section .tbss,\"awT\",@nobits\n.balign 8\n.Lstand:\n{local}.zero 8\n.section .rodata\n.balign 8\n.Lfirst: .quad .Lstand@dtpoff\n.Lreal:\n{real}");
    let (s, o, v) = (out.with_extension("s"), out.with_extension("stub.o"), out.with_extension("map"));
    io(std::fs::write(&s, code + &data + ".section .note.GNU-stack,\"\",@progbits\n"), &s)?;
    // Only what the new calls can reach, not the rest of the files it came from.
    io(std::fs::write(&v, "{ global: rustlive_patch; local: *; };\n"), &v)?;
    let run = |c: &mut Command| -> Res<()> { let r = c.output().map_err(|e| format!("{:?}: {e}", c.get_program()))?; if r.status.success() { Ok(()) } else { Err(format!("linking: {}", String::from_utf8_lossy(&r.stderr).lines().take(5).collect::<Vec<_>>().join("\n"))) } };
    run(Command::new("cc").arg("-c").arg(&s).arg("-o").arg(&o))?;
    // The linker that comes with Rust, where there is one.
    let own = Command::new("rustc").args(["--print", "target-libdir"]).output().map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()).with_file_name("bin").join("gcc-ld")).ok().filter(|p| p.exists());
    run(Command::new("cc").args(own.iter().flat_map(|p| [format!("-B{}", p.display()), "-fuse-ld=lld".into()])).args(["-shared", "-nostdlib", "-Wl,--gc-sections", "-Wl,--no-relax"]).arg(format!("-Wl,--version-script={}", v.display())).args(keep.iter().map(|n| format!("-Wl,-u,{}", text(n)))).args(objs.iter().map(|o| &o.path)).arg(&o).arg("-o").arg(out))?;
    let e = Elf::read(&mut Part::open(out, 0)?)?;
    if (0..e.count()).any(|i| e.sec(i, 0x20, 8) > 0 && (e.title(i).starts_with(b".init_array") || e.title(i).starts_with(b".ctors"))) { return Err("it has code that runs at the start of a program".into()); }
    if let Some((n, _)) = e.iter().find(|(n, s)| matches!(s.kind, Kind::State | Kind::Thread) && !stand.contains(*n) && !n.starts_with(PANIC) && !OURS.contains(n) && !n.starts_with(b".L") && has(n).is_some()) { return Err(format!("`{}` would exist twice", text(n))); }
    Ok(())
}
