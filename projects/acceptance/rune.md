# RUNE membership and acceptance

This host-owned record points to the [project entry point](../rune/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open the retained descriptor fixture in the [public contract inspector](https://giodl73-repo.github.io/CHARTER/rune/). | The inspector identifies the descriptor and recognized profile. | The native report identified `sample.entity` and the artifact download matched the report's artifact bytes. |
| One failure and recovery | Set the descriptor version to `999.0.0`, run by keyboard, then restore the fixture. | The original descriptor can be inspected again after the rejected version. | The invalid version hid results, disabled the generated artifact, and left the exact draft downloadable. Restoring the fixture reproduced the original native report byte for byte. |

Tested revision: `b5dfd95bceb0380bb0f9dc84ffdb10deb49df98a`, staged by
CHARTER revision `76fc416ac8d5abf34047f195d4d3b8c2fbe7276d` and recorded in the [public receipt](https://giodl73-repo.github.io/CHARTER/rune/provenance.json).
Reviewer and review date: Automated Chromium replay at 390 × 844 and
1280 × 900 CSS pixels, December 15, 2026. Run TRACKER's `scripts/check-workbench-ux.cjs`
with Playwright to reproduce the browser checks.

Decision and open evidence: The published descriptor workflow passed at
both widths, including native artifact download, version refusal, and
exact report recovery. This record covers the included sample descriptor.
