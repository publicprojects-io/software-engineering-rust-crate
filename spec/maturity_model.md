# `maturity_model` — Maturity Model for Engineering Metrics Programs

Rust module: [`src/maturity_model.rs`](../src/maturity_model.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/08-04-maturity-model-for-engineering-metrics-programs.md`

## Formula

```text
Honest overall score = minimum(governance, instrumentation, outcome balance,
                                cultural trust, continuous improvement)
(Average is computed alongside it only to make the gap visible.)
```

## Public API

### `MaturityDimension`

```rust
pub enum MaturityDimension {
    Governance,
    Instrumentation,
    OutcomeBalance,
    CulturalTrust,
    ContinuousImprovement,
}
```

One of the five maturity-model dimensions, in the chapter's own order.

- `Governance` — Whether every consequential metric has a named owner and a documented charter.
- `Instrumentation` — Whether metrics come from automated sources rather than self-report wherever possible.
- `OutcomeBalance` — The actual ratio of outcome-weighted to output-weighted metrics on primary dashboards.
- `CulturalTrust` — Whether rollout history has ever included a mishandled, punitive use of a metric, and how it was addressed.
- `ContinuousImprovement` — Whether the organization has a documented history of retiring metrics that stopped earning their keep.

### `minimum_maturity_level`

```rust
pub fn minimum_maturity_level(scores: &[u8]) -> Option<u8>
```

The minimum score across a set of per-dimension maturity levels — the chapter's recommended honest overall score.

Returns: The minimum level, or `None` if `scores` is empty.

### `average_maturity_level`

```rust
pub fn average_maturity_level(scores: &[u8]) -> Option<f64>
```

The arithmetic mean across a set of per-dimension maturity levels — the more flattering composite the chapter explicitly warns against using as the *overall* score. Kept here so callers can compute it alongside [`minimum_maturity_level`] and see the gap between the two.

Returns: The mean level as an `f64`, or `None` if `scores` is empty.

## Sources

- Chapter 8.4, Maturity model for engineering metrics programs.
- *Capability Maturity Model Integration (CMMI)*, Software Engineering
  Institute (structural inspiration).

Topic doc: software-engineering-metrics/locales/en-001/topics/08-04-maturity-model-for-engineering-metrics-programs.md
