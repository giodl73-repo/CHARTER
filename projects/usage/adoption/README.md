# USAGE adoption candidates

| Repository | First study |
| --- | --- |
| [ICELINES](https://github.com/giodl73-repo/ICELINES) | Completed first pilot. Reuse its 100-question audit and search replay as examples of frozen tasks, scoped answers, and retrieval evidence. |
| [MAXIM](https://github.com/giodl73-repo/MAXIM) | Recommended next pilot. Start from the reference-library landing page and measure whether real questions lead readers to the exact guide section that answers them. |
| [TERRAIN](https://github.com/giodl73-repo/TERRAIN) | Import a synthetic site list, plan balanced territories, explain the tradeoff, and export GeoJSON. |
| [PROOF](https://github.com/giodl73-repo/PROOF) | Diagnose and repair realistic Markdown findings, then export the corrected artifact. |
| [BISECT](https://github.com/giodl73-repo/BISECT) | Use a published walkthrough to locate plan inputs, interpret a comparison, and reproduce one result. |
| WITNESS | In the authorized private repo, use a synthetic scenario to produce an evidence-backed result and have a second reader reconstruct the evidence from the replay. |
| [CADENCE](https://github.com/giodl73-repo/CADENCE) | Freeze new public questions and measure whether unfamiliar wording leads to the right guide or tool. The retained paired run is the regression reference. |
| [OCEANIA](https://github.com/giodl73-repo/OCEANIA) | Start with a place or ocean phenomenon, find a matching atlas record, and identify the supporting source and stated limits. |
| [LIBRO](https://github.com/giodl73-repo/LIBRO) | Replay paired editions and modeled recommendation reasons, then compare them with passage-level evidence. |
| REVISTA | Verify issue, masthead, and publication recommendation targets independently when the original panel artifacts are located. |

## ICELINES pilot

The [merged ICELINES wave](https://github.com/giodl73-repo/ICELINES/tree/50be967b7ee11606fd738325f601f24577924dbc/context/waves/2026-12-29-usage-pilot)
contains the question bank, frozen rubric, baseline, local replay, and
receipts. The local replay found 23 full answers, 27 partial answers, 20
in-scope answers not demonstrated, and 30 questions outside scope.
The separate search comparison raised top-five retrieval of complete
answer sections from 7 to 21 of 23. The published baseline remains
available for comparison.

### Verify the handoff on a fresh machine

From a CHARTER checkout, install the CLI with
`cargo install --locked --path projects/usage`. In an ICELINES
checkout at the commit linked above, open
`context/waves/2026-12-29-usage-pilot/local-retest` and run:

~~~sh
charter-usage verify study.json plan.json receipt.json
~~~

Verification uses the committed packet and files. A fresh execution
uses the browser, native, and cache prerequisites in the
[ICELINES replay guide](https://github.com/giodl73-repo/ICELINES/blob/50be967b7ee11606fd738325f601f24577924dbc/context/waves/2026-12-29-usage-pilot/local-retest/README.md).

### Pilot design

Begin on the public landing page in a fresh session. Test mobile and desktop
with fictional profiles representing a first-time hockey fan, a historical
stats reader, a fantasy manager, and a keyboard user. Record the first action
and the first friction point. Score discovery from the landing page separately
from completion after reaching the workbench. Record correctness against the
pinned data and expected calculation. Use the CLI as a secondary comparison
and inspect the season or time window each number represents.

| Public question, paraphrased | Observable success |
| --- | --- |
| How do Gretzky and Lemieux compare at their scoring peaks? [Discussion](https://www.reddit.com/r/nhl/comments/1s47d6s/) | Find a two-player comparison, identify both peak seasons using an agreed minimum games threshold, and verify points per game against the pinned season records. The visible answer specifies raw or era-adjusted scoring. |
| Which less widely rostered players could help with hits, blocks, or shots? [Discussion](https://www.reddit.com/r/fantasyhockey/comments/zz0i7y/) | Find category filters and produce a shortlist for a fixed date range. If roster availability is supplied, verify it against a fixed mock league roster. Otherwise record the public-data shortlist and flag league availability as unsupported in this run. |

### Preliminary observations from December 29, 2026

- In Chromium at 390 × 844, the landing page returned HTTP 200 and showed
  **NHL Fantasy Tracker**. Its initial DOM contained zero anchors whose href
  included `workbench`. The documented direct workbench URL returned HTTP 200
  and showed **League leaders**. The difference gives the first discovery
  test a concrete starting point. [Landing page](https://giodl73-repo.github.io/ICELINES/)
  · [Workbench](https://giodl73-repo.github.io/ICELINES/workbench/)
- The local `icelines 0.26.0` debug binary ran
  `query compare "Wayne Gretzky" "Mario Lemieux" --seasons 38` and displayed
  both players. Its top head-to-head table showed GP and PPG without a season
  label beside those numbers. The command help documentation describes
  `--seasons` as controlling the career-arc rows after the head-to-head.
  Add a check that verifies the visible result identifies the time window
  before treating the comparison as an answer about peak seasons.
- These were exploratory checks. A scored baseline needs an exact browser
  build or deployed source identity, a pinned data package, expected answers,
  and a frozen roster. Keep any adoption manual and local, following the
  ICELINES checkout's validation and publishing rules.

## MAXIM starter

Freeze 30 sourced questions across three guide sections. Give newcomer,
practitioner, and researcher profiles the same pinned starting page.
For each task, record the first query, exact guide anchor, time to the
first useful result, and whether the displayed passage satisfies the
expected answer. Distinguish hard-to-find answers from gaps in the
guide. Reserve fresh questions for testing whether the improvements
transfer. Use the [USAGE packet and receipt workflow](../README.md) in
MAXIM's own wave.
