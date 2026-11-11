import { invokeCommand } from "../../shared/utils/invoke";
import type { FontChoice, Preferences, ThemeChoice } from "./preferences.types";

export function getPreferences(): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_get");
}

export function setTheme(theme: ThemeChoice): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_theme", { theme });
}

export function setFont(font: FontChoice): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_font", { font });
}

export function setZenMode(enabled: boolean): Promise<Preferences> {
  return invokeCommand<Preferences>("preferences_set_zen_mode", { enabled });
}
