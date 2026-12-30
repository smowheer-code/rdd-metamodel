# ADR-0002: Implement the structural checker in Rust

## Status

Proposed

## Context

The repository has no existing software implementation stack. The structural checker needs a dependable command-line interface for local use and CI, while the RDD core itself remains language-neutral.

## Decision

Implement the structural checker as a Rust command-line tool.

## Consequences

- The checker can be distributed as a compiled executable and benefit from Rust's type safety.
- Contributors and CI environments need a Rust toolchain to build and test it.
- Rust is a tooling choice for this checker, not a language requirement for the RDD model or projects that use it.

## Alternatives considered

- Python would make initial development straightforward, but would require a Python runtime in environments using the checker.
- Other compiled languages could provide similar distribution benefits; Rust is selected for this tool's implementation.

## Related goal

[G-0003: Provide a practical RDD structural checker](../goals/G-0003-structural-checker.md)

## Related requirement

[REQ-0007: Structural checker CLI](../requirements/REQ-0007-structural-checker-cli.md)
