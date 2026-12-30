# REQ-0009: Source and test trace references

Source and test comments or docstrings may declare a trace to a requirement using the marker `RDD: REQ-0001`, replacing the example ID with the referenced requirement's stable ID.

The structural checker shall scan UTF-8 text files outside `.rdd/` for these markers and verify that each declared marker refers to an existing requirement. To avoid interpreting prose, URLs, or string literals as declarations, a marker is recognized only on a comment line whose prefix begins with `//`, `#`, `--`, `/*`, `*`, `<!--`, `;`, or `*>`. It shall not require every requirement to have a source or test marker; a requirement may instead have a verification record that explains why it is unverified, as specified by [REQ-0008](REQ-0008-verification-records.md).

These markers establish traceability only. They do not prove that the linked implementation or test satisfies the requirement.

## Status

Proposed

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0003: Traceability without duplication](REQ-0003-traceability.md)

## Acceptance criteria

- AC-1: A marker on a comment line that names an unknown requirement is reported.
- AC-2: Marker text in prose, URLs, and string literals is ignored.
- AC-3: A marker in a docstring that names an unknown requirement is reported.
- AC-4: Every requirement ID in a marker is checked.

## Verification

- AC-1: Test `reports_unresolved_links_and_trace_ids` in [checker tests](../../src/lib.rs)
- AC-2: Test `ignores_trace_marker_text_outside_comment_lines` in [checker tests](../../src/lib.rs)
- AC-3: Unverified: known failure. The checker ignores docstrings and comments that follow code on the same line.
- AC-4: Unverified: known failure. Only the first ID after the marker is checked.
