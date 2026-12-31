# CHARTER

What should a repository promise, who reviews that promise, and where can
someone see the evidence? CHARTER gives those questions a place in the repo.
It works for a library, a research project, a game, or a portfolio with several
projects under one roof.

## Set up or check a repository

From a CHARTER checkout, install the Rust CLI and check the repository you
want to review:

```sh
cargo install --locked --path tools/charter-repo
charter-repo check /path/to/repo
```

The check reports missing entry points, incomplete acceptance evidence, and
structural issues in a project catalog. Use `--json` to get the same findings
for a tool or CI. To add starter files, run `charter-repo setup /path/to/repo`.
Setup preserves existing files. The [setup guide](contracts/repo-setup.md)
shows how to choose a representative task, record a failure and recovery, and
apply the project membership check to a catalog.

Use the [BICK architecture review](contracts/bick.md) to inspect crate roles,
flag dependency faults, and review shared contract candidates.

## See how a review keeps the whole result in view

<a href="https://giodl73-repo.github.io/CHARTER/scenarium/"><img src="docs/images/scenarium-mixed-result.png" alt="SCENARIUM comparison showing completion rate improve from 0.61 to 0.83 and latency increase from 100 to 130 milliseconds, with a mixed metric outcome" width="880"></a>

*The SCENARIUM example improves completion rate while making latency worse.
Select the image and choose **Compare in Rust** to inspect both changes.*

Need to define the work? Start with [PACT](projects/pact/) and
[ROLES](projects/roles/) for the promise and review ownership. Use
[GUIDE](projects/guide/) to explain the task to a reader and
[VTRACE](projects/vtrace/) to connect the requirement to the check and result.
[SCENARIUM](projects/scenarium/) compares runs and [PITFALL](projects/pitfall/)
records recurring failure patterns. The [project catalog](projects/README.md)
covers the other methods and workbenches, including RUNE.
[LEXICON](https://github.com/giodl73-repo/LEXICON) is a standalone reference project.

Use [USAGE](projects/usage/) to turn public questions into repeatable tasks,
check synthetic study evidence, and track what improved on retest. Use
[SEARCH](projects/search/) to check how a search surface ranks expected
destinations, respects filters, distinguishes records, and handles empty results.

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE.md)

## Licensing

Destination-owned software is MIT. Original destination content uses CC BY-NC 4.0. Imported projects and data retain their own terms. See the [scoped license notice](LICENSE.md).
