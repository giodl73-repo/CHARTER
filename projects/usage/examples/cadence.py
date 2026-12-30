"""Convert the retained CADENCE paired CSVs to a USAGE packet."""
import argparse
import csv
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("study", type=Path, help="CADENCE research/usability-2026-12-28")
args = parser.parse_args()
dimensions = ("session", "cohort", "task", "wording", "mobile", "variant", "noise")
plans, runs = [], []


def rating_comment(row):
    complete = row["task_completed"] == "True"
    wording_miss = row["intent_label_match"] == "False"
    overflow = row["page_overflow"] == "True"
    drivers = ["task_completed" if complete else "task_failed"]
    terms = ["8.6 for completion" if complete else "5.4 for failure"]
    if wording_miss:
        drivers.append("wording_miss")
        terms.append("minus 1.2 for a wording miss")
    if overflow:
        drivers.append("viewport_overflow")
        terms.append("minus 0.75 for viewport overflow")
    terms.append(f"plus seeded noise ({row['noise']})")
    return {"reason": ", ".join(terms) + "; rounded and clipped to 0–10.", "drivers": drivers}

for phase, revision in (("before", "c63ab4a"), ("after", "40af61a")):
    folder = args.study / phase
    summary = json.loads((folder / "summary.json").read_text(encoding="utf-8"))
    with (folder / "synthetic-sessions.csv").open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    plans.append(sorted(tuple(row[key] for key in dimensions) for row in rows))
    runs.append({
        "revision": f"CADENCE {revision} / catalog {summary['snapshot']}",
        "command": f"python scripts/check-usability-panel.py --output {folder.as_posix()}",
        "environment": f"Chromium via Playwright 1.57.0 at {summary['site']}",
        "rows": [{
            "id": row["session"],
            "outcome": {"True": "pass", "False": "fail"}[row["task_completed"]],
            "evidence": f"{phase}/synthetic-sessions.csv#session={row['session']}",
            "friction": row["error"] or (row["evidence"] if row["task_completed"] == "False" else None),
            "rating": int(row["model_rating"]),
            "rating_comment": rating_comment(row),
        } for row in rows],
    })
    if summary["seed"] != 76126:
        raise SystemExit(f"Unexpected seed in {phase}")
if plans[0] != plans[1]:
    raise SystemExit("The CADENCE profiles and task variants differ between runs")

print(json.dumps({
    "schema": "charter.usage.v1",
    "seed": 76126,
    "rating_model": "CADENCE retained model: round and clip completion baseline (8.6 or 5.4) minus 1.2 for a wording miss and 0.75 for overflow, plus seeded noise.",
    "tasks": {task: {
        "question": f"CADENCE scripted {task} journey",
        "success": "Runner records the expected visible result for the task variant.",
    } for _, _, task, *_ in plans[0]},
    "plan": [{
        "id": session, "profile": session, "cohort": cohort, "task": task,
        "variant": json.dumps([wording, mobile, variant, noise]),
    } for session, cohort, task, wording, mobile, variant, noise in plans[0]],
    "baseline": runs[0],
    "retest": runs[1],
}))
