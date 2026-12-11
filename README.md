# toon-lsp

[![CI](https://github.com/w0wl0lxd/toon-lsp/actions/workflows/ci.yml/badge.svg)](https://github.com/w0wl0lxd/toon-lsp/actions/workflows/ci.yml)
[![Build Extensions](https://github.com/w0wl0lxd/toon-lsp/actions/workflows/build-extensions.yml/badge.svg)](https://github.com/w0wl0lxd/toon-lsp/actions/workflows/build-extensions.yml)
[![Release](https://img.shields.io/github/v/release/w0wl0lxd/toon-lsp?include_prereleases)](https://github.com/w0wl0lxd/toon-lsp/releases)
[![Rust](https://img.shields.io/badge/rust-edition%202024-orange.svg)](https://www.rust-lang.org/)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0--only-blue.svg)](LICENSE)

Rust library, CLI, and Language Server Protocol (LSP) server for TOON (Token-Oriented Object Notation), a compact encoding of the JSON data model for LLM prompts and configuration files. The parser recovers from syntax errors and returns a partial AST so editor features keep working on incomplete files.

## Why TOON

TOON omits the braces and most quotes that JSON requires:

```toon
service:
  name: gateway
  port: 8080
  features: auth,rate-limit,metrics
```

```json
{
  "service": {
    "name": "gateway",
    "port": 8080,
    "features": ["auth", "rate-limit", "metrics"]
  }
}
```

On text-heavy documents, TOON uses fewer bytes and tokens than JSON, YAML, and TOML; on short key/number configs, JSON can still tokenize smaller. See [Benchmarks](#benchmarks).

## Install

```bash
cargo install toon-lsp
```

Or build from source:

```bash
git clone https://github.com/w0wl0lxd/toon-lsp
cd toon-lsp
cargo build --release
```

Building installs `toon-lsp` and `cargo-toon`, both sharing the same CLI entry point. Running `toon-lsp` with no subcommand (or `toon-lsp lsp`) starts the LSP server over stdin/stdout; most editors launch it automatically.

## Quick start

```bash
echo '{"name": "Alice", "age": 30}' | toon-lsp encode -
printf 'name: Alice\nage: 30\n' | toon-lsp decode - --pretty
toon-lsp check config.toon && toon-lsp format config.toon -o config.toon
```

## Language features

- Arrays: expanded (`- item`), inline comma-separated, and tabular rows
- Comments: `#` line comments and `/* ... */` block comments
- Block strings: `"""` strings preserve newlines and skip escape processing
- Hex integers: `0xFF`, `-0x10`
- References: `${path}` and `${env:VAR}` with cycle detection

```toon
db:
  port: 5432
service:
  db_port: ${db.port}        # 5432
  token: ${env:API_TOKEN}    # from environment
```

## Editor support

11 editors are supported: 10 via LSP (Eclipse, Emacs, Helix, JetBrains, Kate, Neovim, Sublime Text, Vim, VS Code, Zed) and 1 syntax-highlighting only (Notepad++). Setup details are in [`docs/ide-support.md`](docs/ide-support.md).

## Language server features

`toon-lsp` implements 18 LSP capabilities, all backed by the error-recovering AST:

- Editing and navigation: diagnostics, hover, completion, go to definition, find references, rename (with prepare), formatting, code actions, linked editing
- Inspection and structure: code lens, document highlight, document links, folding ranges, inlay hints, selection ranges, semantic tokens (full and range), document symbols, workspace symbols

## Command-line interface

Global flags: `-v`, `-vv`, `-vvv` raise tracing verbosity (`info`, `debug`, `trace`; default `warn`) and write logs to `stderr`, keeping `stdout` clean for piped output and LSP framing.

With no subcommand, `toon-lsp` starts the LSP server. Subcommands:

| Command | Purpose | Key flags |
| --- | --- | --- |
| `lsp` | Start the LSP server over stdin/stdout | (default when omitted) |
| `encode` | Convert JSON or YAML to TOON | `-f, --input-format json\|yaml`, `-i, --indent 2`, `-o, --output` |
| `decode` | Convert TOON to JSON or YAML | `-f, --output-format json\|yaml`, `-p, --pretty`, `-o, --output` |
| `check` | Validate one or more TOON files | `-f, --format text\|json\|github`, `-s, --severity` |
| `format` | Format TOON files | `-i, --indent 2`, `--check`, `-o, --output` |
| `symbols` | List document keys | `-f, --format tree\|json\|flat`, `-t, --types`, `-p, --positions` |
| `diagnose` | Emit structured diagnostics | `-f, --format json\|sarif`, `-c, --context`, `-s, --severity` |
| `graph` | Export reference graph as Mermaid flowchart | `-o, --output` |

All commands accept `-` or omit the input path to read from `stdin`.

```bash
toon-lsp encode data.json -f json --indent 4 | toon-lsp decode - -f yaml
toon-lsp format --check config.toon
toon-lsp graph config.toon -o graph.mmd
```

## Library usage

```rust
use toon_lsp::{parse_with_errors, resolve::resolve};

let (ast, errors) = parse_with_errors("user:\n  name: Alice\n  age: 30");
if let Some(ast) = &ast {
    let name = resolve(ast, "user.name");
    println!("{name:?}");
}
for err in &errors {
    eprintln!("L{}: {}", err.span.start.line + 1, err.kind);
}
```

## Architecture

The scanner attaches UTF-16-compatible `Span` positions to every token, and the parser recovers past syntax errors into a single `AstNode` tree consumed by the LSP server, CLI commands, and `resolve` module. A separate tree-sitter grammar for editor highlighting lives in `editors/shared/tree-sitter-toon`.

```text
source text -> scanner -> parser -> AstNode (with spans) -> LSP server / CLI / resolve
```

## Benchmarks

Run throughput and token-count comparisons locally with:

```bash
cargo bench --bench comparison
cargo run --example token_savings --release
```

Sample output from `examples/token_savings.rs` using `tiktoken-rs` (`o200k_base`):

Long-text prompt:

| Format | Bytes | Tokens |
| --- | ---: | ---: |
| TOON | 762 | 177 |
| JSON | 834 | 182 |
| YAML | 806 | 193 |
| TOML | 859 | 200 |

Compact config:

| Format | Bytes | Tokens |
| --- | ---: | ---: |
| TOON | 596 | 227 |
| JSON | 612 | 185 |
| YAML | 594 | 230 |
| TOML | 629 | 219 |

## Development

CI tests on both stable and nightly Rust (edition 2024); local development pins `nightly` in `rust-toolchain.toml`.

```bash
cargo test && cargo clippy --all-targets --all-features -- -D warnings && cargo fmt --all -- --check
```

## Related

- [toon-format/toon](https://github.com/toon-format/toon): specification and SDKs
- [tower-lsp](https://github.com/ebkalderon/tower-lsp): LSP framework
- [`docs/ide-support.md`](docs/ide-support.md): editor setup guides

## License

Dual-licensed under AGPL-3.0-only ([LICENSE](LICENSE)) and a commercial license ([LICENSING.md](LICENSING.md)). Commercial inquiries: w0wl0lxd@tuta.com.
