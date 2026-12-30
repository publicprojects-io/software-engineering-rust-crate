# Production readiness audit, 25 November 2026

**Hold the next publication until the dependency review and package-content checks pass.** The crate is a good fit for embedding chapter-defined calculations in a reporting pipeline. Its small, independent functions, explicit units, executable examples, and caller-owned data collection are worth preserving. The largest gaps concern what actually ships, what the verification tools exercise, and how callers interpret a few otherwise simple numbers.

## Verified baseline

Reviewed package `software-engineering` 1.1.2 at commit `04926ab6a19c86e24762d0a0777c6b79e6529d06` on macOS arm64. Read the 29 module contracts, the specification index, and the licensing specification. Inspected the 70 public functions, public types and constants, guides, agent indexes, fuzz and benchmark harnesses, automation, and the built archive. Cross-checked chapter locations against book commit `f422155d234adf15cf233b42185dada9a1c186cd`.

| Check | Observed result |
| --- | --- |
| Locked build and `bin/ci` on 1.100.0 | Passed formatting, structure, spec comparison, type checking, Clippy, tests, benchmark smoke cases, and warning-denied rustdoc. |
| Rust 1.98 and 1.99 compatibility | Both passed the repository MSRV script. All three toolchains passed 141 unit/property tests and 103 doctests each. |
| Coverage and examples | `bin/test-coverage` passed at 100% of reported functions, lines, and regions. The three example binaries also ran successfully. |
| Package verification | `cargo package --offline --locked --allow-dirty` built and verified an 86-file archive. Inspection of its contents exposed task 02. |
| Dependency policy | Offline `cargo deny` passed bans, licenses, and sources. Frozen `cargo vet` reported five uncovered entries. |
| Advisory check | `cargo audit --no-fetch` reported no vulnerability against 1,566 cached advisories. The local registry index lock was inaccessible. A fresh online advisory check remains part of release verification. |

Evidence comes from local execution and workflow inspection. Hosted job outcomes, repository protection settings, publication credentials, and the identity of a registry artifact require separate evidence. Mutation testing covered the three disputed operators. The full mutation and fuzz campaigns were outside this run. The network-enabled vet invocation encountered a local macOS system-configuration error, so the ledger finding uses the frozen run. An existing edit to `fuzz/Cargo.lock` and an empty untracked audit file predated the review. Build outputs and consumer probes used temporary directories.

## Agent work queue

Each numbered item can be a separate pull request. P1 identifies release or decision-impacting work. P2 identifies a concrete correctness, verification, or usability gap. P3 identifies a lower-risk improvement. Tasks 01 and 02 are the immediate publication blockers. Task 03 belongs in the release workflow before relying on its attestations for registry provenance.

### 01 · P1 · Reconcile the locked dependency review

- **Evidence.** `cargo vet --locked --frozen` reported that `bytes 1.12.2`, `regex 1.13.2`, `regex-automata 0.4.19`, and `regex-syntax 0.8.12` lack `safe-to-run` coverage. The project itself at 1.1.2 lacks `safe-to-deploy` coverage. The ledger treats the root as a registry crate and exempts 1.1.1. The five entries represent gaps in the review ledger. [Ledger](../../supply-chain/config.toml) · [Security workflow](../../.github/workflows/security.yml)
- **Action.** Review the four dependency deltas under the existing criteria. Record an attributable audit or a deliberate, version-specific exemption under the project policy. Resolve the first-party classification explicitly. Keep lockfile updates and their review evidence in the same change.
- **Acceptance.** Both the frozen local check and the connected CI command `cargo vet --locked` pass against the committed lockfile. The diff explains the basis for each new entry.

### 02 · P1 · Ship the files the package promises

- **Evidence.** The verified archive includes `LICENSE.md` and zero of its seven linked `LICENSES/*/index.md` files. It also omits `CITATION.cff`, linked by the packaged README, and includes two unrelated historical audit READMEs. Cargo successfully compiled this archive. The manifest's unanchored `README.md` pattern also matches nested files. [Manifest](../../Cargo.toml) · [License index](../../LICENSE.md) · [Cargo include rules](https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields)
- **Action.** Include the seven license texts and citation metadata, anchor root-only document patterns, and check the actual package file list in CI. Keep the manifest's seven-way choice aligned with the license specification. Coordinate the metadata repair with task 09.
- **Acceptance.** Package from a clean checkout. Extract the archive, resolve every local link in its license index, confirm the citation file is present, and verify no historical audit README ships. A deliberately omitted license text must fail the check.

### 03 · P1 · Bind the release tag, version, and archive digest

- **Evidence.** The release job tests and packages one checkout, attests its archive, and creates a GitHub release. A second job runs `cargo publish --locked` in a fresh checkout. The workflow checks neither tag equality with the manifest nor equality of the resulting registry and attested digests. Its tag test invocation also omits the separate doctest and contract checks that run on pull requests. The manifest is 1.1.2 while the changelog stops at 1.1.1. [Release workflow](../../.github/workflows/release.yml) · [Changelog](../../CHANGELOG.md)
- **Action.** Before creating release assets, compare the tag to Cargo metadata, check release notes, and run the contract checks and doctests on that commit. Carry the candidate digest across jobs and verify package identity wherever the archive is rebuilt. Publish the final success signal after registry checksum verification. Give retries an explicit path when the version already exists with the expected digest.
- **Acceptance.** A dry-run fixture pairing tag `v1.1.3` with manifest 1.1.2 fails before a write. A correct fixture passes, a digest mismatch fails, and the release procedure can demonstrate agreement among the registry checksum, downloadable archive, and attested subject.

### 04 · P1 · Make operational metrics unambiguous

- **Evidence.** `error_budget_burn_rate(2.16, 43.2)` returns 0.05. Given a 99.9% time-based SLO over 30 days, this is 5% of the monthly budget spent. If those 2.16 downtime minutes occurred in one hour, the observed burn rate for that hour is 36×. A dashboard using 0.05 as the hourly burn multiplier could miss a fast burn. The implementation follows the local specification. [Budget contract](../../spec/error_budget.md) · [Google SRE Workbook, Alerting on SLOs](https://sre.google/workbook/alerting-on-slos/)
- **Evidence.** Cycle time sums five durations while defining deployment as approval through production and testing as time spent verifying. Post-approval tests can occupy both buckets. The worked example also calls review at 30% the largest share while coding is 40%. [Cycle-time module](../../src/cycle_time.rs) · [Cycle-time contract](../../spec/cycle_time.md)
- **Action.** Document full-period budget consumption and show how an observation window changes a burn multiplier. Define a disjoint attribution rule for overlapping cycle stages in both spec and rustdoc. Correct the worked narrative. Preserve existing signatures and chapter-defined arithmetic.
- **Acceptance.** Executable examples distinguish 0.05 spent from 36× burn. A timestamp fixture with commit at hour 0, PR at 1, review at 2, approval at 3, testing from 3 to 5, and production at 6 reconciles the stage sum to six elapsed hours. The example explains where the two testing hours go.

### 05 · P2 · Specify integer limits and exercise them across build profiles

- **Evidence.** A consumer calling `flow_load_from_items(u32::MAX, 1)` panicked with default debug settings and returned zero in release. `cyclomatic_complexity(i64::MAX, 1)` also panicked in debug and returned `i64::MIN` in release. The fuzz target supplies one byte per integer in both functions, so it cannot reach either case. The maturity average also accumulates an unrestricted slice into `u32`, although its typical input is only five scores. [Flow load](../../src/flow_framework.rs) · [Complexity](../../src/code_complexity.rs) · [Maturity](../../src/maturity_model.rs) · [Fuzz target](../../fuzz/fuzz_targets/public_api.rs)
- **Action.** Specify the representable input domain of each existing scalar API. For consumers needing the full domain, prefer an additive checked or wider result with a documented contract. Use a sufficiently wide intermediate for complexity and the maturity sum. Preserve the published 1.x signatures. Expand fuzz input decoding to native widths and add assertions against wider arithmetic for representable results.
- **Acceptance.** Inline tests pass under default and release settings for zero, the largest representable result, and the first unrepresentable case of the checked path. Ordinary chapter examples keep their results. Fuzz seeds exercise both ends of the integer domains.

### 06 · P2 · Restore the mutation campaign's evidentiary value

- **Evidence.** With cargo-mutants 27.1.0, the workflow's top-level `--locked` argument fails during argument parsing. Separately, listing the unfiltered mutations for the escaped-defect score gives three multiply-to-divide replacements. The configured expression hides all three. Only the minor-weight division by 1 is equivalent. A focused run with the filter disabled killed the critical and major replacements. Only the equivalent minor replacement survived. [Mutation workflow](../../.github/workflows/mutation.yml) · [Filter](../../.cargo/mutants.toml) · [Baseline claim](../../COVERAGE.md)
- **Action.** Use a supported invocation for the installed version and forward locking to Cargo, for example `cargo mutants --profile mutants --jobs 2 -- --locked`. Narrow the equivalent-mutation exception, or simplify the unit-weight term so that replacement is never generated. Recalculate the baseline and retain the machine-readable campaign output with the revision and tool version.
- **Acceptance.** A workflow smoke run reaches test execution. The generated list contains the critical and major replacements, the tests kill both, and the documented total matches a completed campaign.

### 07 · P2 · Make the spec and agent indexes reproducible

- **Evidence.** `bin/check-specs` passes although the public constants `CRITICAL_WEIGHT`, `MAJOR_WEIGHT`, and `MINOR_WEIGHT` are missing from the escaped-defects public API list. It compares enum names but skips their variants. The activity spec ends its function descriptions mid-sentence. The flow spec and `llms.json` give a source path ending in a comma. At the reviewed book revision all 33 distinct referenced Markdown filenames exist under `locales/en-001/topics/`, while the instructions direct agents to `chapters/`. The README and agent index also advertise documentation coverage, while that module exposes two bus-factor functions. [Spec checker](../../bin/check-specs) · [Activity contract](../../spec/activity_metrics.md) · [Flow contract](../../spec/flow_framework.md) · [Agent index](../../llms.json) · [Book topics at the reviewed revision](https://github.com/software-engineering-metrics/software-engineering-metrics/tree/f422155d234adf15cf233b42185dada9a1c186cd/locales/en-001/topics)
- **Action.** Provide one deterministic regeneration and check command for the documented contract views. Capture complete summaries, return and zero-guard semantics, constants, enum variants, and multiple chapter references. Record the crate-root Money re-export in the API index. Select a book revision, update agent instructions and topic references together, and retain the required citation style. Check the thematic indexes against the actual API.
- **Acceptance.** Two regenerations have identical output. In a disposable copy, changing a severity constant's documented value, an enum variant, or a source reference causes a clear check failure. Every chapter path resolves against the selected revision. The default offline build can still run independently of a sibling checkout.

### 08 · P2 · Test installation instructions from a consumer crate

- **Evidence.** A fresh consumer depending only on `software-engineering` failed to compile the README Money import with Rust error E0432. The crate's own doctests can import its direct dependency. Changing the consumer import to `software_engineering::rusty_money::{Money, iso}` successfully ran the complete example. The current crate already publicly re-exports that exact dependency. [README](../../README.md) · [Crate root](../../src/lib.rs)
- **Action.** Use the existing re-export in the single-dependency README walkthrough. Where module examples intentionally demonstrate direct `rusty_money` use, state the consumer dependency required. Add a temporary consumer smoke check for the published install and Money snippets.
- **Acceptance.** Both README snippets compile and run against the unpacked candidate using only the advertised manifest. Existing direct-use Money doctests remain runnable and the public re-export remains available in 1.x.

### 09 · P2 · Repair citation metadata and validate its schema

- **Evidence.** A YAML parser rejects `CITATION.cff` at line 2, column 28. Both title and identifier description contain an unquoted colon followed by a space. The repository URL names a different owner from the manifest, and the license field contains the prose value `See license file`. [Citation file](../../CITATION.cff) · [Licensing specification](../../spec/licenses/index.md) · [CFF 1.2 schema guide](https://github.com/citation-file-format/citation-file-format/blob/main/schema-guide.md)
- **Action.** Quote the affected scalars, use the manifest's canonical repository, and represent the offered licenses using schema-supported fields. Validate the file as CFF as well as YAML.
- **Acceptance.** A CFF 1.2 validator accepts the packaged file and a semantic check confirms the canonical repository and agreement with the project's seven license alternatives.

### 10 · P2 · State the edition of the DORA model

- **Evidence.** The module and source chapter describe four metrics and present the framework as silent on rework. DORA's current guide includes deployment rework rate as its fifth metric. A team using the chapter's calculations can otherwise label its dashboard as covering the entire current framework. [DORA module](../../src/dora_metrics.rs) · [DORA's current definitions](https://dora.dev/guides/dora-metrics/)
- **Action.** Identify the four measures as the model implemented from chapter 2.10. Qualify the claim about rework and name the fifth metric in the scope note. A fifth calculation would require its own deliberate chapter/spec change.
- **Acceptance.** The rustdoc and discovery guidance tell a reader which four functions are available and where the current five-metric definition differs. Existing formulas and examples continue to pass.

### 11 · P3 · Correct the performance guidance for collection inputs

- **Evidence.** The benchmark guide describes formulas as allocation-free except for APIs returning a vector. `bus_factor` returns `Option<usize>`, copies its input into a vector, and sorts it. The benchmark embeds a three-element constant input in a group of unrelated formulas, so its timing cannot tell a consumer how cost scales with team size. [Benchmark guide](../../BENCHMARKS.md) · [Bus factor](../../src/documentation_and_knowledge_metrics.rs) · [Harness](../../benches/metrics.rs)
- **Action.** Document the copy, O(n) auxiliary space and O(n log n) worst-case time. Add a dedicated size-parameterized Criterion case if reporting performance of this API. Prepare representative inputs outside the timed loop, obscure them from constant folding, and retain the function's own copy in the measurement.
- **Acceptance.** The guide accurately describes allocations. A benchmark run reports separately named bus-factor cases at several input sizes. Any proposed optimization preserves ordering, threshold, empty-input, and caller-input behavior and includes comparable before/after results.

## Delivery order

Start with tasks 01 and 02. Task 09 can land with 02 because the package will then carry a usable citation file. Complete 03 before the next tagged publication. Prioritize 04 before integrating the crate into alerting or elapsed-time dashboards. Tasks 05 through 08 make the verification and consumer contracts stronger. Tasks 10 and 11 can ship independently. For changes to public behavior, follow the existing stability policy and update the spec, rustdoc, inline tests, and release notes together.
