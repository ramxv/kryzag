# Phase completion report contract

Write a **valid JSON object** to `reports/phases/<phase_id>.json` only after satisfying the phase completion gate. The following is a field-level template, **not evidence of completed work**.

```json
{
  "schema_version": "1.0",
  "phase_id": "P01",
  "phase_title": "<actual phase title>",
  "status": "completed",
  "completed_at": "<actual ISO-8601 timestamp with timezone>",
  "source_plan": "plan.md",
  "source_commit": null,
  "summary": "<factual summary>",
  "tasks": [
    {
      "task_id": "P01-T01",
      "title": "<actual task title>",
      "status": "completed",
      "acceptance_evidence": ["<verified criterion and evidence path/output>"],
      "files_changed": ["<path>"],
      "unit_tests": [
        {
          "command": "<actual command executed>",
          "exit_code": 0,
          "passed": null,
          "failed": null,
          "skipped": null,
          "evidence": "<log path, CI run, or concise captured output>"
        }
      ],
      "test_alternative_reason": null
    }
  ],
  "regression_tests": [
    {
      "command": "<actual command executed>",
      "exit_code": 0,
      "passed": null,
      "failed": null,
      "skipped": null,
      "evidence": "<log path or CI reference>"
    }
  ],
  "test_corrections": [],
  "issues_resolved": [],
  "remaining_risks": []
}
```

## Requirements

- IDs and titles must match `plan.md` exactly.
- `status` in a **completion** report must be `completed`, and every task status must be `completed`.
- Each required test command must have actually run. `exit_code: 0` is permitted only when observed. If counts cannot be determined, use `null`; never invent them.
- Explain any task without unit tests using `test_alternative_reason` and provide evidence of alternate verification in `acceptance_evidence` (and/or `unit_tests` if applicable).
- A zero exit code alone is not enough if the command skipped required tests or executed no tests unexpectedly.
- Document any legitimate test corrections in `test_corrections` with original assertion, reason, changed assertion, and corroborating evidence.
- Keep any secret values out of evidence and logs.
- Validate JSON syntax (e.g., `python -m json.tool reports/phases/P01.json`) before claiming completion.
- If checks fail, use a separate `.progress.json` file and keep the phase incomplete; never write a misleading completion report.
