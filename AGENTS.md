# Agent rules

## Writing

- Use full-width punctuation (`，` `。` `：` `（` `）`) in Chinese and Japanese text in this project: UI strings in `crates/app/locales/app.yml` and documents such as the translated READMEs and changelogs. This rule overrides a global rule that asks for half-width punctuation.

## Testing

- Run `cargo check --workspace --tests` first. It is fast and catches APIs that a merge removed.
- Run `cargo nextest run --workspace` with its default parallelism. All tests must pass.
- Use Nextest for test results. Its per-test process isolation is needed for tests that depend on process-global state, such as cold-start tests and tests that load a DLL.
- If a test fails in the parallel run, rerun it alone with `cargo nextest run -p <crate> -E 'test(=<name>)'`. If it passes alone, rerun the parallel suite to check for an intermittent or concurrency-dependent failure. Some UI tests use real threads alongside GPUI's test clock and can be sensitive to system load.
- Use `--test-threads 1` on the command line only when diagnosing suspected scheduling or resource contention. Keep Nextest profiles parallel by default.
- To compare with a baseline commit in a `git worktree`, give it its own `CARGO_TARGET_DIR`.
  - The worktrees have the same crate names and versions. A shared target dir mixes their build output and gives false errors (for example, `unresolved import fylix_core::path::key`).
  - If that happens, run `cargo clean -p fylix-core -p fylix-remote -p fylix-indexd -p fylix-ui -p fylix-platform -p fylix-app`.
