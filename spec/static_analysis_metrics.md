# `static_analysis_metrics` — Static Analysis and Code Smell Metrics

Rust module: [`src/static_analysis_metrics.rs`](../src/static_analysis_metrics.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/04-04-static-analysis-and-code-smell-metrics.md`

## Formula

```text
Findings per KLOC = findings / (lines_of_code / 1000)

Severity-weighted score = Σ (count × severity_weight)
    Critical = 5, Major = 3, Minor = 1
```

## Public API

### `FindingSeverity`

```rust
pub enum FindingSeverity {
    Critical,
    Major,
    Minor,
}
```

Severity classification for a static-analysis finding.

- `Critical` — A finding with severe, direct risk (e.g. a likely defect or security exposure).
- `Major` — A finding with meaningful but non-severe risk.
- `Minor` — A trivial, mostly stylistic finding.

### `severity_weight`

```rust
pub fn severity_weight(severity: FindingSeverity) -> f64
```

The fixed weight applied to a finding of a given severity in [`severity_weighted_finding_score`]: Critical = 5.0, Major = 3.0, Minor = 1.0 — the same weighting convention this crate uses for escaped defects, so a spike in trivial findings can't visually swamp a smaller but more consequential rise in critical ones.

Returns: The fixed weight for that severity.

### `findings_per_kloc`

```rust
pub fn findings_per_kloc(findings: f64, lines_of_code: f64) -> Option<f64>
```

Findings per thousand lines of code (KLOC) — a normalized density that resists the "the codebase just got bigger" confound a raw finding count has.

Returns: The finding density per KLOC, or `None` if `lines_of_code` is zero.

### `severity_weighted_finding_score`

```rust
pub fn severity_weighted_finding_score(counts: &[(FindingSeverity, f64)]) -> f64
```

A severity-weighted static-analysis finding score, so a spike in trivial findings cannot visually swamp a smaller rise in critical ones.

Returns: The severity-weighted score. An empty slice sums to `0.0`.

## Sources

- Chapter 4.4, Static analysis and code smell metrics.

Topic doc: software-engineering-metrics/locales/en-001/topics/04-04-static-analysis-and-code-smell-metrics.md
