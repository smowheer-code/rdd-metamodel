# RDD artifacts

This directory contains the source-of-truth artifacts for the RDD model developed in this repository.

## Goals

- [G-0001: Develop a practical RDD model](goals/G-0001-rdd-model.md)
- [G-0002: Create a practical RDD tutorial](goals/G-0002-rdd-tutorial.md)
- [G-0003: Provide a practical RDD structural checker](goals/G-0003-structural-checker.md)
- [G-0004: Make RDD straightforward to adopt](goals/G-0004-rdd-adoption.md)

## Requirements

- [REQ-0001: Language-neutral core](requirements/REQ-0001-language-neutral-core.md)
- [REQ-0002: Core artifact definitions](requirements/REQ-0002-core-artifacts.md)
- [REQ-0003: Traceability without duplication](requirements/REQ-0003-traceability.md)
- [REQ-0004: Structural validation](requirements/REQ-0004-structural-validation.md)
- [REQ-0005: Semantic validation](requirements/REQ-0005-semantic-validation.md)
- [REQ-0006: RDD-aware semantic review skill](requirements/REQ-0006-semantic-review-skill.md)
- [REQ-0007: Structural checker CLI](requirements/REQ-0007-structural-checker-cli.md)
- [REQ-0008: Requirement verification records](requirements/REQ-0008-verification-records.md)
- [REQ-0009: Source and test trace references](requirements/REQ-0009-source-trace-references.md)
- [REQ-0010: Repeatable RDD repository setup and upgrade](requirements/REQ-0010-rdd-repository-setup.md)
- [REQ-0011: Visible approval status](requirements/REQ-0011-approval-status.md)
- [REQ-0012: Acceptance criteria and open questions](requirements/REQ-0012-acceptance-criteria.md)
- [REQ-0013: Practical RDD tutorial](requirements/REQ-0013-rdd-tutorial.md)
- [REQ-0014: Installed development loop](requirements/REQ-0014-development-loop.md)
- [REQ-0015: Automatic checks and overview](requirements/REQ-0015-automatic-checks.md)

## ADRs

- [ADR-0001: Store RDD artifacts in `.rdd/`](adrs/ADR-0001-artifact-layout.md)
- [ADR-0002: Implement the structural checker in Rust](adrs/ADR-0002-rust-structural-checker.md)
- [ADR-0003: Keep approval and evidence in the artifact text](adrs/ADR-0003-records-in-artifact-text.md)
- [ADR-0004: Install a marked block and a checker built from source](adrs/ADR-0004-installation.md)

## Tooling

- [Rust structural checker](../README.md#structural-checker)
- [RDD semantic check skill](../.claude/skills/rdd-semantic-check/SKILL.md)
- [RDD setup guide](../docs/rdd-setup.md)

## Conventions

[MODEL.md](MODEL.md) defines the artifact format, statuses, evidence records, and relationships, and [WORKFLOW.md](WORKFLOW.md) defines the development loop. In addition, for this repository:

- Keep the core model language-neutral. Put language-specific conventions in separate documentation as they are established.
- Source and test comments may use `RDD: REQ-0001` markers to link implementation to requirements and ADRs, as defined by [REQ-0009](requirements/REQ-0009-source-trace-references.md).
