---
name: zr-rust
description: Production Rust 1.75+ / 2024 systems engineering runbook covering typed error handling, ownership and unsafe invariants, Tokio async pitfalls, cross-platform Desktop and Android ARM64 builds, and mandatory Cargo verification gates. Use when designing, implementing, refactoring, or hardening Rust crates, CLIs, libraries, or async services.
---

# ZR Rust

Build memory-safe, predictable Rust code that compiles cleanly across Desktop (macOS, Linux, Windows) and Android ARM64 / musl targets.

## Use this skill when

- Writing, refactoring, or optimizing Rust libraries, CLIs, daemons, or async services
- Designing public Rust APIs, error enums, lifetimes, traits, or Cargo workspaces
- Solving borrow-checker, Tokio cancellation, concurrency, or FFI / `unsafe` safety issues
- Preparing cross-platform Rust builds for Desktop or Android ARM64 / musl

## Do not use this skill when

- Investigating an unexplained crash, panic, or regression before isolating root cause (use `zr-debugging` first)
- Writing or enforcing a RED-GREEN-REFACTOR test loop on language-agnostic behavior (use `zr-tdd`)
- Reviewing an existing diff without implementing changes (use `zr-code-review`)
- Performing an OWASP threat model or dependency vulnerability audit across a full app (use `zr-security-audit`)

## Engineering Rules

### 1. Error Handling Contract

- Libraries return typed errors derived with `thiserror` (`#[derive(Debug, thiserror::Error)]`), exposing actionable variants rather than opaque strings. In minimal or offline crates with zero external dependencies, implement `std::fmt::Display` and `std::error::Error` manually on a typed enum instead.
- Binaries and CLI entry points attach context with `anyhow::Context` (`.with_context(|| format!("failed to read {}", path.display()))`).
- Do not use `.unwrap()` or `.expect()` in production runtime paths on external input, I/O, parsing, locks, or channel operations. Return `Result`/`Option` or justify an unreachable invariant with a short inline comment explaining why panic is impossible.
- Do not swallow errors with `let _ = ...` unless ignoring the result is intentional and explained (for example, best-effort cleanup on shutdown).

### 2. Ownership, Borrowing, and `unsafe` Invariants

- Accept borrowed slices (`&str`, `&[T]`, `&Path`, `&OsStr`) at function boundaries when ownership is not required.
- Avoid `.clone()` inside loops or hot paths just to satisfy the borrow checker; restructure lifetimes, pass indices, or use `Cow<'_, str>` / `Arc<str>` where sharing is genuine.
- Keep `unsafe` blocks as small as possible. Every `unsafe` block requires an immediate `// SAFETY:` comment stating every precondition the caller guarantees and why the operation cannot trigger undefined behavior.
- Never cast arbitrary pointers or transmute types without verifying size, alignment, and initialization invariants.

### 3. Tokio Async and Concurrency Discipline

- Never hold a `std::sync::MutexGuard` or `std::sync::RwLockGuard` across an `.await` point. Either drop the guard before awaiting or use `tokio::sync::{Mutex, RwLock}` only when holding the lock across I/O is unavoidable.
- Offload blocking filesystem I/O, heavy parsing, or CPU-bound compression/crypto work to `tokio::task::spawn_blocking` so worker threads are not starved.
- Use bounded channels (`tokio::sync::mpsc::channel(capacity)`) for backpressure instead of unbounded channels fed by external input.
- Handle shutdown and cancellation explicitly via `tokio::select!` or `CancellationToken`, ensuring spawned tasks are joined or aborted cleanly and partial writes are avoided.
- Verify cancellation safety for every future polled repeatedly inside a `loop { tokio::select! { ... } }`.

### 4. Cross-Platform Builds (Desktop & Android ARM64/musl)

- Prefer pure-Rust TLS (`rustls`) over native OpenSSL bindings so builds stay portable across Windows, macOS, Linux, musl, and Android Bionic/ARM64.
- Construct and manipulate filesystem paths with `std::path::{Path, PathBuf}` rather than string concatenation with `/` or `\`.
- Do not hardcode `/bin/sh` or GNU/glibc-only utilities inside `std::process::Command`; call target executables directly with `.args([...])` (never shell-interpolated strings).
- Avoid target-specific assumptions on integer pointer width (`usize` vs `u64`), file permissions (`std::os::unix::fs::PermissionsExt` gated with `#[cfg(unix)]`), and line endings.
- Set `Cargo.toml` feature flags cleanly so optional platform dependencies remain additive and `cargo check --no-default-features` works when applicable.

### 5. Testing and Code Hygiene

- Keep unit tests close to the module (`#[cfg(test)] mod tests`) and integration tests under `tests/`.
- Test boundary inputs: empty slices, invalid UTF-8/paths, integer overflow/underflow, malformed payloads, and error return variants (not just happy paths).
- Run formatting and lints with warnings denied before finishing.

## Verification Ladder

During rapid local iteration (especially on constrained Android ARM64 devices), run targeted `cargo check` and `cargo test <test_name>`. Run the full ladder fresh before committing core changes or cutting a release:

```bash
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

When `cargo-audit` is installed and `Cargo.lock` exists:

```bash
cargo audit
```

Report the exact exit code and pass/fail test count observed. If a crate has no `Cargo.toml` yet, test single-file code with `rustc --edition 2021 --test file.rs -o /tmp/test_bin && /tmp/test_bin` (or `$TMPDIR/test_bin` on Android).

## Safety

- Do not disable Clippy lints globally (`#![allow(clippy::all)]`) to hide defects; narrow `#[allow(...)]` to the single item with a brief reason.
- Respect Scope Lock: avoid refactoring, renaming, or reformatting working modules outside the requested task.
- Never hardcode API keys, tokens, or TLS private keys in Rust source or `build.rs`.
- Keep test artifacts and temporary files in `std::env::temp_dir()` (or `tempfile::TempDir`), never inside user config directories or shared storage.
