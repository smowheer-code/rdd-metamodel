# Repository contribution guidance

Before implementing a behavior or constraint change, read the relevant artifacts
under `.rdd/` and follow `.github/instructions/rdd.instructions.md`. Keep
requirements synchronized with requested behavior: update or add a requirement
when the change introduces or changes externally observable behavior or a
project constraint. Do not turn implementation details into requirements.

If the intended behavior or an important constraint is unclear, ask the user
before deciding it. When intent is clear, proceed without asking whether an
obvious requirement should be recorded; record it as `Proposed`. Preserve trace links and update the
`.rdd/README.md` index when adding artifacts.
