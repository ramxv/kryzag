import { useCallback, useEffect, useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import { clearHistory, listSessions } from "./history.api";
import type { SessionSummary } from "./history.types";

export interface History {
  /** Saved sessions, newest first; `null` until they load. */
  sessions: SessionSummary[] | null;
  error: string;
  /** Deletes every saved session. */
  clear(): void;
}

/** Loads the saved study sessions when the history is shown. */
export function useHistory(): History {
  const [sessions, setSessions] = useState<SessionSummary[] | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(async (): Promise<void> => {
    setError("");
    try {
      setSessions(await listSessions());
    } catch (failure: unknown) {
      setSessions([]);
      setError(errorMessage(failure, "Could not load your history."));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const clear = useCallback(() => {
    setError("");
    clearHistory()
      .then(refresh)
      .catch((failure: unknown) => {
        setError(errorMessage(failure, "Could not clear your history."));
      });
  }, [refresh]);

  return { sessions, error, clear };
}
