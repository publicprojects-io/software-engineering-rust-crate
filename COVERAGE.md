# Test coverage

The required region, function, and line coverage is **100%** for `src/*.rs`.

Install the coverage runner once, then run the project command:

```sh
cargo install cargo-llvm-cov
bin/test-coverage
```

The command runs every library test with every feature, fails if region,
function, or line coverage drops below 100%, and writes an HTML report to
`target/llvm-cov/html/index.html`.
Documentation examples are independently compiled and executed by
`cargo test --doc --all-features` in `bin/ci`.

Coverage shows which code ran; it does not prove that assertions are useful.
Worked examples, boundary cases, property checks, and mutation testing are used
to assess test effectiveness as separate concerns.

## Mutation testing

Run the locked mutation campaign locally with the same command used by
`.github/workflows/mutation.yml`:

```sh
cargo mutants --profile mutants --jobs 2 -- --locked
```

With `cargo-mutants 27.1.0` and `.cargo/mutants.toml` (no operator-replacement
exclusions), the crate generates **481** mutants (**480** viable and **1**
unviable `Default::default()` replacement for `space_framework::SpaceDimension`,
which intentionally does not implement `Default`). Simplifying the unit-weight
minor term in `escaped_defects::severity_weighted_escaped_defect_score` keeps
both `critical * CRITICAL_WEIGHT` and `major * MAJOR_WEIGHT` multiply-to-divide
replacements active and killed by tests without hiding them behind a broad
exclusion regex. Retain machine-readable campaign output (`mutants.out/outcomes.json`)
alongside the tested revision and `cargo-mutants` version when recording a
release campaign baseline.
