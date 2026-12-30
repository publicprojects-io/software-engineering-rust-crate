# Changelog

All notable changes to this project are documented here. This project follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and Semantic
Versioning.

## [Unreleased]

## [1.2.0] - 2026-12-30

### Added

- Checked integer helpers `flow_framework::checked_flow_load_from_items` and
  `code_complexity::checked_cyclomatic_complexity`, plus wider intermediate
  arithmetic in `code_complexity::cyclomatic_complexity` and
  `maturity_model::average_maturity_level`.
- Deterministic spec and agent-index synchronization (`bin/sync-specs`),
  package-content and `CITATION.cff` verification (`bin/check-package`), and
  release tag/changelog/digest verification (`bin/check-release-tag`).
- Size-parameterized Criterion benchmarks for
  `documentation_and_knowledge_metrics::bus_factor` and expanded boundary,
  overflow, and property-based tests.
- Post-quantum cryptography inventory and dependency controls per
  `spec/post-quantum-cryptography/index.md`: cryptographic inventory in
  `SECURITY.md`, explicit `ring` ban in `deny.toml`, and runtime dependency
  guard in `bin/check-structure`.
- Consolidated prioritized `tasks.md` backlog replacing historical
  `docs/audits/` reports.

### Changed

- Upgraded the pinned Rust toolchain to 1.101.0 and raised the MSRV to Rust
  1.99 (N-2).
- Updated the Creative Commons license alternative to `CC-BY-SA-4.0` across
  `Cargo.toml`, `LICENSE.md`, `LICENSES/`, `spec/licenses/index.md`,
  `CITATION.cff`, `README.md`, `llms.txt`, and `llms.json`.
- Shipped `LICENSES/**/*`, `CITATION.cff`, `AGENTS.md`, `llms.txt`, and
  `llms.json` in the crate archive while excluding historical audit docs.
- Upgraded `criterion` dev-dependency to `0.8` and refreshed pinned GitHub
  Actions workflow SHAs.
- Clarified `error_budget::error_budget_burn_rate` full-period consumption vs.
  windowed burn-rate multipliers, defined disjoint stage attribution in
  `cycle_time`, documented the four-metric Chapter 2.10 scope in
  `dora_metrics`, and updated the `README.md` Money example to use the crate's
  `software_engineering::rusty_money` re-export.
- Hardened `.github/workflows/release.yml` to bind git tag, manifest version,
  changelog entry, and archive SHA-256 digest across jobs and retries.

### Fixed

- Reconciled `supply-chain/config.toml` first-party policy and locked
  dependency exemptions for `cargo vet --locked --frozen`.
- Fixed `CITATION.cff` YAML quoting, canonical repository URL, version, and
  CFF 1.2 SPDX license list.
- Fixed `.github/workflows/mutation.yml` argument forwarding (`-- --locked`)
  and removed the overly broad `escaped_defects` mutation exclusion.
- Fixed truncated spec summaries, missing constants/enum variants in `spec/`
  and `API.md`, trailing commas in source paths, and `locales/en-001/topics/`
  book references.

## [1.1.1] - 2026-11-19

### Added

- A 100% coverage gate powered by `cargo-llvm-cov`.
- User guides, runnable examples, security policy, stability policy, roadmap,
  API index, architecture notes, and dependency documentation.
- docs.rs metadata and package-status badges.
- Property, mutation, fuzz, benchmark, CodeQL, and supply-chain verification.
- Reproducible release packaging with an SBOM, checksums, and provenance
  attestations.

### Changed

- The default Rust toolchain now matches the declared Rust 1.98 MSRV.

## [1.1.0] - 2026-11-17

### Added

- Coverage and benchmark command wrappers.
- Contributor and AI-agent guidance.

### Changed

- Financial modules demonstrate direct `rusty-money` usage rather than thin
  wrapper APIs.

## [1.0.0] - 2026-11-17

### Added

- Initial stable release with 29 specification-driven metrics modules.

[Unreleased]: https://github.com/publicprojects-io/software-engineering-rust-crate/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/publicprojects-io/software-engineering-rust-crate/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/publicprojects-io/software-engineering-rust-crate/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/publicprojects-io/software-engineering-rust-crate/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/publicprojects-io/software-engineering-rust-crate/releases/tag/v1.0.0
