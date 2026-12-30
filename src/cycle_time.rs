//! # Cycle Time and Its Components
//!
//! Cycle time is the internal breakdown of a change's flow time (see
//! [`crate::flow_framework`]) into its constituent engineering stages:
//! coding, pickup (waiting for a reviewer to start), review, test, and
//! deploy. Where flow time gives a single end-to-end number, cycle time
//! tells you where that time actually goes once work reaches engineering —
//! the diagnostic layer underneath the summary number.
//!
//! ## Formula
//!
//! ```text
//! Cycle time = coding + pickup + review + test + deploy
//!
//! Disjoint stage partition (attribute each elapsed interval to exactly one stage):
//! coding  = first commit → pull request opened
//! pickup  = pull request opened → first review
//! review  = first review → approval
//! test    = post-approval automated/manual verification (approval → verification complete)
//! deploy  = post-verification release rollout (verification complete → production;
//!           or approval → production when no separate post-approval test stage exists)
//! ```
//!
//! ## Why it matters
//!
//! "Lead time is too long" is not actionable on its own. A team whose lead
//! time is dominated by coding time needs a different intervention than a
//! team whose lead time is dominated by a three-day review queue, which
//! needs a different intervention again than a team losing most of its time
//! to a flaky, slow test suite. Without cycle-time decomposition, teams
//! guess at the bottleneck, and the guess is wrong often enough that fixing
//! the wrong stage wastes real effort while the actual constraint stays
//! untouched. Decomposition by stage also reveals shared, cross-team
//! bottlenecks — for example a single overloaded shared review pool — that
//! no individual team's own metrics can see on their own.
//!
//! ## Example
//!
//! A change with 2 days of coding, 0.5 days waiting for pickup, 1.5 days in
//! review, 0.5 days in post-approval testing, and 0.5 days to deploy has a
//! cycle time of 5 days. Coding is 40% (the largest single share), while
//! review is 30% (the largest non-coding share):
//!
//! ```rust
//! use software_engineering::cycle_time::{cycle_time, stage_percent_of_cycle};
//!
//! let total = cycle_time(2.0, 0.5, 1.5, 0.5, 0.5);
//! assert_eq!(total, 5.0);
//!
//! let coding_share = stage_percent_of_cycle(2.0, total).unwrap();
//! let review_share = stage_percent_of_cycle(1.5, total).unwrap();
//! assert!((coding_share - 40.0).abs() < 1e-9);
//! assert!((review_share - 30.0).abs() < 1e-9);
//! ```
//!
//! Because `cycle_time` sums all five stages, every elapsed interval between
//! first commit and production must be attributed to **exactly one** stage.
//! In the timestamp timeline below, commit occurs at hour 0, PR opens at
//! hour 1, first review starts at hour 2, approval happens at hour 3,
//! post-approval testing runs from hour 3 to hour 5, and production release
//! finishes at hour 6 (6 elapsed hours total). The 2 testing hours (3..5)
//! belong exclusively to `test`, so `deploy` measures only the remaining
//! hour from verification completion (5) to production (6) — not approval
//! (3) to production (6), which would double-count testing and sum to 8
//! hours:
//!
//! ```rust
//! use software_engineering::cycle_time::cycle_time;
//!
//! let commit_h = 0.0;
//! let pr_opened_h = 1.0;
//! let first_review_h = 2.0;
//! let approved_h = 3.0;
//! let testing_done_h = 5.0; // post-approval testing ran from hour 3 to hour 5
//! let production_h = 6.0;
//!
//! let coding = pr_opened_h - commit_h;         // 1.0 h (0..1)
//! let pickup = first_review_h - pr_opened_h;   // 1.0 h (1..2)
//! let review = approved_h - first_review_h;    // 1.0 h (2..3)
//! let test = testing_done_h - approved_h;      // 2.0 h (3..5) — attributed solely to test
//! let deploy = production_h - testing_done_h;  // 1.0 h (5..6) — excludes the 2 testing hours
//!
//! let total = cycle_time(coding, pickup, review, test, deploy);
//! assert_eq!(total, production_h - commit_h);
//! assert_eq!(total, 6.0);
//! ```
//!
//! ## Pitfalls
//!
//! - **Reacting to a lead-time regression without cycle-time diagnosis**:
//!   frequently leads to fixing the wrong stage.
//! - **Assuming active effort, not wait time, is the dominant cost**:
//!   usually wrong — queueing dominates in most real delivery pipelines (see
//!   [`crate::flow_framework::flow_efficiency_percent`]).
//! - **Missing a shared, cross-team bottleneck** by reviewing cycle time
//!   team by team only, rather than aggregating across teams.
//! - **Stage-boundary definitional drift**: marking a stage "started" or
//!   "finished" earlier or later than its documented definition flatters a
//!   number without real improvement. Audit stage-boundary instrumentation
//!   periodically against its documented definition.
//!
//! - **Double-counting overlapping test and deployment intervals**: if
//!   `deploy` is measured from approval to production while post-approval
//!   verification is also recorded in `test`, the summed cycle time exceeds
//!   true elapsed time. Partition elapsed time into disjoint intervals so
//!   each minute belongs to at most one stage (pre-approval CI belongs in
//!   `coding` or `review`; post-approval verification belongs in `test`,
//!   with `deploy` starting once verification completes).
//!
//! ## Sources
//!
//! - Chapter 2.6, "Cycle time and its components."
//!
//! Topic doc: software-engineering-metrics/locales/en-001/topics/02-06-cycle-time-and-its-components.md

/// Cycle time: the sum of a change's five named engineering stages.
///
/// Stage durations must be **disjoint** (non-overlapping) intervals so the
/// sum reconciles to total elapsed time from first commit to production.
/// Pre-approval CI runs belong to `coding` or `review`; post-approval
/// verification belongs exclusively to `test`, and `deploy` begins only
/// after that verification completes.
///
/// # Arguments
///
/// * `coding` — first commit to pull request opened.
/// * `pickup` — pull request opened to first review.
/// * `review` — first review to approval.
/// * `test` — post-approval automated/manual verification (approval to
///   verification complete).
/// * `deploy` — post-verification release rollout (verification complete
///   to production, or approval to production if there is no separate
///   post-approval test stage).
///
/// # Returns
///
/// The total cycle time, in whatever unit the stage durations are expressed.
///
/// # Examples
///
/// ```rust
/// use software_engineering::cycle_time::cycle_time;
///
/// let total = cycle_time(2.0, 0.5, 1.5, 0.5, 0.5);
/// assert_eq!(total, 5.0);
/// ```
#[must_use]
pub fn cycle_time(coding: f64, pickup: f64, review: f64, test: f64, deploy: f64) -> f64 {
    coding + pickup + review + test + deploy
}

/// A single stage's share of total cycle time, as a percentage.
///
/// Use this to set stage-specific improvement targets ("reduce median review
/// wait time from two days to four hours") rather than a vague overall
/// "reduce lead time by 20%" goal that gives a team no guidance on where to
/// focus.
///
/// # Arguments
///
/// * `stage_duration` — the duration of one stage.
/// * `total_cycle_time` — the total cycle time across all stages.
///
/// # Returns
///
/// `Some(percentage)` (e.g. `30.0` for 30%), or `None` when
/// `total_cycle_time` is zero.
///
/// # Examples
///
/// ```rust
/// use software_engineering::cycle_time::stage_percent_of_cycle;
///
/// let review_share = stage_percent_of_cycle(1.5, 5.0).unwrap();
/// assert!((review_share - 30.0).abs() < 1e-9);
/// assert_eq!(stage_percent_of_cycle(1.5, 0.0), None);
/// ```
#[must_use]
pub fn stage_percent_of_cycle(stage_duration: f64, total_cycle_time: f64) -> Option<f64> {
    if total_cycle_time == 0.0 {
        None
    } else {
        Some(stage_duration / total_cycle_time * 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // "Cycle time is the internal breakdown of a change's flow time into its
    // constituent engineering stages: coding time, review time, testing
    // time, and deploy time... further split into pickup time."
    #[test]
    fn cycle_time_sums_the_five_named_stages() {
        let total = cycle_time(2.0, 0.5, 1.5, 0.5, 0.5);
        assert!((total - 5.0).abs() < 1e-9);
    }

    // Worked example: in a 5-day cycle, coding is 40% (largest single share)
    // and review is 30% (largest non-coding share).
    #[test]
    fn coding_and_review_shares_match_five_day_worked_example() {
        let total = cycle_time(2.0, 0.5, 1.5, 0.5, 0.5);
        let coding_share = stage_percent_of_cycle(2.0, total).unwrap();
        let review_share = stage_percent_of_cycle(1.5, total).unwrap();
        assert!((coding_share - 40.0).abs() < 1e-9);
        assert!((review_share - 30.0).abs() < 1e-9);
        assert!(coding_share > review_share);
        assert!(stage_percent_of_cycle(1.5, 0.0).is_none());
    }

    // Disjoint timestamp fixture: commit h=0, PR h=1, first review h=2,
    // approval h=3, post-approval testing h=3..5 (2h), production h=6 (1h
    // post-verification deploy) reconciles to exactly 6 elapsed hours.
    #[test]
    fn disjoint_stage_timestamps_reconcile_to_total_elapsed_hours() {
        let coding = 1.0 - 0.0;
        let pickup = 2.0 - 1.0;
        let review = 3.0 - 2.0;
        let test = 5.0 - 3.0;
        let deploy = 6.0 - 5.0;
        let total = cycle_time(coding, pickup, review, test, deploy);
        assert!((total - 6.0).abs() < 1e-9);
        let shares_sum: f64 = [coding, pickup, review, test, deploy]
            .into_iter()
            .map(|stage| stage_percent_of_cycle(stage, total).unwrap())
            .sum();
        assert!((shares_sum - 100.0).abs() < 1e-9);
    }

    #[test]
    fn zero_stage_durations_produce_zero_cycle_time_and_none_share() {
        let total = cycle_time(0.0, 0.0, 0.0, 0.0, 0.0);
        assert!((total - 0.0).abs() < 1e-9);
        assert_eq!(stage_percent_of_cycle(0.0, total), None);
    }
}
