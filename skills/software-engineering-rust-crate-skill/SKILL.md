---
name: software-engineering-rust-crate-skill
description: Use the `software-engineering` Rust crate (29 std-only modules of pure functions for software-engineering metrics: DORA, flow and cycle time, SPACE and DevEx, pull requests, code churn and complexity, technical debt, test effectiveness, vulnerability management, error budgets and incidents, queueing theory, ROI and unit economics, AI-assisted development, metrics maturity). Trigger when someone wants to compute or explain one of these metrics from raw numbers, pick the right module, interpret an `Option::None`, or write Rust code against the crate. Not for changing the crate's source; use software-engineering-rust-crate-maintainer-skill for that.
---

# software-engineering-rust-crate-skill: using the `software-engineering` crate

`software-engineering` (crates.io, 1.1.x, edition 2024, MSRV 1.99) turns the
chapters of the book *Software Engineering Metrics* into tested, documented
functions. One module per topic, 29 in all; modules do not depend on each
other, do no I/O, and have no notion of time: the caller passes durations,
counts and percentages as plain `f64`.

## Install and first call

```toml
[dependencies]
software-engineering = "1"
```

```rust
use software_engineering::dora_metrics::change_failure_rate_percent;
use software_engineering::return_on_investment::roi;

let before = change_failure_rate_percent(25.0, 100.0).unwrap(); // 25.0
let after = change_failure_rate_percent(8.0, 100.0).unwrap();   // 8.0
let benefit = 100.0 * (before - after) / 100.0 * 12_000.0;      // 204_000
let r = roi(benefit, 150_000.0).unwrap();                       // 0.36
```

Runnable examples in a checkout: `cargo run --example basic_usage`,
`combining_metrics`, `devex_roi`.

## Reading results

- Functions return `Option<f64>`; `None` means a denominator was zero. Handle it
  (omit the row, show "n/a"); do not unwrap on real data.
- Functions that cannot be undefined (plain subtraction such as `flow_time`)
  return a bare value. A few use small `Copy` enums (a SPACE dimension, a
  vulnerability severity) or integers (McCabe cyclomatic complexity).
- Ratios such as ROI are fractions (0.36 = 36%); `*_percent` functions return 0-100.
- No input validation: counts are trusted.

## Money

No public function takes or returns a `rusty_money` type. For currency, import
the crate-root re-export `software_engineering::rusty_money::{Money, iso}` (or
depend on `rusty-money` directly), build `Money` yourself, and convert with
`to_f64_lossy()` when you hand an amount to `return_on_investment::roi` and
friends. `technical_debt`, `unit_economics` and `return_on_investment` each have
a `## Money` doctest showing the pattern (use integer literals with
`Money::mul`/`div`, not `12.0`).

## Finding a module

Module index by theme: `README.md` ("Module index by theme") and the crate-level
docs in `src/lib.rs`. Files in `src/` are the module names, for example
`dora_metrics`, `cycle_time`, `flow_framework`, `lean_value_stream_metrics`,
`space_framework`, `developer_experience_metrics`, `pull_request_metrics`,
`code_churn`, `code_complexity`, `static_analysis_metrics`, `test_effectiveness`,
`escaped_defects`, `technical_debt`, `incident_metrics`, `error_budget`,
`on_call_metrics`, `vulnerability_management`, `queueing_theory`,
`feature_adoption`, `satisfaction_metrics`, `ai_assisted_development`,
`maturity_model`, `unit_economics`, `return_on_investment`.
Each module's rustdoc has Formula, Why it matters, a runnable Example,
Pitfalls and Sources. `spec/<module>.md` is the exact contract (signatures,
formula, zero-guard behavior). `API.md` indexes the public API.

## Docs

| Need | Read |
| --- | --- |
| Guided start | `GETTING_STARTED.md` |
| Crate design | `ARCHITECTURE.md`, `STABILITY.md` (semver promise) |
| Alternatives | `COMPARE.md`; questions in `FAQ.md`, terms in `GLOSSARY.md` |
| Performance and coverage | `BENCHMARKS.md`, `COVERAGE.md` |
| Dependencies and supply chain | `DEPENDENCIES.md`, `supply-chain/` |
| Licenses (any one of seven) | `LICENSE.md`, `LICENSES/` |

## Troubleshooting

- **`None` returned**: zero denominator; check argument order in `# Arguments`.
- **Percent vs fraction confusion**: read the function's `# Returns`.
- **Float equality in tests**: use a tolerance (`(a - b).abs() < 1e-9`).
- **Metric missing**: it is not in the crate; see `ROADMAP.md`.
