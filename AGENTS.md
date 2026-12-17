# Working on alors

This repository builds the `alors` CLI. For guidance on using it in other
projects, see [doc/help_ai.md](doc/help_ai.md).

## Run and verify changes

- Run `cargo run --locked -- --help-ai` to inspect the help from this checkout.
  The installed `alors` may be a different version. The first `--` belongs
  to Cargo.
- Run `cargo test --locked` for the suite or `cargo test --locked --test cli`
  for end-to-end CLI tests. On Unix these tests use both bash and zsh.
- The root `tasks.alors` mixes examples and real tasks. `alors build` and
  `alors test <name>` only echo examples. `alors ci` runs the tests and
  `cargo build --release --locked`. The `install` task writes to
  `/usr/local/bin` and `publish` tags and pushes commits.

## Where changes belong

- `src/parser.rs` parses one file without I/O. `src/loader.rs` reads and
  merges imports. `src/validate.rs` checks the whole graph before execution
  and plans dependencies.
- `src/resolver.rs` selects one task and binds positional arguments.
  When changing how paths or arguments resolve, check `src/complete.rs`
  and the matching tests in `tests/resolve.rs` and `tests/complete.rs`.
- `src/main.rs` handles flags and listings. It embeds `doc/help_ai.md` at
  compile time. Keep that guide and `README.md` in sync with CLI changes.
  `src/executor.rs` runs the shell. Test observable behavior such as working
  directories, output and exit codes in `tests/cli.rs` using harmless fixtures.
