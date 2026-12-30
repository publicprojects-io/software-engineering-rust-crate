//! # Code Complexity Metrics
//!
//! **Cyclomatic complexity**, introduced by Thomas J. `McCabe` in 1976, counts
//! the number of independent paths through a piece of code's control flow:
//! each `if`, loop, and branch adds to the count. Code with more independent
//! paths through it is harder to fully test, harder to reason about, and,
//! in decades of empirical research, measurably more likely to contain
//! defects.
//!
//! ## Formula
//!
//! ```text
//! Cyclomatic complexity = edges - nodes + 2
//!
//! edges = control-flow graph edges
//! nodes = control-flow graph nodes
//! ```
//!
//! ## Why it matters
//!
//! Complexity metrics predict testing and defect difficulty; they do not
//! measure quality directly. For large teams they earn their keep as a
//! triage tool: a way to find, among thousands of files, the small subset
//! most likely to reward a closer look, not as a standalone verdict on code
//! quality.
//!
//! ## Example
//!
//! ```rust
//! use software_engineering::code_complexity::cyclomatic_complexity;
//!
//! // A straight-line function with no branches: 1 node, 0 back-edges
//! // beyond the single entry/exit edge — McCabe's minimum score is 1.
//! // Graph: 2 nodes (entry, exit), 1 edge: 1 - 2 + 2 = 1.
//! assert_eq!(cyclomatic_complexity(1, 2), 1);
//!
//! // A single `if` adds one more independent path: 3 edges, 3 nodes.
//! assert_eq!(cyclomatic_complexity(3, 3), 2);
//! ```
//!
//! ## Pitfalls
//!
//! - **Treating a complexity score as a direct quality verdict** — it
//!   measures one specific property, not overall code quality.
//! - **Decomposition gaming**: splitting a function to lower the score
//!   without genuinely simplifying anything, sometimes scattering the logic
//!   across more files and making it harder to follow.
//! - **Applying a universal threshold without calibrating to your own
//!   codebase** — a parser or rules engine may have legitimately higher
//!   baseline complexity than a typical CRUD service.
//! - **Using complexity metrics to individually evaluate engineers**
//!   invites gaming and misapplies a metric meant for triage, not judgement.
//!
//! ## Sources
//!
//! - Chapter 4.1, Code complexity metrics.
//! - `McCabe`, Thomas J., "A Complexity Measure," *IEEE Transactions on
//!   Software Engineering* (1976).
//!
//! Topic doc: software-engineering-metrics/locales/en-001/topics/04-01-code-complexity-metrics.md

/// `McCabe` cyclomatic complexity: independent paths through control flow.
///
/// `edges - nodes + 2`, computed using a widened `i128` intermediate so
/// representable results never overflow an intermediate subtraction. A
/// straight-line function with no branches scores 1 (the minimum); each
/// additional decision point (`if`, loop, `case` arm, and similar) adds one.
///
/// # Representable domain
///
/// Exact for all `(edges, nodes)` such that
/// `i128::from(i64::MIN) <= i128::from(edges) - i128::from(nodes) + 2 <= i128::from(i64::MAX)`.
/// Results outside `i64` wrap consistently across debug and release builds
/// via two's-complement truncation; callers needing full-domain overflow
/// detection should use [`checked_cyclomatic_complexity`].
///
/// # Arguments
///
/// * `edges` — number of edges in the control-flow graph.
/// * `nodes` — number of nodes in the control-flow graph.
///
/// # Returns
///
/// The cyclomatic complexity score (an integer; can be negative for a
/// malformed or disconnected graph, which the caller should treat as
/// invalid input).
///
/// # Examples
///
/// ```rust
/// use software_engineering::code_complexity::cyclomatic_complexity;
///
/// // Straight-line function: 2 nodes, 1 edge -> complexity 1.
/// assert_eq!(cyclomatic_complexity(1, 2), 1);
/// // Intermediate subtraction `(-2) - i64::MAX` would overflow `i64`,
/// // but the widened `i128` calculation preserves the exact result.
/// assert_eq!(cyclomatic_complexity(-2, i64::MAX), -i64::MAX);
/// ```
#[must_use]
pub fn cyclomatic_complexity(edges: i64, nodes: i64) -> i64 {
    let wide = i128::from(edges) - i128::from(nodes) + 2;
    // Callers within the documented i64 representable domain get an exact
    // result without intermediate overflow; callers needing checked overflow
    // use `checked_cyclomatic_complexity`.
    #[allow(clippy::cast_possible_truncation)]
    let narrowed = wide as i64;
    narrowed
}

/// Checked `McCabe` cyclomatic complexity: computes `edges - nodes + 2` in
/// widened `i128` arithmetic and returns `None` if the result cannot be
/// represented as an `i64`.
///
/// Prefer this over [`cyclomatic_complexity`] whenever `edges` and `nodes`
/// may span the full `i64` domain and out-of-range results must be
/// rejected explicitly.
///
/// # Arguments
///
/// * `edges` — number of edges in the control-flow graph.
/// * `nodes` — number of nodes in the control-flow graph.
///
/// # Returns
///
/// `Some(edges - nodes + 2)` when the exact mathematical value fits in
/// `i64`, or `None` if it falls below `i64::MIN` or above `i64::MAX`.
///
/// # Examples
///
/// ```rust
/// use software_engineering::code_complexity::checked_cyclomatic_complexity;
///
/// assert_eq!(checked_cyclomatic_complexity(1, 2), Some(1));
/// assert_eq!(checked_cyclomatic_complexity(0, 2), Some(0));
/// assert_eq!(checked_cyclomatic_complexity(i64::MAX, 2), Some(i64::MAX));
/// assert_eq!(checked_cyclomatic_complexity(i64::MAX, 1), None);
/// assert_eq!(checked_cyclomatic_complexity(i64::MIN, 2), Some(i64::MIN));
/// assert_eq!(checked_cyclomatic_complexity(i64::MIN, 3), None);
/// ```
#[must_use]
pub fn checked_cyclomatic_complexity(edges: i64, nodes: i64) -> Option<i64> {
    let wide = i128::from(edges) - i128::from(nodes) + 2;
    i64::try_from(wide).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        // Checked and scalar complexity agree with exact i128 arithmetic
        // across the entire i64 domain.
        #[test]
        fn complexity_matches_widened_i128_arithmetic(edges in any::<i64>(), nodes in any::<i64>()) {
            let wide = i128::from(edges) - i128::from(nodes) + 2;
            let checked = checked_cyclomatic_complexity(edges, nodes);
            if let Ok(exact) = i64::try_from(wide) {
                prop_assert_eq!(checked, Some(exact));
                prop_assert_eq!(cyclomatic_complexity(edges, nodes), exact);
            } else {
                prop_assert_eq!(checked, None);
            }
        }
    }

    // "each `if`, loop, and branch adds to the count" — a straight-line
    // function (no branches) has McCabe's documented minimum score of 1.
    #[test]
    fn straight_line_function_has_complexity_one() {
        assert_eq!(cyclomatic_complexity(1, 2), 1);
        assert_eq!(checked_cyclomatic_complexity(1, 2), Some(1));
    }

    // Adding one decision point (one `if`) adds exactly one independent
    // path, per McCabe's formula.
    #[test]
    fn single_if_branch_adds_one_independent_path() {
        assert_eq!(cyclomatic_complexity(3, 3), 2);
        assert_eq!(checked_cyclomatic_complexity(3, 3), Some(2));
    }

    // "a single transaction-validation function with a cyclomatic
    // complexity score more than ten times the codebase's median" — a
    // sanity check that larger graphs produce proportionally larger scores.
    #[test]
    fn more_decision_points_yield_higher_complexity() {
        let simple = cyclomatic_complexity(1, 2);
        let complex = cyclomatic_complexity(21, 12); // 11 decision points
        assert!(complex > simple * 10);
    }

    // Boundary values across both debug and release builds: zero, largest and
    // smallest representable i64 results, intermediate-overflow avoidance,
    // and first unrepresentable cases on the checked path.
    #[test]
    fn complexity_integer_boundaries_and_checked_overflow() {
        assert_eq!(cyclomatic_complexity(0, 2), 0);
        assert_eq!(checked_cyclomatic_complexity(0, 2), Some(0));

        assert_eq!(cyclomatic_complexity(i64::MAX, 2), i64::MAX);
        assert_eq!(checked_cyclomatic_complexity(i64::MAX, 2), Some(i64::MAX));
        assert_eq!(checked_cyclomatic_complexity(i64::MAX, 1), None);

        assert_eq!(cyclomatic_complexity(i64::MIN, 2), i64::MIN);
        assert_eq!(checked_cyclomatic_complexity(i64::MIN, 2), Some(i64::MIN));
        assert_eq!(checked_cyclomatic_complexity(i64::MIN, 3), None);

        // Intermediate subtraction `(-2) - i64::MAX` overflows i64, yet the
        // final value `-i64::MAX` (`i64::MIN + 1`) is representable.
        assert_eq!(cyclomatic_complexity(-2, i64::MAX), i64::MIN + 1);
        assert_eq!(
            checked_cyclomatic_complexity(-2, i64::MAX),
            Some(i64::MIN + 1)
        );
    }
}
