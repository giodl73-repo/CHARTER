# VTRACE membership and acceptance

This host-owned record points to the [project entry point](../vtrace/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Validate the native VTRACE self-package using the documented command. | The package passes structural validation. | Pending replay. |
| One failure and recovery | In a temporary copy omit TRACE.md and repeat the check. | The checker reports a missing trace and clears the finding once it is restored. | Pending replay. |

Tested revision: Pending.
Reviewer and review date: Pending.
Decision and open evidence: Initial membership record. Complete the pending checks before recording runtime acceptance.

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
check. The native self-package replay above remains pending.
