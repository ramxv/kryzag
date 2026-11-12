/** Mirrors `Preferences` in `src-tauri/src/modules/preferences/domain.rs`. */
export type ThemeChoice = "system" | "helios" | "selene" | "eos" | "igui" | "gruvbox";

/** Mirrors `FontChoice`: "system" is the OS font, the others are bundled. */
export type FontChoice = "system" | "inter" | "atkinson" | "nunito" | "literata" | "mono";

export interface Preferences {
  theme: ThemeChoice;
  font: FontChoice;
  zenMode: boolean;
}
