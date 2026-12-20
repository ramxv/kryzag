import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
// Bundled fonts (variable weight), so they work offline and match on every OS.
import "@fontsource-variable/atkinson-hyperlegible-next/wght.css";
import "@fontsource-variable/inter/wght.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "@fontsource-variable/literata/wght.css";
import "@fontsource-variable/nunito/wght.css";
import { errorMessage } from "@/shared/types/app-error";
import { getPreferences, setAccent, setFont, setTheme, setZenMode } from "./preferences.api";
import type { AccentChoice, FontChoice, Preferences, ThemeChoice } from "./preferences.types";

const DEFAULTS: Preferences = {
  theme: "system",
  accent: "moss",
  font: "system",
  zenMode: false,
};
const DARK_QUERY = "(prefers-color-scheme: dark)";

export interface PreferencesControl {
  preferences: Preferences;
  setTheme(theme: ThemeChoice): void;
  /** Sets the Igui theme's accent colour. */
  setAccent(accent: AccentChoice): void;
  setFont(font: FontChoice): void;
  toggleZen(): void;
}

/**
 * The saved preferences, applied to <html> as `data-theme`, `data-accent` and
 * `data-font`.
 * A change shows at once and reverts if Rust can't save it. `onError` must be
 * stable between renders.
 */
export function usePreferences(onError: (message: string) => void): PreferencesControl {
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  // The latest value for callbacks, so a failed save can restore what was there.
  const latest = useRef(DEFAULTS);
  useLayoutEffect(() => {
    latest.current = preferences ?? DEFAULTS;
  }, [preferences]);

  useEffect(() => {
    let active = true;
    void getPreferences()
      .catch(() => DEFAULTS)
      .then((loaded) => {
        if (active) {
          setPreferences((current) => current ?? loaded);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const theme = preferences?.theme;
  useEffect(() => {
    // Until the preferences load, styles.css follows the OS on its own.
    if (!theme) {
      return;
    }
    const root = document.documentElement;
    if (theme !== "system") {
      root.dataset.theme = theme;
      return;
    }
    // "System" resolves to Helios (light) or Selene (dark) and follows the OS.
    const query = window.matchMedia(DARK_QUERY);
    const follow = (): void => {
      root.dataset.theme = query.matches ? "selene" : "helios";
    };
    follow();
    query.addEventListener("change", follow);
    return () => query.removeEventListener("change", follow);
  }, [theme]);

  const accent = preferences?.accent;
  useEffect(() => {
    if (accent) {
      document.documentElement.dataset.accent = accent;
    }
  }, [accent]);

  const font = preferences?.font;
  useEffect(() => {
    if (font) {
      document.documentElement.dataset.font = font;
    }
  }, [font]);

  const change = useCallback(
    (patch: Partial<Preferences>, save: () => Promise<unknown>, failure: string) => {
      const previous = latest.current;
      setPreferences({ ...previous, ...patch });
      save().catch((error: unknown) => {
        setPreferences(previous);
        onError(errorMessage(error, failure));
      });
    },
    [onError],
  );

  return {
    preferences: preferences ?? DEFAULTS,
    setTheme: useCallback(
      (choice) => change({ theme: choice }, () => setTheme(choice), "Could not save the theme."),
      [change],
    ),
    setAccent: useCallback(
      (choice) => change({ accent: choice }, () => setAccent(choice), "Could not save the accent."),
      [change],
    ),
    setFont: useCallback(
      (choice) => change({ font: choice }, () => setFont(choice), "Could not save the font."),
      [change],
    ),
    toggleZen: useCallback(() => {
      const enabled = !latest.current.zenMode;
      change({ zenMode: enabled }, () => setZenMode(enabled), "Could not save Zen mode.");
    }, [change]),
  };
}
