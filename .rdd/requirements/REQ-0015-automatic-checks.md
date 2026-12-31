# REQ-0015: Automatic checks and overview

A repository that uses RDD shall have its artifacts checked on every pull
request, without relying on an AI collaborator to remember it. The same check
shall run locally and use the installed revision of the checker.

An overview shall list what needs a person: artifacts awaiting approval, open
questions, and unverified criteria.

## Status

Proposed

## Goal

[G-0004: Make RDD straightforward to adopt](../goals/G-0004-rdd-adoption.md)

## Acceptance criteria

- AC-1: The installed check builds the checker from the installed revision and passes in a newly set up repository.
- AC-2: The installed workflow runs the check on pull requests.
- AC-3: The setup guide explains how to make merging and publishing depend on the check.
- AC-4: The overview lists unapproved artifacts, open questions, and unverified criteria, and leaves out superseded and dropped artifacts.

## Verification

- AC-1: Test `Install into an empty project and run its check` in [CI workflow](../../.github/workflows/ci.yml)
- AC-2: Unverified: it has not yet run in another repository.
- AC-3: Unverified: no dated review has been recorded.
- AC-4: Test `status_lists_what_needs_a_person` in [CLI tests](../../tests/cli.rs)
