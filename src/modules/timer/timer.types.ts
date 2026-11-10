/** Mirrors `TimerSnapshot` in `src-tauri/src/modules/timer/service.rs`. */
export type TimerStatus =
  | "idle"
  | "running"
  | "paused"
  | "countdownDecision"
  | "awaitingDecision"
  | "saveOrDiscard"
  | "ended";

export type TimerPhase = "focus" | "transitionCountdown" | "break";

export interface TimerConfigView {
  name: string;
  focusSeconds: number;
  breakSeconds: number;
}

export interface TimerSnapshot {
  status: TimerStatus;
  phase: TimerPhase | null;
  remainingMs: number | null;
  completedCycles: number;
  completed: boolean;
  config: TimerConfigView | null;
}

export interface StartTimerRequest {
  name: string;
  focusSeconds: number;
  breakSeconds: number;
}

/** Mirrors `PendingSession` in `src-tauri/src/modules/timer/service.rs`. */
export type ResumePhase =
  | "focus"
  | "break"
  | "countdown"
  | "awaitingDecision"
  | "saveOrDiscard";

export interface PendingSession {
  name: string;
  phase: ResumePhase;
  remainingMs: number;
  completedCycles: number;
}
