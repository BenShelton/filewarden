# Contributing

Contributions are welcome.

The repository pins Rust in `rust-toolchain.toml`; rustup selects it automatically when you work in the repository.

Before opening a PR, please run:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

For changes to enforcement behavior, include tests that do not depend on files in the user's actual home directory or Trash.
