# CHARTER repository acceptance

The workspace maintainer owns repository setup. Follow the [setup guide](contracts/repo-setup.md)
with a local `charter-repo` binary. The [license notice](LICENSE.md) covers
the starter and imported projects.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Run `charter-repo setup <fresh-directory>`, then `charter-repo check <fresh-directory>`. | Setup creates four starter files. The check reads the panel and identifies outstanding evidence. | Four files created. The check recognized the root panel and listed five missing evidence items in the blank record. |
| One failure and recovery | Check the blank draft, supply a completed record, rerun setup, and check again. | The missing findings clear. Setup preserves the completed record. | The corrected record cleared all five missing findings and retained its SHA-256 during repeated setup. |
| Member verification | Run `charter-repo check . --json` from CHARTER. | A structured membership outcome for each registered project. | All 11 members passed. |

Tested revision: CHARTER `a84dbd4d` with the local acceptance documentation updates.
Environment and tool versions: Windows with the local Rust `charter-repo` build.
Reviewer and review date: Automated portfolio audit, 2026-12-13.
Decision and open evidence: Setup and member structure verified. The owning
review panel tracks project runtime checks and legacy advisories.

## Setup replay on public main

At CHARTER `166f792cdf7d5819127d1f8c5a28095635c4f9f5`, setup in a
disposable directory created four starter files. The first check found
five missing evidence items. Supplying the completed acceptance record
cleared all five. Repeating setup preserved its SHA-256. A separate check
of CHARTER reported all 11 member records passed and 380 advisories, with
zero missing items and zero errors. All five locked CLI tests passed:

    cargo test --locked --manifest-path tools/charter-repo/Cargo.toml

Verified on Windows on 2026-12-15.
