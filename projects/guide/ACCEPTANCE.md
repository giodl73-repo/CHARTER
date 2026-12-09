# GUIDE acceptance record

## Scope

Help a maintainer design a task walkthrough that a reader can discover,
follow, and verify. The initial deliverable is guidance, a Markdown template,
and two references. The CHARTER review panel owns the portfolio review.
MDVIEW integration is a downstream follow-up.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From the project index, open GUIDE and the template. Compare the two reference examples. | Readers can find a starting point, distinguish the task from its expected result, and see how to reuse the structure. | The index, README, and template links were verified locally. Fresh-reader task completion is pending. |
| One failure and recovery | Use a sample task with a rejected input and follow the template's recovery section. | A reader finds the correction and identifies the current result. | Pending fresh-reader session. |
| Documentation integration | Run the Rust CHARTER checker on the host and verify changed Markdown paths. | GUIDE is recognized as a source-only project and the local paths resolve. | Local structural check passed. |

Tested revision: Working tree based on faeace36f586e3e925786ae88623d4a18188097e.
Reviewer and review date: Integrating agent, 2026-12-09.
Decision and open evidence: Initial documentation is structurally checked. Fresh-reader validation and MDVIEW rendering are pending.
