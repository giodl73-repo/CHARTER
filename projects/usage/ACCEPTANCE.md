# USAGE acceptance record

The CHARTER host panel owns review of this project. The initial scope is
evidence checking for externally run synthetic usage studies.

| Requirement | Check and observed result |
| --- | --- |
| Verify coverage, provenance fields and raw ratings | `cargo test --locked --manifest-path projects/usage/Cargo.toml` passed the paired fixture, invalid packet controls and model-only case. |
| Reconcile an adopting repo's retained results | The CADENCE adapter and CLI processed both 100-row panels. Completion was 78 then 100. Synthetic NPS was −12 then +18. The checker returned 22 recoveries, zero regressions and zero unresolved assignments. |
| Keep the checking core portable | `cargo check --locked --manifest-path projects/usage/Cargo.toml --lib --target wasm32-unknown-unknown` passed. |

Tested revision: Working tree based on `eda11beae5a8204f5ce9a10d00094c900848d59f`.
Reviewer and review date: Integrating agent, 2026-12-29.
Decision and open evidence: Local CLI and library verified using the fixture
and CADENCE's retained data. The ICELINES adoption below adds a paired
audit and local retest. The CLI is the initial delivery for repository-local study
packets that may contain restricted evidence. The USAGE steward can revisit
a Pages workbench when a public example and browser release are ready.

Host integration: `charter-repo check . --json` reported USAGE membership
passed with no gaps or missing files. Formatting, Clippy with warnings
denied, and `git diff --check` passed.

## Panel and rating feedback follow-up

The seeded panel example at seed 42 checked 24 modeled profiles across six
cohorts, with 24 comments in each pass and no observed completion claims.
The CADENCE adapter retained 200 modeled rating explanations from the
original inputs. Completion, synthetic NPS, and recovery figures matched
the first replay. The follow-up tests also reject inconsistent cohort
references and comments without a rating, and count missing comments.

## Frozen-plan and receipt follow-up

On the same CHARTER base, the native CLI replayed the retained CADENCE
packet with a baseline plan, a paired plan and a receipt for four artifacts
(two CSVs and two summaries). Verification passed for both expected revisions
and all four SHA-256 checksums. The report retained 22 recoveries and
synthetic NPS of -12 and +18. The plan was derived retrospectively for this
replay. A fresh prospectively frozen study is pending.

The locked CLI test rejected changed assignments, wrong revisions, missing
rows, a changed packet, changed or missing artifacts, incomplete receipt
coverage, and a path outside the study folder. The suite, Clippy, portable
WebAssembly compile check and diff check passed.

## Fixture corpus

The CLI fixture suite passed three published packet cases covering a mixed
paired study, an unrated baseline and rejection of duplicate result rows.
The full suite, formatting, Clippy and diff check passed.

## ICELINES downstream adoption

The [merged ICELINES pilot](https://github.com/giodl73-repo/ICELINES/pull/303)
retains five independently verifiable packets at ICELINES revision
`50be967b7ee11606fd738325f601f24577924dbc`. Run
`charter-usage verify study.json plan.json receipt.json` from each
packet directory. The [adoption guide](adoption/README.md#verify-the-handoff-on-a-fresh-machine)
identifies the full local retest and how to pick it up on another computer.
The local retest uses synthetic ratings. A published retest remains open.
