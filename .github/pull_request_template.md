## what changed

## how you checked it

- [ ] `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- [ ] if the compiler's output changed: `cargo run -- build examples/trenches --emit-only` and the regenerated `.rs` is committed
- [ ] if you added a keyword: `docs/words.md` and the grammar in `editors/vscode` know it
- [ ] if a message `open_vault.tock` prints changed: `node brand/make.mjs` redrew the social preview and README header (`cargo test` says so)
