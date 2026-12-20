/// <reference types="bun" />
import { describe, expect, test } from "bun:test";
import type { TimerSnapshot } from "./timer.types";
import { availableActions, formatClock, phaseLabel } from "./timer.view";

function snapshot(overrides: Partial<TimerSnapshot>): TimerSnapshot {
  return {
    status: "running",
    phase: "focus",
    remainingMs: 60_000,
    completedCycles: 0,
    completed: false,
    config: null,
    ...overrides,
  };
}

function actions(overrides: Partial<TimerSnapshot>): string[] {
  return availableActions(snapshot(overrides)).map((entry) => entry.action);
}

describe("formatClock", () => {
  test("rounds up so a full minute shows 01:00", () => {
    expect(formatClock(60_000)).toBe("01:00");
    expect(formatClock(59_001)).toBe("01:00");
    expect(formatClock(59_000)).toBe("00:59");
    expect(formatClock(0)).toBe("00:00");
  });

  test("keeps counting minutes past an hour", () => {
    expect(formatClock(90 * 60_000)).toBe("90:00");
  });
});

describe("availableActions", () => {
  test("offers pause, reset and end during focus", () => {
    expect(actions({})).toEqual(["pause", "reset", "stop"]);
  });

  test("offers to skip a break, but not focus", () => {
    expect(actions({ phase: "break" })).toContain("skipBreak");
    expect(actions({ phase: "focus" })).not.toContain("skipBreak");
  });

  test("offers no reset during the countdown into the break", () => {
    expect(actions({ phase: "transitionCountdown" })).toEqual(["pause", "stop"]);
  });

  test("asks to continue or end when the countdown is paused", () => {
    expect(actions({ status: "countdownDecision" })).toEqual(["continue", "end"]);
  });

  test("offers only save and discard once the session ends", () => {
    expect(actions({ status: "saveOrDiscard", phase: null })).toEqual(["save", "discard"]);
  });
});

test("phaseLabel marks a paused interval", () => {
  expect(phaseLabel(snapshot({}))).toBe("Focus");
  expect(phaseLabel(snapshot({ status: "paused", phase: "break" }))).toBe("Paused · Break");
});
