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

## Goal

[G-0004: Make RDD straightforward to adopt](../goals/G-0004-rdd-adoption.md)

## Verification

- [RDD setup guide](../../docs/rdd-setup.md)
- [Setup script](../../scripts/setup-rdd.sh)
- [Reusable setup templates](../../templates/rdd/.rdd/README.md)
