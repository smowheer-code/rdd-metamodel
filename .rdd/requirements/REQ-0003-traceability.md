# REQ-0003: Traceability without duplication

The RDD model shall support explicit relationships between goals, requirements, architectural decisions, and the implementation, while avoiding unnecessary duplication of information.

The RDD core does not prescribe a language-specific mechanism for linking implementation code to requirements or ADRs. For this repository's structural checker, source and test comments or docstrings may use the stable-ID marker defined in [REQ-0009](REQ-0009-source-trace-references.md).

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)

## Acceptance criteria

- AC-1: A goal and a requirement that disagree about their relationship are reported.
- AC-2: An ADR that serves no goal or requirement is reported.
- AC-3: Implementation files can declare the requirement they serve, and unknown IDs are reported.

## Verification

- AC-1: Test `requires_goal_requirement_links_to_be_reciprocal` in [checker tests](../../src/lib.rs)
- AC-2: Test `requires_adrs_to_link_to_a_goal_or_requirement` in [checker tests](../../src/lib.rs)
- AC-3: Test `reports_unresolved_links_and_trace_ids` in [checker tests](../../src/lib.rs)
