# REQ-0008: Requirement verification records

Each requirement artifact shall contain a `## Verification` section with one of the following:

- One or more relative Markdown links to verification evidence.
- An `Unverified:` note followed by a non-empty rationale.

The structural checker shall require this section and validate that declared local links resolve. It shall not judge whether linked evidence adequately demonstrates satisfaction or whether an unverified rationale is convincing; those are semantic assessments.

A requirement is not required to link to implementation or a test when no such link is appropriate, provided its verification status is explicitly recorded as unverified with a rationale.

Each requirement shall link to its goal before its `## Verification` section. The structural checker shall enforce this ordering.

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0004: Structural validation](REQ-0004-structural-validation.md)

## Verification

[Verification record validation and tests](../../src/lib.rs)
