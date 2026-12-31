# tinyasr (vendored)

- Upstream: https://github.com/dkaraush/tinyasr
- Commit: `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (2026-12-29)
- Licence: Apache-2.0 (`LICENSE`)
- Contents: `src/`, `Cargo.toml` and `LICENSE`, unmodified.

It is copied here instead of being a cargo git dependency because the upstream
repository also stores every model (about 2 GB), which cargo would download on
each clean build. The crates.io release (0.1.0) predates the move to Apache-2.0.

To update: replace those files with the ones from a newer commit, change the
hash above, and re-run `cargo test` and `examples/stt_bench.rs`.
