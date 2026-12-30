#![no_main]

use libfuzzer_sys::fuzz_target;
use software_engineering::{
    activity_metrics as activity, ai_assisted_development as ai, code_churn as churn,
    code_complexity as complexity, communication_metrics as communication,
    customer_and_business_outcome_metrics as outcomes, cycle_time as cycle,
    developer_experience_metrics as devex, documentation_and_knowledge_metrics as knowledge,
    dora_metrics as dora, error_budget as budget, escaped_defects as defects,
    feature_adoption as adoption, flow_framework as flow, incident_metrics as incidents,
    lean_value_stream_metrics as lean, maturity_model as maturity, on_call_metrics as on_call,
    performance_metrics as performance, pull_request_metrics as pull_request,
    queueing_theory as queueing, return_on_investment as investment,
    satisfaction_metrics as satisfaction, space_framework as space,
    static_analysis_metrics as static_analysis, technical_debt as debt,
    test_effectiveness as effectiveness, unit_economics as economics,
    vulnerability_management as vulnerabilities,
};

fn floats(data: &[u8]) -> Option<[f64; 8]> {
    let bytes = data.get(..64)?;
    Some(std::array::from_fn(|index| {
        let start = index * 8;
        f64::from_le_bytes(bytes[start..start + 8].try_into().unwrap())
    }))
}

fn read_u32_le(data: &[u8], offset: usize) -> u32 {
    let bytes: [u8; 4] = data
        .get(offset..offset + 4)
        .and_then(|slice| slice.try_into().ok())
        .unwrap_or([0; 4]);
    u32::from_le_bytes(bytes)
}

fn read_i64_le(data: &[u8], offset: usize) -> i64 {
    let bytes: [u8; 8] = data
        .get(offset..offset + 8)
        .and_then(|slice| slice.try_into().ok())
        .unwrap_or([0; 8]);
    i64::from_le_bytes(bytes)
}

fuzz_target!(|data: &[u8]| {
    let Some([a, b, c, d, e, f, g, h]) = floats(data) else {
        return;
    };

    // Decode full native integer widths for integer-domain APIs and check
    // them against widened reference arithmetic.
    let edges = read_i64_le(data, 0);
    let nodes = read_i64_le(data, 8);
    let expected_complexity = i128::from(edges) - i128::from(nodes) + 2;
    let checked_complexity = complexity::checked_cyclomatic_complexity(edges, nodes);
    if let Ok(exact) = i64::try_from(expected_complexity) {
        assert_eq!(checked_complexity, Some(exact));
        assert_eq!(complexity::cyclomatic_complexity(edges, nodes), exact);
    } else {
        assert_eq!(checked_complexity, None);
    }

    let active_items = read_u32_le(data, 16);
    let waiting_items = read_u32_le(data, 20);
    let expected_flow_load = u64::from(active_items) + u64::from(waiting_items);
    let checked_flow_load = flow::checked_flow_load_from_items(active_items, waiting_items);
    if let Ok(exact) = u32::try_from(expected_flow_load) {
        assert_eq!(checked_flow_load, Some(exact));
        assert_eq!(flow::flow_load_from_items(active_items, waiting_items), exact);
    } else {
        assert_eq!(checked_flow_load, None);
    }

    let _ = activity::is_commit_substitution_gaming_signal(a, b, c, d);
    let _ = activity::commits_per_engineer_per_week(a, b, c);
    let _ = ai::net_cycle_time_change_percent(a, b);
    let _ = ai::is_genuine_productivity_gain(a, b, c, d);
    let _ = churn::code_churn(a, b, c);
    let _ = churn::hotspot_score(a, b);
    let _ = communication::cross_team_dependency_resolution_time_days(a, b);
    let _ = communication::time_to_first_contribution_days(a, b);
    let _ = outcomes::net_revenue_retention_percent(a, b);
    let _ = outcomes::is_outcome_claim_honestly_scoped(read_u32_le(data, 24));
    let _ = cycle::cycle_time(a, b, c, d, e);
    let _ = cycle::stage_percent_of_cycle(a, b);
    let _ = devex::is_focus_block(a);
    let _ = devex::response_rate_percent(a, b);
    let values = [a, b, c, d, e, f, g, h];
    let _ = knowledge::bus_factor(&values, a);
    let _ = knowledge::is_bus_factor_at_risk(
        usize::try_from(read_u32_le(data, 28)).unwrap_or(0),
        usize::try_from(read_u32_le(data, 32)).unwrap_or(0),
    );
    let _ = dora::change_failure_rate_percent(a, b);
    let _ = dora::deployment_frequency_per_day(a, b);
    let _ = dora::lead_time_for_changes_hours(a, b);
    let _ = dora::failed_deployment_recovery_time_hours(a, b);
    let _ = budget::error_budget_minutes(a, b);
    let _ = budget::error_budget_burn_rate(a, b);
    let _ = budget::is_error_budget_exhausted(a, b);
    let _ = defects::escaped_defect_rate_percent(a, b);
    let _ = defects::severity_weighted_escaped_defect_score(a, b, c);
    let _ = adoption::initial_adoption_percent(a, b);
    let _ = adoption::retained_adoption_percent(a, b);
    let _ = flow::flow_velocity(a, b);
    let _ = flow::flow_distribution_percent(a, b);
    let _ = flow::flow_time(a, b);
    let _ = flow::littles_law_wip(a, b);
    let _ = flow::littles_law_flow_time(a, b);
    let _ = flow::flow_efficiency_percent(a, b);
    let _ = incidents::mean_time_to_detect_minutes(&values);
    let _ = incidents::mean_time_to_acknowledge_minutes(&values);
    let _ = incidents::mean_time_to_resolve_minutes(&values);
    let _ = incidents::mean_incident_duration_minutes(&values);
    let _ = lean::percent_complete_and_accurate(a, b);
    let _ = lean::rolled_throughput_yield(&values);
    let _ = lean::takt_time(a, b);
    let scores = data;
    let min_maturity = maturity::minimum_maturity_level(scores);
    let avg_maturity = maturity::average_maturity_level(scores);
    if let (Some(min), Some(avg)) = (min_maturity, avg_maturity) {
        let wide_sum: u128 = scores.iter().map(|&score| u128::from(score)).sum();
        let expected_avg = (wide_sum as f64) / (scores.len() as f64);
        assert!((avg - expected_avg).abs() <= 1e-9);
        assert!(f64::from(min) <= avg + 1e-9);
    }
    let _ = on_call::paging_concentration_percent(a, b);
    let _ = on_call::on_call_frequency_ratio(a, b);
    let _ = on_call::exceeds_sustainable_on_call_frequency(a, b, c);
    let signals: [bool; 8] = std::array::from_fn(|index| data[index] % 2 == 0);
    let _ = performance::converging_signal_count(&signals);
    let _ = performance::has_sufficient_converging_evidence(&signals);
    let _ = pull_request::time_to_first_review(a, b);
    let _ = pull_request::reviewer_load_concentration_ratio(&values);
    let utilization = queueing::utilization(a, b);
    let _ = queueing::is_queue_stable(utilization.unwrap_or(a));
    let _ = investment::roi(a, b);
    let _ = investment::roi_range(a, b, c);
    let _ = satisfaction::satisfaction_net_score(a, b, c);
    let _ = satisfaction::is_satisfaction_declining(a, b, c);
    let dimensions = [
        space::SpaceDimension::Satisfaction,
        space::SpaceDimension::Performance,
        space::SpaceDimension::Activity,
        space::SpaceDimension::Communication,
        space::SpaceDimension::Efficiency,
    ];
    let _ = space::covers_all_dimensions(&dimensions[..usize::from(data[0] % 6)]);
    let _ = space::missing_dimensions(&dimensions[..usize::from(data[1] % 6)]);
    let severity = match data[2] % 3 {
        0 => static_analysis::FindingSeverity::Critical,
        1 => static_analysis::FindingSeverity::Major,
        _ => static_analysis::FindingSeverity::Minor,
    };
    let _ = static_analysis::severity_weight(severity);
    let _ = static_analysis::findings_per_kloc(a, b);
    let _ = static_analysis::severity_weighted_finding_score(&[(severity, a)]);
    let _ = debt::debt_carrying_cost(a, b, c);
    let _ = effectiveness::test_coverage_percent(a, b);
    let _ = effectiveness::mutation_kill_rate_percent(a, b);
    let total = economics::total_engineering_cost(a, b, c);
    let _ = economics::unit_cost(total, d);
    let vulnerability = match data[3] % 4 {
        0 => vulnerabilities::VulnerabilitySeverity::Critical,
        1 => vulnerabilities::VulnerabilitySeverity::High,
        2 => vulnerabilities::VulnerabilitySeverity::Medium,
        _ => vulnerabilities::VulnerabilitySeverity::Low,
    };
    let _ = vulnerabilities::remediation_target_days(vulnerability);
    let _ = vulnerabilities::time_to_remediate_days(a, b);
    let _ = vulnerabilities::is_remediated_within_target(vulnerability, c);
});
