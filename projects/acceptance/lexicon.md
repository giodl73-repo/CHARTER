# LEXICON membership and acceptance

This host-owned record points to the [project entry point](../lexicon/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Render both [Environment](../lexicon/tables/examples/environment.md) and [Deployment Identity](../lexicon/tables/examples/deployment-identity.md) with `pandoc --from=gfm --to=html`. Serve them at their original filenames. In Chromium at 390 × 844, open Environment at `#sense-governed-deployment` and follow Deployment Identity by keyboard. | The link resolves to the operated-deployment sense. Its Environment link returns to the governed-deployment sense. | Both links selected the intended heading as the browser's fragment target. |
| One failure and recovery | In a scratch render, replace `#sense-operated-deployment` with `#sense-missing`, reload the Environment page, and follow the link. Restore the original fragment and repeat. | The unresolved fragment selects no target and the restored link selects the cited sense. | Chromium reported no `:target` for the broken fragment. The restored link selected `sense-operated-deployment`. |

Tested revision: `f53470e6128276167a554878ecd72273e9d4817c`.
Reviewer and review date: CHARTER project acceptance replay, December 15, 2026.
Decision and open evidence: The source reader scenario passed. The forward link makes the existing Deployment Identity relationship navigable from either page. Publication and semantic review of unresolved candidate terms are separate work.

## Public reference inspector

On December 15, 2026, Chromium at 390 × 844 CSS pixels ran the declared
query fixture in the [public inspector](https://giodl73-repo.github.io/CHARTER/lexicon/inspector/).
The report included the declared query state and marked workspace review
assurance as outside the check. A malformed reference removed validated
exports and was rejected. Restoring the reference and running the
inspection by keyboard reproduced the original report byte for byte.

The [public receipt](https://giodl73-repo.github.io/CHARTER/lexicon/inspector/provenance.json)
identifies commit `59e62748c3fdb15d1e5acc82609b9e3124dce1c7`. Run TRACKER's
`scripts/check-workbench-ux.cjs` with Playwright to reproduce this browser
check.
