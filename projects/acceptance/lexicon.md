# Historical LEXICON membership and acceptance

This record describes CHARTER's former LEXICON import. Current source, books,
and inspector are maintained by [LEXICON](https://github.com/giodl73-repo/LEXICON).

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Render both [Environment](https://github.com/giodl73-repo/CHARTER/blob/76fc416ac8d5abf34047f195d4d3b8c2fbe7276d/projects/lexicon/tables/examples/environment.md) and [Deployment Identity](https://github.com/giodl73-repo/CHARTER/blob/76fc416ac8d5abf34047f195d4d3b8c2fbe7276d/projects/lexicon/tables/examples/deployment-identity.md) with `pandoc --from=gfm --to=html`. Serve them at their original filenames. In Chromium at 390 × 844, open Environment at `#sense-governed-deployment` and follow Deployment Identity by keyboard. | The link resolves to the operated-deployment sense. Its Environment link returns to the governed-deployment sense. | Both links selected the intended heading as the browser's fragment target. |
| One failure and recovery | In a scratch render, replace `#sense-operated-deployment` with `#sense-missing`, reload the Environment page, and follow the link. Restore the original fragment and repeat. | The unresolved fragment selects no target and the restored link selects the cited sense. | Chromium reported no `:target` for the broken fragment. The restored link selected `sense-operated-deployment`. |

Tested revision: `f53470e6128276167a554878ecd72273e9d4817c`.
Reviewer and review date: CHARTER project acceptance replay, December 15, 2026.
Decision and open evidence: The source reader scenario passed. The forward link makes the existing Deployment Identity relationship navigable from either page. Publication and semantic review of unresolved candidate terms are separate work.

## Public reference inspector

On December 15, 2026, Chromium at 390 × 844 CSS pixels ran the declared
query fixture in the then-hosted CHARTER inspector.
The report included the declared query state and marked workspace review
assurance as outside the check. A malformed reference removed validated
exports and was rejected. Restoring the reference and running the
inspection by keyboard reproduced the original report byte for byte.

The public receipt at the time identified commit `59e62748c3fdb15d1e5acc82609b9e3124dce1c7`. The [standalone inspector](https://giodl73-repo.github.io/LEXICON/inspector/)
has its own release receipt.
