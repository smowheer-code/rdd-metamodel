# REQ-0007: Structural checker CLI

The repository shall provide a Rust command-line tool that deterministically checks the structural integrity of RDD artifacts and their trace links to source and test files.

The tool shall:

- Check that artifact IDs are unique and use the expected `G`, `REQ`, or `ADR` prefix for their artifact directory.
- Require each requirement to link to at least one goal, and each ADR to link to at least one goal or requirement. A goal may exist before it has requirements.
- Require every goal-requirement link to be reciprocal, so both artifacts agree on the specific relationship.
- Report artifacts in subdirectories and artifacts missing from the index.
- Check that local Markdown link targets resolve.
- Check that Markdown heading fragments resolve, using the anchors GitHub generates and explicit HTML anchors, and that an artifact ID shown as a link label matches the linked artifact.
- Check artifact status as specified by [REQ-0011](REQ-0011-approval-status.md), and acceptance criteria and open questions as specified by [REQ-0012](REQ-0012-acceptance-criteria.md).
- Check requirement verification records as specified by [REQ-0008](REQ-0008-verification-records.md).
- Check declared source and test trace references as specified by [REQ-0009](REQ-0009-source-trace-references.md).
- Leave out files that the project's `.gitignore` files exclude, and any `.git`, `build`, `dist`, `node_modules`, `target`, or `vendor` directory. Artifacts under `.rdd/` are always checked, and personal Git settings have no effect.
- Continue past files that are not valid UTF-8, and report artifacts that are not.
- Report actionable diagnostics with the relevant file and line or artifact context.
- Return a nonzero exit status when structural errors are found and a zero status when validation succeeds, so developers and CI can use the same command.

The tool shall not judge whether verification evidence is adequate or whether linked implementation semantically satisfies a requirement. Those assessments belong to [REQ-0005](REQ-0005-semantic-validation.md).

## Status

Proposed

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0004: Structural validation](REQ-0004-structural-validation.md)

## Acceptance criteria

- AC-1: Duplicate IDs and IDs with the wrong prefix for their directory are reported.
- AC-2: A requirement that links to no goal is reported; a goal without requirements is accepted.
- AC-3: A goal-requirement link that is not reciprocal is reported.
- AC-4: A local Markdown link to a missing target is reported.
- AC-5: A missing heading fragment is reported.
- AC-6: A link label whose artifact ID differs from its target is reported.
- AC-7: Diagnostics name the relevant file, and the line where there is one.
- AC-8: The exit status is zero for a valid project.
- AC-9: The exit status is nonzero when structural errors are found.
- AC-10: An ADR that links to no goal or requirement is reported.
- AC-11: An artifact missing from the index is reported.
- AC-12: An artifact in a subdirectory is reported.
- AC-13: The target of a link around an image is checked.
- AC-14: Heading links that work on GitHub are accepted, and other forms are reported.
- AC-15: Git-ignored files are left out, but ignored artifacts are still checked.
- AC-16: A file that is not UTF-8 does not stop the check, and such an artifact is reported.
- AC-17: An artifact that starts with a byte-order mark is accepted.

## Verification

- AC-1: Test `reports_duplicate_and_misnamed_artifacts` in [checker tests](../../src/lib.rs)
- AC-2: Test `requires_requirements_to_link_to_a_goal` in [checker tests](../../src/lib.rs)
- AC-3: Test `requires_goal_requirement_links_to_be_reciprocal` in [checker tests](../../src/lib.rs)
- AC-4: Test `reports_unresolved_links_and_trace_ids` in [checker tests](../../src/lib.rs)
- AC-5: Test `reports_missing_markdown_heading_fragments` in [checker tests](../../src/lib.rs)
- AC-6: Test `rejects_artifact_link_labels_that_disagree_with_the_target` in [checker tests](../../src/lib.rs)
- AC-7: Test `exits_nonzero_for_structural_errors` in [CLI tests](../../tests/cli.rs)
- AC-8: Test `exits_successfully_for_valid_project` in [CLI tests](../../tests/cli.rs)
- AC-9: Test `exits_nonzero_for_structural_errors` in [CLI tests](../../tests/cli.rs)
- AC-10: Test `requires_adrs_to_link_to_a_goal_or_requirement` in [checker tests](../../src/lib.rs)
- AC-11: Test `requires_every_artifact_in_the_index` in [checker tests](../../src/lib.rs)
- AC-12: Test `reports_artifacts_in_subdirectories` in [checker tests](../../src/lib.rs)
- AC-13: Test `checks_links_around_images` in [checker tests](../../src/lib.rs)
- AC-14: Test `accepts_heading_links_as_github_generates_them` in [checker tests](../../src/lib.rs)
- AC-15: Test `skips_git_ignored_files_but_not_artifacts` in [checker tests](../../src/lib.rs)
- AC-16: Test `continues_past_files_that_are_not_utf8` in [checker tests](../../src/lib.rs)
- AC-17: Test `accepts_artifacts_with_a_byte_order_mark` in [checker tests](../../src/lib.rs)
