# REQ-0008: Requirement verification records

Each requirement shall record, for every acceptance criterion, either evidence or the reason it is unverified. Evidence shall identify the specific test, or the dated review and the revision it examined. Partial verification shall be recordable. [MODEL.md](../MODEL.md#verification) defines the record forms.

The structural checker shall validate these records. It shall not judge whether evidence adequately demonstrates a criterion or whether a rationale is convincing; those are semantic assessments. Requirements that are superseded or dropped need no records.

Each requirement shall link to its goal before its `## Verification` section. The structural checker shall enforce this ordering.

## Status

Proposed

## Goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0004: Structural validation](REQ-0004-structural-validation.md)

## Acceptance criteria

- AC-1: A criterion without a verification record is reported, and partial verification is accepted.
- AC-2: Test evidence is rejected unless the named test appears in a linked, non-empty file outside the artifact directories.
- AC-3: Review evidence is accepted with a date and revision.
- AC-4: Review evidence without a date or revision is rejected.
- AC-5: An unverified record without a reason is rejected.
- AC-6: A goal link that appears only after the verification section is reported.

## Verification

- AC-1: Test `verification_is_recorded_per_criterion` in [checker tests](../../src/lib.rs)
- AC-2: Test `rejects_unusable_evidence` in [checker tests](../../src/lib.rs)
- AC-3: Test `accepts_a_dated_review_of_a_revision` in [checker tests](../../src/lib.rs)
- AC-4: Test `rejects_unusable_evidence` in [checker tests](../../src/lib.rs)
- AC-5: Test `requires_a_reason_for_unverified_criteria` in [checker tests](../../src/lib.rs)
- AC-6: Test `requires_goal_link_before_verification_section` in [checker tests](../../src/lib.rs)
