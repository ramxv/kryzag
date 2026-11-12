import type { StartTimerRequest } from "./timer.types";

export type Block = "focus" | "break";
export type Field = "name" | Block;

export type Validation =
  | { ok: true; request: StartTimerRequest }
  | { ok: false; message: string; fields: Field[] };

/** Keeps durations well inside Rust's `u32` seconds. */
const MAX_MINUTES = 999;
const MINUTE = 60;
const LARGE_STEP = 5 * MINUTE;

/** Basic checks for instant feedback; Rust revalidates authoritatively. */
export function validate(nameRaw: string, focusRaw: string, breakRaw: string): Validation {
  const fail = (message: string, fields: Field[]): Validation => ({
    ok: false,
    message,
    fields,
  });
  const name = nameRaw.trim();
  const focusSeconds = parseDuration(focusRaw);
  const breakSeconds = parseDuration(breakRaw);

  if (!name) {
    return fail("Give this session a name.", ["name"]);
  }
  if (focusSeconds === null) {
    return fail("Enter focus as minutes or mm:ss.", ["focus"]);
  }
  if (breakSeconds === null) {
    return fail("Enter break as minutes or mm:ss.", ["break"]);
  }
  if (focusSeconds === 0) {
    return fail("Focus must be longer than zero.", ["focus"]);
  }
  if (breakSeconds === 0) {
    return fail("Break must be longer than zero.", ["break"]);
  }
  if (focusSeconds <= breakSeconds) {
    return fail("Focus must be longer than the break.", ["focus", "break"]);
  }
  return { ok: true, request: { name, focusSeconds, breakSeconds } };
}

/**
 * Keeps only what a duration can contain: up to 3 minute digits, then an
 * optional ":" and up to 2 second digits. Letters and other symbols are dropped.
 */
export function sanitizeDuration(raw: string): string {
  const allowed = raw.replace(/[^0-9:]/g, "");
  const separator = allowed.indexOf(":");
  if (separator === -1) {
    return allowed.slice(0, 3);
  }
  const minutes = allowed.slice(0, separator).slice(0, 3);
  const seconds = allowed.slice(separator + 1).replace(/:/g, "").slice(0, 2);
  return `${minutes}:${seconds}`;
}

/** Accepts `m`, `mm` or `mm:ss` (up to 999 minutes); returns seconds. */
export function parseDuration(raw: string): number | null {
  const match = /^(\d{1,3})(?::(\d{1,2}))?$/.exec(raw.trim());
  if (!match) {
    return null;
  }
  const minutes = Number(match[1]);
  const seconds = match[2] === undefined ? 0 : Number(match[2]);
  if (seconds > 59) {
    return null;
  }
  return minutes * MINUTE + seconds;
}

/** Steps to the next whole minute (or 5 minutes), never below one minute. */
export function stepDuration(current: number | null, direction: 1 | -1, large: boolean): number {
  const size = large ? LARGE_STEP : MINUTE;
  const value = current ?? 0;
  if (direction > 0) {
    return Math.min(MAX_MINUTES * MINUTE, (Math.floor(value / size) + 1) * size);
  }
  if (value <= MINUTE) {
    return value;
  }
  return Math.max(MINUTE, (Math.ceil(value / size) - 1) * size);
}

export function formatDuration(total: number): string {
  const minutes = Math.floor(total / MINUTE);
  const seconds = total % MINUTE;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

/** A spoken-style span: "1 h 40 min", "20 s". */
export function describeSpan(total: number): string {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / MINUTE);
  const seconds = total % MINUTE;
  const parts: string[] = [];
  if (hours) parts.push(`${hours} h`);
  if (minutes) parts.push(`${minutes} min`);
  if (seconds) parts.push(`${seconds} s`);
  return parts.join(" ") || "0 s";
}
