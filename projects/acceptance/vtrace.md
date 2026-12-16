# VTRACE membership and acceptance

This host-owned record points to the [project entry point](../vtrace/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/vtrace`, run `cargo run --locked -- .`. | The package passes structural validation. | Exit 0 with `VTRACE validation passed`. The locked suite passed all 36 tests. |
| One failure and recovery | In an isolated checkout, move `docs/vtrace/TRACE.md` aside, run the same command, then restore the file and repeat. | The checker reports a missing trace and clears the finding once it is restored. | Exit 1 with one `missing required VTRACE artifact TRACE.md` finding at line 1. After restoration, exit 0 with no findings. |

Tested revision: `cea1e39fadbbaf54d88509ed7074edbccd67ea93`.
Reviewer and review date: CHARTER project acceptance replay, December 15, 2026.
Decision and open evidence: The native self-package and missing-artifact recovery passed. The independent hosted inspector is qualified at its own published source revision.

## Public package inspector

On December 15, 2026, Chromium at 390 × 844 CSS pixels exercised the
[published inspector](https://giodl73-repo.github.io/CHARTER/vtrace/).
The synthetic package initially reported one finding. In `TRACE.md`,
changing `REQ-002` to `REQ-001` and checking by keyboard cleared it.
The native report still recorded `WP-001` as open and described the inputs
as caller assertions. Restoring the draft reproduced the original native
report byte for byte.

The [public build receipt](https://giodl73-repo.github.io/CHARTER/vtrace/build.json)
identifies commit `c2917169cf14c231324735485122e41bdadd49ac`. Run TRACKER's
`scripts/check-workbench-ux.cjs` with Playwright to reproduce this browser
check.
