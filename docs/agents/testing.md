# Test execution policy

The default local and continuous-integration test commands exercise correctness without running
benchmarks, enforcing execution-time budgets, or recursively rerunning acceptance commands.

## Default suites

Stable Rust owns exhaustive test execution. The default exhaustive commands are:

```sh
cargo test --workspace --all-targets
cargo test --workspace --all-targets --features "$FEATURES"
```

`FEATURES` is the list at the top of `.github/workflows/ci.yml`: every feature except `plausible`.
Don't use `--all-features`, because `arbitrary` and `plausible` are mutually exclusive. Test
`plausible` on its own:

```sh
cargo test -p recursa -p recursa-core --all-targets --features plausible
```

The Rust 1.88 lane proves MSRV compatibility without executing that suite a second time. It checks
every workspace target and feature, then executes one representative generated downstream crate:

```sh
cargo +1.88.0 check --workspace --all-targets --features "$FEATURES" --locked
RUSTUP_TOOLCHAIN=1.88.0 cargo +1.88.0 test -p recursa-codegen \
  --test generated_lexing --locked \
  a_downstream_crate_observes_typed_lexing_values_and_exact_matched_text -- --exact
```

Keep `RUSTUP_TOOLCHAIN` set for the smoke test because its test harness starts a nested Cargo
process. This ensures the downstream generated crate is also compiled with Rust 1.88.

The Miri lane runs the LR value stack's unit tests under Miri on nightly. The value stack erases
the type of every semantic value it holds, so its tests are the evidence that a push and the pop
that names the same type are free of undefined behavior:

```sh
cargo +nightly miri test -p recursa-core lr::value_stack:: --locked
```

The filter names the `lr::value_stack` module path. Keep the value stack tests in that module so
the lane keeps covering them.

Tests reached by these commands must assert behavior, structure, diagnostics, or compatibility—not
wall-clock duration. A test may use a timeout only to prove termination or prevent a hung process;
the elapsed time is not a performance contract.

## What CI skips

The "Scope" job in `.github/workflows/ci.yml` passes the changed paths to `scripts/ci-scope.sh`,
which picks one of three scopes:

| Scope | When | What runs |
| --- | --- | --- |
| `none` | Only the website, prose or changelogs changed | No Rust job |
| `examples` | The examples or the diagrams changed too | The Stable and Rust 1.88 lanes, without the `recursa-codegen` tests and the smoke test |
| `full` | Anything else changed | Everything |

A path that the script doesn't know gets the `full` scope. If a Rust test starts to read a file in
`site/`, `docs/` or `examples/`, add that file to the `full` case of the script.

The Stable lane compiles through sccache, because the downstream fixtures compile the same
dependencies again in each target directory. A test that starts Cargo must not clear
`RUSTC_WRAPPER`, unless it tests Cargo's own build output.

## Manual performance and aggregate evidence

Benchmarks, representative-scale performance checks, execution-time budgets, and tests that rerun
other test commands must be opt-in. Mark such Rust tests `#[ignore]` with a reason and document one
explicit `--ignored --exact` command. Do not add that command to the default CI workflow.

The generated-behavior aggregate is intentionally manual because it executes the same acceptance
commands that the default workspace suite already runs independently:

```sh
cargo test -p recursa-codegen --test generation_functional_matrix --locked \
  every_green_generation_evidence_command_executes_without_pending_rows -- \
  --ignored --exact
```

The representative PostgreSQL lexical-family DFA memory budget is also manual:

```sh
cargo test -p recursa-codegen --lib --locked \
  lexical::tests::postgresql_pattern_families_stay_within_the_memory_budget -- \
  --ignored --exact
```

The representative balanced-tail deduplication complexity bound is likewise manual:

```sh
cargo test -p recursa-codegen --lib --locked \
  analysis::decision_product_tests::balanced_tail_deduplication_is_subquadratic_in_materialized_rows -- \
  --ignored --exact
```

The LALR(1) construction over the pg-sql grammar is manual because it analyzes an external
checkout (`PG_SQL_MANIFEST_DIR`, else the sibling `pg-sql` directory) and prints a conflict
report rather than asserting one. It is an integration test, and runs in release, because the
library's unit-test build enables the materializer's cycle-cut oracle, which is exponential at
pg-sql's size:

```sh
cargo test -p recursa-codegen --release --test lr_pg_sql --locked \
  pg_sql_grammar_constructs_and_reports_its_conflicts -- --ignored --exact --nocapture
```

Representative-scale and benchmark work associated with the deferred performance ticket remains
manual until the user explicitly requests it. Correctness failures discovered by ordinary tests
remain part of the default suite even when their fixture compilation is relatively slow.

## Adding tests

- Keep functional correctness tests in the default suite.
- Put Criterion benches or equivalent harnesses under an explicit benchmark command.
- Keep machine-speed thresholds out of default tests and CI.
- Avoid aggregate tests that invoke other default test commands; when historical acceptance requires
  one, keep it ignored and manual as above.
- Keep exhaustive execution in the Stable lane. The MSRV lane checks all targets and features and
  runs only the representative downstream-generation smoke test.
- Exercise planner diagnostics directly at the source-analysis or emission-planning seam. Retain a
  small downstream-Cargo smoke matrix for errors whose observable contract includes Cargo or Rust
  compiler integration.
- When many scenarios need the same downstream fixture, use one serialized, stable fixture
  workspace and reset its authored and generated state between scenarios. Reuse compiled dependency
  artifacts only; do not share a target directory between independent temporary package roots.
