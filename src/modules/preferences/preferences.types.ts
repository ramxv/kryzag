/** Mirrors `Preferences` in `src-tauri/src/modules/preferences/domain.rs`. */
export type ThemeChoice = "system" | "helios" | "selene" | "eos";

export interface Preferences {
  theme: ThemeChoice;
  zenMode: boolean;
}
