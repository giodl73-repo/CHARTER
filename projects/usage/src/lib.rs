//! Validate a USAGE study packet and derive results from its raw rows.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Study {
    schema: String,
    seed: u64,
    rating_model: Option<String>,
    recommendation: Option<Recommendation>,
    profiles: Option<BTreeMap<String, Profile>>,
    tasks: BTreeMap<String, Task>,
    plan: Vec<Assignment>,
    baseline: Run,
    retest: Option<Run>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recommendation {
    pub target: String,
    pub question: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub cohort: String,
    pub goal: String,
    pub familiarity: String,
    pub context: String,
    pub vocabulary: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Task {
    question: String,
    source_url: Option<String>,
    success: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    id: String,
    profile: String,
    cohort: String,
    task: String,
    variant: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    revision: String,
    command: String,
    environment: String,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    outcome: Outcome,
    evidence: String,
    friction: Option<String>,
    rating: Option<u8>,
    rating_comment: Option<RatingComment>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RatingComment {
    pub reason: String,
    pub drivers: Vec<String>,
}

#[derive(Serialize)]
pub struct RatingFeedback {
    pub assignment: String,
    pub profile: String,
    pub cohort: String,
    pub task: String,
    pub rating: u8,
    pub comment: RatingComment,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Pass,
    Fail,
    Blocked,
    ModelOnly,
}

#[derive(Default, Serialize)]
pub struct Metrics {
    pub passed: usize,
    pub failed: usize,
    pub blocked: usize,
    pub model_only: usize,
    pub unrated: usize,
    pub ratings_without_comment: usize,
    pub promoters: usize,
    pub passives: usize,
    pub detractors: usize,
    pub synthetic_nps: Option<f64>,
    pub synthetic_nps_minus_one: Option<f64>,
    pub synthetic_nps_plus_one: Option<f64>,
}

#[derive(Serialize)]
pub struct RunMetrics {
    pub overall: Metrics,
    pub modeled_rating_feedback: Vec<RatingFeedback>,
    pub by_task: BTreeMap<String, Metrics>,
    pub by_cohort: BTreeMap<String, Metrics>,
}

#[derive(Serialize)]
pub struct Report {
    pub seed: u64,
    pub recommendation: Option<Recommendation>,
    pub rating_model: Option<String>,
    pub profiles_by_cohort: BTreeMap<String, usize>,
    pub baseline: RunMetrics,
    pub retest: Option<RunMetrics>,
    pub recovered: Vec<String>,
    pub regressed: Vec<String>,
    pub unresolved: Vec<String>,
}

/// Extract the fields that must stay fixed while results are collected.
/// The study template may supply empty run rows before execution.
pub fn frozen_plan(json: &str) -> Result<serde_json::Value, String> {
    let study: Study = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if study.schema != "charter.usage.v1" || study.plan.is_empty() {
        return Err("expected charter.usage.v1 and a nonempty plan".into());
    }
    required(&[&study.baseline.revision], "planned baseline revision")?;
    if let Some(retest) = &study.retest {
        required(&[&retest.revision], "planned retest revision")?;
    }
    let mut assignments = study.plan;
    assignments.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(serde_json::json!({
        "schema": "charter.usage.plan.v1",
        "seed": study.seed,
        "rating_model": study.rating_model,
        "recommendation": study.recommendation,
        "profiles": study.profiles,
        "tasks": study.tasks,
        "assignments": assignments,
        "baseline_revision": study.baseline.revision,
        "retest_revision": study.retest.map(|run| run.revision),
    }))
}

/// An error indicates malformed or inconsistent evidence. A valid packet can
/// still contain failed tasks. Evidence references are attestations by the runner.
pub fn check(json: &str) -> Result<Report, String> {
    let study: Study = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if study.schema != "charter.usage.v1" || study.plan.is_empty() {
        return Err("expected charter.usage.v1 and a nonempty plan".into());
    }
    for (id, task) in &study.tasks {
        required(&[id, &task.question, &task.success], "task")?;
        if let Some(url) = &task.source_url {
            let valid = url.strip_prefix("https://").is_some_and(|suffix| {
                let host = suffix.split(['/', '?', '#']).next().unwrap_or("");
                !host.is_empty() && !url.chars().any(char::is_whitespace)
            });
            if !valid {
                return Err(format!("task {id} needs an HTTPS source URL"));
            }
        }
    }
    if let Some(recommendation) = &study.recommendation {
        required(
            &[&recommendation.target, &recommendation.question],
            "recommendation",
        )?;
    }
    if let Some(profiles) = &study.profiles {
        for (id, profile) in profiles {
            required(
                &[
                    id,
                    &profile.cohort,
                    &profile.goal,
                    &profile.familiarity,
                    &profile.context,
                ],
                "profile",
            )?;
            if profile.vocabulary.is_empty()
                || profile.vocabulary.iter().any(|term| term.trim().is_empty())
            {
                return Err(format!("profile {id} needs nonblank vocabulary"));
            }
        }
    }
    let mut plan = BTreeMap::new();
    let mut profile_cohorts = BTreeMap::<_, BTreeSet<_>>::new();
    for entry in &study.plan {
        required(
            &[&entry.id, &entry.profile, &entry.cohort, &entry.variant],
            "assignment",
        )?;
        if !study.tasks.contains_key(&entry.task) || plan.insert(entry.id.as_str(), entry).is_some()
        {
            return Err(format!("unknown task or duplicate assignment {}", entry.id));
        }
        if let Some(profiles) = &study.profiles {
            let profile = profiles
                .get(&entry.profile)
                .ok_or_else(|| format!("unknown profile {}", entry.profile))?;
            if profile.cohort != entry.cohort {
                return Err(format!(
                    "profile {} has a conflicting cohort",
                    entry.profile
                ));
            }
        }
        profile_cohorts
            .entry(&entry.cohort)
            .or_default()
            .insert(&entry.profile);
    }
    let profiles_by_cohort = profile_cohorts
        .into_iter()
        .map(|(cohort, profiles)| (cohort.clone(), profiles.len()))
        .collect();

    let model = study
        .rating_model
        .as_ref()
        .is_some_and(|text| !text.trim().is_empty());
    let baseline = check_run(&study.baseline, &plan, model)?;
    let retest = study
        .retest
        .as_ref()
        .map(|run| check_run(run, &plan, model))
        .transpose()?;
    let mut recovered = Vec::new();
    let mut regressed = Vec::new();
    let mut unresolved = Vec::new();
    for (&id, before) in &baseline {
        let after = retest.as_ref().map(|rows| rows[id]);
        if let Some(after) = after {
            if (before.outcome == Outcome::ModelOnly) != (after.outcome == Outcome::ModelOnly) {
                return Err(format!(
                    "assignment {id} changed between modeled and observed evidence"
                ));
            }
            match (&before.outcome, &after.outcome) {
                (Outcome::Fail | Outcome::Blocked, Outcome::Pass) => recovered.push(id.into()),
                (Outcome::Pass, Outcome::Fail | Outcome::Blocked) => regressed.push(id.into()),
                _ => {}
            }
        }
        if matches!(
            after.unwrap_or(before).outcome,
            Outcome::Fail | Outcome::Blocked
        ) {
            unresolved.push(id.into());
        }
    }
    Ok(Report {
        seed: study.seed,
        recommendation: study.recommendation,
        rating_model: study.rating_model,
        profiles_by_cohort,
        baseline: summarize(&baseline, &plan),
        retest: retest.as_ref().map(|rows| summarize(rows, &plan)),
        recovered,
        regressed,
        unresolved,
    })
}

fn required(fields: &[&str], label: &str) -> Result<(), String> {
    if fields.iter().any(|field| field.trim().is_empty()) {
        return Err(format!("{label} has a blank required field"));
    }
    Ok(())
}

fn check_run<'a>(
    run: &'a Run,
    plan: &BTreeMap<&str, &Assignment>,
    model: bool,
) -> Result<BTreeMap<&'a str, &'a Row>, String> {
    required(&[&run.revision, &run.command, &run.environment], "run")?;
    let mut rows = BTreeMap::new();
    for row in &run.rows {
        if !plan.contains_key(row.id.as_str()) || rows.insert(row.id.as_str(), row).is_some() {
            return Err(format!(
                "revision {} has an unexpected or duplicate row {}",
                run.revision, row.id
            ));
        }
        required(&[&row.evidence], &row.id)?;
        if matches!(row.outcome, Outcome::Fail | Outcome::Blocked) {
            required(
                &[row.friction.as_deref().unwrap_or("")],
                &format!("friction for {}", row.id),
            )?;
        }
        if row.rating.is_some_and(|rating| rating > 10 || !model) {
            return Err(format!(
                "row {} needs a 0â€“10 rating and a documented rating model",
                row.id
            ));
        }
        if let Some(comment) = &row.rating_comment {
            if row.rating.is_none() {
                return Err(format!(
                    "row {} has a rating comment without a rating",
                    row.id
                ));
            }
            required(
                &[&comment.reason],
                &format!("rating comment for {}", row.id),
            )?;
            let mut drivers = BTreeSet::new();
            for driver in &comment.drivers {
                if driver.trim().is_empty() || !drivers.insert(driver.trim()) {
                    return Err(format!(
                        "row {} has blank or duplicate rating drivers",
                        row.id
                    ));
                }
            }
        }
    }
    let missing: Vec<_> = plan
        .keys()
        .copied()
        .filter(|id| !rows.contains_key(id))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "revision {} is missing assignments: {}",
            run.revision,
            missing.join(", ")
        ));
    }
    Ok(rows)
}

fn summarize(rows: &BTreeMap<&str, &Row>, plan: &BTreeMap<&str, &Assignment>) -> RunMetrics {
    let mut by_task = BTreeMap::<String, Vec<&Row>>::new();
    let mut by_cohort = BTreeMap::<String, Vec<&Row>>::new();
    let mut feedback = Vec::new();
    for (&id, &row) in rows {
        let assignment = plan[id];
        if let (Some(rating), Some(comment)) = (row.rating, &row.rating_comment) {
            feedback.push(RatingFeedback {
                assignment: id.into(),
                profile: assignment.profile.clone(),
                cohort: assignment.cohort.clone(),
                task: assignment.task.clone(),
                rating,
                comment: comment.clone(),
            });
        }
        by_task
            .entry(assignment.task.clone())
            .or_default()
            .push(row);
        by_cohort
            .entry(assignment.cohort.clone())
            .or_default()
            .push(row);
    }
    RunMetrics {
        overall: metrics(rows.values().copied()),
        modeled_rating_feedback: feedback,
        by_task: by_task
            .into_iter()
            .map(|(id, rows)| (id, metrics(rows)))
            .collect(),
        by_cohort: by_cohort
            .into_iter()
            .map(|(id, rows)| (id, metrics(rows)))
            .collect(),
    }
}

fn metrics<'a>(rows: impl IntoIterator<Item = &'a Row>) -> Metrics {
    let mut metrics = Metrics::default();
    let mut ratings = Vec::new();
    for row in rows {
        match row.outcome {
            Outcome::Pass => metrics.passed += 1,
            Outcome::Fail => metrics.failed += 1,
            Outcome::Blocked => metrics.blocked += 1,
            Outcome::ModelOnly => metrics.model_only += 1,
        }
        match row.rating {
            Some(rating) => {
                ratings.push(rating);
                if row.rating_comment.is_none() {
                    metrics.ratings_without_comment += 1;
                }
                match rating {
                    0..=6 => metrics.detractors += 1,
                    7..=8 => metrics.passives += 1,
                    _ => metrics.promoters += 1,
                }
            }
            None => metrics.unrated += 1,
        }
    }
    metrics.synthetic_nps = nps(&ratings, 0);
    metrics.synthetic_nps_minus_one = nps(&ratings, -1);
    metrics.synthetic_nps_plus_one = nps(&ratings, 1);
    metrics
}

fn nps(ratings: &[u8], shift: i32) -> Option<f64> {
    if ratings.is_empty() {
        return None;
    }
    let balance: i64 = ratings
        .iter()
        .map(|rating| match i32::from(*rating) + shift {
            ..=6 => -1,
            7..=8 => 0,
            _ => 1,
        })
        .sum();
    Some(100.0 * balance as f64 / ratings.len() as f64)
}
