# Set up RDD in another repository

This repository provides a small, repeatable bootstrap for applying its
project-neutral RDD conventions in a new repository. The setup installs:

- `.rdd/MODEL.md`, which defines the artifact format, and starter templates for
  goals, requirements, and ADRs;
- persistent `AGENTS.md` and GitHub Copilot instructions that keep
  requirements synchronized with behavior changes;
- the RDD semantic-review skill.

It does not copy this repository's own goals, requirements, ADRs, Rust checker,
or project-specific implementation. It does not invent an initial goal: the
new repository's owner supplies and approves project intent.

## AI-assisted setup

In the new repository, ask an AI coding agent:

> Set up RDD in this repository using `smowheer/rdd-metamodel`. Follow its
> `docs/rdd-setup.md`, use a specific commit or tag of the metamodel, and run
> its `scripts/setup-rdd.sh` from this repository's root. Do not copy the
> metamodel's project-specific artifacts. If this repository already has
> overlapping agent instructions, integrate rather than overwrite them. After
> setup, help me identify the initial project goal; ask focused questions
> instead of inventing intent.

The agent should read this guide from the selected metamodel revision, clone
that revision to a temporary directory, and execute its setup script with the
new repository as the current working directory. Record the selected commit or
tag in the setup change so the source of the installed templates is known.

## Manual setup

From the new repository's root, run the script from a checked-out copy of this
repository. Replace `YOUR_COMMIT_OR_TAG` with the reviewed metamodel revision:

```sh
RDD_METAMODEL_REF=YOUR_COMMIT_OR_TAG
git clone https://github.com/smowheer/rdd-metamodel.git /tmp/rdd-metamodel
git -C /tmp/rdd-metamodel checkout "$RDD_METAMODEL_REF"
scripts_path=/tmp/rdd-metamodel/scripts/setup-rdd.sh
"$scripts_path"
```

The script copies only the reusable files under `templates/rdd/`. It refuses
to overwrite any destination file; if a path already exists, merge the relevant
guidance manually and rerun after resolving the collision. It creates no
project-specific artifacts.

## After bootstrap

1. Review `AGENTS.md` and `.github/instructions/rdd.instructions.md` to ensure
   they complement the repository's existing agent configuration.
2. Work with the repository owner to define an initial goal, and set
   its status to approved once they confirm the wording. Create requirements only for agreed behavior and constraints; leave unrelated
   artifact directories empty.
3. Link artifacts, update `.rdd/README.md`, and add verification evidence as
   implementation proceeds.
4. Use the installed semantic-review skill for RDD alignment reviews. Add
   deterministic structural validation where it fits the project's toolchain.
