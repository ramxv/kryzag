/** The example session the page follows. Visitors change it on the clock. */
export interface Session {
  /** Minutes of focus. */
  focus: number;
  /** Minutes of break. */
  rest: number;
}

export const defaultSession: Session = { focus: 50, rest: 10 };

/** The clock's dial shows one hour, so a cycle has to fit in it. */
export const dialMinutes = 60;

const countdownSeconds = 10;
const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

/** Applies Kryzag's rule (focus is longer than the break) and fits the dial. */
export function fitSession(wanted: Session, changed: keyof Session): Session {
  if (changed === "focus") {
    const focus = clamp(Math.round(wanted.focus), 2, dialMinutes - 1);
    return { focus, rest: clamp(wanted.rest, 1, Math.min(focus - 1, dialMinutes - focus)) };
  }
  const { focus } = wanted;
  return { focus, rest: clamp(Math.round(wanted.rest), 1, Math.min(focus - 1, dialMinutes - focus)) };
}

export function formatClock(seconds: number): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${pad(Math.floor(seconds / 60))}:${pad(Math.floor(seconds % 60))}`;
}

const minutes = (count: number) => `${count} ${count === 1 ? "minute" : "minutes"}`;

/** Every piece of page text that depends on the session. */
export function describeSession({ focus, rest }: Session) {
  const focusEnd = focus * 60;
  const breakStart = focusEnd + countdownSeconds;
  return {
    focusClock: formatClock(focusEnd),
    ratio: `${focus} / ${rest}`,
    ratioMinutes: `${focus} / ${rest} min`,
    cycle: `${focus + rest}-minute cycle`,
    focusKey: `${focus} min focus`,
    breakKey: `${rest} min break`,
    focusLabel: `Focus · ${focus} min`,
    breakLabel: `Break · ${rest} min`,
    focusMinutes: minutes(focus),
    breakMinutes: minutes(rest),
    focusTotal: `${focus} min`,
    musicAt: formatClock(focusEnd * 0.3),
    zenAt: formatClock(focusEnd * 0.7),
    focusEnd: formatClock(focusEnd),
    breakStart: formatClock(breakStart),
    cycleEnd: formatClock(breakStart + rest * 60),
  };
}

export type SessionText = keyof ReturnType<typeof describeSession>;
