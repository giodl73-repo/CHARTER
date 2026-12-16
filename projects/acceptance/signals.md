# SIGNALS membership and acceptance

This host-owned record points to the [project entry point](../signals/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Use the project convention to compare a proposed change with the status quo. | The decision names an expected observation and evidence that could change it. | The [checkout replay](../signals/docs/decision-replay.md) compared the documentation pilot with the existing quickstart and identified the evidence needed to proceed. |
| One failure and recovery | Revisit a proposal lacking comparison evidence and retain the open decision. | The record keeps missing evidence explicit. | The absent path exited nonzero and kept the decision open. The corrected tracked-file lookup returned all three required instructions. |

Tested base: CHARTER `98687ce8a1664ad955a5e851436f1a1b2fc52715` plus the linked checkout exercise.
Reviewer: Automated portfolio replay on Windows.
Decision and open evidence: Accepted the checkout exercise for a documentation pilot. Plugin command execution and first-time reader adoption remain open. The CHARTER role checker passed and reported 329 advisories, down from 333 after adding the workflow roles' metadata.
