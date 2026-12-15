# FRAMES membership and acceptance

This host-owned record points to the [project entry point](../frames/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run the locked coordination example from the project quickstart. | The example selects Four-way stop and shows an action cue, evidence boundary, and failure mode. | Locked coordination example returned Four-way stop with the documented cues. |
| One failure and recovery | Review the example's unequal-authority failure mode before reusing its cue. | The reader can identify the condition that invalidates the analogy. | The example explicitly says to check whether the parties are peers or one owner has authority. It identifies unequal authority, urgency, or safety rules as conditions that invalidate the cue. |

Tested revision: CHARTER `9d8f391d24544a76f09f2efd3d4747ebd9023603`, FRAMES tree `1d7228b482678df21de1f82e6815000e22d860ae`.
Reviewer and review date: Automated acceptance replay, 2026-12-15 on Windows.
Decision and open evidence: The locked coordination example and both public-scope Rust tests passed. The boundary check inspected the example output for the documented failure condition.
