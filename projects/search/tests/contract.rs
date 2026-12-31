use charter_search::{check, Plan, Results};
use serde_json::{json, Value};

fn fixture() -> (Plan, Value) {
    let plan = serde_json::from_str(include_str!("../examples/plan.json")).unwrap();
    let results = serde_json::from_str(include_str!("../examples/results.json")).unwrap();
    (plan, results)
}

#[test]
fn paired_wording_and_controls_pass() {
    let (plan, results) = fixture();
    let report = check(&plan, &serde_json::from_value(results).unwrap()).unwrap();
    assert!(report.passed);
    assert_eq!(report.cases.len(), 6);
    assert_eq!((report.top_one, report.within_requested_rank), (3, 3));
}

#[test]
fn reports_rank_scope_empty_and_label_regressions() {
    let (plan, mut results) = fixture();
    results["cases"][0]["hits"] = json!([{"id":"other"}]);
    results["cases"][2]["hits"][1]["disambiguator"] = json!("  NAMED   CURRENT ");
    results["cases"][3]["hits"][0] = json!({"id":"note:beacon","facets":{"basin":"South Basin"}});
    results["cases"][4]["total"] = json!(2);
    results["cases"][4]["hits"] = json!([{"id":"note:beacon","facets":{"basin":"South Basin"}},{"id":"note:beacon","facets":{"basin":"South Basin"}}]);
    let results: Results = serde_json::from_value(results).unwrap();
    let report = check(&plan, &results).unwrap();
    assert!(!report.passed);
    assert_eq!(report.top_one, 1);
    assert_eq!(report.cases[0].failures.len(), 1);
    assert_eq!(report.cases[2].failures.len(), 1);
    assert_eq!(report.cases[3].failures.len(), 3);
    assert_eq!(report.cases[4].failures.len(), 2);
}

#[test]
fn rejects_incomplete_or_changed_observations() {
    let (plan, original) = fixture();
    for (field, value) in [
        ("hits", json!([])),
        ("query", json!("a different query")),
        ("filters", json!({"basin":"North Basin"})),
    ] {
        let mut results = original.clone();
        results["cases"][0][field] = value;
        assert!(check(&plan, &serde_json::from_value(results).unwrap()).is_err());
    }
    let mut results = original;
    results["cases"].as_array_mut().unwrap().pop();
    assert!(check(&plan, &serde_json::from_value(results).unwrap()).is_err());
}
