/** Mirrors `PresetView` in `src-tauri/src/modules/presets/service.rs`. */
export type PresetSource = "suggested" | "user";

export interface Preset {
  id: number;
  name: string;
  focusSeconds: number;
  breakSeconds: number;
  source: PresetSource;
}
