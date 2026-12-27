# rustlive

An experiment: edit a Rust function and see the result in milliseconds, without
waiting for a build.

Your app is compiled once. When you save a file, rustlive compares each function
with the compiled one, and from then on interprets only the functions you
changed. Everything else, including every crate you depend on, stays compiled.

    cargo build --release
    ./target/release/rustlive hybrid path/to/your/crate run

Then edit any source file. In a workspace, name the crate with the program:
every crate of the workspace that it uses can be edited as well. If an edit needs something that was never
compiled before, rustlive compiles only that and loads it into the running app,
in about a second (on x86-64 Linux; elsewhere it builds the app again). Changed types and signatures need a new build of the app. The
old version keeps running until the new one is ready.

**This is a development toy. Never use it in production.** It holds raw pointers
into compiled code and trusts that your code would pass the borrow checker.

## How it works

1. It runs `cargo check` on a copy of the workspace and asks rustc to dump the type
   of every expression and call. This uses an unstable compiler option, switched
   on for your own crates only; the toolchain can be stable.
2. For each distinct call into another crate it generates one small typed
   wrapper. It also generates conversions for your own types, and a check at the
   entry of each function: "edited since the build?"
3. rustc compiles the result, and the wrappers it rejects are dropped.

What rustc said about each call is kept. Code that an edit did not change uses that
answer, for its exact place in the source. New code runs at once if its types follow
from there. If they do not, or if it needs something the interpreter does not have, the
old version runs until the edit is compiled, about a second later (on x86-64 Linux).

So before an edit runs, each call in it is matched with what rustc decided: this
function, for these types. What matches nothing is compiled. If the interpreter still
gets stuck on the way, the function starts over from the beginning, compiled, as long as
nobody can have noticed the first try: while it runs, rustlive writes down whether it
changed something outside, printed or sent anything. If it did, that one call panics.

When you save, most edits run interpreted right away. In the background, rustc
checks it, shows its errors, and compiles the edited functions in their new version,
with the types and helpers you added next to them. They take over as soon as they are
ready. A call that the app never made gets its wrapper.

This becomes a small library. What the app already has is replaced by its address
in the app, so there is one copy of every counter and setting. If that cannot be
guaranteed, rustlive builds the app again instead.

The libraries your project depends on are the ones plain cargo builds: what is in
`target/debug` already gets a hard link, which takes neither time nor disk space.
The part of rustlive that runs inside of the app is built once per machine and
version of Rust, which takes about 40 s, and is not added to your dependencies.

Interpreted code works on your values where they are in memory, not on copies. It
can look into a type that cannot be cloned or rebuilt, and change it through
`&mut self`. What it changed is written back before compiled code looks again.
Locks and other values end when they would in Rust: what you overwrite or remove from a
list is dropped at that moment, and what a reference points to is not.

A generic function is compiled for some types, and only rustc knows for which. So next
to it there is a second function with the same type parameters. It makes the wrappers
for the `T` at hand, while the first one is interpreted.

Every crate of a workspace is interpreted by itself, with its own names: a `Config`
here is not the `Config` there. The same goes for modules: names are looked up like
Rust does it, through `use`, `super` and globs. Each knows the types of the crates it uses, so it can
read their fields and match their variants.

An interpreter does what `#[derive(..)]` would do. For a type that compares, orders,
prints or clones in its own way, it asks that type, also when the type is a part of
something else. Where it cannot ask, it refuses.

Nothing is specific to a framework, with one exception: sqlx's `query!` macros
build types that have no name, so `adapters/sqlx_postgres.rs` does their job at
run time. It is copied into apps that use them with Postgres.

Your sources are never modified. The generated copy is in `target/rustlive/app`.

## Measured

2 cores, Rust 1.97, debug builds, medians.

### actix-web + sqlx + Postgres

zero2prod (github.com/LukeMathWalker/zero-to-production, commit 970987c), 2,100
lines, with no code written for it:

| | rustlive | cargo |
|---|---|---|
| Edit a handler, get the new HTTP response | 4.2 ms | 3.2 s (build + restart) |
| Edit an SQL query, get the new HTTP response | 4.8 ms | not measured |
| Edit that needs a call never compiled before | 0.8 s, no restart | not measured |
| Edit with `json!`, `select!` or a thread | 0.8 to 1.1 s, no restart | not measured |
| The same, if you look 1.5 s after saving | 2 ms (the first time after a start: up to 1 s more) | |
| Changed signature | 8 to 9 s, the old version answers meanwhile | not measured |
| First run, in a project that plain cargo built before | 22 s, 0.6 GB more | |
| First run, from an empty folder | 1.8 min, 1.7 GB | 1.7 to 2 min, 1.5 GB |
| Its 25 API tests, nothing edited | 25 pass | 25 pass |
| Its 25 API tests, everything possible interpreted | 25 pass | |
| 36 HTTP requests compared with plain cargo | 36 identical | |
| The same with every editable function compiled alone | 36 identical | |

81 of its 83 functions can be edited live.

### axum

A small app in the usual style, with everything in `main.rs`: `Json(user): Json<User>`
as a parameter, `State`, a lock from tokio, `-> impl IntoResponse`, an error type. 15 of
its 16 functions can be edited live, all but `main`. Interpreted, it gives the same
answers to 21 requests.

| Edit | |
|---|---|
| Handlers, the `Json` ones too, a default method of a trait, an `impl Iterator` | 6 to 33 ms |
| Something never compiled before (another status, `json!`, a new helper) | 0.6 to 1.4 s, no restart |
| Another type behind `impl IntoResponse` | 5 to 9 s, a rebuild |

### mdBook, a workspace

mdBook (github.com/rust-lang/mdBook, commit fa459cc) has 8 crates that the program
uses. 270 of their 326 functions can be edited live, in all 8.

| | rustlive | cargo |
|---|---|---|
| Edit a function in any of the crates | 1 to 6 ms | 2.1 s (build, without the restart) |
| Edit that needs new compiled code | 1 to 2.5 s, no restart | |
| Changed signature, 3 files | 5 to 7 s, the old version runs meanwhile | not measured |
| New field in a type of the core crate | 11 to 13 s, the old version runs meanwhile | 6.5 s |
| First run, in a project that plain cargo built before | 44 s, 1.1 GB more | |
| The guide, built with nothing edited | 78 files, all identical | 78 files |

So a changed type in a crate that all others use takes about twice as long as with cargo.

Building the guide with each of the 270 interpreted alone:

| Functions | |
|---|---|
| 105 | reached, and all 78 files are identical |
| 88 | not reached by this |
| 60 | refused before running, so they would be compiled |
| 17 | stop while running, with an error that says why |

### ripgrep

ripgrep (github.com/BurntSushi/ripgrep, commit 496a9db) has 10 crates, many generic
functions, and a program without a library in `crates/core/main.rs`. 2,130 of its 2,335
functions can be edited live. The first run takes 89 s after a plain build of 17 s, and
1.1 GB more. Nothing edited, its 504 tests pass.

Each of the 2,130 interpreted alone, on 13 command lines, compared with the real `rg`:

| Functions | |
|---|---|
| 1,204 | reached, and output and exit code are the same |
| 671 | not reached |
| 214 | refused before running, so they would be compiled |
| 41 | stop while running, with an error that says why |

### just

`just` 1.42.4 has 20,000 lines, full of lifetimes and closures. 511 of its 542
functions can be edited live.

| | rustlive | cargo |
|---|---|---|
| Start it, nothing edited | 8 ms | 5 ms |
| Start it with an edited function | 99 ms | |
| Its 506 unit tests, nothing edited | 506 pass | 506 pass |
| Its 924 integration tests, nothing edited | 922 pass | 922 pass |

The two integration tests that fail do so with plain cargo as well, on the
machine this was measured on.

With everything interpreted at once except 11 functions, the results are the
same: 506 and 922 pass. Those 11 use something that is not supported, and say so.

If they are too much for the interpreter, most can be compiled alone: 383 of 447 when
that was last counted. That they compile was checked, not that they behave the same.

Interpreting each of the 511 alone, and running the 506 unit tests each time:

| Functions | |
|---|---|
| 294 | reached by these tests, and all 506 pass |
| 176 | not reached by these tests |
| 41 | refused before running, so they would be compiled |

## Limits

- The interpreter checks neither types nor borrows. rustc's errors show a moment
  after you save, and by then the edit is already running.
- These need a new build of the app: changed signatures, changed types that
  compiled code knows, another type behind `impl Trait`, `main`, and functions that
  return a specific iterator of the standard library, like `slice::Iter`.
- A generic function has to do without knowing its type: it cannot be edited live if
  it names its type parameter (`T::default()`), takes a closure, an iterator, a future
  or a `Hasher`, or makes a value of that type with `parse`, `into`, `collect` and the
  like. It is not compiled alone either.
- The interpreter does not support closures handed to other threads, creating an
  `Rc` or `RefCell`, user macros, `format_args!`, `select!`, `join!`, calculations with
  128 bits, raw pointers, a closure as an `fn(..)`, a `dyn Trait` made of a `T`, a
  `&mut` to a part of a list that is kept in a variable, `query!` columns with a type
  override. Functions that use them are compiled alone, or with the app if that fails.
  It fails if they use something new from another module.
- What the check misses shows when the code runs. Mostly the function starts over as
  compiled code. If it had already changed something, that one call panics, and the next
  one gets the compiled version. A wrong result without a word is possible too. How often
  all of this happens is measured above.
- On macOS and Windows, nothing can be compiled for the running app. An edit that
  rustlive is not sure about is tried there, so one call may fail before the new build.
- A long text is copied whenever an interpreted function reads it, so a parser gets slow
  if one of its small functions is interpreted (issue #10).
- A generic function that gets stuck runs as it was before the edit, until the app is
  built again.
- Loading code into the running app works on x86-64 Linux only, and with
  `hybrid ... run`. Without that, the app is built again.
- A program needs its `main.rs` or `lib.rs` in a folder of its own. Without a library,
  a `main` that a macro makes (`#[launch]`) keeps single functions from being compiled.
- New source files are only seen by the next build.
- The app has only the debug information that backtraces need. For a debugger, use
  plain cargo.
- It uses features of rustc that are not stable (`specialization`, `-Zshare-generics`),
  by way of `RUSTC_BOOTSTRAP`, so a new version of Rust can break it. Your own crates
  are compiled that way too: a `#![feature]` that stable Rust refuses is not noticed here.
- `cargo clean` removes rustlive's folder as well, because it is in `target`.
- Where Rust would pick a method or a value by its type and rustlive cannot tell
  which one is meant, it refuses.
- In new code, a number gets its type when it meets a typed value, so overflow on
  one that never does is checked as 64-bit, not `i32`.
- `#[tracing::instrument]` works, and so do the macros of `log` and `tracing`, but not
  events with fields (`info!(user = 1, "..")`).
- Some memory is never freed, for instance when compiled code wants a
  `&'static str`.
- Interpreted code runs 3 to 70 times slower than a debug build.
- A crate of a workspace is not live if it is a macro, if a macro or build script uses
  it, or if it has neither `src/lib.rs` nor `src/main.rs`. Changing it, or a
  `Cargo.toml`, builds the app again.
- When a type changes, no edit is taken in until the new version of the app is ready.
- Maps whose keys are equal in their own way are refused. So is a `BTreeMap` whose keys
  have their own order, and making a value of a type with a `Drop`.
- Traits that a macro of your own implements are not seen. Compiled code is asked instead,
  or it refuses. An unseen `Drop` can give wrong results.
- Swapping two `&mut` (`mem::swap(&mut self.a, &mut self.b)` where both are references) is
  refused: it would swap what they point to.
- Two functions with the same name in different crates are told apart by what `use`
  says. After `use some::prelude::*` that can fail, and then it refuses if there are
  several.
- Developed on Linux. On macOS (Apple silicon) and Windows, `check.sh` passes as well,
  but code cannot be loaded into the running app there: whatever needs new compiled code
  builds the app again.
- It depends on how cargo and rustc work inside, so a new version can break it. All
  checks pass with Rust 1.97 and 1.101.

## The interpreter on its own

    ./target/release/rustlive run demo/misc.rs
    ./target/release/rustlive watch-test demo/calc/src     # edit demo/calc/src/main.rs
    ./check.sh                                             # everything below, and more
    ./demo/live/run.sh                                     # edit a program while it runs
    ./demo/many/run.sh                                     # the same with a workspace
    ./demo/solo/run.sh                                     # and with a program without a library

## Debugging

- `LIVE_LOG=1 rustlive hybrid <crate>` prints what rustc rejected and why.
- `LIVE=all` interprets everything that can be, edited or not.
- `LIVE=only:some::module::function` does it for one function. Good for tests. In a
  workspace, with the crate in front.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
