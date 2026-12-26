# Requirements-Driven Development (RDD)

This repository is a place to develop a practical metamodel and set of practices for Requirements-Driven Development. It is intended to become a baseline for future repositories: a shared explanation of what RDD means here and how development can be organized around it.

## Motivation

RDD grows out of an interest in Spec-Driven Development, while questioning aspects of that approach. The goal is to explore how a more rigorous, traceable development process can work particularly well together with AI—not simply to add more documents or ceremony.

## Core artifacts

RDD distinguishes three kinds of information:

- **Goals** express intent: why a capability or change matters and what outcome it should serve.
- **Requirements** describe what the system must do (functional requirements) and the qualities or constraints it must satisfy (non-functional requirements).
- **Architecture Decision Records (ADRs)** capture significant architectural decisions and their rationale.

These artifacts should relate to one another where appropriate. They should each have a clear purpose, and information should not be duplicated unnecessarily. The implementation should be traceable to the relevant requirements and decisions.

## Traceability from code

Ideally, code can point back to the requirements or ADRs it implements, so that the connection is visible and can be checked. Possible language-specific approaches have been discussed—for example, Rust macros or C# attributes with Roslyn analyzers—but neither approach has been established or validated here.

The metamodel should stay language-neutral for now. Language-specific conventions and tooling can be described separately as the ideas mature.

## Two complementary checks

RDD aims to make two different kinds of validation possible:

1. **Deterministic structural validation** checks objective properties of the artifact graph: references resolve, links are not broken, and required relationships are present.
2. **AI-assisted semantic validation** assesses whether the intent, goals, and requirements are consistent with one another and with the implementation.

Structural checks can establish that the expected links exist; they cannot establish that the links express the right meaning. Semantic checks can help assess meaning, but are not deterministic. The intent is to combine both rather than treat either as sufficient on its own.

## Current status

This README records the starting concepts, not a finished standard or an implemented tool. The artifact formats, exact relationship rules, code-level traceability mechanism, and workflow for semantic checks remain open for exploration.
