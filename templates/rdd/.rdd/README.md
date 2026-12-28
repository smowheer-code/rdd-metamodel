# RDD artifacts

This directory is the source of truth for this repository's goals,
requirements, and significant architecture decisions. Keep artifacts specific
to this project; do not copy example artifacts from the RDD metamodel project.

## Layout

- `goals/`: desired outcomes and why they matter.
- `requirements/`: functional behavior and project constraints.
- `adrs/`: significant technical decisions and their trade-offs.
- `templates/`: starting formats for new artifacts.

## Conventions

- Keep one artifact per Markdown file. Use IDs such as `G-0001`,
  `REQ-0001`, and `ADR-0001`, with independent four-digit sequences per type.
- Use a first-level heading starting with the ID and link related artifacts
  with relative Markdown links. Goal-requirement links are reciprocal. Avoid
  duplicating artifact content.
- Each requirement links to its goal before `## Verification`. Include
  relative evidence links or an `Unverified:` rationale.
- Update this file's index when adding goals, requirements, or ADRs.
- Keep the core model language-neutral. Use project documentation for
  language- or platform-specific practices.

## Goals

Add links here as goals are created.

## Requirements

Add links here as requirements are created.

## ADRs

Add links here as ADRs are created.

## AI collaboration

Follow `.github/instructions/rdd.instructions.md`. Record requirements when
requested work changes externally observable behavior or project constraints.
Ask the user when intended behavior or a material constraint is ambiguous;
never invent project intent to populate these directories.
