# REQ-0014: Installed development loop

After setup, an AI collaborator shall follow the RDD workflow for ordinary
requests without anyone adding instructions elsewhere, such as in the settings
of an AI product. The installed files shall cover updating the requirement
first, asking a person to approve it, building with evidence for each criterion,
checking, reporting what needs a person, and repeating the semantic review from
time to time.

## Status

Proposed

## Goal

[G-0004: Make RDD straightforward to adopt](../goals/G-0004-rdd-adoption.md)

## Acceptance criteria

- AC-1: The instructions are installed in files that Claude Code and GitHub Copilot load by themselves.
- AC-2: The instructions and workflow cover each step named above.
- AC-3: Given a plain request to change behavior, an AI collaborator in a newly set up repository updates the requirement, asks for approval, and adds evidence without being reminded.

## Verification

- AC-1: Test `setup_installs_a_valid_project_without_artifacts` in [setup tests](../../tests/setup.rs)
- AC-2: Unverified: no dated review has been recorded.
- AC-3: Unverified: no trial with an AI collaborator has been recorded.
