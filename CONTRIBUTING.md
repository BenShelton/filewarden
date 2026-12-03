# Contributing

Contributions are welcome.

Before opening a PR, please run:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

For changes to enforcement behavior, include tests that do not depend on files in the user's actual home directory or Trash.
