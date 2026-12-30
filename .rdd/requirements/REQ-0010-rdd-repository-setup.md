# REQ-0010: Repeatable RDD repository setup and AI guidance

The metamodel shall provide a repeatable, language-neutral way to install its
project-neutral RDD conventions, artifact templates, and persistent AI
instructions in another repository without copying the metamodel's
project-specific artifacts.

The setup shall not overwrite existing files. Persistent AI instructions shall
direct collaborators to keep requirements synchronized with changes to
externally observable behavior or project constraints, distinguish
requirements from implementation details, and ask the user when intent or a
material constraint is ambiguous. Setup shall not invent project-specific
goals or requirements.

## Status

Proposed

## Goal

[G-0004: Make RDD straightforward to adopt](../goals/G-0004-rdd-adoption.md)

## Acceptance criteria

- AC-1: Setup in an empty repository installs valid conventions and creates no goals, requirements, or ADRs.
- AC-2: Setup leaves existing files unchanged and names the conflict.
- AC-3: Setup can be completed in a repository that already has an `AGENTS.md`.
- AC-4: An AI collaborator following the installed instructions asks about ambiguous intent and records requirement changes.

## Verification

- AC-1: Test `setup_installs_a_valid_project_without_artifacts` in [setup tests](../../tests/setup.rs)
- AC-2: Test `setup_does_not_overwrite_existing_files` in [setup tests](../../tests/setup.rs)
- AC-3: Unverified: known failure. Setup stops whenever the file exists, even after the guidance has been merged.
- AC-4: Unverified: no trial with an AI collaborator has been recorded.
