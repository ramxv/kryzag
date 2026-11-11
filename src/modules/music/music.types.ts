/** Mirrors `TrackInfo` in src-tauri/src/modules/music/domain.rs. */
export interface TrackInfo {
  /** The tag title, or the file name without its extension. */
  title: string;
  artist: string | null;
  album: string | null;
  /** Lowercase file extension, such as "mp3". */
  extension: string;
  /** Whole seconds, when the file states its length. */
  durationSeconds: number | null;
}

/** Mirrors `MusicView` in src-tauri/src/modules/music/service.rs. */
export interface MusicView {
  folder: string | null;
  /** 0–100. */
  volume: number;
  /** False while the user has paused the music; it still only plays during focus. */
  enabled: boolean;
  trackCount: number;
  /** Every track in the folder, in folder order, with its metadata. */
  tracks: TrackInfo[];
  /** The current track, if any. */
  track: TrackInfo | null;
  /** Index of the current track in `tracks`. */
  current: number | null;
  /** Whether music is playing right now. */
  playing: boolean;
}
