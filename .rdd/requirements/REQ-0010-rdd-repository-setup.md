# REQ-0010: Repeatable RDD repository setup and upgrade

The metamodel shall provide one language-neutral command that installs its
project-neutral conventions, templates, AI instructions, and checks in another
repository, and that upgrades an earlier installation.

Setup shall not lose anything the project wrote. It may add a marked block to a
shared file and replace files that belong to RDD. It shall not copy this
repository's own artifacts or invent goals and requirements. It shall record the
installed revision.

## Status

Proposed

## Goal

[G-0004: Make RDD straightforward to adopt](../goals/G-0004-rdd-adoption.md)

## Acceptance criteria

- AC-1: Setup in an empty repository installs valid conventions and creates no goals, requirements, or ADRs.
- AC-2: Setup keeps the existing content of `AGENTS.md` and `CLAUDE.md` and adds the RDD instructions to it.
- AC-3: Running setup again changes nothing.
- AC-4: Setup upgrades every earlier published version, removes files that are no longer used, and keeps the project's artifacts and index.
- AC-5: A locally changed file that setup replaces is kept as a copy and reported.
- AC-6: Setup stops before writing anything if a file would be written outside the project.
- AC-7: The installed files name the revision they came from.

## Verification

- AC-1: Test `setup_installs_a_valid_project_without_artifacts` in [setup tests](../../tests/setup.rs)
- AC-2: Test `setup_adds_to_existing_instructions` in [setup tests](../../tests/setup.rs)
- AC-3: Test `repeating_setup_changes_nothing` in [setup tests](../../tests/setup.rs)
- AC-4: Test `setup_upgrades_earlier_versions` in [setup tests](../../tests/setup.rs)
- AC-5: Test `upgrade_keeps_local_changes` in [setup tests](../../tests/setup.rs)
- AC-6: Test `setup_refuses_to_write_outside_the_project` in [setup tests](../../tests/setup.rs)
- AC-7: Test `setup_installs_a_valid_project_without_artifacts` in [setup tests](../../tests/setup.rs)
