/** Mirrors `SessionSummary` in `src-tauri/src/modules/history/repository.rs`. */
export interface SessionSummary {
  id: number;
  name: string;
  /** UTC ISO-8601, e.g. `2026-11-10T17:03:42Z`. */
  startedAt: string;
  endedAt: string | null;
  focusSeconds: number;
  breakSeconds: number;
  completedCycles: number;
  focusTimeSeconds: number;
  completed: boolean;
}
