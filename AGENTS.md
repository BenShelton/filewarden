# AGENTS.md

## Project Overview

`filewarden` is a Rust CLI (`fw`) for declarative, per-folder file retention policies. It scans directories for files whose **last-modified time** exceeds a configured retention period, and can safely move them to the system Trash.

- **Binary name**: `fw`
- **Language**: Rust (edition 2021, MSRV 1.75)
- **Development toolchain**: Pinned in `rust-toolchain.toml` and used by CI
- **Platform**: macOS primary, scanning and trash are intentionally portable
- **License**: MIT OR Apache-2.0

## Architecture

```
src/
├── main.rs            # CLI entry point (clap derive). Commands: check, enforce, init
├── lib.rs             # Re-exports all modules publicly
├── config.rs          # TOML config loading, validation, Policy deserialization
├── engine.rs          # Filesystem scanning (walkdir), Violation detection, exclude globs
├── output.rs          # Human-readable and JSON report formatting
├── trash_backend.rs   # TrashBackend trait + SystemTrash impl (uses `trash` crate)
├── notify.rs          # macOS osascript notifications (compile-gated to macos)
├── commands/          # Command implementations (check, enforce, init)
│   ├── mod.rs         # Command module exports
│   ├── check.rs       # Check command implementation
│   ├── enforce.rs     # Enforce command implementation
│   └── init.rs        # Init command implementation
└── init.rs            # Scaffolds default config.toml to ~/.config/filewarden/
```

### Key design principles

1. **Policy engine is read-only** — it only identifies violations. Trash is a separate concern behind a trait (`TrashBackend`).
2. **Safety over convenience** — `enforce` moves to Trash (never permanently deletes). `enforce --dry-run` is also read-only. Symlinks not followed by default. Directories are never removed.
3. **Config describes staleness, not actions** — enforcement is an explicit command choice, not a config toggle.
4. **Exit codes**: `0` = command completed successfully, including checks with violations; `1` = error. `check` currently does not use a distinct exit code for violations.

## Configuration

Default path: `~/.config/filewarden/config.toml` (override with `--config`)

```toml
version = 1

[[policies]]
name = "downloads"
path = "~/Downloads"
retain = "14d"                    # humantime duration
recursive = true                  # default: true
exclude = [".DS_Store", "*.keep"] # globset globs, relative to policy root
follow_symlinks = false           # default: false
```

- `version` defaults to `1`; other versions are rejected.
- `name` is optional (derived from the path's filename if omitted).
- `path` supports `~` expansion.
- `retain` uses `humantime` duration strings (`12h`, `30d`, `8w`, etc.).
- `exclude` uses a default list when omitted; an explicit list replaces it, and `exclude = []` excludes nothing.

## Dependencies

| Crate | Purpose |
|---|---|
| `clap` (derive) | CLI argument parsing |
| `toml` + `serde` | Config deserialization |
| `walkdir` | Recursive filesystem traversal |
| `globset` | Exclude pattern matching |
| `humantime` | Human-readable duration parsing |
| `trash` | Cross-platform Trash/Recycle Bin |
| `dirs` | Platform config/home directory paths |
| `anyhow` | Error handling |
| `serde_json` | JSON output |

Dev deps: `filetime`, `tempfile`.

## Commands

| Command | Description |
|---|---|
| `fw check` | Report violations (read-only) |
| `fw check --json` | Machine-readable JSON output |
| `fw check --notify` | Send macOS notification if violations found |
| `fw enforce` | Move violations to Trash |
| `fw enforce --dry-run` | Preview enforcement without changes |
| `fw init` | Scaffold default config (use `--force` to overwrite) |

All commands accept `--config <path>` to override the default config location.

## Testing

- **Unit tests**: Inline in `config.rs`, `init.rs`, `notify.rs`.
- **Integration tests**: `tests/filewarden.rs` — tests `scan_policy` with real temp directories and manipulated mtime.
- Run everything with: `cargo test --all-features`

### CI gates

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

CI runs on macOS and Linux.

## Adding Features

### Adding a new CLI subcommand

1. Add a variant to the `Command` enum in `src/main.rs`.
2. Handle it in the `run()` match.
3. Add logic in a new module under `src/commands/`.

### Adding a new policy config field

1. Add the field to `PolicyConfig` (deserialize struct) in `src/config.rs`.
2. Propagate it through to `Policy` (runtime struct) in `Config::policies()`.
3. Use it in `engine.rs` (`scan_policy`).
4. Update the default config template in `init.rs` and `examples/config.toml`.
5. Add tests.

### Adding a new output format

1. Add a new function to `output.rs`.
2. Wire it into `main.rs` behind a new CLI flag.

### Platform-specific code

- Use `#[cfg(target_os = "...")]` for platform-gated behavior (see `notify.rs`).
- The `trash` crate handles cross-platform trash; no platform-specific code needed there.
- Notifications are currently macOS-only (`osascript`). Linux support would need `notify-send` or similar.

## File to Always Update

When making changes, keep these in sync:

| Change type | Files to update |
|---|---|
| New config option | `config.rs`, `init.rs` (template), `examples/config.toml`, `README.md` |
| New CLI flag | `main.rs`, `README.md` |
| New dependency | `Cargo.toml` |
| New command | `src/commands/` module files, `main.rs`, `README.md` |
| New feature | `README.md` (Possible next features → implemented), relevant tests |

## Gotchas

- **`mtime` only**: The scanner uses filesystem modification time. Opening a file does not extend retention.
- **Future timestamps**: Files with a modification time in the future are treated as age zero (not violations).
- **Exclude globs are relative**: Patterns in `exclude` are matched against paths relative to the policy root, not absolute paths.
- **Notify is macOS-only**: On non-macOS platforms, a command returns an error if it needs to send a notification.
