# REQ-0003: Traceability without duplication

The RDD model shall support explicit relationships between goals, requirements, architectural decisions, and the implementation, while avoiding unnecessary duplication of information.

The RDD core does not prescribe a language-specific mechanism for linking implementation code to requirements or ADRs. For this repository's structural checker, source and test comments or docstrings may use the stable-ID marker defined in [REQ-0009](REQ-0009-source-trace-references.md).

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)

## Verification

[Source and test trace reference validation](../../src/lib.rs)
