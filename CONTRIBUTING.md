# Contributing to CLIAS

The README defines the language-independent protocol. When changing a
requirement, update the examples and conformance fixtures alongside it. Keep
the Rust producer usable without external dependencies. It supports Rust 1.77
and later.

Run the checks from the repository root.

```sh
cargo fmt --manifest-path rust/Cargo.toml --check
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```

The [conformance fixtures](rust/tests/conformance/) are shared examples for
implementations in any language. The `git-compose-commit` prototype vendors
`rust/src/lib.rs`. Sync that copy when changing producer behavior and run the
prototype's integration tests.

The [repository licenses](README.md#licensing) describe the terms for spec and
implementation contributions.
