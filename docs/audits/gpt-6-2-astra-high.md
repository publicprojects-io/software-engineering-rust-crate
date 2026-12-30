**Hold the next publication until the dependency review passes and the crate ships all seven license texts.** The calculation library passed its build, lint, documentation, and coverage checks. The release package and dependency ledger each have a reproducible defect.

The [production-readiness audit](docs/audits/production-readiness-2026-11-25.md) contains **11 prioritized coding tasks**, each with evidence, affected files, and acceptance criteria.

| Priority | Finding | Recommended action |
|---|---|---|
| P1 | The verified `.crate` omits all seven license texts linked by `LICENSE.md` and the citation file linked by the README. | Fix the package allowlist and check links against the extracted archive in CI. |
| P1 | Frozen `cargo vet` reports four dependency versions missing review coverage and a first-party policy entry that still covers 1.1.1. | Reconcile the ledger with the 1.1.2 lockfile and verify it in connected CI. |
| P1 | The release workflow attests one archive and republishes from a fresh checkout. It checks neither tag-to-manifest agreement nor registry-to-attestation digest equality. | Verify the version before creating release assets and verify the digest before declaring publication successful. |
| P1 for dashboard use | The error-budget function reports the fraction spent. In the audit example, `0.05` of a monthly budget spent in one hour corresponds to **36× hourly burn**. Cycle-time inputs can also count post-approval testing twice. | Document observation windows and disjoint stage boundaries with executable examples. [Google SRE burn-rate definition](https://sre.google/workbook/alerting-on-slos/) |

The audit also reproduces a README Money example that fails in a fresh consumer, integer overflow that panics in debug and wraps in release, and a mutation filter that suppresses two meaningful severity-weight changes. A targeted mutation run confirmed the existing tests catch both once the filter is removed.

**Verified locally:** all 141 unit and property tests and 103 doctests passed on Rust 1.98, 1.99, and 1.100. The coverage gate reached 100% of reported functions, lines, and regions. Hosted release execution, a fresh online advisory scan, and the full fuzz and mutation campaigns remain unverified. The audit report was the only project file I added.