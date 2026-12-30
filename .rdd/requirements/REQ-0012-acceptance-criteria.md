# REQ-0012: Acceptance criteria and open questions

Every requirement that is still wanted shall list individually identified
acceptance criteria, so that evidence can be matched to a specific claim.

Artifacts shall have a defined place for open questions, and an artifact with
open questions shall not be approved.

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)

## Acceptance criteria

- AC-1: A requirement without uniquely identified acceptance criteria is reported.
- AC-2: An approved artifact with open questions is reported.
- AC-3: A dropped requirement needs no criteria.

## Verification

- AC-1: Test `requires_identified_unique_acceptance_criteria` in [checker tests](../../src/lib.rs)
- AC-2: Test `approved_artifacts_cannot_have_open_questions` in [checker tests](../../src/lib.rs)
- AC-3: Test `retired_requirements_need_no_criteria_or_verification` in [checker tests](../../src/lib.rs)
