# USAGE

Use public questions and seeded synthetic sessions to find where a product
fails to answer a real question, help someone find a feature, or support a
reader's task. The Rust library and CLI check the study packet and recalculate
results from its raw rows.

1. Collect questions in the language people use. Record the public source URL
   when available and paraphrase where appropriate. Keep private material and
   unnecessary personal information out of shareable packets.
2. Translate each question into a task with an observable success criterion.
   Choose profiles, cohorts, variants, and a seed. Freeze the assignments
   before the baseline, and reserve fresh questions for a later discovery test.
3. Run each assignment at a pinned revision and retain the evidence. Capture
   the first point of friction and blocked runs. If you use a rating model,
   document its assumptions and retain individual scores and missing ratings.
4. Prioritize observed gaps, make targeted changes, and rerun the same
   assignments. Inspect recovery, regressions, and unresolved cases. Use fresh
   questions to assess whether the improvement transfers beyond the original
   sample. Record the fix and follow-up in the owning repo's VTRACE or issue.

See the [roadmap](ROADMAP.md) for fresh-question testing and downstream adoption.

For search tasks, use [SEARCH](../search/README.md) to verify ranks, filters,
visible labels, and empty results from the same replay. Keep task success
and friction in the USAGE packet.

## Run the checker

From this directory:

~~~sh
cargo run --locked -- examples/study.json
cargo test --locked
~~~

For CI, install with `cargo install --locked --path projects/usage` from a
CHARTER checkout and run `charter-usage path/to/study.json`. Invalid packets
exit nonzero. A valid packet can describe a broken product. To make completion
a release gate, apply the adopting repo's policy to the JSON report. Rust
consumers can call `charter_usage::check` directly.

Use the [validation fixtures](fixtures/README.md) to test the CLI or a
consumer against known inputs and expected output.

The [example packet](examples/study.json) is the v1 template. A task has a
question, success criterion, and optional HTTPS source pointer. Every
assignment names a profile, cohort, task, and variant, including any relevant
device, wording, or model inputs. Each run records its revision, command,
environment, and one evidence row per planned assignment. A retest uses the
same assignment IDs. Preserve the original plan and raw artifacts alongside
the packet so reviewers can inspect the pairing. Evidence strings point to
raw traces or describe a retained observation.

`pass`, `fail`, and `blocked` describe task execution. A failure or block
requires a friction note. `model_only` describes a simulated preference or
fit score without a completed product task. The report derives task counts
and synthetic NPS overall, by task, and by cohort, including missing ratings and sensitivity to a
one-point shift in either direction. Synthetic ratings provide a model
diagnostic. Human sentiment and unaided discovery require their own evidence.
A checker pass verifies the supplied packet's structure, pairing and
arithmetic. Reviewers verify the source links, run provenance, and claims
against the retained artifacts.

## Verify retained artifacts

Before running the study, fill in the packet's protocol and expected baseline
revision. Set `baseline.rows` to an empty array and `retest` to null. Save the
plan independently of the runner, for example in a reviewed commit.

~~~sh
charter-usage freeze baseline-template.json > baseline-plan.json
~~~

When the fix is ready, prepare a template with the planned retest revision
and empty retest rows. Extend the baseline plan before running the retest.
The extension checks that the original protocol and baseline revision still
match. If both target revisions are known upfront, freeze a paired template
directly.

~~~sh
charter-usage extend baseline-plan.json paired-template.json > paired-plan.json
~~~

Populate the study packet from the runner, then generate and keep a receipt
with its raw outputs. Add one flag per artifact. Paths are relative to the
study packet's directory and use forward slashes. Use just the baseline flag
and baseline plan for a single-run study. Keep the baseline packet and
receipt when extending a study so its original artifacts can still be checked
against the initial record.

~~~sh
charter-usage seal study.json paired-plan.json --baseline before/sessions.csv --retest after/sessions.csv > receipt.json
charter-usage verify study.json paired-plan.json receipt.json
~~~

`verify` checks the frozen assignments, task definitions, roster, scoring
protocol and expected revisions, then verifies the receipt's SHA-256
checksums for the packet, plan and listed artifacts. It returns the study
report with a verification summary. Keep the frozen plan and receipt in
reviewed or independently retained storage. The checks establish consistency
with those records. Execution remains runner-attested, and task claims still
need review against the raw evidence. Windows PowerShell 5.1 users should
capture JSON output as UTF-8 without a BOM.

## Synthetic panels and recommendation feedback

Use the optional `profiles` roster to define each fictional user's cohort, goal,
familiarity, context, and vocabulary before assigning tasks. Include constraints
that change the journey, such as input method, device, connection, time budget,
and entry point. Vary those conditions within cohorts where practical, and
record cohort counts alongside results. The checker counts distinct assigned
profiles per cohort and validates roster references and cohort membership.
The roster and assignments apply to both passes.

From this directory, run the illustrative seeded panel:

~~~sh
python examples/panel.py --seed 42 > panel.json
cargo run --locked -- panel.json
~~~

It runs 24 fictional profiles across six cohorts through modeled conditions for
a fictional product, including first-time visits, recurring use, keyboard
navigation, source checking, a slow connection, and unfamiliar vocabulary.
All demo rows are `model_only`. A cohort mix exercises different scenarios
and supplies no estimate of their prevalence in the actual user base.

With recommendation scoring, record the exact `recommendation.question` and
`recommendation.target` along with the `rating_model`. Use one recommendation
target and prompt per packet so that the aggregate has a clear meaning.
A rated row may include `rating_comment` with a `reason` and a list of
`drivers` for recurring factors. Describe the factor that affected the score.
The JSON report retains these as `modeled_rating_feedback` with the assignment,
profile, cohort, task, and score. It also counts rated rows missing a comment.
CADENCE comments explain the recorded scoring inputs, including wording misses
and overflow. Keep observations and synthetic reasons in their corresponding
fields, and quote human feedback only from a separately documented study.

NPS is 100 × (promoters minus detractors) / rated rows. Promoters score 9–10,
passives score 7–8, and detractors score 0–6. The sensitivity check shifts
all ratings by one point in each direction within the 0–10 range. If a profile
rates several tasks, the overall score pools those ratings. Use task-level
results to review an individual task and report missing ratings separately.

## Prior studies

- CADENCE's paired browser sessions exposed startup races, viewport overflow,
  and unfamiliar labels. Its public question bank broadened coverage beyond the
  scripted panel. Feed the original CSVs through the [CADENCE adapter](examples/cadence.py)
  with `python examples/cadence.py /path/to/CADENCE/research/usability-2026-12-28`,
  capture stdout as a JSON packet, and run the checker. The adapter checks
  the retained session, cohort, task, wording, viewport, variant, and noise
  fields across both passes. This replay checks retained results.
- LIBRO kept manuscript revisions and modeled scores paired. Its passage
  review supplied direct evidence about edits. LIBRO credits REVISTA's fictional
  profile groups, raw ratings by edition, and separate recommendation targets.
  Give each target its own task ID to keep the scores interpretable.
- OCEANIA is a candidate for a question-to-atlas-task pilot. Its original
  synthetic study artifacts still need to be located before writing an adapter.

Software and technical documentation follow [CHARTER's license](../../LICENSE.md).
