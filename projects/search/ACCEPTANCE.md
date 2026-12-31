# SEARCH acceptance record

The CHARTER host panel owns SEARCH review. This first release supplies a
repository-local checker and portable Rust library.

Tested revision: Working tree based on `f0974caacddee98c9f35494026e7e8b839930552`. Reviewer and review date: Integrating agent, 2026-12-30.

| Requirement | Evidence |
| --- | --- |
| Check ranks, facets, exclusions, labels, and honest empty results | The checked-in six-case example passed. The Rust suite also exercised valid failing results and invalid captures with missing or changed evidence. |
| Exercise an existing downstream adapter | Folio `74d60cfe62d0a173b5f78b2d2143db5f9bd5ddd0` and Octavo `b79879096045616e075d56881c7d63c8179114c3` passed a 14-case OCEANIA replay. Eleven of 12 expected destinations ranked first, all 12 appeared in the top three, and both empty-result controls passed. The replay reused previously reviewed queries. |
| Supply a repeatable repository gate | `charter-search PLAN.json RESULTS.json` emits per-case JSON and fails the process when requirements are unmet. The SEARCH workflow runs the checker, formatting, tests, and Clippy. |

Decision and open evidence: The rule and checker are ready for opt-in consumer
CI. The Folio replay used its connected browse adapter with local catalog data.
The SEARCH project does not yet run in downstream CI.
