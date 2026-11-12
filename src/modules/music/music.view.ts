import type { MusicView, TrackInfo } from "./music.types";

/** Seconds as m:ss (or h:mm:ss), or "" when unknown. */
export function formatLength(seconds: number | null): string {
  if (seconds === null) {
    return "";
  }
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = String(seconds % 60).padStart(2, "0");
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}`
    : `${minutes}:${rest}`;
}

/** Details for a tooltip: title, artist (unless left out), album, format and length. */
export function describeTrack(info: TrackInfo, { artist = true } = {}): string {
  const details = [
    artist ? info.artist : null,
    info.album,
    info.extension.toUpperCase(),
    formatLength(info.durationSeconds),
  ].filter(Boolean);
  return details.length > 0 ? `${info.title}\n${details.join(" · ")}` : info.title;
}

/** The player's status line: state, artist and length. */
export function describeStatus(view: MusicView): string {
  const state = view.playing ? "Playing" : view.enabled ? "Plays while you focus" : "Paused";
  return [state, view.track?.artist, formatLength(view.track?.durationSeconds ?? null)]
    .filter(Boolean)
    .join(" · ");
}

export function folderName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

export function folderHint(view: MusicView): string {
  if (!view.folder) {
    return "Plays while you focus";
  }
  if (view.trackCount === 0) {
    return "No music files found";
  }
  return `${view.trackCount} ${view.trackCount === 1 ? "track" : "tracks"} · Change`;
}
