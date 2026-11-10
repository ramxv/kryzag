import { invokeCommand } from "../../shared/utils/invoke";
import type { SessionSummary } from "./history.types";

export function listSessions(): Promise<SessionSummary[]> {
  return invokeCommand<SessionSummary[]>("history_sessions");
}
