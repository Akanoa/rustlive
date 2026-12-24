# rustlive

An experiment: edit a Rust function and see the result in milliseconds, without
waiting for a build.

Your app is compiled once. When you save a file, rustlive compares each function
with the compiled one, and from then on interprets only the functions you
changed. Everything else, including every crate you depend on, stays compiled.

    cargo build --release
    ./target/release/rustlive hybrid path/to/your/crate run

Then edit any file under `src/`. If an edit needs something that was never
compiled before, rustlive says what, rebuilds and restarts the app by itself.

**This is a development toy. Never use it in production.** It holds raw pointers
into compiled code and trusts that your code would pass the borrow checker.

## How it works

1. It runs `cargo check` on a copy of the crate and asks rustc to dump the type
   of every expression and call. This uses an unstable compiler option, switched
   on for your own crate only; the toolchain can be stable.
2. For each distinct call into another crate it generates one small typed
   wrapper. It also generates conversions for your own types, and a check at the
   entry of each function: "edited since the build?"
3. rustc compiles the result, and the wrappers it rejects are dropped.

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
| Edit a handler, get the new HTTP response | 4.0 ms | 3.2 s (build + restart) |
| Edit an SQL query, get the new HTTP response | 5.1 ms | not measured |
| Edit that needs a call never compiled before | 17 s | not measured |
| Its 25 API tests, nothing edited | 25 pass | 25 pass |
| Its 25 API tests, everything possible interpreted | 25 pass | |
| 36 HTTP requests compared with plain cargo | 36 identical | |

73 of its 83 functions can be edited live.

### just

`just` 1.42.4 has 20,000 lines, full of lifetimes and closures. All 506 unit
tests pass with nothing edited. 185 of its 538 functions have an entry check.
Interpreting each of those 185 alone, and running all 506 tests each time:

| Functions | |
|---|---|
| 88 | reached by the tests, and all 506 pass |
| 42 | not reached by any test, so not known |
| 33 | refused before running: "needs a rebuild" |
| 22 | stop while running, with an error that says why |

So on a project like this one, expect to rebuild often.

## Limits

- No type checking and no borrow checking. Run `cargo check` next to it.
- These need a rebuild: new functions, changed signatures or types, new calls
  into other crates, `main`, `&mut self` methods, generic functions called from
  compiled code, functions that return iterators or trait objects.
- Not supported in an edited function: closures handed to other threads,
  creating an `Rc` or `RefCell`, user macros, `select!`, `join!`, `&mut` slices,
  128-bit integers, `query!` columns with a type override.
- Some of this only shows when the code runs. That call then panics, and the
  function goes back to its compiled version until the rebuild.
- An integer literal gets its type when it meets a typed value, so overflow on
  one that never does is checked as 64-bit, not `i32`.
- `#[tracing::instrument]` works; `tracing::info!` and friends are ignored inside
  an edited function.
- Some memory is never freed, for instance when compiled code wants a
  `&'static str`.
- Interpreted code runs 3 to 70 times slower than a debug build.
- One crate at a time, without settings inherited from a workspace. Only tried
  on Linux.

## The interpreter on its own

    ./target/release/rustlive run demo/misc.rs
    ./target/release/rustlive watch-test demo/calc/src     # edit demo/calc/src/main.rs
    ./check.sh                                             # compare output with rustc

## Debugging

- `LIVE_LOG=1 rustlive hybrid <crate>` prints what rustc rejected and why.
- `LIVE=all` interprets everything that can be, edited or not.
- `LIVE=only:some::module::function` does it for one function. Good for tests.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
