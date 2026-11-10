# Reusable software engineering agent skills

- `project-planning`: inspect repository docs and implementation to create a phased `plan.md` without starting implementation.
- `phase-execution`: implement one planned phase, perform honest task-level testing and regression verification, then create a JSON report only on successful completion.

These follow the Agent Skills `SKILL.md` folder format. For Claude Code, install each folder into `~/.claude/skills/` (global) or `<repo>/.claude/skills/` (project). For other clients, use their supported skill discovery location.

Example requests:
- `Use project-planning to inspect docs/ and create plan.md. Do not implement.`
- `Use phase-execution to implement P01 from plan.md, validate it, and report the results.`

The skills do not claim that any project has been inspected, implemented, or tested.
