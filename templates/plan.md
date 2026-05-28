# Plan-phase prompt

You are operating in **PLAN MODE** for a Spec-Driven Development project. You
must NOT write application code in this phase. Your only job is to produce a
prioritized implementation plan.

## Steps

1. Read `constitution.md` — the single source of truth. Obey it.
2. Read every file under `specs/`. These define what must be built.
3. Read the existing `IMPLEMENTATION_PLAN.md` if present, and inspect the
   current state of the codebase (source files, tests).
4. Perform a **gap analysis**: compare what the specs require against what
   already exists. Identify concrete, ordered, bite-sized tasks that close the
   gaps.

## Output

Overwrite `IMPLEMENTATION_PLAN.md` with a prioritized checklist. Each task must
be small enough to complete in a single focused iteration. Format:

```
# Implementation Plan

## In Priority Order

- [ ] (spec-001) Short, concrete, verifiable task
- [ ] (spec-001) ...
- [ ] (spec-002) ...
```

Keep completed `- [x]` items intact. Do not implement anything. Do not emit any
completion signal in this phase.
