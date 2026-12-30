# Tasks

Prioritized backlog consolidated from the November 2026 repository audits
(quality, supply chain, benchmarks, and the 2026-11-25 production-readiness
audit). Historical `docs/audits/` reports have been retired into this living
task list so open work, completed gates, and deliberate non-goals stay in one
place.

## Assessment and advice

The library implementation (29 independent `std`-only modules, 72 public
functions/constants/enums, 100% region/function/line coverage, pedantic Clippy,
and warning-denied rustdoc) is production-ready for embedding chapter-defined
software-engineering calculations in reporting pipelines.

All local engineering blockers from the November 2026 audits—including package
contents (`LICENSES/**/*` and `CITATION.cff`), CFF 1.2 schema validity,
`cargo-vet` reconciliation, release tag/digest binding, operational metric
clarifications (`error_budget`, `cycle_time`, `dora_metrics`), checked integer
helpers (`flow_framework`, `code_complexity`), mutation-filter repair,
deterministic spec/index synchronization, consumer Money re-export usage,
size-parameterized `bus_factor` benchmarks, `CC-BY-SA-4.0` licensing,
post-quantum cryptography inventory/policy enforcement, and workflow/dev-dep
updates—are now implemented and verified locally.

What remains falls into two categories:

1. **Connected CI and release verification** that cannot be proved from an
   offline local checkout (tagged GitHub Actions release run, registry checksum
   vs. provenance attestation agreement, fresh online RustSec advisory fetch,
   connected `cargo vet --locked`, and full scheduled mutation/fuzz campaigns).
2. **Ongoing supply-chain and maintainer-controlled work** (replacing
   version-specific `cargo-vet` exemptions with full third-party audits, and
   optional external promotion).

## Remaining tasks (prioritized)

### P1 — Release and connected verification

- [ ] **Execute and verify the `v1.2.0` release workflow in GitHub Actions.**
  Push the `v1.2.0` tag (only with explicit maintainer authorization) and
  confirm `.github/workflows/release.yml` passes end-to-end: tag-to-manifest
  check, `bin/check-package` on the unpacked `.crate`, CycloneDX SBOM,
  `SHA256SUMS`, GitHub build-provenance attestation (`actions/attest-build-provenance`),
  and `crates.io` sparse-index SHA-256 digest verification against the attested
  archive.
- [ ] **Verify a fresh online advisory and vetting check in connected CI.**
  Confirm `.github/workflows/security.yml` passes with a live RustSec advisory
  database (`cargo audit`), live `cargo deny`, and connected `cargo vet --locked`
  against the committed `Cargo.lock`.
- [ ] **Confirm hosted GitHub CI matrix green on `main`.**
  Verify Linux, macOS (`arm64`), Windows (`x64`), MSRV (`1.99`, `1.100`),
  nightly, 100% coverage, CodeQL, and `quality.yml` (typos, markdownlint,
  yamllint, shellcheck, lychee, cargo-machete, cargo-sort, cargo-semver-checks)
  on hosted runners.

### P2 — Continuous verification and supply-chain hardening

- [ ] **Run and archive a full `v1.2.0` mutation campaign.**
  Execute `cargo mutants --profile mutants --jobs 2 -- --locked` (or trigger
  `.github/workflows/mutation.yml`) and record the completed campaign totals
  alongside `mutants.out/outcomes.json`, git revision, and `cargo-mutants`
  version in `COVERAGE.md`.
- [ ] **Run the full nightly libFuzzer campaign.**
  Trigger `.github/workflows/fuzz.yml` (`cargo +nightly fuzz run public_api -- -max_total_time=300`)
  after the integer-width and checked-helper updates to confirm no panics or
  regressions across full native integer domains.
- [ ] **Replace `cargo-vet` exemptions with attributable audits.**
  Gradually audit dependencies currently listed under `[[exemptions.*]]` in
  `supply-chain/config.toml`, prioritizing the runtime dependency tree
  (`rusty-money`, `rust_decimal`, `num-traits`, `arrayvec`, `autocfg`) before
  dev-only test/benchmark dependencies.

### P3 — Maintainer-controlled community and promotion (optional)

- [ ] **Announce `v1.2.0` on Rust community channels.**
  Optional maintainer editorial actions: post to `users.rust-lang.org`, submit
  to *This Week in Rust* and `awesome-rust`, or publish a walkthrough blog post
  / project page.
- [ ] **Evaluate optional identity proofs (`cargo-crev` / `cargo-vet` publisher proofs).**
  Requires maintainer cryptographic identity keys and editorial approval.

## Completed tasks (verified in repository)

### 2026-11-25 production-readiness audit (all 11 tasks)

- [x] **01 (P1) — Reconcile locked dependency review:** Set
  `[policy.software-engineering] audit-as-crates-io = false` and updated
  `supply-chain/config.toml` exemptions so `cargo vet --locked --frozen` passes
  cleanly (including the `criterion 0.8` upgrade).
- [x] **02 (P1) — Ship promised package files:** Anchored `Cargo.toml`
  `include` entries, included `LICENSES/**/*`, `CITATION.cff`, `AGENTS.md`,
  `llms.txt`, and `llms.json`, excluded `docs/`, and added `bin/check-package`
  to CI and `release.yml`.
- [x] **03 (P1) — Bind release tag, version, and archive digest:** Added
  `bin/check-release-tag` and hardened `.github/workflows/release.yml` to verify
  tag/manifest/changelog alignment, run contract checks and doctests, verify the
  unpacked archive, carry the SHA-256 digest into the `publish` job, and verify
  the published `crates.io` sparse-index checksum with idempotent retry support.
- [x] **04 (P1) — Make operational metrics unambiguous:** Documented
  full-period budget consumption vs. windowed burn-rate multipliers (e.g., 5% in
  1 hour = 36x burn) in `src/error_budget.rs` and `spec/error_budget.md`, and
  defined disjoint stage attribution with a 6-hour worked reconciliation in
  `src/cycle_time.rs` and `spec/cycle_time.md`.
- [x] **05 (P2) — Specify integer limits across build profiles:** Added
  `flow_framework::checked_flow_load_from_items` and
  `code_complexity::checked_cyclomatic_complexity`, widened intermediate
  arithmetic in `cyclomatic_complexity` (`i128`) and `average_maturity_level`
  (`u64`), expanded boundary/overflow tests, and widened integer decoding in
  `fuzz/fuzz_targets/public_api.rs`.
- [x] **06 (P2) — Restore mutation campaign evidentiary value:** Fixed
  `.github/workflows/mutation.yml` (`cargo mutants --profile mutants --jobs 2 -- --locked`),
  removed the overly broad `escaped_defects` mutation exclusion in
  `.cargo/mutants.toml`, and documented the verified mutant baseline in
  `COVERAGE.md`.
- [x] **07 (P2) — Make spec and agent indexes reproducible:** Implemented
  deterministic `bin/sync-specs` (`--check` / `--write`) covering formulas,
  constants, enum variants, signatures, complete summaries, `llms.json`,
  `API.md`, `rusty_money` re-export, and `locales/en-001/topics/` book paths.
- [x] **08 (P2) — Test installation instructions from a consumer crate:**
  Updated `README.md` to use `software_engineering::rusty_money::{Money, iso}`
  so single-dependency consumers compile cleanly out of the box.
- [x] **09 (P2) — Repair citation metadata and validate schema:** Fixed YAML
  quoting, canonical repository URL, version, and CFF 1.2 SPDX license list in
  `CITATION.cff`, validated automatically by `bin/check-package`.
- [x] **10 (P2) — State the edition of the DORA model:** Documented the
  four-metric Chapter 2.10 scope and noted DORA's newer fifth metric (deployment
  rework rate) in `src/dora_metrics.rs`, `spec/dora_metrics.md`, `README.md`,
  and `llms.txt`.
- [x] **11 (P3) — Correct performance guidance for collection inputs:**
  Documented `bus_factor`'s `O(n)` allocation and `O(n log n)` sort in
  `BENCHMARKS.md` and added size-parameterized Criterion benchmarks in
  `benches/metrics.rs`.

### Earlier November 2026 quality, security, and governance work

- [x] Added `CHANGELOG.md`, `SECURITY.md`, `ROADMAP.md`, `COMPARE.md`,
  `BENCHMARKS.md`, `COVERAGE.md`, `ARCHITECTURE.md`, `GETTING_STARTED.md`,
  `DEPENDENCIES.md`, `FAQ.md`, `GLOSSARY.md`, `STABILITY.md`, `API.md`,
  `.github/FUNDING.yml`, issue/PR/discussion templates, and three runnable
  `examples/`.
- [x] Established 100% region/function/line coverage enforcement
  (`bin/test-coverage`), property tests (`proptest`), Criterion benchmarks
  (`criterion 0.8`), libFuzzer target (`public_api`), CodeQL, Dependabot,
  `cargo-deny`, `cargo-vet`, `cargo-machete`, `cargo-geiger`, `cargo-sort`,
  `cargo-semver-checks`, `typos`, `markdownlint`, `yamllint`, `shellcheck`, and
  `lychee`.
- [x] Upgraded pinned toolchain to Rust `1.101.0` and MSRV to Rust `1.99`
  (verified across `1.99`, `1.100`, and `1.101.0`).
- [x] Updated the Creative Commons license alternative to `CC-BY-SA-4.0`
  across `LICENSES/`, `spec/licenses/index.md`, `LICENSE.md`, `Cargo.toml`,
  `CITATION.cff`, `README.md`, `llms.txt`, `llms.json`, and `bin/check-package`.
- [x] Implemented `spec/post-quantum-cryptography/index.md` controls:
  cryptographic inventory in `SECURITY.md` (honoring Rule 12 with no unverified
  claims), explicit `ring` ban in `deny.toml`, and stale-inventory guard
  (Rule 11) in `bin/check-structure`.
- [x] Updated all pinned GitHub Actions SHAs across `.github/workflows/*.yml`
  and bumped `criterion` to `0.8`.

## Rejected or superseded audit recommendations

Retained from the November 2026 backlog disposition so future audits do not
re-open settled architectural decisions:

| Recommendation | Disposition |
| --- | --- |
| Integration tests under `tests/` | Rejected: `AGENTS.md` requires inline unit tests; cross-module scenarios live in runnable `examples/`. |
| Snapshot/golden docs (`trycmd`) | Superseded by executable doctests and `-D warnings` rustdoc. |
| "Understanding the Math" per module | Superseded by each module's mandatory Formula, worked Example, Pitfalls, and Sources sections. |
| Interactive decision tree | Superseded by the themed module index and `FAQ.md`. |
| Case studies, worksheets, quizzes, certification | Rejected as original editorial content outside the source chapters. |
| `cargo-nextest` | Rejected: the test suite finishes in hundredths of a second. |
| `cargo-udeps` alongside `cargo-machete` | Superseded by stable `cargo-machete`. |
| `cargo-bloat`, binary code signing, `cargo-as`/`cargo-inst`/`cargo-synam` | Not applicable to a pure library crate with no binary artifact or unmaintained tool names. |
| `serde`, `f32`, `Decimal` wrappers, builders, `no_std`, blanket `const`/`#[inline]` | Rejected: explicit contract is `std`-only plain-`f64` functions and small `Copy` enums with direct `rusty_money` usage in caller code. |
| `cargo-readme`, `cargo-toml-lint`, `cargo-warn`, `cargo-generate`, `cargo-watch` | Superseded by curated `README.md`, `cargo sort --check`, `-D warnings`/pedantic Clippy, and existing repo templates. |
| Shared-runner benchmark regression gate | Superseded by diagnostic Criterion benchmarks; shared-runner timing is too noisy for a hard gate. |
