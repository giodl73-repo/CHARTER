# SCENARIUM membership and acceptance

This host-owned record points to the [project entry point](../scenarium/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Select Improved metrics and run the comparison by keyboard. | The workbench reports an improved metric outcome and exports a native comparison. | Passed. The previous download disabled when the example changed. |
| One failure and recovery | Run Error findings, then restore Improved metrics and compare again. | The workbench reports candidate error alongside improved metrics. Restoring the earlier example clears the warning and recovers its output. | Passed. The recovered native comparison matched the original improved comparison byte for byte. |
| Browser comparison and recovery | Open the public workbench at 390 CSS pixels, observe the bundled Mixed example, enter malformed candidate JSON, submit by keyboard, restore the original candidate, and submit again. | Mixed comparison, rejected draft retained, stale download disabled, and exact native output restored. | Passed. The recovered native download matched the initial bytes and the native comparison embedded in the workbench report. |

Tested revision: The browser artifact reports SCENARIUM source
`998fd0fcac316f5759ea5e2976a7a5fc68198a4d` in
[build provenance](https://giodl73-repo.github.io/CHARTER/scenarium/provenance.json).
Its source tree matches `projects/scenarium` at CHARTER `a84dbd4d`.
The launcher catalog matched NETWORK `0b3a700c`.
Environment and tool versions: Chromium through Playwright 1.63.0 at 390
by 844 CSS pixels. Reproduce with TRACKER's
`node scripts/check-workbench-ux.cjs <path-to-playwright>`. All 18 tests
passed with `cargo test --locked --manifest-path projects/scenarium/Cargo.toml`.
Reviewer and review date: Automated portfolio browser check, 2026-12-13.
Decision and open evidence: Mixed, Improved metrics, Error findings, and
malformed-input recovery passed. The metrics describe the supplied
synthetic records. Candidate error findings remain visible for review.

## Six published example comparisons

On CHARTER `166f792cdf7d5819127d1f8c5a28095635c4f9f5`, replayed
all six [published example pairs](https://giodl73-repo.github.io/CHARTER/scenarium/examples.json)
through the public workbench by keyboard at 390 CSS pixels. The download
disabled after each selection and matched the independently generated
native `comparison_json` byte for byte after comparison.

| Example | Observed outcome |
| --- | --- |
| Mixed | Mixed |
| Improved metrics | Improved |
| Regressed metrics | Regressed |
| Equivalent metrics | Equivalent |
| Target direction | Improved, with the direction displayed as toward 90 |
| Error findings | Improved, with the candidate warning and `example-error` visible |

From the CHARTER root, build the native adapter and pass it the selected
example pair as a JSON file:

    cargo +1.95.0 build --locked --manifest-path projects/scenarium/web/adapter/Cargo.toml --bin scenarium-compare
    projects/scenarium/web/adapter/target/debug/scenarium-compare <pair.json>

The [live receipt](https://giodl73-repo.github.io/CHARTER/scenarium/provenance.json)
identified staged revision `542e04d2`, Rust 1.95.0, and wasm-bindgen 0.2.127.
Verified on Windows with Chromium on 2026-12-15.
