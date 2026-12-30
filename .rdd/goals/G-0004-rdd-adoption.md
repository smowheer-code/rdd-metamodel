# G-0004: Make RDD straightforward to adopt

Make it practical for a new repository to adopt this metamodel consistently
with a minimal, repeatable setup, including AI guidance that keeps project
requirements aligned with requested changes.

## Status

Proposed

## Success criteria

- A repository can install the reusable RDD conventions and AI guidance from a
  checked-out revision without copying this repository's project-specific
  artifacts.
- Setup preserves existing files and makes collisions explicit.
- AI collaborators update requirements for clear behavior or constraint
  changes, and ask the project owner when intent is ambiguous rather than
  inventing project requirements.

## Requirements

- [REQ-0010: Repeatable RDD repository setup and AI guidance](../requirements/REQ-0010-rdd-repository-setup.md)
