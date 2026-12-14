# AGENTS.md

Repository instructions for `toon-lsp`, a Rust library, CLI, and Language Server Protocol (LSP) server for TOON (Token-Oriented Object Notation).

## Stack & Layout

- **Language:** Rust (edition 2024, resolver 3, toolchain pinned in `rust-toolchain.toml`).
- **Toolchain & env:** Nix flake (`flake.nix`) + `mise` (`.mise.toml` installs `cargo-nextest`, `cargo-deny`, `cargo-audit`, `cargo-llvm-cov`, `cargo-insta`).
- **Key directories:**
  - `src/` — error-recovering parser/AST, resolver, CLI (`toon-lsp` and `cargo-toon`), and `tower-lsp` server.
  - `tests/` — integration and snapshot (`insta`) tests.
  - `benches/` — Criterion benchmarks (`decoder_bench`, `comparison`).
  - `editors/` — editor extensions and configs (11 editors).
  - `docs/` — documentation including `docs/ide-support.md`.
  - `examples/`, `scripts/`.

## Commands

- Format check: `cargo fmt --all -- --check`
- Lint: `cargo clippy -- -D warnings` (CI enforces `clippy::pedantic`)
- Tests: `cargo nextest run`
- Doctests: `cargo test --doc`
- Benchmarks: `cargo bench`
- Policy & security: `cargo deny check`, `cargo audit`
- Build release: `cargo build --release`

## Engineering Rules

- `unsafe_code = "forbid"` is enforced in `Cargo.toml`.
- `clippy::pedantic` is enabled project-wide; keep changes clean under `cargo clippy -- -D warnings`.
- Keep `toon-format` at `default-features = false` (do not pull in its default `cli` feature).
- Keep `stdout` clean for piped CLI output and LSP JSON-RPC framing; send tracing/log output to `stderr`.
- Parser changes must preserve error recovery (partial AST + diagnostics) so LSP features continue working on incomplete files.
- Follow `CONTRIBUTING.md` and `DCO.txt`.
