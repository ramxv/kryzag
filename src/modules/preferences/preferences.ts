import { isAppError } from "../../shared/types/app-error";
import { getPreferences, setTheme, setZenMode } from "./preferences.api";
import type { Preferences, ThemeChoice } from "./preferences.types";

const DEFAULTS: Preferences = { theme: "system", zenMode: false };
const DARK_QUERY = "(prefers-color-scheme: dark)";
/** How long revealed controls stay visible in Zen mode after activity. */
const REVEAL_MS = 3000;

export const THEME_PICKER_TEMPLATE = `
  <label class="theme-picker" data-ref="themePicker">
    <span>Theme</span>
    <select name="theme">
      <option value="system">Follow system</option>
      <option value="helios">Helios</option>
      <option value="selene">Selene</option>
      <option value="eos">Eos</option>
    </select>
  </label>
`;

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

/** Wires the theme <select>: changes apply immediately and are saved. */
export function bindThemePicker(
  picker: HTMLElement,
  initial: ThemeChoice,
  onError: (message: string) => void,
): void {
  const select = picker.querySelector<HTMLSelectElement>("select");
  if (!select) {
    throw new Error("Theme picker <select> not found");
  }
  select.value = initial;
  select.addEventListener("change", () => {
    const choice = select.value as ThemeChoice;
    const previous = document.documentElement.dataset.themeChoice as ThemeChoice;
    applyTheme(choice);
    setTheme(choice).catch((error: unknown) => {
      applyTheme(previous);
      select.value = previous;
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
 * the clock shows. Activity reveals the controls for a few seconds. The timer
 * itself is never affected.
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

  const show = (): void => {
    root.dataset.zen = enabled ? "on" : "off";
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

  show();
  return { enabled: () => enabled, toggle };
}
