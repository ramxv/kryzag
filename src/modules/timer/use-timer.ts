import { useCallback, useEffect, useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import {
  discardPendingSession,
  getPendingSession,
  getTimerState,
  onTimerState,
  resumePendingSession,
} from "./timer.api";
import type { PendingSession, TimerSnapshot } from "./timer.types";

/** A snapshot from Rust and when it arrived, on the `performance.now()` clock. */
export interface TimerReading {
  snapshot: TimerSnapshot;
  receivedAt: number;
}

export interface Timer {
  /** The latest state from Rust; `null` until the first one arrives. */
  reading: TimerReading | null;
  /** An interrupted session found at launch, until it is resumed or dropped. */
  pending: PendingSession | null;
  /** Runs a timer command and shows its snapshot; resolves to whether it worked. */
  run(request: () => Promise<TimerSnapshot>): Promise<boolean>;
  resumePending(): void;
  discardPending(): void;
}

/**
 * Mirrors the timer that Rust owns: it follows `timer://state` events and
 * never keeps time itself. `onError` must be stable between renders.
 */
export function useTimer(onError: (message: string) => void): Timer {
  const [reading, setReading] = useState<TimerReading | null>(null);
  const [pending, setPending] = useState<PendingSession | null>(null);

  const apply = useCallback((snapshot: TimerSnapshot) => {
    setReading({ snapshot, receivedAt: performance.now() });
  }, []);

  const run = useCallback(
    async (request: () => Promise<TimerSnapshot>): Promise<boolean> => {
      try {
        apply(await request());
        return true;
      } catch (error: unknown) {
        onError(errorMessage(error, "Something went wrong."));
        return false;
      }
    },
    [apply, onError],
  );

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const start = async (): Promise<void> => {
      const stop = await onTimerState((snapshot) => {
        if (active) {
          apply(snapshot);
        }
      });
      if (!active) {
        stop();
        return;
      }
      unlisten = stop;

      const snapshot = await getTimerState();
      if (!active) {
        return;
      }
      apply(snapshot);
      if (snapshot.status !== "idle") {
        return;
      }
      try {
        const found = await getPendingSession();
        if (active) {
          setPending(found);
        }
      } catch (error: unknown) {
        onError(errorMessage(error, "Could not check for an unfinished session."));
      }
    };

    start().catch((error: unknown) => {
      if (active) {
        onError(errorMessage(error, "Something went wrong."));
      }
    });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [apply, onError]);

  const resumePending = useCallback(() => {
    void run(resumePendingSession).then((ok) => {
      if (ok) {
        setPending(null);
      }
    });
  }, [run]);

  const discardPending = useCallback(() => {
    discardPendingSession()
      .then(() => setPending(null))
      .catch((error: unknown) => {
        onError(errorMessage(error, "Could not start a new session."));
      });
  }, [onError]);

  return { reading, pending, run, resumePending, discardPending };
}
