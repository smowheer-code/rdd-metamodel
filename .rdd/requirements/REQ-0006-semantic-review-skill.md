# REQ-0006: RDD-aware semantic review skill

The repository shall provide an AI agent skill tailored to the `.rdd/` artifact structure that assesses semantic consistency between relevant goals, requirements, ADRs, and implementation.

The skill shall ground findings in inspectable evidence, identify uncertainty and scope limitations, and complement rather than replace deterministic structural validation.

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)
[G-0002: Create a practical RDD tutorial](../goals/G-0002-rdd-tutorial.md)

## Related requirement

[REQ-0005: Semantic validation](REQ-0005-semantic-validation.md)

## Acceptance criteria

- AC-1: Following the skill produces findings that cite an artifact and a file, test, or observed behavior.
- AC-2: Following the skill reports uncertainty and the scope reviewed.

## Verification

- AC-1: Unverified: the [recorded review](../../docs/rdd-semantic-review.md) names no date or revision and predates this format. Repeat it.
- AC-2: Unverified: the [recorded review](../../docs/rdd-semantic-review.md) names no date or revision and predates this format. Repeat it.
