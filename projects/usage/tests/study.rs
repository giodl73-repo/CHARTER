use serde_json::{json, Value};

const EXAMPLE: &str = include_str!("../examples/study.json");

#[test]
fn reports_recovery_and_recomputes_ratings() {
    let report = charter_usage::check(EXAMPLE).unwrap();
    assert_eq!(report.recovered, ["mobile-1"]);
    assert!(report.unresolved.is_empty());
    let before = &report.baseline.by_task["export"];
    assert_eq!(before.failed, 1);
    assert_eq!(before.synthetic_nps, Some(-100.0));
    assert_eq!(before.synthetic_nps_plus_one, Some(0.0));
    let after = &report.retest.unwrap().by_cohort["newcomer"];
    assert_eq!(after.passed, 1);
    assert_eq!(after.synthetic_nps, Some(100.0));
    assert_eq!(after.synthetic_nps_minus_one, Some(0.0));
}

#[test]
fn rejects_incomplete_or_inconsistent_packets() {
    let original: Value = serde_json::from_str(EXAMPLE).unwrap();
    for (pointer, replacement, expected) in [
        ("/retest/rows", json!([]), "missing assignments"),
        ("/baseline/rows/0/rating", json!(11), "0â€“10"),
        ("/rating_model", json!(null), "rating model"),
        ("/baseline/rows/0/friction", json!(""), "friction"),
        (
            "/baseline/rows/0/outcome",
            json!("model_only"),
            "modeled and observed",
        ),
        ("/baseline/rows/0/evidence", json!(" "), "blank required"),
        ("/baseline/rows/0/id", json!("unknown"), "unexpected"),
    ] {
        let mut study = original.clone();
        *study.pointer_mut(pointer).unwrap() = replacement;
        assert!(charter_usage::check(&study.to_string())
            .err()
            .unwrap()
            .contains(expected));
    }
    let mut duplicate = original;
    let rows = duplicate["baseline"]["rows"].as_array_mut().unwrap();
    rows.push(rows[0].clone());
    assert!(charter_usage::check(&duplicate.to_string())
        .err()
        .unwrap()
        .contains("duplicate"));
}

#[test]
fn model_only_rows_do_not_count_as_completion() {
    let mut study: Value = serde_json::from_str(EXAMPLE).unwrap();
    study["retest"] = Value::Null;
    study["baseline"]["rows"][0]["outcome"] = json!("model_only");
    study["baseline"]["rows"][0]["rating"] = Value::Null;
    let report = charter_usage::check(&study.to_string()).unwrap();
    let metrics = &report.baseline.by_task["export"];
    assert_eq!(metrics.model_only, 1);
    assert_eq!(metrics.passed, 0);
    assert_eq!(metrics.unrated, 1);
    assert_eq!(metrics.synthetic_nps, None);
}

#[test]
fn preserves_modeled_feedback_and_validates_rich_profiles() {
    let mut study: Value = serde_json::from_str(EXAMPLE).unwrap();
    study["recommendation"] = json!({
        "target": "export workflow",
        "question": "How likely are you to recommend the export workflow?"
    });
    study["profiles"] = json!({"reader-1": {
        "cohort": "newcomer", "goal": "Share selected results",
        "familiarity": "First visit", "context": "Phone with a narrow viewport",
        "vocabulary": ["send my results"]
    }});
    let comment =
        json!({"reason": "The clipped button stopped the export.", "drivers": ["clipping"]});
    study["baseline"]["rows"][0]["rating_comment"] = comment.clone();
    let report = charter_usage::check(&study.to_string()).unwrap();
    assert_eq!(report.profiles_by_cohort["newcomer"], 1);
    assert_eq!(report.recommendation.unwrap().target, "export workflow");
    assert_eq!(report.baseline.overall.ratings_without_comment, 0);
    assert_eq!(report.retest.unwrap().overall.ratings_without_comment, 1);
    let feedback = &report.baseline.modeled_rating_feedback[0];
    assert_eq!(feedback.rating, 6);
    assert_eq!(feedback.profile, "reader-1");
    assert_eq!(feedback.comment.drivers, ["clipping"]);

    let mut mismatched = study.clone();
    mismatched["profiles"]["reader-1"]["cohort"] = json!("expert");
    assert!(charter_usage::check(&mismatched.to_string())
        .err()
        .unwrap()
        .contains("conflicting cohort"));
    study["baseline"]["rows"][0]["rating"] = Value::Null;
    assert!(charter_usage::check(&study.to_string())
        .err()
        .unwrap()
        .contains("without a rating"));
}
