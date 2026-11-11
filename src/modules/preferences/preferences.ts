import { isAppError } from "../../shared/types/app-error";
import { icon, type IconName } from "../../shared/ui/icons";
import { getPreferences, setTheme, setZenMode } from "./preferences.api";
import type { Preferences, ThemeChoice } from "./preferences.types";
import { setWindowFullscreen } from "./window.api";

const DEFAULTS: Preferences = { theme: "system", zenMode: false };
const DARK_QUERY = "(prefers-color-scheme: dark)";
/** How long revealed controls stay visible in Zen mode after activity. */
const REVEAL_MS = 3000;

const THEMES: { value: ThemeChoice; label: string; hint: string; icon: IconName }[] = [
  { value: "system", label: "System", hint: "Match your OS", icon: "desktop" },
  { value: "helios", label: "Helios", hint: "Warm light", icon: "sun" },
  { value: "selene", label: "Selene", hint: "Cool dark", icon: "moon" },
  { value: "eos", label: "Eos", hint: "Soft dawn", icon: "sunHorizon" },
];

/** Theme choices as a radio group: native arrow-key navigation, one tab stop. */
const THEME_PICKER_TEMPLATE = `
  <fieldset class="theme-picker" data-ref="themePicker">
    <legend class="settings-label">Theme</legend>
    ${THEMES.map(
      (theme) => `
      <label class="theme-option">
        <input type="radio" name="theme" value="${theme.value}" class="visually-hidden" />
        ${icon(theme.icon, "theme-option-icon")}
        <span class="theme-option-text">
          <span class="theme-option-label">${theme.label}</span>
          <span class="theme-option-hint">${theme.hint}</span>
        </span>
        ${icon("check", "theme-option-check")}
      </label>`,
    ).join("")}
  </fieldset>
`;

/** A gear button that opens a small settings popover holding the theme picker. */
export const SETTINGS_TEMPLATE = `
  <div class="settings" data-ref="settings">
    <button type="button" class="icon-button settings-toggle" aria-label="Settings" title="Settings"
      aria-expanded="false" aria-controls="settings-panel">${icon("gearSix")}</button>
    <div class="settings-panel" id="settings-panel" role="group" aria-label="Settings" hidden>
      ${THEME_PICKER_TEMPLATE}
    </div>
  </div>
`;

/** Opens and closes the settings popover; Escape or a click outside closes it. */
export function bindSettings(container: HTMLElement): void {
  const toggle = container.querySelector<HTMLButtonElement>(".settings-toggle");
  const panel = container.querySelector<HTMLElement>(".settings-panel");
  if (!toggle || !panel) {
    throw new Error("Settings toggle or panel not found");
  }

  const setOpen = (open: boolean): void => {
    panel.hidden = !open;
    toggle.setAttribute("aria-expanded", String(open));
  };

  toggle.addEventListener("click", () => {
    const opening = Boolean(panel.hidden);
    setOpen(opening);
    if (opening) {
      panel
        .querySelector<HTMLInputElement>("input:checked, input")
        ?.focus();
    }
  });
  container.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !panel.hidden) {
      event.stopPropagation();
      setOpen(false);
      toggle.focus();
    }
  });
  document.addEventListener("pointerdown", (event) => {
    if (!panel.hidden && !container.contains(event.target as Node)) {
      setOpen(false);
    }
  });
}

/** Loads preferences, falling back to the defaults if they can't be read. */
export async function loadPreferences(): Promise<Preferences> {
  try {
    return await getPreferences();
  } catch {
    return DEFAULTS;
  }
}

/**
 * Applies a theme choice to <html data-theme>. "system" resolves to Helios
 * (light) or Selene (dark) and follows OS changes while it stays selected.
 */
export function applyTheme(choice: ThemeChoice): void {
  const root = document.documentElement;
  root.dataset.themeChoice = choice;
  const dark = window.matchMedia(DARK_QUERY).matches;
  root.dataset.theme = choice === "system" ? (dark ? "selene" : "helios") : choice;
}

window.matchMedia(DARK_QUERY).addEventListener("change", () => {
  const choice = document.documentElement.dataset.themeChoice as ThemeChoice | undefined;
  if (choice === "system") {
    applyTheme("system");
  }
});

/** Wires the theme radio group: changes apply immediately and are saved. */
export function bindThemePicker(
  picker: HTMLElement,
  initial: ThemeChoice,
  onError: (message: string) => void,
): void {
  const radios = Array.from(
    picker.querySelectorAll<HTMLInputElement>('input[name="theme"]'),
  );
  if (radios.length === 0) {
    throw new Error("Theme picker radios not found");
  }
  const check = (choice: ThemeChoice): void => {
    for (const radio of radios) {
      radio.checked = radio.value === choice;
    }
  };
  check(initial);
  picker.addEventListener("change", (event) => {
    const radio = event.target as HTMLInputElement;
    const choice = radio.value as ThemeChoice;
    const previous = document.documentElement.dataset.themeChoice as ThemeChoice;
    applyTheme(choice);
    setTheme(choice).catch((error: unknown) => {
      applyTheme(previous);
      check(previous);
      onError(isAppError(error) ? error.message : "Could not save the theme.");
    });
  });
}

export interface ZenMode {
  enabled(): boolean;
  toggle(): void;
}

/**
 * Zen mode: while a session is timed (see `data-timed` on the run view), only
 * the clock shows. Activity reveals the controls for a few seconds. While Zen
 * is on and a session is shown, the window goes fullscreen; it returns to its
 * normal (maximized) size on the setup screen or when Zen is turned off. The
 * timer itself is never affected.
 */
export function bindZenMode(
  run: HTMLElement,
  button: HTMLButtonElement,
  initial: boolean,
  onError: (message: string) => void,
): ZenMode {
  const root = document.documentElement;
  let enabled = initial;
  let hideTimer: number | undefined;
  let fullscreen = false;

  const syncFullscreen = (): void => {
    const wanted = enabled && !run.hidden;
    if (wanted === fullscreen) {
      return;
    }
    fullscreen = wanted;
    setWindowFullscreen(wanted).catch((error: unknown) => {
      console.error("Could not change fullscreen", error);
    });
  };

  const show = (): void => {
    root.dataset.zen = enabled ? "on" : "off";
    syncFullscreen();
    button.setAttribute("aria-pressed", String(enabled));
    button.title = enabled ? "Leave Zen mode (Z)" : "Zen mode: show only the clock (Z)";
  };

  const reveal = (): void => {
    if (!enabled) {
      return;
    }
    run.dataset.reveal = "";
    window.clearTimeout(hideTimer);
    hideTimer = window.setTimeout(() => {
      delete run.dataset.reveal;
    }, REVEAL_MS);
  };

  const toggle = (): void => {
    enabled = !enabled;
    show();
    if (enabled) {
      reveal();
    }
    setZenMode(enabled).catch((error: unknown) => {
      enabled = !enabled;
      show();
      onError(isAppError(error) ? error.message : "Could not save Zen mode.");
    });
  };

  button.addEventListener("click", toggle);
  window.addEventListener("pointermove", reveal);
  window.addEventListener("pointerdown", reveal);
  window.addEventListener("keydown", (event) => {
    const target = event.target as HTMLElement | null;
    const typing =
      target instanceof HTMLInputElement ||
      target instanceof HTMLTextAreaElement ||
      target instanceof HTMLSelectElement;
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    if (!typing && plain && event.key.toLowerCase() === "z" && !run.hidden) {
      event.preventDefault();
      toggle();
      return;
    }
    reveal();
  });

  // The run view is shown and hidden as the session starts and ends.
  new MutationObserver(syncFullscreen).observe(run, {
    attributes: true,
    attributeFilter: ["hidden"],
  });

  show();
  return { enabled: () => enabled, toggle };
}
