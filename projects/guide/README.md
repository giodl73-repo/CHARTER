# GUIDE

Design task guides that help readers reach and recognize their first useful
result. GUIDE is a CHARTER project for authors and reviewers of technical,
research, and publication guides.

## Design a guide around a task

Name what the reader will accomplish and link the guide from the place they
start. Give them a concrete input and the prerequisites that affect the result.
Use the same commands, controls, and labels they will encounter. Show what they
should observe and what they can keep, share, or cite. Use a common failure
to show how they can recover and confirm which result is current.

A short task can live in a README. A workflow that crosses several tools may
need its own walkthrough, with the artifact and manual action at each handoff.
Choose the form that makes the task easiest to complete. The
[task guide template](TEMPLATE.md) is an optional starting point.

## Reference examples

- **MDVIEW / MDPATH.** The resolution guide pairs a concrete URI with a short
  Rust call and names the expected label, line range, and element type. That
  makes the resolved object recognizable. A standalone walkthrough could go
  further by giving readers a fixture they can run as-is and showing how to
  recover from an unresolved target.
  [MDPATH resolution guide](https://github.com/giodl73-repo/MDVIEW/blob/main/projects/mdpath/docs/guides/03-resolution.md)
- **NETWORK / CHARTER.** The SCENARIUM walkthrough names two bundled examples,
  tells readers to expect the same improved metric in both, and asks them to
  locate the evidence error in the second. That comparison teaches readers to
  inspect evidence alongside the headline result.
  [CHARTER workflow walkthrough](https://giodl73-repo.github.io/NETWORK/journeys.html#charter)

## Review it with a reader

Have someone start at the intended entry point with a clean checkout or the
live site. Ask them to find the guide, complete the task, identify the expected
result, and handle the documented failure. Record the version they used, where
they needed help, and what they produced. Use that observation to revise the
guide. Link checks can confirm discoverability and target existence.

## Formatting and publishing

GUIDE's design guidance works with Markdown, web pages, or print. MDVIEW can
uses the template in a runnable walkthrough that renders its own Markdown to HTML and shows how to recover from a missing input.
[Render a task guide with PROOF](https://github.com/giodl73-repo/MDVIEW/blob/main/docs/guides/proof-rendering.source.md).
The human walkthrough evaluates whether the rendered guide helps the reader
complete the task. The project uses CHARTER's [scoped licensing](../../LICENSE.md).
