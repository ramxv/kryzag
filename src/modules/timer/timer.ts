import { isAppError } from "../../shared/types/app-error";
import { renderPresetPicker } from "../presets/preset-picker";
import {
  deletePreset,
  listPresets,
  savePreset,
  updatePreset,
} from "../presets/presets.api";
import type { Preset } from "../presets/presets.types";
import { discardSession, saveSession } from "../sessions/session.api";
import { HISTORY_TEMPLATE, mountHistory } from "../history/history";
import { MUSIC_PANEL_TEMPLATE, mountMusic } from "../music/music";
import { icon } from "../../shared/ui/icons";
import { bindTabs } from "../../shared/ui/tabs";
import {
  SETTINGS_TEMPLATE,
  applyFont,
  applyTheme,
  bindFontPicker,
  bindSettings,
  bindThemePicker,
  bindZenMode,
  loadPreferences,
} from "../preferences/preferences";
import {
  continueSession,
  endSession,
  discardPendingSession,
  getPendingSession,
  getTimerState,
  onTimerState,
  pauseTimer,
  resumePendingSession,
  resetTimer,
  resumeTimer,
  skipBreak,
  startPresetTimer,
  startTimer,
} from "./timer.api";
import {
  SETUP_TEMPLATE,
  bindSetup,
  type SetupController,
} from "./timer-setup";
import type {
  PendingSession,
  StartTimerRequest,
  TimerSnapshot,
} from "./timer.types";

type Action =
  | "pause"
  | "resume"
  | "reset"
  | "skipBreak"
  | "stop"
  | "continue"
  | "end"
  | "save"
  | "discard";

const ACTIONS: Record<Action, () => Promise<TimerSnapshot>> = {
  pause: pauseTimer,
  resume: resumeTimer,
  reset: resetTimer,
  skipBreak: skipBreak,
  stop: endSession,
  continue: continueSession,
  end: endSession,
  save: saveSession,
  discard: discardSession,
};

/** Local re-render rate for the countdown between Rust events. */
const RENDER_INTERVAL_MS = 200;

const TEMPLATE = `
  <div class="shell" data-ref="shell">
    <button type="button" class="icon-button sidebar-toggle" data-ref="sidebarToggle"
      aria-controls="sidebar" aria-expanded="true" hidden>${icon("sidebarSimple")}</button>
    <aside class="sidebar" data-ref="sidebar" id="sidebar" aria-label="Presets and history" hidden>
      <header class="sidebar-header">
        <div class="tabs" role="tablist" aria-label="Sidebar" data-ref="tabs">
          <button type="button" role="tab" id="tab-presets" data-tab="presets"
            aria-controls="panel-presets" aria-selected="true">Presets</button>
          <button type="button" role="tab" id="tab-history" data-tab="history"
            aria-controls="panel-history" aria-selected="false">History</button>
        </div>
        ${SETTINGS_TEMPLATE}
      </header>
      <div class="sidebar-panel" role="tabpanel" id="panel-presets"
        aria-labelledby="tab-presets" data-ref="presets">
        <p class="sidebar-hint">Pick a preset to fill in the form.</p>
        <ul class="preset-list"></ul>
        <p class="sidebar-empty preset-empty" hidden>No presets yet. Tick “Save as a preset” when you start a session.</p>
      </div>
      <div class="sidebar-panel" role="tabpanel" id="panel-history"
        aria-labelledby="tab-history" hidden>
        ${HISTORY_TEMPLATE}
      </div>
    </aside>
    <section class="timer">
      <div class="resume" data-ref="resume" hidden>
        <p class="resume-title">Continue your last session?</p>
        <p class="resume-detail" data-ref="resumeDetail"></p>
        <div class="timer-controls">
          <button type="button" class="button-primary" data-ref="resumeContinue">Continue</button>
          <button type="button" data-ref="resumeNew">Start new</button>
        </div>
      </div>
      ${SETUP_TEMPLATE}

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
          <button type="button" data-action="stop">End session</button>
          <button type="button" data-action="continue">Continue</button>
          <button type="button" data-action="end">End session</button>
          <button type="button" data-action="save" class="button-primary">Save session</button>
          <button type="button" data-action="discard">Discard</button>
          <button type="button" class="zen-toggle" data-ref="zenToggle" aria-pressed="false">Zen</button>
        </div>
        <p class="timer-cycles" data-ref="cycles"></p>
      </div>

      <p class="timer-error" data-ref="error" role="alert"></p>
      <p class="timer-notice" data-ref="notice" aria-live="polite"></p>
    </section>
    <button type="button" class="icon-button sidebar-toggle sidebar-toggle-right" data-ref="musicToggle"
      aria-controls="music-sidebar" aria-expanded="true">${icon("musicNotes")}</button>
    <aside class="sidebar sidebar-right" id="music-sidebar" aria-label="Music">
      ${MUSIC_PANEL_TEMPLATE}
    </aside>
  </div>
`;

interface Refs {
  setup: HTMLFormElement;
  resume: HTMLElement;
  resumeDetail: HTMLElement;
  resumeContinue: HTMLButtonElement;
  resumeNew: HTMLButtonElement;
  history: HTMLElement;
  shell: HTMLElement;
  sidebar: HTMLElement;
  sidebarToggle: HTMLButtonElement;
  musicToggle: HTMLButtonElement;
  tabs: HTMLElement;
  settings: HTMLElement;
  themePicker: HTMLElement;
  fontPicker: HTMLElement;
  zenToggle: HTMLButtonElement;
  presets: HTMLElement;
  run: HTMLElement;
  name: HTMLElement;
  phase: HTMLElement;
  clock: HTMLElement;
  prompt: HTMLElement;
  cycles: HTMLElement;
  error: HTMLElement;
  notice: HTMLElement;
  buttons: Record<Action, HTMLButtonElement>;
}

export async function mountTimer(root: HTMLElement): Promise<void> {
  root.innerHTML = TEMPLATE;
  const refs = collectRefs(root);

  const preferences = await loadPreferences();
  applyTheme(preferences.theme);
  applyFont(preferences.font);
  const showError = (message: string): void => {
    refs.error.textContent = message;
  };
  bindSettings(refs.settings);
  bindSidebarToggle(refs.shell, refs.sidebarToggle, LEFT_SIDEBAR);
  bindSidebarToggle(refs.shell, refs.musicToggle, MUSIC_SIDEBAR);
  bindThemePicker(refs.themePicker, preferences.theme, showError);
  bindFontPicker(refs.fontPicker, preferences.font, showError);
  bindZenMode(refs.run, refs.zenToggle, preferences.zenMode, showError);
  await mountMusic(root, showError);

  let latest: TimerSnapshot | null = null;
  let receivedAt = 0;

  const apply = (snapshot: TimerSnapshot): void => {
    latest = snapshot;
    receivedAt = performance.now();
    render(refs, snapshot);
    renderClock(refs, snapshot, 0);
  };

  const run = async (request: () => Promise<TimerSnapshot>): Promise<boolean> => {
    refs.error.textContent = "";
    refs.notice.textContent = "";
    try {
      apply(await request());
      return true;
    } catch (error: unknown) {
      refs.error.textContent = isAppError(error)
        ? error.message
        : "Something went wrong.";
      return false;
    }
  };

  let presets: Preset[] = [];
  let selected: Preset | null = null;
  let editingId: number | null = null;
  let current: StartTimerRequest | null = null;
  let setup: SetupController | null = null;

  /** The existing preset (suggested or saved) the form currently matches. */
  const matching = (): Preset | null =>
    current === null
      ? null
      : (presets.find((preset) => matches(preset, current as StartTimerRequest)) ??
        null);

  // An existing preset cannot be saved again, so hide the option for it.
  const refreshSaveOption = (): void => {
    setup?.setSaveAllowed(current !== null && matching() === null);
  };

  const errorMessage = (error: unknown, fallback: string): string =>
    isAppError(error) ? error.message : fallback;

  const showPresets = (): void => {
    renderPresetPicker(
      refs.presets,
      presets,
      { selectedId: selected?.id ?? null, editingId },
      {
        onPick: (preset) => {
          selected = preset;
          setup?.fill(preset);
          showPresets();
        },
        onEdit: (preset) => {
          editingId = preset.id;
          showPresets();
        },
        onCancelEdit: () => {
          editingId = null;
          showPresets();
        },
        onSave: async (preset, values) => {
          try {
            const updated = await updatePreset(preset.id, values);
            editingId = null;
            // Keep the form in step when it was showing this preset.
            if (selected?.id === preset.id) {
              selected = updated;
              setup?.fill(updated);
            }
            await loadPresets();
            return null;
          } catch (error: unknown) {
            return errorMessage(error, "Could not save the preset.");
          }
        },
        onDelete: async (preset) => {
          try {
            await deletePreset(preset.id);
            if (selected?.id === preset.id) {
              selected = null;
            }
            if (editingId === preset.id) {
              editingId = null;
            }
            await loadPresets();
            return null;
          } catch (error: unknown) {
            return errorMessage(error, "Could not delete the preset.");
          }
        },
      },
    );
  };

  const loadPresets = async (): Promise<void> => {
    try {
      presets = await listPresets();
      showPresets();
      refreshSaveOption();
    } catch (error: unknown) {
      refs.error.textContent = isAppError(error)
        ? error.message
        : "Could not load presets.";
    }
  };

  setup = bindSetup(
    refs.setup,
    (request, { save }) => {
      void run(async () => {
        const existing = matching();
        if (existing) {
          return startPresetTimer(existing.id);
        }
        if (save) {
          const saved = await savePreset(request);
          selected = saved;
          void loadPresets();
          return startPresetTimer(saved.id);
        }
        // "Do not save": start from the form values without storing them.
        return startTimer(request);
      });
    },
    (request) => {
      current = request;
      if (selected && (request === null || !matches(selected, request))) {
        selected = null;
        showPresets();
      }
      refreshSaveOption();
    },
  );
  refreshSaveOption();

  for (const action of Object.keys(ACTIONS) as Action[]) {
    refs.buttons[action].addEventListener("click", () => {
      void run(ACTIONS[action]).then((ok) => {
        if (ok && action === "save") {
          refs.notice.textContent = "Session saved.";
          if (sidebarTabs.current() === "history") {
            void history.refresh();
          }
        } else if (ok && action === "discard") {
          refs.notice.textContent = "Session discarded.";
        }
      });
    });
  }

  window.setInterval(() => {
    if (latest) {
      renderClock(refs, latest, performance.now() - receivedAt);
    }
  }, RENDER_INTERVAL_MS);

  await onTimerState(apply);
  await run(getTimerState);

  const history = mountHistory(refs.history);
  const sidebarTabs = bindTabs(refs.tabs, (tab) => {
    if (tab === "history") {
      void history.refresh();
    }
  });

  const hideResume = (): void => {
    refs.resume.hidden = true;
    if (latest) {
      render(refs, latest);
    }
  };
  refs.resumeContinue.addEventListener("click", () => {
    void run(resumePendingSession).then((ok) => {
      if (ok) {
        hideResume();
      }
    });
  });
  refs.resumeNew.addEventListener("click", () => {
    refs.error.textContent = "";
    discardPendingSession()
      .then(hideResume)
      .catch((error: unknown) => {
        refs.error.textContent = isAppError(error)
          ? error.message
          : "Could not start a new session.";
      });
  });
  // `latest` is assigned from callbacks, so read it through a function to keep
  // TypeScript from narrowing it to its initial `null`.
  const latestSnapshot = (): TimerSnapshot | null => latest;
  const atLaunch = latestSnapshot();
  if (atLaunch?.status === "idle") {
    try {
      const pending = await getPendingSession();
      if (pending) {
        refs.resumeDetail.textContent = describePending(pending);
        refs.resume.hidden = false;
        render(refs, latestSnapshot() ?? atLaunch);
      }
    } catch (error: unknown) {
      refs.error.textContent = isAppError(error)
        ? error.message
        : "Could not check for an unfinished session.";
    }
  }
  await loadPresets();
}

const SIDEBAR_KEY = "kryos.sidebarCollapsed";

/**
 * Collapses or expands the whole sidebar. The choice is a per-device view
 * convenience, so it lives in localStorage (best effort) rather than Rust.
 */
interface SidebarConfig {
  /** localStorage key that remembers the collapsed state. */
  key: string;
  /** `data-*` attribute on the shell that the CSS reads. */
  attribute: "sidebar" | "music";
  name: string;
}

const LEFT_SIDEBAR: SidebarConfig = { key: SIDEBAR_KEY, attribute: "sidebar", name: "sidebar" };
const MUSIC_SIDEBAR: SidebarConfig = {
  key: "kryos.musicSidebarCollapsed",
  attribute: "music",
  name: "music",
};

function bindSidebarToggle(
  shell: HTMLElement,
  toggle: HTMLButtonElement,
  { key, attribute, name }: SidebarConfig,
): void {
  const set = (collapsed: boolean): void => {
    shell.dataset[attribute] = collapsed ? "collapsed" : "open";
    toggle.setAttribute("aria-expanded", String(!collapsed));
    const label = collapsed ? `Show ${name}` : `Hide ${name}`;
    toggle.setAttribute("aria-label", label);
    toggle.title = label;
  };
  let collapsed = false;
  try {
    collapsed = window.localStorage.getItem(key) === "true";
  } catch {
    // Storage unavailable: start expanded.
  }
  set(collapsed);
  toggle.addEventListener("click", () => {
    collapsed = !collapsed;
    set(collapsed);
    try {
      window.localStorage.setItem(key, String(collapsed));
    } catch {
      // Not remembered; the toggle still works for this run.
    }
  });
}

/** True when the form still holds exactly the picked preset's values. */
function matches(preset: Preset, request: StartTimerRequest): boolean {
  return (
    preset.name === request.name &&
    preset.focusSeconds === request.focusSeconds &&
    preset.breakSeconds === request.breakSeconds
  );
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
    resume: ref("resume"),
    resumeDetail: ref("resumeDetail"),
    resumeContinue: ref<HTMLButtonElement>("resumeContinue"),
    resumeNew: ref<HTMLButtonElement>("resumeNew"),
    history: ref("history"),
    shell: ref("shell"),
    sidebar: ref("sidebar"),
    sidebarToggle: ref<HTMLButtonElement>("sidebarToggle"),
    musicToggle: ref<HTMLButtonElement>("musicToggle"),
    tabs: ref("tabs"),
    settings: ref("settings"),
    themePicker: ref("themePicker"),
    fontPicker: ref("fontPicker"),
    zenToggle: ref<HTMLButtonElement>("zenToggle"),
    presets: ref("presets"),
    run: ref("run"),
    name: ref("name"),
    phase: ref("phase"),
    clock: ref("clock"),
    prompt: ref("prompt"),
    cycles: ref("cycles"),
    error: ref("error"),
    notice: ref("notice"),
    buttons: {
      pause: button("pause"),
      resume: button("resume"),
      reset: button("reset"),
      skipBreak: button("skipBreak"),
      stop: button("stop"),
      continue: button("continue"),
      end: button("end"),
      save: button("save"),
      discard: button("discard"),
    },
  };
}

function render(refs: Refs, snapshot: TimerSnapshot): void {
  const { status, phase } = snapshot;
  const timed = status === "running" || status === "paused";
  const inInterval = phase === "focus" || phase === "break";

  // The launch prompt to resume an interrupted session replaces the setup
  // form. The sidebar (presets, history, settings) only shows beside the form.
  const choosing = status === "idle" && refs.resume.hidden;
  refs.setup.hidden = !choosing;
  refs.sidebar.hidden = !choosing;
  refs.sidebarToggle.hidden = !choosing;
  refs.run.hidden = status === "idle";
  // Zen mode only reduces the view while a focus, break or countdown is
  // running or paused; decision prompts always stay visible.
  refs.run.toggleAttribute("data-timed", status === "running" || status === "paused");
  refs.zenToggle.hidden = !(status === "running" || status === "paused");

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
    stop: timed,
    continue: status === "countdownDecision" || status === "awaitingDecision",
    end: status === "countdownDecision" || status === "awaitingDecision",
    save: status === "saveOrDiscard",
    discard: status === "saveOrDiscard",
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

function describePending(pending: PendingSession): string {
  const left = formatClock(pending.remainingMs);
  switch (pending.phase) {
    case "focus":
      return `${pending.name} · Focus, ${left} left`;
    case "break":
      return `${pending.name} · Break, ${left} left`;
    case "countdown":
      return `${pending.name} · About to start a break`;
    case "awaitingDecision":
      return `${pending.name} · Break finished`;
    case "saveOrDiscard":
      return `${pending.name} · Ended, not saved yet`;
  }
}

function promptText(snapshot: TimerSnapshot): string {
  switch (snapshot.status) {
    case "countdownDecision":
      return "Paused before the break. Continue or end the session?";
    case "awaitingDecision":
      return "Break finished. Start another cycle?";
    case "saveOrDiscard":
      return snapshot.completed
        ? "Session complete. Save it to your history?"
        : "Session ended before a full cycle. Save it anyway?";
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
