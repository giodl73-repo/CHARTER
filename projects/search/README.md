# SEARCH

SEARCH defines what a repository promises when it provides search. The product
owns its index, query processing, ranking, and interface. SEARCH supplies a
portable contract and a Rust checker for observed behavior.

## Reader-facing rules

1. **Respect the request.** Keep explicit filters and meaningful qualifiers when
   retrying a question. Check that every reported hit in the inspected window
   satisfies the chosen facets. Include forbidden IDs for exclusions the
   product can verify.
2. **Rank the intended destination.** For a named-item lookup, expect the
   stable ID near the top. Include both the name and a natural question that
   asks for the same destination. Choose the acceptable rank per case. A
   first-place assertion can protect a sufficiently specific exact lookup.
3. **Distinguish same-name records.** Keep useful alternatives visible and
   collect the labels the reader actually sees, such as record type, basin, or
   edition. A hidden field makes a poor acceptance criterion.
4. **Allow an honest empty result.** Test an unknown query and a known query
   under an incompatible filter. A retry may expose separately labeled related
   suggestions. Count only actual search hits in the primary result window.

Use reviewed expected IDs and realistic queries. Freeze the plan before running
the adapter. Cover each claim you make in your acceptance record. Use fresh
queries to see whether a fix generalizes.

## Run the checker

~~~sh
cargo install --locked --path projects/search
charter-search projects/search/examples/plan.json projects/search/examples/results.json
~~~

A downstream CI job can pin a CHARTER revision, install the CLI from the
checkout, run its own search surface, then pass the retained plan and captured
results to the CLI. Exit status 0 means the assertions passed. Status 1 means
the results failed one or more assertions. Status 2 means the plan or
observations could not be checked. Statuses 0 and 1 emit a JSON report with
first-place and within-threshold counts, plus per-case failures. Rust consumers
can call `charter_search::check` directly.

## Capture contract

The [example plan](examples/plan.json) and [example observations](examples/results.json)
show the two versioned formats. The plan holds a positive capture window and
each case's ID, exact query, optional facets and forbidden IDs, and expectation.
Use `ranked` for any acceptable ID within the chosen rank, `distinct` for all
listed IDs within the rank with different visible labels, or `empty` for a
total of zero.

Capture the revision and command, plus the exact submitted query and filters
for each case. Record the engine's total and the first `min(total, window)`
hits in display order. Each hit carries its stable ID, the facet values needed
for the assertions, and an optional visible disambiguator. Use the catalog's
stable facet IDs consistently, and capture labels from the actual rendered
surface when the expectation is about presentation.

The checker rejects mismatched inputs and missing, extra, or repeated cases.
It checks the supplied totals and rows together. Facet, duplicate, forbidden-ID,
rank, and label checks cover the captured window. Keep the raw trace and
review how the capture adapter obtains IDs, facets, and totals. The checker
cannot establish retrieval quality beyond the cases and results supplied.

Use [USAGE](../usage/README.md) for paired reader-task outcomes and friction.
A SEARCH pass establishes the declared search assertions for the captured
revision. Use [VTRACE](../vtrace/) to connect those assertions to the adopting
repository's acceptance evidence.
