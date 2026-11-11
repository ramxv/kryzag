/** Mirrors `MusicView` in src-tauri/src/modules/music/service.rs. */
export interface MusicView {
  folder: string | null;
  /** 0–100. */
  volume: number;
  /** False while the user has paused the music; it still only plays during focus. */
  enabled: boolean;
  trackCount: number;
  /** Every track in the folder, in folder order, by title. */
  tracks: string[];
  /** Title of the current track. */
  track: string | null;
  /** Index of the current track in `tracks`. */
  current: number | null;
  /** Whether music is playing right now. */
  playing: boolean;
}
