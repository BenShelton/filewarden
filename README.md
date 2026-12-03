# filewarden

`filewarden` is a small CLI for declarative, per-folder file retention policies.
It reports files whose **last-modified time** is older than each folder's configured retention period, and can optionally move those files to the operating system Trash.

The initial target is macOS, while the scanning and Trash implementation are intentionally portable.

## Safety model

- `fw check` is read-only.
- `fw enforce --dry-run` is read-only.
- `fw enforce` moves files to Trash; it never permanently deletes them.
- The config describes *what is stale*, not whether deletion is enabled. Enforcement must be explicitly selected at invocation time.
- Symlinks are not followed unless a policy explicitly enables that behavior.
- Directories themselves are never removed.

## Install

From source:

```bash
cargo install --path .
```

Using cargo:

```bash
cargo install filewarden
```

## Configuration

By default the config is read from:

```text
~/.config/filewarden/config.toml
```

You can always choose an explicit path with `--config`.

Create the default config and its parent directories with:

```bash
fw init
```

This refuses to overwrite an existing config. Use `fw init --force` to replace it.

Example:

```toml
version = 1

[[policies]]
name = "downloads"
path = "~/Downloads"
retain = "14d"
recursive = true
exclude = ["*.keep", ".DS_Store"]

[[policies]]
name = "work"
path = "~/Documents/Work"
retain = "30d"
recursive = true
exclude = [".git/**", "**/*.keep"]

[[policies]]
name = "archive"
path = "~/Documents/Archive"
retain = "180d"
```

Durations use human-readable values such as `12h`, `30d`, `8w`, or combinations accepted by the `humantime` crate.

Exclude globs are matched against paths relative to the policy root.

## Usage

Report violations:

```bash
fw check
```

Report violations and send a macOS notification:

```bash
fw check --notify
```

Notifications are only supported on macOS. On other platforms, the command returns an error if it needs to send a notification.

Machine-readable output:

```bash
fw check --json
```

Preview enforcement:

```bash
fw enforce --dry-run
```

Move violating files to Trash:

```bash
fw enforce
```

## Exit codes

- `0`: success, or successful enforcement/dry-run
- `1`: configuration, filesystem, notification, or enforcement error

At present, `check` does not use a distinct exit code for violations; inspect its output (or use `--json`) to determine whether any were found.

## Scheduling on macOS

An example launchd file is provided at `examples/com.example.filewarden.plist`.

Copy and edit it:

```bash
cp examples/com.example.filewarden.plist ~/Library/LaunchAgents/com.example.filewarden.plist
```

Replace `YOUR_USERNAME`, the binary location, config path, and schedule. Then load it:

```bash
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.example.filewarden.plist
```

To use automatic Trash enforcement instead of alerts, change the `ProgramArguments` command from:

```xml
<string>check</string>
<string>--notify</string>
```

to:

```xml
<string>enforce</string>
<string>--notify</string>
```

I recommend running scheduled `check --notify` for a while before switching a machine to scheduled enforcement.

## macOS privacy permissions

A launchd process may not automatically have access to protected folders such as Desktop, Documents, removable volumes, or some application data. Depending on where you apply policies, macOS may require Full Disk Access or Files and Folders permission for the executable/shell hosting `filewarden`.

## Development

The repository pins Rust in `rust-toolchain.toml`; rustup selects it automatically. CI uses the same version.

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

CI runs those checks on both macOS and Linux.

## Design notes

The policy engine only identifies violations. Trash handling is behind a small backend abstraction so enforcement behavior can be tested separately without deleting real files. The scanner uses filesystem `mtime`; merely opening a file does not extend its retention period.

A file timestamp in the future is treated as age zero and is not a violation.

## Possible next features

Good candidates for later releases include policy-level `min_size`, include globs, per-policy actions, an interactive approval mode, retention based on creation time, filesystem boundary controls, richer logging, and Homebrew packaging.
