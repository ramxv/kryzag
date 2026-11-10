import { invokeCommand } from "../../shared/utils/invoke";
import type { TimerSnapshot } from "../timer/timer.types";

/** Saves the ended session to history; the timer returns to idle. */
export function saveSession(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("session_save");
}

/** Drops the ended session without saving; the timer returns to idle. */
export function discardSession(): Promise<TimerSnapshot> {
  return invokeCommand<TimerSnapshot>("session_discard");
}
