# REQ-0001: Language-neutral core

The RDD core model shall be independent of any programming language. Language-specific conventions and tooling shall be documented separately from the core model.

## Status

Proposed

## Goal

[G-0001: Develop a practical RDD model](../goals/G-0001-rdd-model.md)

## Acceptance criteria

- AC-1: The artifact format in [MODEL.md](../MODEL.md) requires no particular programming language.
- AC-2: The setup script installs a valid project without language-specific tooling.

## Verification

- AC-1: Unverified: no dated review of the format has been recorded.
- AC-2: Test `setup_installs_a_valid_project_without_artifacts` in [setup tests](../../tests/setup.rs)
