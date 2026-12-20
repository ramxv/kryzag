/// <reference types="bun" />
import { expect, test } from "bun:test";
import type { SessionSummary } from "./history.types";
import { describeSession, formatDate } from "./history.view";

const session: SessionSummary = {
  id: 1,
  name: "Reading",
  startedAt: "2026-11-10T17:03:42Z",
  endedAt: null,
  focusSeconds: 3000,
  breakSeconds: 600,
  completedCycles: 2,
  focusTimeSeconds: 6000,
  completed: true,
};

test("describeSession sums up the session in one line", () => {
  expect(describeSession(session)).toBe("50 min / 10 min · 2 cycles · 1 h 40 min focused");
});

test("describeSession handles one cycle and durations under a minute", () => {
  const short = { ...session, focusSeconds: 20, breakSeconds: 10, completedCycles: 1, focusTimeSeconds: 0 };
  expect(describeSession(short)).toBe("20 s / 10 s · 1 cycle · 0 s focused");
});

test("formatDate returns an unreadable date unchanged", () => {
  expect(formatDate("not a date")).toBe("not a date");
});
