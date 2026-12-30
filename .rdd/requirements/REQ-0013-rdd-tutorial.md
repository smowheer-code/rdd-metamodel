# REQ-0013: Practical RDD tutorial

The repository shall provide a tutorial that guides developers who are new to RDD through applying it to a small project, from intent through implementation and review. It shall use the repository's `.rdd/` conventions as its practical model.

## Status

Proposed

## Goal

[G-0002: Create a practical RDD tutorial](../goals/G-0002-rdd-tutorial.md)

## Acceptance criteria

- AC-1: A reader can identify which artifact to create, what belongs in it, and how to link it to related artifacts.
- AC-2: One worked example runs from a goal through requirements and an ADR to implementation responsibilities and the evidence that would verify them, without implying that illustrative evidence has been executed.
- AC-3: The artifacts in the worked example pass the structural checker.
- AC-4: The tutorial explains functional and non-functional requirements, traceability, and the distinct roles of structural and semantic validation, without presenting either validation as a substitute for the other.
- AC-5: The example shows a generic AI collaborator throughout, and how a person reviews and owns the resulting artifacts and decisions.
- AC-6: Each step has a checkpoint that helps readers apply it to their own project.
- AC-7: The tutorial can be followed without a specific programming language, repository platform, or AI product.

## Verification

- AC-1: Unverified: no walkthrough by a new reader has been recorded.
- AC-2: Unverified: no dated review of the tutorial has been recorded.
- AC-3: Test `tutorial_artifacts_are_valid` in [setup tests](../../tests/setup.rs)
- AC-4: Unverified: no dated review of the tutorial has been recorded.
- AC-5: Unverified: no dated review of the tutorial has been recorded.
- AC-6: Unverified: no dated review of the tutorial has been recorded.
- AC-7: Unverified: no dated review of the tutorial has been recorded.
