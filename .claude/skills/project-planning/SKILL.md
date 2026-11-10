---
name: project-planning
description: Analyze a software repository and its docs/ to create or revise a phased, dependency-aware plan.md with task acceptance criteria, test requirements, and objective completion gates. Use when asked to plan a project, roadmap implementation, break requirements into phases, or prepare work before coding.
---

# Project planning

Produce an actionable, evidence-based implementation plan. **Planning does not authorize implementation.**

## Workflow

1. Locate the repository root and read applicable `AGENTS.md`, project instructions, `README.md`, and documentation in `docs/` (including nested files). Inspect relevant code, tests, build configuration and version-control status. Do not assume documentation accurately reflects implementation; label discrepancies.
2. Extract requirements, domain invariants, architectural boundaries, nonfunctional constraints, existing features, missing work, open questions, and dependencies. Cite repository file paths or headings in the plan for significant requirements. Do not invent product requirements.
3. Identify an implementation sequence with coherent, reasonably small phases. Give every phase a stable ID (`P01`, `P02`, ...) and every task a stable ID (`P01-T01`, ...). Define dependencies by ID. Avoid circular dependencies; list blockers explicitly.
4. For **each task**, specify its scope, expected deliverable, objective acceptance criteria, and relevant unit tests (including negative/edge cases). If a task cannot meaningfully be unit-tested, explain why and specify an appropriate verifiable alternative; do not claim that non-unit tests are unit tests.
5. For each phase, specify the regression/validation commands (or `TBD — inspect project tooling`), prerequisites, completion gate, and required `reports/phases/<phase_id>.json` artifact. A phase is complete only when all its tasks and acceptance criteria are verified, task-specific unit tests pass where applicable, relevant regression tests pass, and its truthful JSON report is written.
6. Write/update `plan.md` in the repository root using the format below. Preserve already verified progress and evidence when revising a pre-existing plan. Never reset or mark a phase complete without evidence. If `docs/` is missing or materially incomplete, state the limitation and build only what can be grounded in the available repository; clearly mark unresolved requirements.
7. Summarize the resulting phases, key assumptions, and blockers to the user. **Stop after planning**: do not implement features, run migrations or publish fabricated completion reports unless explicitly requested separately.

## `plan.md` format

```markdown
# Implementation Plan

## Sources and current state
- Requirements: `docs/...`
- Existing implementation: ...
- Assumptions and unresolved questions: ...

## Execution rules
- Status: `pending` | `in_progress` | `blocked` | `completed`.
- Tasks require objective acceptance evidence and applicable task-specific unit tests.
- Never modify valid tests just to force a pass; see phase-execution skill.
- Phase closure requires regression checks and a JSON completion report.

## Phase P01 — <title>
- **Status:** pending
- **Objective:** ...
- **Depends on:** none
- **Source requirements:** `docs/...`
- **Tasks:**
  - [ ] **P01-T01 — <title>**
    - Scope/deliverable: ...
    - Depends on: none
    - Acceptance criteria: ...
    - Unit tests to add/run: ...
  - [ ] **P01-T02 — <title>** ...
- **Phase verification:** task-specific tests plus relevant regression commands ...
- **Completion gate:** all tasks verified, no blockers, regression passes, report written.
- **Report:** `reports/phases/P01.json` (create only after verified completion).
```

## Guardrails

- A checked task or `completed` phase means **verified**, not merely implemented or planned. New work starts `pending` unless trustworthy repository evidence proves otherwise.
- Do not silently change domain rules or scope. Note uncertainties and proceed only with safely grounded tasks.
- Acceptance criteria must describe observable behavior, not vague goals such as "works".
- Prefer project-native test tooling and smallest meaningful independent tasks.
- JSON completion reports are created by the `phase-execution` workflow, not by the planner.
