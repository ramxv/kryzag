import { invokeCommand } from "../../shared/utils/invoke";
import type { SessionSummary } from "./history.types";

export function listSessions(): Promise<SessionSummary[]> {
  return invokeCommand<SessionSummary[]>("history_sessions");
}

/** Deletes every saved session; resolves to how many were removed. */
export function clearHistory(): Promise<number> {
  return invokeCommand<number>("history_clear");
}
