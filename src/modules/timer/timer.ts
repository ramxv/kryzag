import { isAppError } from "../../shared/types/app-error";
import {
  continueSession,
  endSession,
  getTimerState,
  onTimerState,
  pauseTimer,
  resetTimer,
  resumeTimer,
  skipBreak,
  startTimer,
} from "./timer.api";
import type { TimerSnapshot } from "./timer.types";

type Action =
  | "pause"
  | "resume"
  | "reset"
  | "skipBreak"
  | "continue"
  | "end";

const ACTIONS: Record<Action, () => Promise<TimerSnapshot>> = {
  pause: pauseTimer,
  resume: resumeTimer,
  reset: resetTimer,
  skipBreak: skipBreak,
  continue: continueSession,
  end: endSession,
};

/** Local re-render rate for the countdown between Rust events. */
const RENDER_INTERVAL_MS = 200;

const TEMPLATE = `
  <section class="timer">
    <form class="timer-setup" data-ref="setup" novalidate>
      <label class="field">
        <span>Name</span>
        <input name="name" type="text" maxlength="80" value="Study" required />
      </label>
      <fieldset class="field duration">
        <legend>Focus</legend>
        <input name="focusMinutes" type="number" min="0" step="1" value="50" aria-label="Focus minutes" /> min
        <input name="focusSeconds" type="number" min="0" max="59" step="1" value="0" aria-label="Focus seconds" /> s
      </fieldset>
      <fieldset class="field duration">
        <legend>Break</legend>
        <input name="breakMinutes" type="number" min="0" step="1" value="10" aria-label="Break minutes" /> min
        <input name="breakSeconds" type="number" min="0" max="59" step="1" value="0" aria-label="Break seconds" /> s
      </fieldset>
      <button type="submit">Start</button>
    </form>

    <div class="timer-run" data-ref="run" hidden>
      <p class="timer-name" data-ref="name"></p>
      <p class="timer-phase" data-ref="phase"></p>
      <p class="timer-clock" data-ref="clock" aria-live="off">00:00</p>
      <p class="timer-prompt" data-ref="prompt"></p>
      <div class="timer-controls">
        <button type="button" data-action="pause">Pause</button>
        <button type="button" data-action="resume">Resume</button>
        <button type="button" data-action="reset">Reset</button>
        <button type="button" data-action="skipBreak">Skip break</button>
        <button type="button" data-action="continue">Continue</button>
        <button type="button" data-action="end">End session</button>
      </div>
      <p class="timer-cycles" data-ref="cycles"></p>
    </div>

    <p class="timer-error" data-ref="error" role="alert"></p>
  </section>
`;

interface Refs {
  setup: HTMLFormElement;
  run: HTMLElement;
  name: HTMLElement;
  phase: HTMLElement;
  clock: HTMLElement;
  prompt: HTMLElement;
  cycles: HTMLElement;
  error: HTMLElement;
  buttons: Record<Action, HTMLButtonElement>;
}

export async function mountTimer(root: HTMLElement): Promise<void> {
  root.innerHTML = TEMPLATE;
  const refs = collectRefs(root);

  let latest: TimerSnapshot | null = null;
  let receivedAt = 0;

  const apply = (snapshot: TimerSnapshot): void => {
    latest = snapshot;
    receivedAt = performance.now();
    render(refs, snapshot);
    renderClock(refs, snapshot, 0);
  };

  const run = async (request: () => Promise<TimerSnapshot>): Promise<void> => {
    refs.error.textContent = "";
    try {
      apply(await request());
    } catch (error: unknown) {
      refs.error.textContent = isAppError(error)
        ? error.message
        : "Something went wrong.";
    }
  };

  refs.setup.addEventListener("submit", (event) => {
    event.preventDefault();
    const request = readSetup(refs.setup);
    if (typeof request === "string") {
      refs.error.textContent = request;
      return;
    }
    void run(() => startTimer(request));
  });

  for (const action of Object.keys(ACTIONS) as Action[]) {
    refs.buttons[action].addEventListener("click", () => {
      void run(ACTIONS[action]);
    });
  }

  window.setInterval(() => {
    if (latest) {
      renderClock(refs, latest, performance.now() - receivedAt);
    }
  }, RENDER_INTERVAL_MS);

  await onTimerState(apply);
  await run(getTimerState);
}

function collectRefs(root: HTMLElement): Refs {
  const ref = <T extends HTMLElement>(name: string): T => {
    const element = root.querySelector<T>(`[data-ref="${name}"]`);
    if (!element) {
      throw new Error(`Timer element [data-ref="${name}"] not found`);
    }
    return element;
  };
  const button = (action: Action): HTMLButtonElement => {
    const element = root.querySelector<HTMLButtonElement>(
      `[data-action="${action}"]`,
    );
    if (!element) {
      throw new Error(`Timer button [data-action="${action}"] not found`);
    }
    return element;
  };

  return {
    setup: ref<HTMLFormElement>("setup"),
    run: ref("run"),
    name: ref("name"),
    phase: ref("phase"),
    clock: ref("clock"),
    prompt: ref("prompt"),
    cycles: ref("cycles"),
    error: ref("error"),
    buttons: {
      pause: button("pause"),
      resume: button("resume"),
      reset: button("reset"),
      skipBreak: button("skipBreak"),
      continue: button("continue"),
      end: button("end"),
    },
  };
}

/** Returns a start request, or a message explaining why the input is invalid. */
function readSetup(form: HTMLFormElement): StartRequestOrError {
  const data = new FormData(form);
  const name = String(data.get("name") ?? "").trim();
  const focusSeconds = toSeconds(data.get("focusMinutes"), data.get("focusSeconds"));
  const breakSeconds = toSeconds(data.get("breakMinutes"), data.get("breakSeconds"));

  if (!name) {
    return "The time block needs a name.";
  }
  if (focusSeconds === null || breakSeconds === null) {
    return "Durations must be whole minutes and seconds (0–59).";
  }
  if (focusSeconds === 0) {
    return "The focus block must be longer than zero.";
  }
  if (breakSeconds === 0) {
    return "The break block must be longer than zero.";
  }
  if (focusSeconds <= breakSeconds) {
    return "The focus block must be longer than the break block.";
  }
  return { name, focusSeconds, breakSeconds };
}

type StartRequestOrError =
  | { name: string; focusSeconds: number; breakSeconds: number }
  | string;

function toSeconds(
  minutesRaw: FormDataEntryValue | null,
  secondsRaw: FormDataEntryValue | null,
): number | null {
  const minutes = Number(minutesRaw || 0);
  const seconds = Number(secondsRaw || 0);
  if (
    !Number.isInteger(minutes) ||
    !Number.isInteger(seconds) ||
    minutes < 0 ||
    seconds < 0 ||
    seconds > 59
  ) {
    return null;
  }
  return minutes * 60 + seconds;
}

function render(refs: Refs, snapshot: TimerSnapshot): void {
  const { status, phase } = snapshot;
  const timed = status === "running" || status === "paused";
  const inInterval = phase === "focus" || phase === "break";

  refs.setup.hidden = status !== "idle";
  refs.run.hidden = status === "idle";

  refs.name.textContent = snapshot.config?.name ?? "";
  refs.phase.textContent = phaseLabel(snapshot);
  refs.prompt.textContent = promptText(snapshot);
  refs.cycles.textContent =
    snapshot.completedCycles > 0
      ? `Cycles completed: ${snapshot.completedCycles}`
      : "";

  const visible: Record<Action, boolean> = {
    pause: status === "running",
    resume: status === "paused",
    reset: timed && inInterval,
    skipBreak: timed && phase === "break",
    continue: status === "countdownDecision" || status === "awaitingDecision",
    end: status === "countdownDecision" || status === "awaitingDecision",
  };
  for (const action of Object.keys(visible) as Action[]) {
    refs.buttons[action].hidden = !visible[action];
  }
  refs.buttons.continue.textContent =
    status === "awaitingDecision" ? "Start another cycle" : "Continue";
}

function renderClock(
  refs: Refs,
  snapshot: TimerSnapshot,
  elapsedSinceSnapshotMs: number,
): void {
  if (snapshot.remainingMs === null) {
    refs.clock.hidden = true;
    return;
  }
  refs.clock.hidden = false;
  const remaining =
    snapshot.status === "running"
      ? Math.max(0, snapshot.remainingMs - elapsedSinceSnapshotMs)
      : snapshot.remainingMs;
  refs.clock.textContent = formatClock(remaining);
}

function phaseLabel(snapshot: TimerSnapshot): string {
  const name =
    snapshot.phase === "focus"
      ? "Focus"
      : snapshot.phase === "break"
        ? "Break"
        : snapshot.phase === "transitionCountdown"
          ? "Break starts in"
          : "";
  return snapshot.status === "paused" ? `Paused · ${name}` : name;
}

function promptText(snapshot: TimerSnapshot): string {
  switch (snapshot.status) {
    case "countdownDecision":
      return "Paused before the break. Continue or end the session?";
    case "awaitingDecision":
      return "Break finished. Start another cycle?";
    case "saveOrDiscard":
    case "ended":
      return snapshot.completed ? "Session complete." : "Session ended.";
    default:
      return "";
  }
}

/** Formats milliseconds as mm:ss, rounding up so a full minute shows 01:00. */
function formatClock(ms: number): string {
  const total = Math.ceil(ms / 1000);
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}
