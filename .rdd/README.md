# RDD artifacts

This directory contains the source-of-truth artifacts for the RDD model developed in this repository.

## Goals

- [G-0001: Develop a practical RDD model](goals/G-0001-rdd-model.md)
- [G-0002: Create a practical RDD tutorial](goals/G-0002-rdd-tutorial.md)

## Requirements

- [REQ-0001: Language-neutral core](requirements/REQ-0001-language-neutral-core.md)
- [REQ-0002: Core artifact definitions](requirements/REQ-0002-core-artifacts.md)
- [REQ-0003: Traceability without duplication](requirements/REQ-0003-traceability.md)
- [REQ-0004: Structural validation](requirements/REQ-0004-structural-validation.md)
- [REQ-0005: Semantic validation](requirements/REQ-0005-semantic-validation.md)
- [REQ-0006: RDD-aware semantic review skill](requirements/REQ-0006-semantic-review-skill.md)

## ADRs

- [ADR-0001: Store RDD artifacts in `.rdd/`](adrs/ADR-0001-artifact-layout.md)

## Tooling

- [RDD semantic check skill](../.github/skills/rdd-semantic-check/SKILL.md)

## Conventions

- Keep one artifact per Markdown file.
- Give each artifact a stable ID with a four-digit sequence, such as `G-0001`, `REQ-0001`, or `ADR-0001`. Number sequences independently by artifact type.
- Use relative Markdown links to express relationships between artifacts. Avoid copying an artifact's content into another; link to it instead.
- Keep the core model language-neutral. Put language-specific conventions in separate documentation as they are established.

These conventions are intentionally lightweight. More detailed schemas and validation rules can be added as the model develops.
