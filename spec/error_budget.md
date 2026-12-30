# `error_budget` — SLIs, SLOs, and Error Budgets

Rust module: [`src/error_budget.rs`](../src/error_budget.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/06-01-slis-slos-and-error-budgets.md`

## Formula

```text
Error budget (minutes) = (100 − SLO%) / 100 × period days × 24 × 60
Budget spent fraction   = actual downtime / error budget
  (returned by `error_budget_burn_rate`; a full-period consumption ratio,
   NOT an observation-window burn multiplier)
Windowed burn multiplier = budget spent fraction × (SLO period / observation window)
Budget exhausted         when budget spent fraction ≥ 1.0
```

## Public API

### `error_budget_minutes`

```rust
pub fn error_budget_minutes(slo_percent: f64, period_days: f64) -> f64
```

The allowed downtime, in minutes, implied by an availability SLO over a given period.

Returns: The allowed downtime for the period, in minutes.

### `error_budget_burn_rate`

```rust
pub fn error_budget_burn_rate(actual_downtime_minutes: f64, budget_minutes: f64) -> Option<f64>
```

Fraction of the full-period error budget that has been spent.

Returns: The fraction of the full-period error budget spent, or `None` if `budget_minutes` is zero.

### `is_error_budget_exhausted`

```rust
pub fn is_error_budget_exhausted(actual_downtime_minutes: f64, budget_minutes: f64) -> Option<bool>
```

Whether the error budget is exhausted: burn rate at or above `1.0`.

Returns: `Some(true)` if the budget is exhausted or overspent, `Some(false)` otherwise, or `None` if `budget_minutes` is zero.

## Sources

- Chapter 6.1, SLIs, SLOs, and error budgets.
- Google SRE Workbook, "Alerting on SLOs"
  (<https://sre.google/workbook/alerting-on-slos/>).

Topic doc: software-engineering-metrics/locales/en-001/topics/06-01-slis-slos-and-error-budgets.md
