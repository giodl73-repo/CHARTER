# SIGNALS membership and acceptance

This host-owned record points to the [project entry point](../signals/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Use the project convention to compare a proposed change with the status quo. | The decision names an expected observation and evidence that could change it. | The [checkout replay](../signals/docs/decision-replay.md) compared the documentation pilot with the existing quickstart and identified the evidence needed to proceed. |
| One failure and recovery | Revisit a proposal lacking comparison evidence and retain the open decision. | The record keeps missing evidence explicit. | The absent path exited nonzero and kept the decision open. The corrected tracked-file lookup returned all three required instructions. |

Tested revision: CHARTER `76fc416ac8d5abf34047f195d4d3b8c2fbe7276d`.
Reviewer and review date: Automated checkout replay on Windows, December 15, 2026.
Decision and open evidence: The documented missing path exited 1. The corrected
query exited 0 and listed the quickstart, competitor instructions, and topic
status instructions. The documentation pilot can proceed. Plugin command
execution and first-time reader adoption remain open.
