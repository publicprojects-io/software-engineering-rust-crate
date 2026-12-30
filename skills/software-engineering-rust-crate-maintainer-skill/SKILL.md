---
name: software-engineering-rust-crate-maintainer-skill
description: Maintain the `software-engineering` Rust crate itself (publicprojects-io/software-engineering-rust-crate): add or change a metric module, keep src/, spec/, README, lib.rs index and AI-discovery files in sync, pass bin/ci (structure, spec-drift, clippy, tests, docs), and release. Use whenever editing src/, spec/, Cargo.toml, CI workflows or preparing a release here. Not for callers of the crate; use software-engineering-rust-crate-skill for that.
---

# software-engineering-rust-crate-maintainer-skill

**`AGENTS.md` is canonical** (`CLAUDE.md` supplements it). `spec/` is the source
of truth: where a file disagrees with the spec, fix the file or change the spec on
purpose in the same commit. The repo also carries a step-by-step project skill,
`.claude/skills/add-metrics-module/SKILL.md`; use it for the recurring task of
adding a module.

## Layout

| Path | Contents |
| --- | --- |
| `src/*.rs` | one file per topic (29) plus `lib.rs`; tests are inline (`#[cfg(test)] mod tests`); there is no `tests/` directory |
| `spec/<module>.md`, `spec/README.md` | one contract per module: `## Formula` and a `### \`fn\`` heading per public item |
| `bin/` | `ci`, `check-structure`, `check-specs`, `sync-specs`, `check-package`, `check-release-tag`, `test`, `test-coverage`, `test-benchmarks`, `make-ci-minimum-supported-rust-version` |
| `examples/`, `benches/`, `fuzz/` | runnable examples, criterion, cargo-fuzz |
| `supply-chain/`, `deny.toml` | cargo-vet and cargo-deny config |
| `llms.txt`, `llms.json` | AI-discovery files |
| Top-level guides | `API.md`, `ARCHITECTURE.md`, `STABILITY.md`, `ROADMAP.md`, `COVERAGE.md`, `BENCHMARKS.md`, `DEPENDENCIES.md`, `COMPARE.md`, `FAQ.md`, `GLOSSARY.md`, `GETTING_STARTED.md` |
| `.github/workflows/` | `ci`, `quality`, `security`, `codeql`, `fuzz`, `mutation`, `release` (tag `vX.Y.Z`) |

## Build, test, lint

```sh
cargo build
cargo test                        # unit tests + doctests; `cargo test dora_metrics::` for one module
cargo clippy --all-targets        # deny(clippy::pedantic) and deny(missing_docs) in lib.rs
cargo doc --no-deps
make ci                           # = bin/ci: fmt --check, bin/check-structure, bin/check-specs, cargo check, clippy -D warnings, tests, doctests, doc (-D warnings)
make test-coverage                # cargo-llvm-cov; a 100% gate
make ci-minimum-supported-rust-version   # MSRV 1.99
make test-benchmarks              # criterion; just has equivalent recipes (just ci, coverage, msrv)
```

`bin/check-structure` requires `pub mod` lines in `src/lib.rs` to be alphabetical
and exactly match the file set in `src/` and `spec/`. `bin/check-specs` fails on
"formula drift" (the spec's `## Formula` block must equal the module doc's) and
"public API drift" (every `pub fn`/`pub enum` needs a matching `### \`name\``
heading, in order, with a matching signature). Edit the spec and the code together.

## Module doc and test conventions

Every module doc follows: title, prose, `## Formula` (text block), `## Why it
matters`, `## Example` (runnable), `## Pitfalls`, `## Sources` (chapter numbers),
and a `Topic doc:` line. Each public function gets a one-line summary,
`# Arguments`, `# Returns`, `# Examples`, and `#[must_use]` if pure. Return
`Option<_>` wherever a denominator can be zero. Tests: compare computed floats
with `(a - b).abs() < 1e-9`, never `assert_eq!`; doctests may use exact
`assert_eq!`. A `usize as f64` cast needs a justified one-line
`#[allow(clippy::cast_precision_loss)]`. Use `f64::total_cmp` for sorting.

## Adding a module

1. Read the source chapter in the sibling `software-engineering-metrics` repo
   (`locales/en-001/topics/<NN>-<NN>-<slug>.md` at commit
   `f422155d234adf15cf233b42185dada9a1c186cd`); synthesize the formula.
2. `pub mod <name>;` in `src/lib.rs` (alphabetical) plus its themed doc index and
   the README "Module index by theme".
3. Write `src/<name>.rs`, run `bin/sync-specs --write` to regenerate
   `spec/<name>.md`, `llms.json`, and `API.md`, and update `spec/README.md` and
   `llms.txt`; update the module count wherever stated.
4. `make ci`.

## Money convention

No `_money` wrapper functions and no `rusty_money` types in public signatures. A
financial module shows a `## Money` doctest using `rusty_money::{Money, iso}`
directly and `to_f64_lossy()`. `rusty-money` is the one dependency; adding another
needs the user's approval.

## Release

Current version 1.2.0; `CHANGELOG.md` follows Keep a Changelog and semver
(`STABILITY.md`: additive in minor, deprecate before removal). Bump `Cargo.toml`
and `Cargo.lock`, add the changelog section, align `CITATION.cff` and the README
install line, run `make ci`, `make test-coverage`, MSRV. A `vX.Y.Z` tag triggers
`release.yml` (tests, `cargo package --locked`, CycloneDX SBOM, checksums,
provenance, then `cargo publish --locked`). Tagging and publishing are outward,
irreversible actions: get explicit maintainer authorization. Report security
issues per `SECURITY.md`.

## Pitfalls

- Several sessions share the checkout; run `git status -sb` first and keep
  `Cargo.lock` and `fuzz/Cargo.lock` noise out of unrelated commits.
- `mutants.out*` directories are gitignored mutation-testing output.
