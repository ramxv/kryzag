import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { invokeCommand } from "../../shared/utils/invoke";
import type {
  PendingSession,
  StartTimerRequest,
  TimerSnapshot,
} from "./timer.types";

const TIMER_STATE_EVENT = "timer://state";

export function getTimerState(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_get_state");
}

export function startTimer(request: StartTimerRequest): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_start", {
    name: request.name,
    focusSeconds: request.focusSeconds,
    breakSeconds: request.breakSeconds,
  });
}

export function startPresetTimer(presetId: number): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_start_preset", { presetId });
}

export function pauseTimer(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_pause");
}

export function resumeTimer(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_resume");
}

export function resetTimer(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_reset");
}

export function skipBreak(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_skip_break");
}

export function continueSession(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_continue");
}

export function endSession(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("timer_end");
}

/** The interrupted session waiting to be resumed, if any. */
export function getPendingSession(): Promise<PendingSession | null> {
  return invokeCommand<PendingSession | null>("active_session_pending");
}

/** Restores the interrupted session, paused. */
export function resumePendingSession(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("active_session_resume");
}

/** Forgets the interrupted session so a new one can start. */
export function discardPendingSession(): Promise<void> {
  return invokeCommand<void>("active_session_discard");
}

export function onTimerState(
  handler: (snapshot: TimerSnapshot) => void,
): Promise<UnlistenFn> {
  return listen<TimerSnapshot>(TIMER_STATE_EVENT, (event) =>
    handler(event.payload),
  );
}
