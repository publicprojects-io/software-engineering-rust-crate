# `escaped_defects` — Escaped Defect Rate and Quality Escapes

Rust module: [`src/escaped_defects.rs`](../src/escaped_defects.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/05-01-escaped-defect-rate-and-quality-escapes.md`

## Formula

```text
Escaped defect rate (%) = escaped defects / (escaped defects + caught defects) × 100
Severity-weighted score  = critical × 5 + major × 3 + minor × 1
```

## Public API

### `CRITICAL_WEIGHT`

```rust
pub const CRITICAL_WEIGHT: f64 = 5.0;
```

Weight applied to a critical-severity escaped defect in [`severity_weighted_escaped_defect_score`].

### `MAJOR_WEIGHT`

```rust
pub const MAJOR_WEIGHT: f64 = 3.0;
```

Weight applied to a major-severity escaped defect in [`severity_weighted_escaped_defect_score`]. See [`CRITICAL_WEIGHT`].

### `MINOR_WEIGHT`

```rust
pub const MINOR_WEIGHT: f64 = 1.0;
```

Weight applied to a minor-severity escaped defect in [`severity_weighted_escaped_defect_score`]. See [`CRITICAL_WEIGHT`].

### `escaped_defect_rate_percent`

```rust
pub fn escaped_defect_rate_percent(escaped_defects: f64, caught_defects: f64) -> Option<f64>
```

Escaped defect rate: the percentage of all found defects that escaped to production rather than being caught first.

Returns: The escaped defect rate as a percentage, or `None` if both counts are zero.

### `severity_weighted_escaped_defect_score`

```rust
pub fn severity_weighted_escaped_defect_score(critical: f64, major: f64, minor: f64) -> f64
```

A severity-weighted escaped-defect score, so a spike in minor issues cannot visually swamp a smaller rise in critical ones.

Returns: The severity-weighted score.

## Sources

- Chapter 5.1, Escaped defect rate and quality escapes.

Topic doc: software-engineering-metrics/locales/en-001/topics/05-01-escaped-defect-rate-and-quality-escapes.md
