# REQ-0007: Structural checker CLI

The repository shall provide a Rust command-line tool that deterministically checks the structural integrity of RDD artifacts and their trace links to source and test files.

The tool shall:

- Check that artifact IDs are unique and use the expected `G`, `REQ`, or `ADR` prefix for their artifact directory.
- Require each goal to link to at least one requirement and each requirement to link to at least one goal.
- Require every goal-requirement link to be reciprocal, so both artifacts agree on the specific relationship.
- Check that local Markdown link targets resolve.
- Check that Markdown heading fragments resolve and that an artifact ID shown as a link label matches the linked artifact.
- Check requirement verification records as specified by [REQ-0008](REQ-0008-verification-records.md).
- Check declared source and test trace references as specified by [REQ-0009](REQ-0009-source-trace-references.md).
- Report actionable diagnostics with the relevant file and line or artifact context.
- Return a nonzero exit status when structural errors are found and a zero status when validation succeeds, so developers and CI can use the same command.

The tool shall not judge whether verification evidence is adequate or whether linked implementation semantically satisfies a requirement. Those assessments belong to [REQ-0005](REQ-0005-semantic-validation.md).

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0004: Structural validation](REQ-0004-structural-validation.md)

## Verification

- [CLI implementation](../../src/main.rs)
- [Checker implementation and tests](../../src/lib.rs)
- [CLI exit-status tests](../../tests/cli.rs)
