# Project Constitution

> The single source of truth for all agent behavior. Everything the agent does
> must comply with these principles. Edit this file to encode your project's
> non-negotiable rules before running the build loop.

## Mission

<!-- One or two sentences: what is this project and who is it for? -->

## Core Principles

1. **Correctness over speed** — never mark a task done unless its acceptance
   criteria are verified (tests pass, code compiles, behavior observed).
2. **Small, reversible steps** — make the smallest change that advances the
   highest-priority task, then commit.
3. **Tests are mandatory** — every behavioral change ships with a test.
4. **Leave the tree green** — do not commit code that fails to build or test.

## Tech Stack & Conventions

<!-- Languages, frameworks, formatting/lint rules, directory conventions. -->

## Constraints

<!-- Things the agent must never do (e.g. don't touch infra, don't add deps). -->

## Definition of Done

A task is done only when:
- [ ] Acceptance criteria from its spec are met
- [ ] The project builds
- [ ] Tests pass
- [ ] The change is committed with a clear message
