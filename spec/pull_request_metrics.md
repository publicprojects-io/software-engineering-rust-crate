# `pull_request_metrics` — Pull Request and Code Review Metrics

Rust module: [`src/pull_request_metrics.rs`](../src/pull_request_metrics.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/02-09-pull-request-and-code-review-metrics.md`

## Formula

```text
Time to first review        = t(first substantive comment or approval) - t(opened)
Reviewer load concentration = max(reviews per reviewer) / mean(reviews per reviewer)
```

## Public API

### `time_to_first_review`

```rust
pub fn time_to_first_review(opened_at: f64, first_response_at: f64) -> f64
```

Time to first review: the interval from a pull request being opened to a reviewer's first substantive comment or approval.

Returns: The elapsed time between opening and first review response, in the same unit as the inputs.

### `reviewer_load_concentration_ratio`

```rust
pub fn reviewer_load_concentration_ratio(reviews_per_reviewer: &[f64]) -> Option<f64>
```

Reviewer load concentration ratio: the busiest reviewer's review count divided by the mean review count across all reviewers.

Returns: `Some(ratio)` where `ratio` is the maximum value divided by the mean of `reviews_per_reviewer`; `None` when the slice is empty or the mean is zero (ratio undefined). A ratio near `1.0` indicates evenly distributed review load; a high ratio indicates concentration on a small number of people.

## Sources

- Chapter 2.9, Pull request and code review metrics.

Topic doc: software-engineering-metrics/locales/en-001/topics/02-09-pull-request-and-code-review-metrics.md
