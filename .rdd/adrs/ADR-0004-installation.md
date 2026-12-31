# ADR-0004: Install a marked block and a checker built from source

## Status

Proposed

## Context

Repositories that adopt RDD often already have instructions for AI assistants.
They need later versions of the rules, and a checker that matches the rules they
installed. The metamodel publishes no compiled programs yet.

## Decision

- Put the short rules in a marked block in `AGENTS.md`, and import that file from
  `CLAUDE.md`. Replace only the block on upgrade.
- Keep everything else that belongs to RDD in files of its own. Use the
  metamodel's Git history to tell unchanged files from files the project edited,
  and keep a copy of edited ones.
- Install a small script that builds the checker from the installed revision and
  caches it. The CI workflow only calls that script.

## Consequences

- One command installs and upgrades, and assistants load the rules by themselves.
- Rules and checker always come from the same revision.
- Checking needs Git and Rust, and the first run takes about a minute.
- Setup needs a full Git clone.

## Alternatives considered

- Stopping when a file exists is the safest, but made both existing projects and
  upgrades impossible.
- A manifest with checksums would work without Git history, but would not help
  projects that installed an earlier version.
- Compiled releases would start faster and remove the need for Rust, but need a
  release process for several platforms. They can later replace the build inside
  the same script.

## Related requirements

- [REQ-0010: Repeatable RDD repository setup and upgrade](../requirements/REQ-0010-rdd-repository-setup.md)
- [REQ-0014: Installed development loop](../requirements/REQ-0014-development-loop.md)
- [REQ-0015: Automatic checks and overview](../requirements/REQ-0015-automatic-checks.md)
