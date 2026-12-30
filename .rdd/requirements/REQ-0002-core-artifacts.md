# REQ-0002: Core artifact definitions

The RDD model shall define:

- Goals as statements of intent and desired outcomes.
- Requirements as functional requirements and non-functional constraints.
- Architecture Decision Records (ADRs) as records of significant architectural decisions and their rationale.

[MODEL.md](../MODEL.md) shall be the single definition of the artifact format. Other guidance links to it.

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)
[G-0002: Create a practical RDD tutorial](../goals/G-0002-rdd-tutorial.md)

## Acceptance criteria

- AC-1: [MODEL.md](../MODEL.md) states the purpose, location, and sections of goals, requirements, and ADRs.
- AC-2: The definition installed in other repositories is identical to the one used here.

## Verification

- AC-1: Unverified: no dated review of the definitions has been recorded.
- AC-2: Test `installed_guidance_matches_this_repository` in [setup tests](../../tests/setup.rs)
