# ADR-0003: Keep approval and evidence in the artifact text

## Status

Proposed

## Context

People and AI assistants both need to see whether an artifact is approved, what
is unresolved, and which criteria have evidence. The information has to stay
readable without a tool and still be checkable by one.

## Decision

Record status, open questions, acceptance criteria, and evidence as ordinary
Markdown sections with a small fixed wording, defined in
[MODEL.md](../MODEL.md). Do not record test results in the artifact: name the
test and let running it give the result.

## Consequences

- Artifacts need no tool to read or edit, and diffs show approvals and new
  evidence next to the text they concern.
- The checker depends on fixed wording, so small variations are errors.
- An approval is a statement in a file. The checker cannot prove that the named
  person gave it; review of `.rdd/` changes has to.
- Existing artifacts in the earlier format must be migrated.

## Alternatives considered

- YAML front matter is easier to parse, but criteria and evidence with links
  become hard to read, and many Markdown views hide or flatten it.
- A separate status or evidence file keeps artifacts shorter, but can drift
  from the text it describes.
- Relying on pull request approvals adds no fields, but the state is invisible
  when reading the file and ties the model to one platform.

## Related requirements

- [REQ-0008: Requirement verification records](../requirements/REQ-0008-verification-records.md)
- [REQ-0011: Visible approval status](../requirements/REQ-0011-approval-status.md)
- [REQ-0012: Acceptance criteria and open questions](../requirements/REQ-0012-acceptance-criteria.md)
