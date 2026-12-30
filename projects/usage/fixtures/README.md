# USAGE validation fixtures

Run `cargo test --locked --test fixtures` from the USAGE project directory.
The test runs the compiled CLI on each packet and compares its output with
independently specified values in [cases.json](cases.json). Expected values
use JSON Pointers, so another tool can load the same packets and assertions.

| Packet | What it exercises |
| --- | --- |
| [Paired mixed outcomes](paired-mixed.json) | Recovery, regression, unresolved work, observed versus modeled rows, an absent rating, comment coverage, NPS categories and sensitivity, and one profile assigned twice. |
| [Unrated baseline](baseline-unrated.json) | A single run with an observed success and no NPS denominator. |
| [Invalid duplicate](invalid-duplicate.json) | A repeated assignment result must fail with a diagnostic. |

The [receipt test](../tests/receipt.rs) uses temporary copies to exercise
file changes, missing files, wrong revisions, incomplete runs, and paths
outside the study folder. The corpus uses fictional data. Keep product
observations in the adopting repo's evidence.
