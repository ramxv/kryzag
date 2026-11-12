import { invokeCommand } from "../../shared/utils/invoke";
import type { AccentChoice, FontChoice, Preferences, ThemeChoice } from "./preferences.types";

export function getPreferences(): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_get");
}

export function setTheme(theme: ThemeChoice): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_theme", { theme });
}

export function setAccent(accent: AccentChoice): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_accent", { accent });
}

export function setFont(font: FontChoice): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_font", { font });
}

export function setZenMode(enabled: boolean): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_zen_mode", { enabled });
}
