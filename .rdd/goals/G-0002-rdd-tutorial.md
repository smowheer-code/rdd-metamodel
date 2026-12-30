# G-0002: Create a practical RDD tutorial

Create a clear, practical tutorial that helps readers understand Requirements-Driven Development and learn how to apply it to their own projects.

## Status

Proposed

## Related RDD requirements

- [REQ-0002: Core artifact definitions](../requirements/REQ-0002-core-artifacts.md)
- [REQ-0004: Structural validation](../requirements/REQ-0004-structural-validation.md)
- [REQ-0005: Semantic validation](../requirements/REQ-0005-semantic-validation.md)
- [REQ-0006: RDD-aware semantic review skill](../requirements/REQ-0006-semantic-review-skill.md)

## Requirements

- Target developers who are new to RDD and guide them through applying it to a small project from intent through implementation and review.
- Keep the example language- and tool-neutral, while making the repository's `.rdd/` artifact conventions the primary practical model.
- Explain goals, functional and non-functional requirements, ADRs, traceability, and the distinct roles of structural and semantic validation.
- Show a generic AI collaborator throughout the example, including how a person reviews and owns the resulting artifacts and decisions.
- Use one end-to-end worked example with checkpoints that help readers apply each step to their own project.

## Acceptance criteria

- A reader can identify which artifact to create, what belongs in it, and how to link it to related artifacts.
- The example shows a change flowing from a goal through requirements and an ADR to implementation responsibilities, and identifies concrete tests or other evidence that would verify those responsibilities. Do not imply that illustrative evidence has been executed.
- The tutorial distinguishes deterministic structural checks from AI-assisted semantic assessment and does not present either as a substitute for the other.
- The tutorial can be followed without a specific programming language, repository platform, or AI product.
