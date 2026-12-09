# Start a repository with CHARTER

From a CHARTER checkout, run this with Python 3.10 or later:

    python tools/setup-repo.py /path/to/repo

The command adds a README, agent instructions, review roles, and a project
acceptance record. It preserves existing files. If the destination is new,
run `git init /path/to/repo` to put the files under version control. You can also copy the
[starter files](../templates/repo-starter/) by hand. Set the repository's
license and notices based on what you own and have permission to distribute.

For a portfolio, run the starter at the root and copy
[the acceptance record](../templates/repo-starter/ACCEPTANCE.md) into each
named project. Register each project in the host catalog. Keep shared review
responsibilities at the host and record project-specific reviewers with the
evidence.

## Pick the check that fits the deliverable

| Deliverable | Representative task | Failure and recovery |
| --- | --- | --- |
| Library or CLI | Run a pinned input through the public API or command. | Reject malformed input and rerun with corrected input. |
| App, workbench, or game | Complete a useful task with a sample and inspect its output. Exercise the public path on a supported device. | Recover from invalid input or a rejected action, then confirm which result is current. |
| Research or data | Reproduce one claim or transform one pinned dataset and inspect its provenance. | Remove or alter a required input, check the finding, then restore it. |
| Publication, media, or reference | Open or build a representative artifact and trace its credits and rights. | Check a broken reference or invalid edition input, then rebuild or reopen the corrected artifact. |

Use the [integration contract](../PROJECT_INTEGRATION.md) for catalog and release
checks and the [hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md)
for browser and source-only acceptance.

## Use the CHARTER methods where they help

| Method | Use in the acceptance record |
| --- | --- |
| [SIGNALS](../projects/signals/) | Before starting, compare the proposed change with the status quo and state what evidence would justify doing it. |
| [PACT](../projects/pact/) | Write the user promise, scope, and acceptance criteria. |
| [ROLES](../projects/roles/) | Assign who owns the project, verification, and release decision. |
| [VTRACE](../projects/vtrace/) | Trace a requirement to the check, revision, observation, and evidence. |
| [SCENARIUM](../projects/scenarium/) | Compare a baseline and candidate when a deterministic run can demonstrate the change. |
| [PITFALL](../projects/pitfall/) | Retain a recurring failure and turn it into a check when the pattern warrants it. |

The starter is a common entry point. It can grow into the full project methods
as checks, decisions, and evidence accumulate.
