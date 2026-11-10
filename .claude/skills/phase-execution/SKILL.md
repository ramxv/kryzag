---
name: phase-execution
description: Execute one phase from a repository plan.md with dependency checks, task-by-task implementation and honest unit-test verification, regression tests, and a machine-readable reports/phases/PXX.json completion report. Use when asked to implement, continue, validate, or complete a planned phase.
---

# Phase execution

Execute a specific phase from `plan.md`, and only report completion when independently verifiable conditions are met.

## Entry and safety

1. Read the repository instructions, `plan.md`, the relevant `docs/`, current code/tests, and git status. Select the explicitly requested phase; if none is specified, choose the first eligible pending phase and state the choice. Never assume an unverified prerequisite is complete.
2. Verify phase prerequisites and task dependencies. Resolve ambiguities conservatively, documenting any blocking decisions. Do not expand scope into unrelated phases.
3. Note baseline failures before modifying code; distinguish pre-existing failures from regressions. Do not claim a clean baseline if none was run.
4. Preserve user modifications and unrelated files. Require explicit authorization before destructive operations, production migrations, deployments, irreversible changes, or other high-impact actions.

## Per-task execution loop

For each eligible task in dependency order:

1. Translate its acceptance criteria into observable checks. Identify relevant **unit tests** for new or changed logic, covering success, failure and meaningful edge cases. If unit testing is not applicable, record a justified alternative (such as integration, contract or static checks).
2. Implement the smallest scoped change that meets the task. Add or update tests as needed to validate the **documented intended behavior**, not the current buggy behavior.
3. Run the applicable test commands and inspect real exit codes, failures, skipped tests and output. Fix implementation defects and rerun. Never fabricate execution, outputs, coverage, or test counts.
4. **Test integrity:** Never delete, skip, weaken assertions, mock away the behavior under test, change expected values merely to make tests green, or alter configuration to bypass valid checks. A genuinely wrong/outdated test may be corrected only with a clear explanation based on requirements, the original vs updated assertions, and corroborating checks. Record that change in the report.
5. Mark a task complete only when its acceptance criteria have verifiable evidence and all applicable required tests pass. If an environment limitation prevents testing, mark the task/phase `blocked` or `in_progress`, never `completed`.
6. Record files changed, verification commands, observed exit codes, actual results, and issue resolution as work progresses.

## Phase completion gate

Before declaring the phase complete:

- Every phase task is verified as completed; task dependencies and acceptance criteria satisfied.
- Every applicable task-level unit test passes; test exclusions/justified alternatives are explicit.
- Run relevant phase-wide regression tests and other specified validations. Record any pre-existing failures; a required failing test still blocks closure unless the plan explicitly allows an evidence-backed exception that the user approved.
- No unresolved blocking defects, unresolved tests, or unapproved changes remain.
- Prepare the JSON report at `reports/phases/<phase_id>.json` following `references/report-schema.md`. Validate that the JSON parses and matches actual evidence.
- Only **after** the report exists and passes validation, update `plan.md` task checkboxes and phase status to `completed`. If any check fails, leave phase `in_progress` or `blocked`; do not write a falsely completed report.

## Failed or interrupted execution

- Preserve partial work and mark the phase `in_progress` or `blocked` with the blocker, failed command and next action in `plan.md`.
- Do not create a completion report for an incomplete phase. Optionally write a clearly named progress log, such as `reports/phases/<phase_id>.progress.json`, which must not claim completion.
- Avoid infinite retry loops; escalate persistent issues with concrete logs or observed constraints.

## Reporting contract

Consult `references/report-schema.md` before writing a completion report. At minimum, report phase ID/name, actual completion timestamp, summary, completed task IDs, files changed, per-task test commands and results (including skipped counts), regression test results, issues resolved, and remaining nonblocking risks. Include provenance such as tested commit SHA when available. Use measured numbers only; use `null` for unavailable counts and explain their absence.

## Finish

Give the user the phase outcome, tests actually executed, report path if completed, and remaining blockers/risks. Never conflate "implemented" with "verified" or "planned" with "completed".
