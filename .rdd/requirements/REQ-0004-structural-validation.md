# REQ-0004: Structural validation

The RDD model shall support deterministic validation of structural integrity, including checking that references resolve and required relationships are present. Structural validation checks the form and resolution of declared links; it does not determine whether linked evidence semantically proves a requirement.

## Status

Proposed

## Goals

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)
[G-0002: Create a practical RDD tutorial](../goals/G-0002-rdd-tutorial.md)
[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Acceptance criteria

- AC-1: A reference to a missing file is reported.
- AC-2: A requirement without a goal is reported.

## Verification

- AC-1: Test `reports_unresolved_links_and_trace_ids` in [checker tests](../../src/lib.rs)
- AC-2: Test `requires_requirements_to_link_to_a_goal` in [checker tests](../../src/lib.rs)
