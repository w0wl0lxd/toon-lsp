// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2024-2025 w0wl0lxd
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Regression tests ensuring tracing output writes to stderr and never corrupts stdout.

use assert_cmd::Command;
use predicates::prelude::*;

/// Get a command for the toon-lsp binary
#[allow(deprecated)]
fn toon_lsp() -> Command {
    Command::cargo_bin("toon-lsp").expect("Failed to find toon-lsp binary")
}

#[test]
fn test_lsp_verbose_logging_goes_to_stderr_not_stdout() {
    // Closing stdin immediately causes the LSP server to exit cleanly after emitting
    // its startup `tracing::info!("Starting TOON Language Server")` log line.
    // Stdout carries JSON-RPC frames and must never receive tracing output.
    let mut cmd = toon_lsp();
    cmd.args(["-v", "lsp"]).write_stdin("");

    cmd.assert()
        .success()
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("Starting TOON Language Server"));
}

#[test]
fn test_lsp_default_mode_rust_log_goes_to_stderr_not_stdout() {
    let mut cmd = toon_lsp();
    cmd.env("RUST_LOG", "info").write_stdin("");

    cmd.assert()
        .success()
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("Starting TOON Language Server"));
}

#[test]
fn test_cli_json_stdout_uncorrupted_with_verbose_and_rust_log() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("simple.toon");

    let output = toon_lsp()
        .env("RUST_LOG", "trace")
        .args(["-vvv", "symbols", "--format", "json"])
        .arg(&fixture)
        .output()
        .expect("Failed to execute toon-lsp");

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout must remain valid JSON under -vvv");
    assert!(parsed.is_array());
}
