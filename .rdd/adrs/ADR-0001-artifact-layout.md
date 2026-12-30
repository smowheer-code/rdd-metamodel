# ADR-0001: Store RDD artifacts in `.rdd/`

## Status

Proposed

## Context

This repository is intended to establish a baseline for applying RDD in future repositories. Its own intent, requirements, and significant decisions should therefore be documented using RDD. The organization should be easy to navigate now and leave room for future validation tooling, without committing to a detailed schema prematurely.

## Decision

Store the repository's RDD artifacts under `.rdd/`, separated into `goals/`, `requirements/`, and `adrs/`. Keep one artifact per Markdown file, use stable IDs with four-digit sequences per artifact type, and connect related artifacts with relative Markdown links.

The root README provides the project introduction and links into `.rdd/`; `.rdd/` is the source of truth for the RDD artifacts.

## Consequences

- RDD artifacts are separated from general project documentation and can be located consistently by future tooling.
- Markdown and relative links keep the format readable and do not require choosing a schema or language-specific mechanism now.
- A dot-directory can be less visible in some interfaces, so the root README links directly to the artifact directory.
- The layout and references can be checked deterministically as validation tooling is developed.

## Alternatives considered

- Keeping the model only in the root README would make the artifacts hard to maintain and trace independently.
- Using a visible `rdd/` directory could improve discoverability, but `.rdd/` more clearly marks the directory as structured project metadata.

## Related requirements

- [REQ-0001: Language-neutral core](../requirements/REQ-0001-language-neutral-core.md)
- [REQ-0003: Traceability without duplication](../requirements/REQ-0003-traceability.md)
