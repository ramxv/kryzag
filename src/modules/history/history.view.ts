import type { SessionSummary } from "./history.types";

/** Local date and time, e.g. "Mon, Nov 10, 12:03 PM". */
export function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  return date.toLocaleString(undefined, {
    weekday: "short",
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
  });
}

/** One line of details: "50 min / 10 min · 2 cycles · 1 h 40 min focused". */
export function describeSession(session: SessionSummary): string {
  const cycles = `${session.completedCycles} ${session.completedCycles === 1 ? "cycle" : "cycles"}`;
  return [
    `${span(session.focusSeconds)} / ${span(session.breakSeconds)}`,
    cycles,
    `${span(session.focusTimeSeconds)} focused`,
  ].join(" · ");
}

/** Compact duration: "25 min", "1 h 40 min", "20 s". */
function span(total: number): string {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  const parts: string[] = [];
  if (hours) parts.push(`${hours} h`);
  if (minutes) parts.push(`${minutes} min`);
  if (seconds && !hours) parts.push(`${seconds} s`);
  return parts.join(" ") || "0 s";
}
