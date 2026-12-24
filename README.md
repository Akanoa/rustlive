# rustlive

An experiment: what does the Rust edit loop feel like with an interpreter?

It parses your crate once, stays running, and keeps every function in memory.
When a file changes it re-parses that file, compares each function with the
version it has, and replaces only the ones that differ. Functions are prepared
the first time they are called. Moving code to another line is not a change.

It runs alone (small programs, no crates) or as a hybrid: your request handlers
are interpreted while actix, sqlx and the other crates stay compiled.

    cargo build --release
    ./target/release/rustlive run demo/misc.rs
    ./target/release/rustlive watch-test demo/calc/src     # edit demo/calc/src/main.rs
    ./target/release/rustlive watch src --call 'module::function(1, "a")'
    ./check.sh                                             # compare output with rustc

## Hybrid: actix-web + sqlx + Postgres

Tested on zero2prod (github.com/LukeMathWalker/zero-to-production, commit
970987c), 2,100 lines. All 12 handlers and the code they call are interpreted,
except password checks, idempotency storage and the email client.

| | hybrid | cargo |
|---|---|---|
| Edit a handler, get the new HTTP response | 4.7 ms | 3.2 s (build + restart) |
| Edit an SQL query, get the new HTTP response | 5.6 ms | not measured |
| Project's own API tests | 25 of 25 pass | 25 of 25 pass |
| Same 36 requests to both servers | 36 identical responses | |
| GET /admin/dashboard | 1.2 ms | 0.9 ms |

To try it, put `zero-to-production` next to this folder, then:

    cd zero-to-production
    git apply ../rustlive/hybrid/zero2prod.patch
    cp ../rustlive/hybrid/live.rs src/
    SQLX_OFFLINE=true cargo build          # once
    LIVE=1 LIVE_LOG=1 ./target/debug/zero2prod

It needs Postgres and Redis, as upstream does. Without `LIVE=1` the same binary
runs the compiled handlers.

`hybrid/live.rs` is the bridge: 381 hand-written lines covering only the actix,
sqlx and other calls this app makes. A call it does not know returns a 500 that
says what is missing. `#[tracing::instrument]` is ignored. New routes, middleware
and changes to native types still need a rebuild. Never use it in production.

## Alone, measured (2 cores, Rust 1.97, medians)

| Edit one function, wait for the result | rustlive | cargo check | cargo |
|---|---|---|---|
| demo/calc, 6 tests | 3.2 ms | 60 ms | 151 ms (`cargo test`) |
| `just` 1.42.4, 20,000 lines | 3.9 ms | 442 ms | 1,021 ms (`cargo build`) |

The `just` row is not like for like: cargo builds the whole app, while rustlive
runs one call to the edited function.

| Run time | rustlive | debug build | release build |
|---|---|---|---|
| fib(27) | 45 ms | 1.3 ms | 0.4 ms |
| sieve to 1,000,000 | 435 ms | 12 ms | 1.4 ms |
| n-body, 20,000 steps | 146 ms | 2.0 ms | 0.5 ms |
| count 100,000 words | 64 ms | 18 ms | 5.3 ms |

## Limits

- No type checking and no borrow checking. It will happily run code that rustc
  rejects, so run `cargo check` next to it.
- No external crates without a bridge, no user macros, threads, files or network,
  no `join!` or spawned tasks, no `Rc`/`RefCell`, no 128-bit integers, no `&mut` slices.
- Types are dynamic. An integer literal gets its type when it meets a typed
  value, so overflow on a never-typed literal is checked as 64-bit, not `i32`.
- Unsupported features normally stop with `NOT SUPPORTED BY RUSTLIVE`, but do not
  rely on it: 1 of `just`'s 96 unit tests gave a wrong result instead.
  13 of the 96 pass; the other 82 stop at something unsupported.
- Deleted functions stay in memory until you restart it.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
