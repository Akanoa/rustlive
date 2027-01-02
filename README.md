# rustlive

An experiment: edit a Rust function and see the result in milliseconds, without
waiting for a build.

![rustlive demo: edit a test, see the result in milliseconds](demo/gifs/demo.gif)

*[Full quality video (MP4)](demo/gifs/demo.mp4)*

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

    ./target/release/rustlive hybrid path/to/your/crate test

runs the tests, with the arguments of `cargo test`. After an edit, those that are already
built start right away and interpret what you changed, while rustc checks it. If that is not
enough, plain cargo runs them, if it has built tests of this project before, and rustlive
builds its own in the background for the next edit.

**This is a development toy. Never use it in production.** It holds raw pointers
into compiled code and trusts that your code would pass the borrow checker.

## How it works

1. It runs `cargo check` on a copy of the workspace and asks rustc to dump the type
   of every expression and call. This uses an unstable compiler option, switched
   on for your own crates only; the toolchain can be stable.
2. For each distinct call into another crate it generates one small typed
   wrapper. It also generates a table for each of your own types, with its size, its
   fields and how to make one, and a check at the entry of each function: "edited
   since the build?" All that is done with those tables, for types of any kind, is in
   the part of rustlive that is compiled once.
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

Tests look for edits before the first one starts, and say so if one needs a build. What a
thread has read of the source is there for the next one: each test runs in a thread of its
own, and reading a program takes longer than most tests.

The libraries your project depends on are the ones plain cargo builds: what is in
`target/debug` already gets a hard link, which takes neither time nor disk space.
The part of rustlive that runs inside of the app is built once per machine and
version of Rust, which takes about 40 s, and is not added to your dependencies.

Interpreted code works on your values where they are in memory, not on copies. It
can look into a type that cannot be cloned or rebuilt, and change it through
`&mut self`. What it changed is written back before compiled code looks again.
A text, list or map is not read before somebody asks for something in it, and then only
that is read. So a function with `self.src[self.at..].chars().next()` takes 2 µs, whether
`src` has a thousand letters or 300,000, and `self.items[i].n += 1`, `push`, `pop`,
`insert` and `map.get(..)` do not depend on the size either (`demo/size`).
Locks and other values end when they would in Rust: what you overwrite or remove from a
list is dropped at that moment, and what a reference points to is not.

A generic function is compiled for some types, and only rustc knows for which. So next
to it there is a second function with the same type parameters. It makes the wrappers
for the `T` at hand, while the first one is interpreted.

The macros of your project (`macro_rules!`) are written out in the copy that is compiled: where it
says `ok!(self.next())`, there is the code that this makes, on the same lines. So functions that use
them are edited like any other, and those that a macro makes as a whole are live too. An edit of the
macro changes everything that uses it, and needs a build only if one of those functions cannot be
interpreted, or if it is still a macro somewhere, in a test for example. Names that a macro brings
along do not meet yours: they get another name there. If rustc does not accept what comes out, the
macro stays one, and what uses it is compiled.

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

### Code it had never seen

Whether an edit can be trusted should not depend on the project. So `projects/run.py` takes real
projects, interprets every function that their tests reach, each one alone with everything else
compiled, and runs those tests.

The first look is the one that counts. These five were new, and nothing had been changed for them:

| First look at getopts, rust-ini, mailparse, yaml-rust2 and ron | |
|---|---|
| Functions reached | 628 |
| Right | 477 |
| Refused before running, so they would be compiled | 99 |
| Got stuck and started over as compiled code | 6 |
| Failed: 38 stopped halfway, 6 gave a wrong result | 44 |
| Too slow for the time limit | 2 |

What failed there is fixed. Two more were new when the macros of a project became live, and both are
full of them:

| First look at | serde_json | num-bigint |
|---|---|---|
| Functions reached | 500 | 1,300 |
| Right | 419 | 1,067 |
| Refused before running, so they would be compiled | 71 | 202 |
| Got stuck and started over as compiled code | 4 | 8 |
| Failed | 6 | 17 |
| Too slow for the time limit | 0 | 6 |

What failed there is fixed too. In num-bigint, 67 of 170 tests failed with everything interpreted at
once, and some of that was a wrong result without a word. Nothing of it was about big numbers: Rust makes
a copy where the interpreter went on with the same value, or the other way round. `let mut n = ZERO;`
changed the constant for everybody, and a change through the `&mut` in `pair.1` was lost.

With five more, bitflags, uuid, chrono, http and httparse, only the unit tests of the library ran, with
everything interpreted at once. What failed first is fixed, and of their 667 tests 664 pass now.
Two take too long: they go through millions of names or bytes. One asks if a text is still at the
same address, and it is not (issue #32). The latest two: in num-rational 51 of 52 passed, and now
all do. In indexmap 131 of 140 passed and eight stopped halfway. Those work now. Their
reasons were not about indexmap: in evalexpr, 52 functions had lost their wrappers in the same way.
The ninth asks for an address.

These are 24 projects now, at commit 2913e35:

| Project | Reached | Right | Compiled instead | Too slow |
|---|---|---|---|---|
| getopts | 39 | 38 | 1 | 0 |
| rust-ini | 90 | 75 | 15 | 0 |
| mailparse | 80 | 80 | 0 | 0 |
| yaml-rust2 | 186 | 179 | 7 | 0 |
| cron | 109 | 104 | 5 | 0 |
| humantime | 26 | 26 | 0 | 0 |
| evalexpr | 230 | 226 | 4 | 0 |
| semver | 62 | 47 | 15 | 0 |
| pastel | 167 | 143 | 24 | 0 |
| rust-csv | 297 | 280 | 17 | 0 |
| roxmltree | 189 | 184 | 4 | 1 |
| handlebars | 247 | 225 | 22 | 0 |
| tera | 469 | 433 | 36 | 0 |
| fancy-regex | 486 | 460 | 26 | 0 |
| ron | 526 | 470 | 56 | 0 |
| fend | 560 | 486 | 74 | 0 |
| similar | 449 | 376 | 63 | 10 |
| minijinja | 986 | 833 | 151 | 2 |
| algorithms | 1,260 | 1,160 | 89 | 11 |
| exercism | 409 | 391 | 13 | 5 |
| zero2prod | 70 | 53 | 17 | 0 |
| serde_json | 500 | 447 | 53 | 0 |
| num-bigint | 1,300 | 1,253 | 39 | 8 |
| indexmap | 445 | 270 | 175 | 0 |
| **all** | **9,182** | **8,239** | **906** | **37** |

Nothing stops halfway, nothing starts over, and no result is wrong. "Compiled instead" is what is
refused before it runs. The slow ones need more than 30 seconds, and more than twice what
the tests take one by one, or their tests measure time themselves. At most 120 tests run for
each function. What each function did is in `projects/results`, and every pull request is
compared with that.

One function at a time is not how anybody works. So every test also runs with everything interpreted
that can be, and three times with a random part of that. Of 9,034 tests, 9,008 are right,
26 are too slow, and none fails. mdBook builds
the same 78 files with everything interpreted and in 40 random mixes, ripgrep prints the same for
13 command lines in 30.

Then there are edits like those at work: a condition the other way round, another number, a call
less, a line that prints something. `projects/edits.py` makes them at random, runs all tests with
rustlive and with plain cargo, and compares which ones fail. Every pull request does that 15
times in each project. Of 345 edits, all give the same as with cargo, and 246 need no build.

This says nothing about all code. The next new project can still show something that none of these
has: a plain `*p.n() += 5` once gave a wrong result, and all of these projects were fine.

The same for `std`: `demo/matrix` writes small functions, one for each method in daily use, with
values of many types, in every way that a value can get into a function, and calls of functions with
type parameters. Of 17,293, 16,990 are right, 292 are refused and would be compiled, 11
start over, and none is wrong. Another 7,728 change something behind a `&mut`, for 84 ways to get
one: 7,252 are right, 476 are refused, and none is wrong. `./std.sh` runs them all, and so does
every pull request.

Most of what these call is compiled somewhere in the app. New code may be the first to call
something, or to have a value of some type. `./new.sh` builds the app without all of that, and
then lets the same functions come in as an edit. Of 14,924, 10,589 run at once, and all of them are
right. 992 wait for the compiler because rustlive is not sure about them, and 3,343 because they
need a call that is not compiled. To be sure, rustlive has to know the type of everything in the
new code, and rustc has not seen it yet. So it finds out itself, from what is written there and
from what rustc said about the rest of the crate.

`projects/new.py 10 7` does that with real projects: every tenth function of 20 of those above is
new. Of 795, 446 run at once, and no test fails because of one of them. What waits is mostly about
type parameters and types of other crates: only who calls it knows what they are.

### actix-web + sqlx + Postgres

zero2prod (github.com/LukeMathWalker/zero-to-production, commit 970987c), 2,100
lines, with no code written for it:

| | rustlive | cargo |
|---|---|---|
| Edit a handler, get the new HTTP response | 2 to 5 ms | 3.2 s (build + restart) |
| Edit an SQL query, get the new HTTP response | 4.8 ms | not measured |
| Edit that needs a call never compiled before | 0.9 to 1.0 s, no restart | not measured |
| Edit with `json!`, `select!` or a thread | 0.9 to 1.0 s, no restart | not measured |
| The same, if you look 1.5 s after saving | 2 ms (the first time after a start: up to 1 s more) | |
| Changed signature | 9 to 10 s, the old version answers meanwhile | not measured |
| Edit a check, run the 22 tests about subscriptions (4.5 s of it are the tests) | 5 s | 9.5 to 11 s |
| First run, in a project that plain cargo built before | 29 s, 0.6 GB more | |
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
uses. 320 of their 326 functions can be edited live, in all 8.

| | rustlive | cargo |
|---|---|---|
| Edit a function in any of the crates | 1 to 6 ms | 2.1 s (build, without the restart) |
| Edit that needs new compiled code | 1 to 2.5 s, no restart (the first one after a start: 5 s) | |
| Changed signature, 3 files | 6 to 8 s, the old version runs meanwhile | not measured |
| Edit a function of another crate, run 8 tests | 0.6 to 1.1 s | 2.9 to 4.3 s |
| New field in a type of the core crate | 12 to 14 s, the old version runs meanwhile | 5.9 s (build, without the restart) |
| Start again, nothing changed | 0.5 s | 0.1 s |
| First run, in a project that plain cargo built before | 47 s, 0.9 GB more | |
| The guide, built with nothing edited | 78 files, all identical | 78 files |

So a changed type in a crate that all others use takes twice as long as with cargo: rustc goes
over each of them once more, to say what is new in there.

Building the guide with each of the 320 interpreted alone:

| Functions | |
|---|---|
| 152 | reached, and all 78 files are identical |
| 74 | refused before running, so they would be compiled |
| 94 | not reached by this |

### ripgrep

ripgrep (github.com/BurntSushi/ripgrep, commit 496a9db) has 10 crates, many generic
functions, and a program without a library in `crates/core/main.rs`. 2,208 of its 2,328
functions can be edited live. The first run takes 52 s after a plain build of 17 s, and
0.9 GB more. Nothing edited, its 504 tests pass.

Each of the 2,208 interpreted alone, on 13 command lines, compared with the real `rg`:

| Functions | |
|---|---|
| 1,332 | reached, and output and exit code are the same |
| 82 | refused before running, so they would be compiled |
| 794 | not reached |

### just

`just` 1.42.4 has 20,000 lines, full of lifetimes and closures. 524 of its 541
functions can be edited live.

| | rustlive | cargo |
|---|---|---|
| Start it, nothing edited | 8 ms | 5 ms |
| Start it with an edited function | 99 ms | |
| Edit a function, run its 506 unit tests | 0.7 to 1.2 s | 1.6 to 2 s |
| The same if the edit cannot be interpreted | 1.8 to 2.3 s | |
| New field in a type, build | 9 s | 4.8 s |
| First run, in a project that plain cargo built before | 38 s, 0.4 GB more | |
| Its 506 unit tests, nothing edited | 506 pass | 506 pass |
| Its 924 integration tests, nothing edited | 922 pass | 922 pass |

The two integration tests that fail do so with plain cargo as well, on the
machine this was measured on.

With everything interpreted at once that can be, the results are the same: 506 and
922 pass.

If they are too much for the interpreter, most can be compiled alone: 383 of 447 when
that was last counted. That they compile was checked, not that they behave the same.

Interpreting each of the 524 alone, and running the 506 unit tests each time:

| Functions | |
|---|---|
| 302 | reached by these tests, and all 506 pass |
| 186 | not reached by these tests |
| 36 | refused before running, so they would be compiled |

## Limits

- The interpreter checks neither types nor borrows. rustc's errors show a moment
  after you save, and by then the edit is already running.
- These need a new build of the app: changed signatures, changed types that
  compiled code knows, another type behind `impl Trait`, `main`, and functions that
  return a specific iterator of the standard library, like `slice::Iter`.
- A generic function is interpreted with what was compiled for the types that it has at that
  moment: `T::default()`, `text.parse::<T>()`, `f(x)` with an `F: Fn(T)`. An edit that needs something
  else of a `T` is compiled. So is a function that hands one of its own closures to another generic
  function which cannot be interpreted: no compiled version of that knows the closure. A generic
  function is never compiled alone.
- Some types notice that they are changed, like the `Mut<Health>` of a game engine: they have a
  `DerefMut` of their own. rustc knows where that is called. For a new line that may do so, it is
  asked first, so that edit is compiled.
- The interpreter does not support closures handed to other threads,
  `format_args!`, `select!`, `join!`, raw pointers, a closure as an `fn(..)`, a `dyn Trait` made of a `T`, a
  `&mut` to a part of a list that is kept in a variable, `query!` columns with a type
  override. Functions that use them are compiled alone, or with the app if that fails.
  It fails if they use something new from another module.
- What the check misses shows when the code runs. Mostly the function starts over as
  compiled code. If it had already changed something, that one call panics, and the next
  one gets the compiled version. A wrong result without a word, or a crash, is possible too:
  none in the 24 projects above.
- A list of the interpreter has no room to spare that one could ask for. Where a module calls
  `.capacity()`, the functions in it that make or fill such a list are compiled.
- A function that returns a `&mut` to a text or a number is compiled: the interpreter has a copy
  of those, and the caller would change the copy.
- On macOS and Windows, nothing can be compiled for the running app. An edit that
  rustlive is not sure about is tried there, so one call may fail before the new build. It
  can also be wrong: 40 of the 14,924 functions of `new.sh` would be.
- What concerns a list or map as a whole (`sort`, `retain`, a loop) looks at all of it, one
  value after the other. A text that is changed anywhere but at its end is copied, and so is
  one that `mem::take` or `mem::replace` takes out.
- A generic function that gets stuck runs as it was before the edit, until the app is
  built again.
- Loading code into the running app works on x86-64 Linux only, and with
  `hybrid ... run`. Without that, the app is built again.
- A program needs its `main.rs` or `lib.rs` in a folder of its own. Without a library,
  a `main` that a macro makes (`#[launch]`) keeps single functions from being compiled.
- New source files are only seen by the next build.
- In a `#![no_std]` crate, something of `std` in your code is not noticed as an error: the copy has it.
- When a test panics that is not built again, it names the line of the last build, and
  below that where this line is now.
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
- Each function that can be edited checks first if it was. That shows where nearly everything is a call
  to a tiny function: a test of httparse that reads 65,536 requests byte by byte takes 39 s
  instead of 15 s, and 67 s once something is edited (issue #31).
- A `&str` that compiled code returned and interpreted code stored has the same text, but it can be at
  another address (issue #32).
- A crate of a workspace is not live if it is a macro, if a macro or build script uses
  it, or if it has neither `src/lib.rs` nor `src/main.rs`. Changing it, or a
  `Cargo.toml`, builds the app again.
- When a type changes, no edit is taken in until the new version of the app is ready.
- Maps whose keys are equal in their own way are refused. So is a `BTreeMap` whose keys
  have their own order, and making a value of a type with a `Drop`.
- A function that uses a macro of another library, or a procedural one, is compiled after an edit,
  except for the common ones: `println!`, `vec!`, `matches!`, `anyhow!`, `log`, `tracing`, `query!` and
  the like. Of your own macros, those with `$$` or `${count(..)}` in them, those that ask for
  `column!()`, and those that rustc does not accept written out are left as they are.
- Traits that such a macro implements are not seen. Compiled code is asked instead,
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
    ./std.sh                                               # all of `std` in daily use, some minutes
    ./new.sh 10 3                                          # a tenth of that, as edits with calls that nobody compiled yet
    projects/new.py 10 7 ron                               # the same with every tenth function of a real project
    python3 projects/run.py ron                            # a real project, function by function
    python3 projects/mix.py target/../deps/ron-1234 100    # a program with tests, in 100 random mixes
    python3 projects/edits.py ron 20                       # 20 random edits, the same as with plain cargo?
    ./memory.sh                                            # is anything used after it was freed?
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
