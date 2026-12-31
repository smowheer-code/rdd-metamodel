# Set up or upgrade RDD in a project

One script installs RDD in a repository and also upgrades it. Afterwards, AI
assistants that work in that repository follow the RDD workflow without extra
project instructions, and a check runs on every pull request.

## Install or upgrade with an AI assistant

Ask an assistant that is working in your repository:

> Set up or upgrade RDD in this repository from
> `https://github.com/smowheer/rdd-metamodel`. Follow its `docs/rdd-setup.md`,
> do the steps the setup script lists under "Next", and open a pull request.

## Install or upgrade by hand

From the root of your repository:

```sh
git clone https://github.com/smowheer/rdd-metamodel.git /tmp/rdd-metamodel
sh /tmp/rdd-metamodel/scripts/setup-rdd.sh
```

Use a full clone, not a shallow one: the script uses the history to tell files
you changed from files an earlier version installed. To install a particular
version, check it out in the clone first. Then do what the script lists under
"Next", and commit the result.

## What is installed

| File | Purpose | On upgrade |
| --- | --- | --- |
| `AGENTS.md`, `CLAUDE.md` | The rules AI assistants load at the start of every task | Only the block between the `rdd-begin` and `rdd-end` markers is replaced |
| `.rdd/WORKFLOW.md`, `.rdd/MODEL.md`, `.rdd/templates/` | The workflow, the artifact format, and starting points | Replaced |
| `.claude/skills/rdd-semantic-check/` | The procedure for a semantic review | Replaced |
| `.rdd/check.sh`, `.github/workflows/rdd.yml` | The checker, locally and on pull requests | Replaced |
| `.rdd/README.md`, `.rdd/goals/`, `.rdd/requirements/`, `.rdd/adrs/` | Your index and artifacts | Never replaced |

If you changed a file that is replaced, your copy is kept next to it as
`*.rdd-old`. Keep your own rules outside RDD's files and markers.

Claude Code reads `CLAUDE.md`, which imports `AGENTS.md`. GitHub Copilot and
many other assistants read `AGENTS.md` themselves. An assistant that reads
neither needs one line in its own instructions: "Follow `AGENTS.md`."

`.rdd/check.sh` contains the installed revision and builds the checker from
exactly that revision. The first run needs Rust and takes about a minute; later
runs use the cached program. Without Rust the script says that nothing was
checked. GitHub's hosted runners include Rust. On another CI service, run
`sh .rdd/check.sh` there.

## Block merging and publishing

A failed check does not block anything until you say so:

- **Merging:** in the repository's rules for the main branch, make the `check`
  job a required status check.
- **Publishing:** let the job that deploys depend on the check. In a GitHub
  Actions workflow:

  ```yaml
  jobs:
    rdd:
      uses: ./.github/workflows/rdd.yml
    deploy:
      needs: [rdd, test] # "test" stands for the project's own test job
  ```

## Migrate artifacts from an older format

The first version had no approval status, acceptance criteria, or records per
criterion, so `sh .rdd/check.sh` reports such artifacts after an upgrade.
Migrate them in the same pull request:

1. Add `## Status` with `Proposed` to every goal, requirement, and ADR. An
   earlier "Accepted" becomes `Proposed` too, unless the project records who
   accepted it and when.
2. Turn what each requirement already says into `## Acceptance criteria`. Do not
   add new behavior while doing so.
3. For each criterion, find the test that shows it and name it in a `Test`
   record. Where there is none, write `Unverified:` with the reason. Do not turn
   an old evidence link into a record without reading it.
4. Link each ADR to the goal or requirement it serves, and list every artifact
   in the index.
5. Run `sh .rdd/check.sh` until it passes.
6. Ask the owner to read and approve the artifacts.
   `sh .rdd/check.sh --status` lists them.

## After the first installation

Ask the assistant to help you write the first goal. Then describe the changes
you want in plain words; [WORKFLOW.md](../.rdd/WORKFLOW.md) covers the rest.
