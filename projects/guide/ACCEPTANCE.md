# GUIDE acceptance record

## Scope

Help a maintainer design a task walkthrough that a reader can discover,
follow, and verify. The initial deliverable is guidance, a Markdown template,
and two references. The CHARTER review panel owns the portfolio review.
MDVIEW provides a runnable formatting example.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From the project index, open GUIDE and the template. Compare the two reference examples. | Readers can find a starting point, distinguish the task from its expected result, and see how to reuse the structure. | The index, README, and template links were verified locally. Fresh-reader task completion is pending. |
| One failure and recovery | Use a sample task with a rejected input and follow the template's recovery section. | A reader finds the correction and identifies the current result. | Pending fresh-reader session. |
| Documentation integration | Run the Rust CHARTER checker on the host and verify changed Markdown paths. | GUIDE is recognized as a source-only project and the local paths resolve. | Local structural check passed. |

Tested revision: Working tree based on faeace36f586e3e925786ae88623d4a18188097e.
Reviewer and review date: Integrating agent, 2026-12-09.
Decision and open evidence: Initial documentation is structurally checked, and the MDVIEW formatting and recovery rehearsal passed. Fresh-reader validation remains pending.

## MDVIEW formatting and recovery rehearsal

On Windows with Rust 1.95.0, the integrating agent started in a clean
checkout of MDVIEW at `d17c7d7b87f342794ff7d6c2638b22998b78c131` and
located the [published walkthrough](https://github.com/giodl73-repo/MDVIEW/blob/d17c7d7b87f342794ff7d6c2638b22998b78c131/docs/guides/proof-rendering.source.md)
from the repository README. The documented locked Cargo command compiled
one file to `guide.html`. The rendered HTML contained the title, four
task sections in order, and the command code block.

With a missing source path, PROOF reported that it found no source files,
returned exit code 0, and preserved the prior HTML. After restoring the
documented input path, the command reported one compiled file and produced
the same output SHA-256,
`a6c6f86e043dabf110a0f62b99c48181d72dfb341cfa6b6c9126a89c53faf3be`.
The exercise confirms the documented workflow and recovery behavior.
Reader observations are still pending.
Guide: TEMPLATE.md
