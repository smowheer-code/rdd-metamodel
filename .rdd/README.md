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
- [REQ-0010: Repeatable RDD repository setup and AI guidance](requirements/REQ-0010-rdd-repository-setup.md)

## ADRs

- [ADR-0001: Store RDD artifacts in `.rdd/`](adrs/ADR-0001-artifact-layout.md)
- [ADR-0002: Implement the structural checker in Rust](adrs/ADR-0002-rust-structural-checker.md)

## Tooling

- [Rust structural checker](../README.md#structural-checker)
- [RDD semantic check skill](../.github/skills/rdd-semantic-check/SKILL.md)
- [RDD setup guide](../docs/rdd-setup.md)

## Conventions

- Keep one artifact per Markdown file.
- Give each artifact a stable ID with a four-digit sequence, such as `G-0001`, `REQ-0001`, or `ADR-0001`. Number sequences independently by artifact type.
- Use relative Markdown links to express relationships between artifacts. Goal-requirement links are reciprocal. Avoid copying an artifact's content into another; link to it instead.
- Keep the core model language-neutral. Put language-specific conventions in separate documentation as they are established.
- Give each requirement a `## Verification` section with either relative links to evidence or an `Unverified:` rationale, as defined by [REQ-0008](requirements/REQ-0008-verification-records.md).
- Place the requirement's goal link before its `## Verification` section.
- Source and test comments or docstrings may use `RDD: REQ-0001` markers to link implementation to requirements, as defined by [REQ-0009](requirements/REQ-0009-source-trace-references.md).

These conventions are intentionally lightweight. More detailed schemas and validation rules can be added as the model develops.
