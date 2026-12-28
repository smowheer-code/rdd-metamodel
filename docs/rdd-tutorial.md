# A practical tutorial to Requirements-Driven Development

This tutorial walks through Requirements-Driven Development (RDD) using a small reading-list feature. You will move from desired outcome to requirements, an architecture decision, implementation, and review. The examples use the `.rdd/` conventions in this repository, but do not require a particular programming language, development platform, or AI assistant.

RDD keeps the reason for a change connected to what is built. It is not a promise that every project needs a large document set: create enough structure to make intent clear, decisions explainable, and implementation reviewable.

## The example

Imagine a small application where a person keeps links to articles they want to read later. They want to save a link and find it again. We will work on a single change: saving a reading item and listing saved items.

Before writing artifacts, clarify the problem with the people who understand it. For this example, assume they agree that a saved item has a URL and an optional title, and that the items belong to one user's private list. Treat these as example assumptions, not universal product requirements.

**Checkpoint:** Write one sentence describing the problem without choosing a technical solution. Note any assumptions that need confirmation.

## 1. Record the goal

A goal describes intent and a desired outcome. It should answer “why?” without prescribing implementation.

For a real project, create one goal per Markdown file under `.rdd/goals/`. Use a stable ID and a descriptive filename, for example:

```text
.rdd/goals/G-0001-reading-list.md
```

Example content:

```markdown
# G-0001: Keep a personal reading list

Help readers save articles they intend to read and find those articles later.
```

Keep the goal focused on an outcome, not a feature checklist. If the goal changes, update the goal rather than copying its statement into every related artifact.

**AI collaboration:** Ask an AI assistant to suggest a concise goal from your problem statement. Ask it to distinguish outcomes from proposed solutions. You own the goal: confirm that it describes the actual need and remove unsupported assumptions.

**Checkpoint:** Can you explain who benefits and what changes for them if this goal is met?

## 2. Turn the goal into requirements

Requirements describe what the system must do (functional requirements) and the constraints or qualities it must satisfy (non-functional requirements). Make them specific enough that someone can assess whether a proposed implementation meets them.

Create each requirement in its own file under `.rdd/requirements/`. Link it to the goal with a relative Markdown link. For example:

```text
.rdd/requirements/REQ-0001-save-reading-item.md
.rdd/requirements/REQ-0002-private-list.md
```

`REQ-0001-save-reading-item.md`:

```markdown
# REQ-0001: Save and list reading items

The system shall let a user save a reading item with a URL and an optional
title, and later retrieve the saved items in that user's list.

## Goal

[G-0001: Keep a personal reading list](../goals/G-0001-reading-list.md)
```

`REQ-0002-private-list.md`:

```markdown
# REQ-0002: Keep reading lists private

The system shall only show a user's saved reading items to that user.

## Goal

[G-0001: Keep a personal reading list](../goals/G-0001-reading-list.md)
```

These are deliberately small examples. In a real project, clarify details that affect behavior: for example, what happens when a URL is invalid or saved twice, or how a user is identified. Do not silently turn an open question into a requirement.

Avoid vague requirements such as “the list should be fast” unless you can agree on a useful measure and how it will be observed. If a quality constraint matters, make it testable in the project context. A language-neutral example could say: “For a list of up to 1,000 items, show the first page within two seconds under the agreed test conditions.” The threshold and conditions must come from the project, not from RDD itself.

**AI collaboration:** Ask the assistant to find ambiguity, missing cases, and requirements that combine multiple behaviors. Ask it to propose measurable wording, but have the relevant people decide what behavior and thresholds are correct.

**Checkpoint:** For each requirement, can you describe evidence that would convince a reviewer it is satisfied? Mark unresolved questions instead of hiding them in implementation assumptions.

## 3. Record significant decisions

An Architecture Decision Record (ADR) captures a significant choice and why it was made. It does not need to document every small implementation detail. Create ADRs under `.rdd/adrs/` when a decision has meaningful consequences or alternatives worth remembering.

Suppose the project has to choose how saved items are stored. The right choice depends on its context; RDD does not prescribe a database. An example ADR might look like this:

```text
.rdd/adrs/ADR-0001-store-reading-items.md
```

```markdown
# ADR-0001: Store reading items in the application's existing datastore

## Status

Accepted

## Context

Reading items must persist between sessions and remain scoped to their owner.
The application already has a supported datastore.

## Decision

Store each reading item in the existing datastore with an association to its
owner.

## Consequences

- The feature uses the application's established persistence and backup path.
- Access checks must enforce the owner association when listing items.
- The implementation depends on the existing datastore's availability.
```

An ADR should expose the reasoning that matters, including relevant alternatives and consequences. If the decision is not actually settled, do not label it accepted.

**AI collaboration:** Ask the assistant to compare options against constraints you provide and to surface trade-offs. The people accountable for the project make and record the decision; the assistant should not invent project constraints or approve an ADR.

**Checkpoint:** Would someone revisiting this decision understand its context, the chosen option, and its important consequences?

## 4. Keep artifacts connected

This repository uses a lightweight structure:

```text
.rdd/
  README.md
  goals/
  requirements/
  adrs/
```

Use a stable ID in each artifact's heading and filename. Number goals (`G-`), requirements (`REQ-`), and ADRs (`ADR-`) independently. Keep one artifact per Markdown file. Link related artifacts with relative Markdown links rather than duplicating their contents. Update `.rdd/README.md` when adding artifacts so readers can discover them.

The example requirements link to their goal. The ADR explains a decision relevant to satisfying those requirements. As implementation work is planned and delivered, preserve a path back to the requirements—for example, by referring to the relevant requirement IDs in a work item, pull request, change description, or test documentation. Choose a convention that fits the project and use it consistently. RDD's language-neutral core does not require a universal way to link source code to requirements.

When a requirement changes, follow its links to identify affected decisions and implementation. When an ADR changes, check which requirements and work depend on it. This is traceability: being able to follow the relationships, not copying the same text into multiple places.

**AI collaboration:** Ask an assistant to check whether links resolve and to map a proposed change to relevant artifacts. Verify its references; a plausible-looking ID is not evidence that an artifact exists.

**Checkpoint:** Starting from the goal, can another person follow links to the requirements and relevant decisions, then identify where implementation evidence belongs?

## 5. Implement against the requirements

Plan and implement the change using the requirements as the basis for the work. For this example, the implementation needs to let a user save an item, retrieve that user's items, and enforce the privacy requirement. The ADR informs the persistence approach. The exact modules, APIs, database schema, and tests are project- and language-specific, so this tutorial does not prescribe them.

At a behavior level, the save path accepts a URL and optional title, associates the item with the user who saved it, and persists it. The list path retrieves only items belonging to the requesting user. The owner comes from the application's trusted user identity, not from an unverified value supplied with a request. This describes what the example must do without prescribing how a particular stack implements it.

Make the trace from requirement to implementation responsibility and verification explicit:

| Requirement | Implementation responsibility | Verification evidence to create |
| --- | --- | --- |
| REQ-0001 | Save the supplied URL and optional title for the authenticated user; list that user's saved items | A test saves an item as user A, then confirms user A can retrieve its URL and title |
| REQ-0002 | Derive the owner from trusted identity and restrict list results to that owner | A test confirms user B cannot retrieve user A's item, while user A still can |

The ADR selects the application's existing datastore and an owner association; the implementation responsibility must preserve that choice and enforce ownership when listing. These are behavior-level implementation contracts and test cases, not executable code or reports of tests that have actually run. In a real project, create and run the tests (and link them from each requirement's `## Verification` section) before claiming the implementation is verified. No testing framework or programming language is prescribed here.

An implementation can satisfy the happy path and still fail a constraint such as privacy. Add relevant failure and boundary cases—such as invalid URLs and duplicate saves—to the project's test approach when their expected behavior has been agreed.

**AI collaboration:** Give an assistant the relevant goal, requirements, ADR, and project context before asking it to plan or implement. Ask it to identify which requirement each proposed change addresses and what evidence should be added. Review the code and evidence yourself; an assistant's claim that a requirement is satisfied is not proof.

**Checkpoint:** For every requirement, can you point to implementation evidence? Does every part of the change serve a requirement or an explicitly recorded decision?

## 6. Validate structure and meaning

RDD benefits from two complementary kinds of validation:

**Structural validation** is deterministic. It checks properties such as whether referenced files exist, links resolve, IDs are unique, and required relationships are present. These checks can be automated. Run the checks available in your project; if none exist, use a review checklist and consider adding a validator as the artifact set grows. A structurally valid set of files can still be incomplete or contradictory.

**Semantic validation** assesses whether the artifacts and implementation make sense together: whether requirements fulfill the goal, the ADR supports the requirements, and the implementation evidence demonstrates the required behavior. A human or AI assistant can help with this assessment. It involves judgment and uncertainty, so it is not a deterministic substitute for structural validation.

For an AI-assisted semantic review, provide the scope and ask for evidence-based findings. A tool-neutral prompt:

> Review the linked goal, requirements, ADR, and implementation evidence for this change. Identify gaps, contradictions, unsupported assumptions, and requirements without evidence. For every finding, cite the relevant artifact or code/test location. Separate confirmed issues from questions and uncertainties. Do not treat missing evidence as proof that behavior is absent, and do not modify files.

Review the findings against the actual project. Correct valid gaps, add missing evidence, or document a decision where needed. Do not ask an AI reviewer to return only “approved”: useful review explains what was checked and what remains uncertain.

In this repository, the [RDD semantic check skill](../.github/skills/rdd-semantic-check/SKILL.md) is an example of a repository-aware review aid. It complements structural checks rather than replacing them.

**Checkpoint:** Have you checked both that the artifact structure is sound and that the meaning and implementation align? Are limitations and unresolved questions visible?

## 7. Complete the change and learn from it

Before considering the change complete:

- Confirm the goal still describes the intended outcome.
- Confirm each requirement is clear, linked, and supported by implementation evidence.
- Confirm each relevant ADR reflects the actual decision and status.
- Run available structural checks and review their results.
- Review semantic findings, including any uncertainty or scope limitations.
- Update artifacts when the delivered behavior or decision differs from the plan.

RDD is iterative. Discovery during implementation may change a requirement or reveal a new decision. Update the source artifact and its relationships rather than leaving the documentation to describe an outdated plan.

## Take this workflow to your project

Start small: identify an outcome, write only the requirements needed for the change, and record decisions that will matter later. Use the repository's `.rdd/` layout, stable IDs, one-file-per-artifact convention, and relative links to make relationships navigable. Choose project-specific ways to connect requirements to implementation evidence. Validate structure deterministically, assess meaning with human judgment, and use AI as a collaborator whose suggestions are checked—not as the owner of intent or decisions.

To install the conventions and persistent AI guidance in a new repository,
follow the [RDD setup guide](rdd-setup.md).
