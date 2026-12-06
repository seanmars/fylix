# Agent rules

## Writing

- Use full-width punctuation (`，` `。` `：` `（` `）`) in Chinese and Japanese text in this project: UI strings in `crates/app/locales/app.yml` and documents such as the translated READMEs and changelogs. This rule overrides a global rule that asks for half-width punctuation.

## Testing

- Run `cargo check --workspace --tests` first. It is fast and catches APIs that a merge removed.
- Judge results with `cargo nextest run --workspace` (about 40 seconds). All tests must pass.
  - nextest runs each test in its own process. The tests need that, because they use process-global state (for example, the cold start can be claimed once, and a loaded DLL stays loaded).
  - Do not judge results with `cargo test`. It runs all tests of a crate in one process. About 12 tests then fail with `--test-threads=1`, and about 50 UI tests fail in a parallel run. Those failures are not regressions.
- A regression is a test that fails under nextest and still fails when run alone (`cargo nextest run -p <crate> -E 'test(=<name>)'`).
- To compare with a baseline commit in a `git worktree`, give it its own `CARGO_TARGET_DIR`.
  - The worktrees have the same crate names and versions. A shared target dir mixes their build output and gives false errors (for example, `unresolved import fylix_core::path::key`).
  - If that happens, run `cargo clean -p fylix-core -p fylix-remote -p fylix-indexd -p fylix-ui -p fylix-platform -p fylix-app`.
