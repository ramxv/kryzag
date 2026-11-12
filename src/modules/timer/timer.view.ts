import type { PendingSession, TimerSnapshot } from "./timer.types";

/** Everything the run view's buttons can ask for. */
export type TimerAction =
  | "pause"
  | "resume"
  | "reset"
  | "skipBreak"
  | "stop"
  | "continue"
  | "end"
  | "save"
  | "discard";

/** True while a focus, break or countdown is running or paused. */
export function isTimed(snapshot: TimerSnapshot): boolean {
  return snapshot.status === "running" || snapshot.status === "paused";
}

/** The buttons to offer for a snapshot, in display order. */
export function availableActions(snapshot: TimerSnapshot): { action: TimerAction; label: string }[] {
  const { status, phase } = snapshot;
  const timed = isTimed(snapshot);
  const deciding = status === "countdownDecision" || status === "awaitingDecision";
  const all: { action: TimerAction; label: string; visible: boolean }[] = [
    { action: "pause", label: "Pause", visible: status === "running" },
    { action: "resume", label: "Resume", visible: status === "paused" },
    { action: "reset", label: "Reset", visible: timed && (phase === "focus" || phase === "break") },
    { action: "skipBreak", label: "Skip break", visible: timed && phase === "break" },
    { action: "stop", label: "End session", visible: timed },
    {
      action: "continue",
      label: status === "awaitingDecision" ? "Start another cycle" : "Continue",
      visible: deciding,
    },
    { action: "end", label: "End session", visible: deciding },
    { action: "save", label: "Save session", visible: status === "saveOrDiscard" },
    { action: "discard", label: "Discard", visible: status === "saveOrDiscard" },
  ];
  return all.filter((entry) => entry.visible);
}

export function phaseLabel(snapshot: TimerSnapshot): string {
  const name =
    snapshot.phase === "focus"
      ? "Focus"
      : snapshot.phase === "break"
        ? "Break"
        : snapshot.phase === "transitionCountdown"
          ? "Break starts in"
          : "";
  return snapshot.status === "paused" ? `Paused · ${name}` : name;
}

export function promptText(snapshot: TimerSnapshot): string {
  switch (snapshot.status) {
    case "countdownDecision":
      return "Paused before the break. Continue or end the session?";
    case "awaitingDecision":
      return "Break finished. Start another cycle?";
    case "saveOrDiscard":
      return snapshot.completed
        ? "Session complete. Save it to your history?"
        : "Session ended before a full cycle. Save it anyway?";
    case "ended":
      return snapshot.completed ? "Session complete." : "Session ended.";
    default:
      return "";
  }
}

export function describePending(pending: PendingSession): string {
  const left = formatClock(pending.remainingMs);
  switch (pending.phase) {
    case "focus":
      return `${pending.name} · Focus, ${left} left`;
    case "break":
      return `${pending.name} · Break, ${left} left`;
    case "countdown":
      return `${pending.name} · About to start a break`;
    case "awaitingDecision":
      return `${pending.name} · Break finished`;
    case "saveOrDiscard":
      return `${pending.name} · Ended, not saved yet`;
  }
}

/** Formats milliseconds as mm:ss, rounding up so a full minute shows 01:00. */
export function formatClock(ms: number): string {
  const total = Math.ceil(ms / 1000);
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}
