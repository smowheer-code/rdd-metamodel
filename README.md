# Requirements-Driven Development (RDD)

This repository develops a practical, language-neutral metamodel and set of practices for Requirements-Driven Development. It grows from an interest in Spec-Driven Development, while exploring how a more rigorous, traceable approach can work particularly well with AI—not simply add more documentation or ceremony.

The RDD artifacts for this repository are maintained in [`.rdd/`](.rdd/README.md). They are the source of truth for the model being developed here; this README is the project introduction.

[MODEL.md](.rdd/MODEL.md) defines the artifact format: how approval, acceptance criteria, open questions, and evidence are recorded.

The initial direction is captured by [goal G-0001](.rdd/goals/G-0001-rdd-model.md), its [requirements](.rdd/README.md#requirements), and [ADR-0001](.rdd/adrs/ADR-0001-artifact-layout.md), which records the artifact layout. A further goal is to create a [practical RDD tutorial](.rdd/goals/G-0002-rdd-tutorial.md). The repository also includes an [RDD semantic check skill](.claude/skills/rdd-semantic-check/SKILL.md).

The repository includes a [structural checker](.rdd/goals/G-0003-structural-checker.md) to validate artifact structure and trace links deterministically, complementary to semantic review.

## Set up RDD in another repository

Follow the [RDD setup guide](docs/rdd-setup.md) to install RDD in a new or
existing repository, or to upgrade it. Setup adds the artifact format, the
[development loop](.rdd/WORKFLOW.md) for AI assistants, and a check that runs on
every pull request. It keeps what your project already wrote.

## Structural checker

Run the checker from this repository with:

```sh
cargo run -- .
```

Add `--status` to list what needs a person: artifacts awaiting approval, open questions, and unverified criteria. Pass another project root to validate a different repository. The command exits nonzero when it finds structural errors and is suitable for local use or CI.

## Tutorial

Start with the [practical RDD tutorial](docs/rdd-tutorial.md) for an end-to-end, language-neutral walkthrough using the repository's `.rdd/` conventions.
