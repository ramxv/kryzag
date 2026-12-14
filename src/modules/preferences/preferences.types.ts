/** Mirrors `Preferences` in `src-tauri/src/modules/preferences/domain.rs`. */
export type ThemeChoice = "system" | "helios" | "selene" | "eos" | "igui" | "gruvbox" | "kryeohs";

/** Mirrors `AccentChoice`: the Igui theme's accent colour. */
export type AccentChoice = "moss" | "ember" | "glacier" | "orchid" | "bone";

/** Mirrors `FontChoice`: "system" is the OS font, the others are bundled. */
export type FontChoice = "system" | "inter" | "atkinson" | "nunito" | "literata" | "mono";

export interface Preferences {
  theme: ThemeChoice;
  accent: AccentChoice;
  font: FontChoice;
  zenMode: boolean;
}
