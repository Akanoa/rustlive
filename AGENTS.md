# AGENTS.md

Guidelines for AI agents and human contributors working on rustlive.

## Project overview

rustlive is a Rust interpreter that swaps in only edited functions, giving millisecond feedback without full rebuilds. It has two modes:

- **Bare mode** (`rustlive run|test <files>`): Pure interpretation, no compilation. Fast startup but limited — no rustc analysis data, so some patterns are refused.
- **Hybrid mode** (`rustlive hybrid <dir> run|test`): Compiles first, then interprets only edits. Falls back to compiled code for unsupported patterns. This is the primary mode.

## Code style

The codebase uses a **dense, compact style** — long lines, minimal vertical whitespace, heavy use of single-letter variable names and inline expressions. This is intentional and consistent across the project.

### Formatting

```bash
# Check formatting (advisory in CI — reports but doesn't block)
cargo fmt --check

# Apply formatting
cargo fmt
```

The project uses a **dense style** that doesn't match default rustfmt. A `rustfmt.toml` is provided with permissive settings, but `cargo fmt --check` may still report differences. CI runs it as **advisory** (`continue-on-error: true`) — it reports but doesn't block merges.

When editing:
- Match the surrounding code's density and naming conventions
- Don't reformat unrelated code
- Keep lines long if the surrounding code does so

### Linting

```bash
# Run clippy (BLOCKING in CI — -D warnings)
cargo clippy --release -- -D warnings
```

Clippy runs with `-D warnings` in CI — **all warnings block merges**. The crate has a minimal set of `#![allow()]` for lints that conflict with the dense style (see `src/lib.rs`). Deny-by-default lints that flag intentional patterns (raw pointer derefs, interior mutability) have targeted `#[allow()]` attributes.

### Avoiding `unwrap()` and `expect()`

Non-test code should **not** use `.unwrap()` or `.expect()` — they cause panics. These lints are `allow`ed at crate level so `-D warnings` passes, but a separate CI step ("Unwrap report") tracks the count using `--force-warn`. `clippy.toml` exempts test code (`allow-unwrap-in-tests = true`).

When editing non-test code:
- Use `?` with proper error types instead of `.unwrap()`
- Use `if let` / `match` for `Option`/`Result` handling
- Use `.unwrap_or()`, `.unwrap_or_else()`, `.ok_or()` for fallback values
- If an invariant is truly guaranteed, document why

There are ~294 existing `.unwrap()`/`.expect()` calls in non-test code (visible in the CI "Unwrap report" step). New code should not add more. Gradual replacement is tracked in issue #27 — once the count reaches zero, the crate-level `allow` will be removed and these lints will become blocking.

## Build

```bash
cargo build --release
```

Requires Rust 1.97 or 1.101. Uses `RUSTC_BOOTSTRAP` for unstable features (`specialization`, `-Zshare-generics`).

## Test

```bash
# Full test suite (what CI runs)
./check.sh

# All of std in daily use
./std.sh

# Memory safety (requires valgrind)
./memory.sh

# Quick smoke tests
./target/release/rustlive run demo/misc.rs
./target/release/rustlive run demo/calc/src/main.rs
./target/release/rustlive test demo/calc/src
./target/release/rustlive hybrid demo/tricky test
```

## Key files

| Path | Purpose |
|------|---------|
| `src/main.rs` | CLI entry point, bare mode and hybrid mode dispatch |
| `src/eval.rs` | The interpreter core (~102 KB) |
| `src/lower.rs` | AST → interpreter IR lowering (~109 KB) |
| `src/rt.rs` | Runtime for hybrid mode — app registry, method dispatch (~141 KB) |
| `src/gen.rs` | Code generation for compiled wrappers (~343 KB) |
| `src/value.rs` | Value representation (~103 KB) |
| `src/sure.rs` | Static analysis: what can be safely interpreted (~88 KB) |
| `src/prog.rs` | Program representation (~97 KB) |
| `src/methods.rs` | Method call handling (~63 KB) |
| `demo/` | Example projects and test cases |
| `projects/` | Real-world project test harness (Python) |
| `check.sh` | Main CI test script |

## Making changes

1. Create a branch: `vibe/<short-slug>-<suffix>`
2. Make focused changes — don't reformat unrelated code
3. Build: `cargo build --release`
4. Test: run relevant demo tests and `./check.sh` if changing core interpreter logic
5. Push and open a PR

## CI

GitHub Actions runs on every PR:
- `check.yml`: `cargo fmt --check` (advisory), `cargo clippy --release -- -D warnings` (**blocking**), unwrap/expect report (informational), Build + `./check.sh` on Ubuntu and Windows, memory checks (valgrind), std tests
- `package.yml`: crate contents, `cargo package`, crates.io dry run, packaged CLI smoke tests, and `git-cliff` validation
- `release.yml`: manual release previews; publishing requires `main`, `publish=true`, and the protected `crates.io` environment
- `macos.yml`: macOS-specific checks
- `projects.yml`: Real-world project compatibility tests (22 crates)

All checks must pass before merging.
