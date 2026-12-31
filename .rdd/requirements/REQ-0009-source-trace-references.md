# REQ-0009: Source and test trace references

Source and test comments or docstrings may declare a trace to a requirement or ADR with a marker such as `RDD: REQ-0001`. One marker may name several IDs, separated by commas or spaces, and an ID may be followed by a criterion, as in `RDD: REQ-0001 AC-1, ADR-0002`. The criterion is for readers and is not checked. Goals are reached through requirements, so a marker does not name them.

The structural checker shall verify that every ID in a marker belongs to an existing requirement or ADR. It scans the UTF-8 text files outside `.rdd/` that [REQ-0007](REQ-0007-structural-checker-cli.md) does not leave out. To avoid reading prose, URLs, or string literals as declarations, it recognizes a marker only:

- on a line that begins with `//`, `#`, `--`, `/*`, `*`, `<!--`, `;`, or `*>`;
- directly after one of those tokens at the end of a line of code, when a space precedes the token; or
- at the start of a line, optionally after an opening triple quote, when an ID follows it, as in a docstring.

In Markdown files only `<!--` comments count. A string literal that contains a space, a comment token, and a marker is indistinguishable from a comment without parsing the language, and is treated as one.

The checker shall not require every requirement to have a marker; verification is recorded as specified by [REQ-0008](REQ-0008-verification-records.md). Markers establish traceability only. They do not prove that the linked implementation or test satisfies the requirement.

## Status

Proposed

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0003: Traceability without duplication](REQ-0003-traceability.md)

## Acceptance criteria

- AC-1: A marker that names an unknown requirement or ADR is reported.
- AC-2: Marker text in prose and URLs is ignored.
- AC-3: Markers in docstrings and in comments that follow code are checked.
- AC-4: Every ID in a marker is checked.
- AC-5: Marker text at the start of a string literal, and configuration keys with the same name, are ignored.
- AC-6: In Markdown, unknown IDs in HTML comments are reported.

## Verification

- AC-1: Test `markers_can_name_an_adr_but_not_a_goal` in [checker tests](../../src/lib.rs)
- AC-2: Test `ignores_trace_marker_text_outside_comment_lines` in [checker tests](../../src/lib.rs)
- AC-3: Test `checks_markers_in_trailing_comments_and_docstrings` in [checker tests](../../src/lib.rs)
- AC-4: Test `checks_every_id_in_a_marker` in [checker tests](../../src/lib.rs)
- AC-5: Test `ignores_marker_text_in_strings_and_configuration` in [checker tests](../../src/lib.rs)
- AC-6: Test `reports_unknown_trace_markers_in_markdown_files` in [checker tests](../../src/lib.rs)
