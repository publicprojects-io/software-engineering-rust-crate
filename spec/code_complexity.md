# `code_complexity` — Code Complexity Metrics

Rust module: [`src/code_complexity.rs`](../src/code_complexity.rs)

Source chapter: `software-engineering-metrics/locales/en-001/topics/04-01-code-complexity-metrics.md`

## Formula

```text
Cyclomatic complexity = edges - nodes + 2

edges = control-flow graph edges
nodes = control-flow graph nodes
```

## Public API

### `cyclomatic_complexity`

```rust
pub fn cyclomatic_complexity(edges: i64, nodes: i64) -> i64
```

`McCabe` cyclomatic complexity: independent paths through control flow.

Returns: The cyclomatic complexity score (an integer; can be negative for a malformed or disconnected graph, which the caller should treat as invalid input).

### `checked_cyclomatic_complexity`

```rust
pub fn checked_cyclomatic_complexity(edges: i64, nodes: i64) -> Option<i64>
```

Checked `McCabe` cyclomatic complexity: computes `edges - nodes + 2` in widened `i128` arithmetic and returns `None` if the result cannot be represented as an `i64`.

Returns: `Some(edges - nodes + 2)` when the exact mathematical value fits in `i64`, or `None` if it falls below `i64::MIN` or above `i64::MAX`.

## Sources

- Chapter 4.1, Code complexity metrics.
- `McCabe`, Thomas J., "A Complexity Measure," *IEEE Transactions on
  Software Engineering* (1976).

Topic doc: software-engineering-metrics/locales/en-001/topics/04-01-code-complexity-metrics.md
