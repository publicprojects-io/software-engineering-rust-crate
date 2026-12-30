# Specifications

Each file here is the single-source-of-truth contract for one `src/*.rs`
module: its formula, its public function/enum signatures, and the
source chapter it implements. `src/<name>.rs`'s `## Formula` doc-comment
section must match `spec/<name>.md`'s `## Formula` section; if you
change one, change the other in the same commit.

These files are deterministically generated from each module's rustdoc
(`//!` module doc and `///` item docs) by `bin/sync-specs --write` and
verified by `bin/check-specs` — they are a structured *view* of the
implementation's contract, not hand-maintained prose. Source chapter paths
reference `software-engineering-metrics/locales/en-001/topics/` (verified
at book commit `f422155d234adf15cf233b42185dada9a1c186cd`; offline builds
do not require a sibling checkout). If a module's formula, constants, enum
variants, function signatures, or sources change, run
`bin/sync-specs --write` rather than editing `spec/*.md` by hand.

A few modules (`technical_debt`, `return_on_investment`, `unit_economics`)
additionally show, in their own "Money" section below, how to combine
their plain-`f64` functions with
[`rusty-money`](https://crates.io/crates/rusty-money)'s `Money` type
directly — calling `Money`'s own `add`/`sub`/`mul`/`div` inline, not
through a wrapper function this crate provides. No function's signature
in this crate takes or returns a `rusty_money` type.

## Flow metrics

- [`flow_framework`](flow_framework.md) — flow velocity, flow distribution, flow time, flow load, Little's law, flow efficiency
- [`cycle_time`](cycle_time.md) — the five-stage cycle-time breakdown (coding, pickup, review, test, deploy)
- [`queueing_theory`](queueing_theory.md) — utilization and queue stability
- [`lean_value_stream_metrics`](lean_value_stream_metrics.md) — percent complete and accurate, rolled throughput yield, takt time
- [`pull_request_metrics`](pull_request_metrics.md) — time to first review, reviewer load concentration
- [`dora_metrics`](dora_metrics.md) — four-metric Chapter 2.10 DORA model: deployment frequency, lead time for changes, change failure rate, recovery time (excludes DORA's newer fifth metric, deployment rework rate)

## Developer experience

All five SPACE dimensions (chapter 3.1) have their own dedicated module:

- [`space_framework`](space_framework.md) — the five SPACE dimensions and coverage checks
- [`developer_experience_metrics`](developer_experience_metrics.md) — focus time, survey response rate
- [`satisfaction_metrics`](satisfaction_metrics.md) — eNPS-style satisfaction score, satisfaction trend
- [`performance_metrics`](performance_metrics.md) — converging-signal count, sufficient converging evidence
- [`activity_metrics`](activity_metrics.md) — commit-splitting gaming signal, activity rate as context only
- [`communication_metrics`](communication_metrics.md) — cross-team dependency resolution time, time to first contribution

## Code and quality

- [`code_complexity`](code_complexity.md) — McCabe cyclomatic complexity
- [`test_effectiveness`](test_effectiveness.md) — test coverage, mutation kill rate
- [`code_churn`](code_churn.md) — code churn, hotspot score
- [`technical_debt`](technical_debt.md) — debt carrying cost, with a direct Money usage example
- [`static_analysis_metrics`](static_analysis_metrics.md) — findings per KLOC, severity-weighted finding score
- [`documentation_and_knowledge_metrics`](documentation_and_knowledge_metrics.md) — bus factor and bus-factor risk check

## Product and business

- [`escaped_defects`](escaped_defects.md) — escaped defect rate, severity-weighted score
- [`feature_adoption`](feature_adoption.md) — initial adoption, retained adoption
- [`unit_economics`](unit_economics.md) — unit cost, cost-component split, with a direct Money usage example
- [`return_on_investment`](return_on_investment.md) — ROI and ROI as a range, with a direct Money usage example
- [`customer_and_business_outcome_metrics`](customer_and_business_outcome_metrics.md) — net revenue retention, honestly-scoped outcome claims

## Reliability, operations, and security

- [`error_budget`](error_budget.md) — error budget and burn rate
- [`incident_metrics`](incident_metrics.md) — MTTD, MTTA, MTTR, mean duration
- [`on_call_metrics`](on_call_metrics.md) — on-call paging concentration
- [`vulnerability_management`](vulnerability_management.md) — severity levels, vulnerability time-to-remediate

## AI-assisted development

- [`ai_assisted_development`](ai_assisted_development.md) — net cycle-time change, genuine vs false productivity gain

## Metrics programs

- [`maturity_model`](maturity_model.md) — minimum and average maturity scoring across dimensions
