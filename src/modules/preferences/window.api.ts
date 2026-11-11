import { getCurrentWindow } from "@tauri-apps/api/window";

/** Window adapter: Zen mode asks for real fullscreen while a session runs. */
export function setWindowFullscreen(fullscreen: boolean): Promise<void> {
  return getCurrentWindow().setFullscreen(fullscreen);
}
