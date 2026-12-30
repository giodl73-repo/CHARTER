"""Emit a seeded example panel for a fictional results product."""
import argparse
import json
import random

COHORTS = [
    ("first_visit", "Share a result today", "first visit", "phone", "send results", "export"),
    ("repeat_user", "Reuse last week's report", "weekly use", "desktop", "download report", "export"),
    ("keyboard_user", "Export without a pointer", "occasional use", "keyboard only", "save selection", "export"),
    ("reviewer", "Verify where a result came from", "domain expert", "desktop", "original source", "verify"),
    ("low_bandwidth", "Check evidence on a slow connection", "first visit", "slow phone", "where is the proof", "verify"),
    ("plain_language", "Explain a result to a colleague", "new to the domain", "tablet", "how do we know", "verify"),
]

TASKS = {
    "export": {"question": "How do I share the chosen results?", "success": "The export contains the selected rows."},
    "verify": {"question": "Where did this result come from?", "success": "The source record identifies the selected result."},
}


def session(assignment, profile, time_available, noise, after):
    context = profile["context"]
    task = assignment["task"]
    ready = after or profile["cohort"] not in {"first_visit", "keyboard_user"}
    discoverable = after or task != "verify" or profile["cohort"] == "reviewer"
    slow = "slow phone" in context and time_available == 30
    drivers, reasons = [], []
    if not ready:
        drivers.append("export_control")
        reasons.append("the export control is inaccessible in this context")
    if not discoverable:
        drivers.append("source_label")
        reasons.append("the source link uses unfamiliar wording")
    if slow:
        drivers.append("time_budget")
        reasons.append("the source takes longer than the available time")
    passed = not drivers
    if passed:
        drivers.append("task_completed")
        reasons.append("the expected result is available within the session constraints")
    reason = "; ".join(reasons)
    rating = max(0, min(10, round((8.5 if passed else 6.5) - (0 if passed else len(drivers)) + noise)))
    return {
        "id": assignment["id"],
        "outcome": "model_only",
        "evidence": f"Illustrative rules for {task}: {reason}.",
        "rating": rating,
        "rating_comment": {"reason": f"Modeled score drivers: {reason}.", "drivers": drivers},
    }


def make_study(seed):
    rng = random.Random(seed)
    profiles, plan, inputs = {}, [], []
    for cohort, goal, familiarity, device, wording, task in COHORTS:
        for index in range(1, 5):
            key = f"{cohort}-{index}"
            seconds = rng.choice([30, 90, 180])
            entry = rng.choice(["home", "shared result"])
            profile = {
                "cohort": cohort,
                "goal": goal,
                "familiarity": familiarity,
                "context": f"{device}; {seconds}s available; starts from {entry}",
                "vocabulary": [wording],
            }
            profiles[key] = profile
            assignment = {"id": key, "profile": key, "cohort": cohort, "task": task, "variant": profile["context"]}
            plan.append(assignment)
            inputs.append((assignment, profile, seconds, rng.gauss(0, 0.9)))

    def run(after):
        return {
            "revision": "fictional-rules-after" if after else "fictional-rules-before",
            "command": f"python examples/panel.py --seed {seed}",
            "environment": "Seeded rules for a fictional product",
            "rows": [session(*entry, after) for entry in inputs],
        }

    return {
        "schema": "charter.usage.v1",
        "seed": seed,
        "recommendation": {
            "target": "fictional results product",
            "question": "How likely are you to recommend this product to someone with the same task?",
        },
        "rating_model": "Round and clip 8.5 when the modeled task would pass, or 6.5 minus one per barrier otherwise, plus fixed seeded noise (SD 0.9).",
        "profiles": profiles,
        "tasks": TASKS,
        "plan": plan,
        "baseline": run(False),
        "retest": run(True),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=42)
    args = parser.parse_args()
    if not 0 <= args.seed < 2**64:
        parser.error("--seed must be an unsigned 64-bit integer")
    print(json.dumps(make_study(args.seed), indent=2))
