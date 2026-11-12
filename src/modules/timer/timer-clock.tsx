import { useEffect, useState } from "react";
import { formatClock } from "./timer.view";
import type { TimerReading } from "./use-timer";

/** Local re-render rate for the countdown between Rust events. */
const RENDER_INTERVAL_MS = 200;

/**
 * The countdown. Rust owns the time: this only draws the last snapshot's
 * remaining time minus what has passed since it arrived.
 */
export function TimerClock({ reading }: { reading: TimerReading }) {
  const { snapshot, receivedAt } = reading;
  const running = snapshot.status === "running";
  const [now, setNow] = useState(receivedAt);

  useEffect(() => {
    setNow(performance.now());
    if (!running) {
      return;
    }
    const interval = window.setInterval(() => setNow(performance.now()), RENDER_INTERVAL_MS);
    return () => window.clearInterval(interval);
  }, [running, receivedAt]);

  if (snapshot.remainingMs === null) {
    return null;
  }
  const elapsed = running ? Math.max(0, now - receivedAt) : 0;
  return (
    <p
      aria-live="off"
      className="mt-3 mb-9 text-[6rem] leading-none font-light tabular-nums igui:font-extrabold igui:tracking-[-0.03em]"
    >
      {formatClock(Math.max(0, snapshot.remainingMs - elapsed))}
    </p>
  );
}
