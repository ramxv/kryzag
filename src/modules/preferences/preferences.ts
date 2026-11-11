import { isAppError } from "../../shared/types/app-error";
import { icon, type IconName } from "../../shared/ui/icons";
// Bundled fonts (variable weight), so they work offline and match on every OS.
import "@fontsource-variable/atkinson-hyperlegible-next/wght.css";
import "@fontsource-variable/inter/wght.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "@fontsource-variable/literata/wght.css";
import "@fontsource-variable/nunito/wght.css";
import { getPreferences, setFont, setTheme, setZenMode } from "./preferences.api";
import type { FontChoice, Preferences, ThemeChoice } from "./preferences.types";
import { setWindowFullscreen } from "./window.api";

const DEFAULTS: Preferences = { theme: "system", font: "system", zenMode: false };
const DARK_QUERY = "(prefers-color-scheme: dark)";
/** How long revealed controls stay visible in Zen mode after activity. */
const REVEAL_MS = 3000;

const THEMES: { value: ThemeChoice; label: string; hint: string; icon: IconName }[] = [
  { value: "system", label: "System", hint: "Match your OS", icon: "desktop" },
  { value: "helios", label: "Helios", hint: "Warm light", icon: "sun" },
  { value: "selene", label: "Selene", hint: "Cool dark", icon: "moon" },
  { value: "eos", label: "Eos", hint: "Soft dawn", icon: "sunHorizon" },
  { value: "igui", label: "Igui", hint: "Brutalist forest", icon: "treeEvergreen" },
];

/**
 * One collapsible settings section: a header row showing the current choice,
 * which expands `body` (a radio group). Only one section is open at a time.
 */
function settingsSection(id: string, label: string, body: string): string {
  return `
    <section class="settings-section" data-section="${id}">
      <button type="button" class="settings-section-toggle" aria-expanded="false"
        aria-controls="settings-${id}">
        <span class="settings-section-label">${label}</span>
        <span class="settings-section-value" data-section-value></span>
        ${icon("caretDown", "settings-section-caret")}
      </button>
      <div class="settings-section-body" id="settings-${id}" hidden>${body}</div>
    </section>`;
}

/** Theme choices as a radio group: native arrow-key navigation, one tab stop. */
const THEME_PICKER_TEMPLATE = `
  <fieldset class="theme-picker" data-ref="themePicker">
    <legend class="visually-hidden">Theme</legend>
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

/** Each font's name is shown in that font, as a preview (see styles.css). */
const FONTS: { value: FontChoice; label: string; hint: string }[] = [
  { value: "system", label: "System", hint: "Your OS font" },
  { value: "inter", label: "Inter", hint: "Clean and neutral" },
  { value: "atkinson", label: "Atkinson", hint: "Easy to read" },
  { value: "nunito", label: "Nunito", hint: "Soft and rounded" },
  { value: "literata", label: "Literata", hint: "Bookish serif" },
  { value: "mono", label: "JetBrains Mono", hint: "Monospace" },
];

const FONT_PICKER_TEMPLATE = `
  <fieldset class="theme-picker font-picker" data-ref="fontPicker">
    <legend class="visually-hidden">Font</legend>
    ${FONTS.map(
      (font) => `
      <label class="theme-option font-option" data-font-option="${font.value}">
        <input type="radio" name="font" value="${font.value}" class="visually-hidden" />
        <span class="font-option-sample" aria-hidden="true">Aa</span>
        <span class="theme-option-text">
          <span class="theme-option-label">${font.label}</span>
          <span class="theme-option-hint">${font.hint}</span>
        </span>
        ${icon("check", "theme-option-check")}
      </label>`,
    ).join("")}
  </fieldset>
`;

/** A gear button that opens a small settings popover: theme, then font. */
export const SETTINGS_TEMPLATE = `
  <div class="settings" data-ref="settings">
    <button type="button" class="icon-button settings-toggle" aria-label="Settings" title="Settings"
      aria-expanded="false" aria-controls="settings-panel">${icon("gearSix")}</button>
    <div class="settings-panel" id="settings-panel" role="group" aria-label="Settings" hidden>
      ${settingsSection("theme", "Theme", THEME_PICKER_TEMPLATE)}
      ${settingsSection("font", "Font", FONT_PICKER_TEMPLATE)}
    </div>
  </div>
`;

/**
 * Opens and closes the settings popover; Escape or a click outside closes it.
 * Inside, the sections work as an accordion and their headers show the
 * current choice.
 */
export function bindSettings(container: HTMLElement): void {
  const toggle = container.querySelector<HTMLButtonElement>(".settings-toggle");
  const panel = container.querySelector<HTMLElement>(".settings-panel");
  if (!toggle || !panel) {
    throw new Error("Settings toggle or panel not found");
  }

  const sections = Array.from(panel.querySelectorAll<HTMLElement>(".settings-section"));
  const parts = (section: HTMLElement) => ({
    header: section.querySelector<HTMLButtonElement>(".settings-section-toggle"),
    body: section.querySelector<HTMLElement>(".settings-section-body"),
    value: section.querySelector<HTMLElement>("[data-section-value]"),
  });

  /** Opens `target` and closes the others; `null` closes them all. */
  const expand = (target: HTMLElement | null): void => {
    for (const section of sections) {
      const { header, body } = parts(section);
      const open = section === target;
      header?.setAttribute("aria-expanded", String(open));
      if (body) {
        body.hidden = !open;
      }
    }
  };

  /** Shows each section's checked option label in its header. */
  const showValues = (): void => {
    for (const section of sections) {
      const { value } = parts(section);
      const checked = section.querySelector<HTMLInputElement>("input:checked");
      const label = checked
        ?.closest(".theme-option")
        ?.querySelector(".theme-option-label")?.textContent;
      if (value) {
        value.textContent = label ?? "";
      }
    }
  };

  for (const section of sections) {
    const { header, body } = parts(section);
    header?.addEventListener("click", () => {
      const opening = Boolean(body?.hidden);
      expand(opening ? section : null);
      if (opening) {
        body?.querySelector<HTMLInputElement>("input:checked, input")?.focus();
      }
    });
  }
  panel.addEventListener("change", showValues);

  const setOpen = (open: boolean): void => {
    panel.hidden = !open;
    toggle.setAttribute("aria-expanded", String(open));
  };

  toggle.addEventListener("click", () => {
    const opening = Boolean(panel.hidden);
    if (opening) {
      showValues();
      expand(null);
    }
    setOpen(opening);
    if (opening) {
      sections[0]?.querySelector<HTMLButtonElement>(".settings-section-toggle")?.focus();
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

/** Applies a font choice to <html data-font>; styles.css maps it to a stack. */
export function applyFont(choice: FontChoice): void {
  document.documentElement.dataset.font = choice;
}

/** Wires the theme radio group: changes apply immediately and are saved. */
export function bindThemePicker(
  picker: HTMLElement,
  initial: ThemeChoice,
  onError: (message: string) => void,
): void {
  bindChoicePicker(picker, "theme", initial, {
    current: () => document.documentElement.dataset.themeChoice as ThemeChoice,
    apply: applyTheme,
    save: setTheme,
    failure: "Could not save the theme.",
    onError,
  });
}

/** Wires the font radio group: changes apply immediately and are saved. */
export function bindFontPicker(
  picker: HTMLElement,
  initial: FontChoice,
  onError: (message: string) => void,
): void {
  bindChoicePicker(picker, "font", initial, {
    current: () => document.documentElement.dataset.font as FontChoice,
    apply: applyFont,
    save: setFont,
    failure: "Could not save the font.",
    onError,
  });
}

interface ChoiceHandlers<T extends string> {
  current(): T;
  apply(choice: T): void;
  save(choice: T): Promise<unknown>;
  /** Shown when saving fails and there's no specific error message. */
  failure: string;
  onError(message: string): void;
}

/** A radio group whose choice applies at once and reverts if saving fails. */
function bindChoicePicker<T extends string>(
  picker: HTMLElement,
  name: string,
  initial: T,
  { current, apply, save, failure, onError }: ChoiceHandlers<T>,
): void {
  const radios = Array.from(
    picker.querySelectorAll<HTMLInputElement>(`input[name="${name}"]`),
  );
  if (radios.length === 0) {
    throw new Error(`${name} picker radios not found`);
  }
  const check = (choice: T): void => {
    for (const radio of radios) {
      radio.checked = radio.value === choice;
    }
  };
  check(initial);
  picker.addEventListener("change", (event) => {
    const choice = (event.target as HTMLInputElement).value as T;
    const previous = current();
    apply(choice);
    save(choice).catch((error: unknown) => {
      apply(previous);
      check(previous);
      onError(isAppError(error) ? error.message : failure);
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
