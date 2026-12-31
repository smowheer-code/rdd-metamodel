# G-0004: Make RDD straightforward to adopt

Make it practical for a new repository to adopt this metamodel consistently
with a minimal, repeatable setup, including AI guidance that keeps project
requirements aligned with requested changes.

## Status

Approved by Smowheer on 2026-12-31

## Success criteria

- A repository can install the reusable RDD conventions and AI guidance from a
  checked-out revision without copying this repository's project-specific
  artifacts.
- Setup and upgrades keep what the project wrote and report anything that needs
  a decision.
- After setup, the development loop works without instructions added elsewhere,
  and checks run without anyone having to remember them.
- AI collaborators update requirements for clear behavior or constraint
  changes, and ask the project owner when intent is ambiguous rather than
  inventing project requirements.

## Requirements

- [REQ-0010: Repeatable RDD repository setup and upgrade](../requirements/REQ-0010-rdd-repository-setup.md)
- [REQ-0014: Installed development loop](../requirements/REQ-0014-development-loop.md)
- [REQ-0015: Automatic checks and overview](../requirements/REQ-0015-automatic-checks.md)
