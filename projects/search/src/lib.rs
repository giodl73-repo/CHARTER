use serde::{Deserialize, Serialize};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

pub const PLAN_SCHEMA: &str = "charter.search-plan.v1";
pub const RESULTS_SCHEMA: &str = "charter.search-results.v1";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub window: usize,
    pub cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub id: String,
    pub query: String,
    #[serde(default)]
    pub filters: BTreeMap<String, String>,
    #[serde(default)]
    pub forbidden_ids: Vec<String>,
    pub expect: Expectation,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Expectation {
    Ranked { ids: Vec<String>, within: usize },
    Empty,
    Distinct { ids: Vec<String>, within: usize },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Results {
    pub schema: String,
    pub revision: String,
    pub command: String,
    pub cases: Vec<Observation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub id: String,
    pub query: String,
    #[serde(default)]
    pub filters: BTreeMap<String, String>,
    pub total: usize,
    pub hits: Vec<Hit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hit {
    pub id: String,
    #[serde(default)]
    pub facets: BTreeMap<String, String>,
    pub disambiguator: Option<String>,
}

#[derive(Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub revision: String,
    pub passed: bool,
    pub ranked_cases: usize,
    pub top_one: usize,
    pub within_requested_rank: usize,
    pub cases: Vec<CaseReport>,
}

#[derive(Serialize)]
pub struct CaseReport {
    pub id: String,
    pub first_expected_rank: Option<usize>,
    pub failures: Vec<String>,
}

fn is_unique_nonblank(values: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    values
        .iter()
        .all(|value| !value.trim().is_empty() && seen.insert(value))
}

fn valid_filters(filters: &BTreeMap<String, String>) -> bool {
    filters
        .iter()
        .all(|(key, value)| !key.trim().is_empty() && !value.trim().is_empty())
}

/// Validate an independently saved plan against a consumer's observed result window.
/// An invalid packet is an error. A valid packet with regressions returns a failed report.
pub fn check(plan: &Plan, results: &Results) -> Result<Report, String> {
    if plan.schema != PLAN_SCHEMA || results.schema != RESULTS_SCHEMA {
        return Err("Unsupported search plan or results schema".into());
    }
    if plan.cases.is_empty() || plan.window == 0 {
        return Err("A search plan requires cases and a positive result window".into());
    }
    if results.revision.trim().is_empty() || results.command.trim().is_empty() {
        return Err("Results require a source revision and capture command".into());
    }
    let mut observations = BTreeMap::new();
    for result in &results.cases {
        if observations.insert(result.id.as_str(), result).is_some() {
            return Err(format!("Duplicate observed case {}", result.id));
        }
    }
    let mut seen = BTreeSet::new();
    let mut report = Report {
        schema: "charter.search-report.v1",
        revision: results.revision.clone(),
        passed: true,
        ranked_cases: 0,
        top_one: 0,
        within_requested_rank: 0,
        cases: Vec::with_capacity(plan.cases.len()),
    };
    for case in &plan.cases {
        if case.id.trim().is_empty()
            || case.query.trim().is_empty()
            || !seen.insert(&case.id)
            || !valid_filters(&case.filters)
            || !is_unique_nonblank(&case.forbidden_ids)
        {
            return Err(format!("Invalid or duplicate planned case {:?}", case.id));
        }
        let result = observations
            .remove(case.id.as_str())
            .ok_or_else(|| format!("Missing observed case {}", case.id))?;
        if result.query != case.query
            || result.filters != case.filters
            || result.hits.len() != result.total.min(plan.window)
            || result.hits.iter().any(|hit| hit.id.trim().is_empty())
        {
            return Err(format!(
                "Query, filter, or result window mismatch for {}",
                case.id
            ));
        }
        let mut case_report = CaseReport {
            id: case.id.clone(),
            first_expected_rank: None,
            failures: Vec::new(),
        };
        let failures = &mut case_report.failures;
        let mut ranks = BTreeMap::new();
        for (index, hit) in result.hits.iter().enumerate() {
            match ranks.entry(hit.id.as_str()) {
                Entry::Vacant(entry) => {
                    entry.insert(index + 1);
                }
                Entry::Occupied(_) => failures.push(format!("Duplicate result {}", hit.id)),
            }
            if case.forbidden_ids.contains(&hit.id) {
                failures.push(format!("Forbidden result {}", hit.id));
            }
            for (key, value) in &case.filters {
                if hit.facets.get(key) != Some(value) {
                    failures.push(format!(
                        "Result {} does not satisfy facet {}={}",
                        hit.id, key, value
                    ));
                }
            }
        }

        match &case.expect {
            Expectation::Empty if result.total > 0 => {
                failures.push(format!("Expected no results, got {}", result.total));
            }
            Expectation::Empty => {}
            Expectation::Ranked { ids, within } | Expectation::Distinct { ids, within } => {
                let distinct = matches!(&case.expect, Expectation::Distinct { .. });
                if ids.len() < if distinct { 2 } else { 1 }
                    || !is_unique_nonblank(ids)
                    || *within == 0
                    || *within > plan.window
                    || (distinct && ids.len() > *within)
                    || ids.iter().any(|id| case.forbidden_ids.contains(id))
                {
                    return Err(format!("Invalid rank expectation for {}", case.id));
                }
                let first_rank = ids
                    .iter()
                    .filter_map(|id| ranks.get(id.as_str()))
                    .min()
                    .copied();
                case_report.first_expected_rank = first_rank;
                if distinct {
                    let mut labels = BTreeSet::new();
                    for id in ids {
                        let rank = ranks
                            .get(id.as_str())
                            .copied()
                            .filter(|rank| rank <= within);
                        let label =
                            rank.and_then(|rank| result.hits[rank - 1].disambiguator.as_ref());
                        if !label.is_some_and(|label| {
                            let canonical = label
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                                .to_lowercase();
                            !canonical.is_empty() && labels.insert(canonical)
                        }) {
                            failures.push(format!(
                                "Result {id} needs a distinct visible label in the first {within}"
                            ));
                        }
                    }
                } else {
                    report.ranked_cases += 1;
                    report.top_one += usize::from(first_rank == Some(1));
                    if first_rank.is_some_and(|rank| rank <= *within) {
                        report.within_requested_rank += 1;
                    } else {
                        failures.push(format!(
                            "Expected a listed destination in the first {within} results"
                        ));
                    }
                }
            }
        }
        report.passed &= failures.is_empty();
        report.cases.push(case_report);
    }
    if let Some(id) = observations.keys().next() {
        return Err(format!("Unplanned observed case {id}"));
    }
    Ok(report)
}
