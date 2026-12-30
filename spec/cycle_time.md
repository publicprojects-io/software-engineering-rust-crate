# `cycle_time` — Cycle Time and Its Components

Rust module: [`src/cycle_time.rs`](../src/cycle_time.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/02-06-cycle-time-and-its-components.md`

## Formula

```text
Cycle time = coding + pickup + review + test + deploy

Disjoint stage partition (attribute each elapsed interval to exactly one stage):
coding  = first commit → pull request opened
pickup  = pull request opened → first review
review  = first review → approval
test    = post-approval automated/manual verification (approval → verification complete)
deploy  = post-verification release rollout (verification complete → production;
          or approval → production when no separate post-approval test stage exists)
```

## Public API

### `cycle_time`

```rust
pub fn cycle_time(coding: f64, pickup: f64, review: f64, test: f64, deploy: f64) -> f64
```

Cycle time: the sum of a change's five named engineering stages.

Returns: The total cycle time, in whatever unit the stage durations are expressed.

### `stage_percent_of_cycle`

```rust
pub fn stage_percent_of_cycle(stage_duration: f64, total_cycle_time: f64) -> Option<f64>
```

A single stage's share of total cycle time, as a percentage.

Returns: `Some(percentage)` (e.g. `30.0` for 30%), or `None` when `total_cycle_time` is zero.

## Sources

- Chapter 2.6, "Cycle time and its components."

Topic doc: software-engineering-metrics/locales/en-001/topics/02-06-cycle-time-and-its-components.md
