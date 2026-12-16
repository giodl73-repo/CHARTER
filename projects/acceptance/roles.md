# ROLES membership and acceptance

This host-owned record points to the [project entry point](../roles/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/roles`, run `pwsh -NoProfile -File tests/check-proof.ps1` against the retained minimal panel and invalid fixture. | The minimal panel is accepted. | The minimal panel exited 0 with `OK`. |
| One failure and recovery | Inspect the invalid-slug result from the same proof, then run `pwsh -NoProfile -File tools/check-roles.ps1 -Path examples/minimal`. | The checker exposes a structured diagnostic, and the minimal panel still passes. | The invalid fixture exited 1 with `slug must be lowercase kebab-case`. Rechecking the minimal panel exited 0. |

Tested revision: `42e85097b6114fbc27896e325aab34e9eecdb368`.
Reviewer and review date: Automated PowerShell replay, December 15, 2026.
Decision and open evidence: The fixture proof passed. It covers role
metadata validation. Review quality and downstream adoption require
evidence from the owning repositories.
