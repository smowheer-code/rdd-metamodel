# REQ-0011: Visible approval status

Every goal, requirement, and ADR shall show whether a person has approved it, so
that a reader can tell confirmed intent from an AI's draft. An approval shall
name the person and the date. The states and the rules for changing them are
defined in [MODEL.md](../MODEL.md#status).

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)

## Acceptance criteria

- AC-1: An artifact with a missing or malformed status is reported.
- AC-2: Proposed, approved, and dropped artifacts are accepted.
- AC-3: An ADR acceptance names a person and a date.
- AC-4: A superseded artifact links to its successor of the same type.
- AC-5: An AI collaborator following the instructions records its drafts as `Proposed` and never approves them itself.

## Verification

- AC-1: Test `rejects_missing_or_malformed_status` in [checker tests](../../src/lib.rs)
- AC-2: Test `accepts_every_status_form` in [checker tests](../../src/lib.rs)
- AC-3: Test `adr_status_uses_accepted` in [checker tests](../../src/lib.rs)
- AC-4: Test `superseded_must_link_to_the_same_artifact_type` in [checker tests](../../src/lib.rs)
- AC-5: Unverified: no trial with an AI collaborator has been recorded.
