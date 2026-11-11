import { isAppError } from "../../shared/types/app-error";
import { icon } from "../../shared/ui/icons";
import {
  chooseMusicFolder,
  getMusic,
  nextTrack,
  onMusicState,
  selectTrack,
  setMusicEnabled,
  setMusicVolume,
} from "./music.api";
import type { MusicView, TrackInfo } from "./music.types";

/** Volume changes are saved after the slider rests this long. */
const VOLUME_DEBOUNCE_MS = 120;

/**
 * The music sidebar, shown in every timer state. Rust decides when music
 * plays (only during a running focus); these controls pause or play it, skip
 * a track, set the volume and pick the folder. A paused player stays paused
 * until Play, even across focus intervals and restarts.
 */
export const MUSIC_PANEL_TEMPLATE = `
  <header class="sidebar-header music-header">
    <h2 class="music-title">Music</h2>
  </header>
  <div class="music-panel">
    <div class="music-player" data-music="player" hidden>
      <div class="music-now">
        ${icon("musicNotes", "music-now-icon")}
        <span class="music-now-text">
          <span class="music-track" data-music="track"></span>
          <span class="music-status" data-music="status"></span>
        </span>
      </div>
      <div class="music-controls">
        <button type="button" class="icon-button" data-music="toggle" aria-pressed="true"></button>
        <button type="button" class="icon-button" data-music="next"
          aria-label="Next track" title="Next track">${icon("skipForward")}</button>
        <input type="range" class="music-volume" data-music="volume" min="0" max="100" step="1"
          aria-label="Music volume" />
      </div>
    </div>
    <div class="music-source">
      <p class="sidebar-hint">Folder</p>
      <button type="button" class="music-folder" data-music="choose">
        ${icon("folderSimple", "music-folder-icon")}
        <span class="music-folder-text">
          <span class="music-folder-name" data-music="folderName"></span>
          <span class="music-folder-hint" data-music="folderHint"></span>
        </span>
      </button>
    </div>
    <ol class="music-tracks" data-music="tracks" aria-label="Tracks" hidden></ol>
  </div>
`;

/** Wires the music panel, which must already be in `root`. */
export async function mountMusic(
  root: HTMLElement,
  onError: (message: string) => void,
): Promise<void> {
  const part = <T extends HTMLElement>(name: string): T => {
    const element = root.querySelector<T>(`[data-music="${name}"]`);
    if (!element) {
      throw new Error(`Music element ${name} not found`);
    }
    return element;
  };
  const choose = part<HTMLButtonElement>("choose");
  const folderName = part("folderName");
  const folderHint = part("folderHint");
  const player = part("player");
  const track = part("track");
  const status = part("status");
  const toggle = part<HTMLButtonElement>("toggle");
  const next = part<HTMLButtonElement>("next");
  const volume = part<HTMLInputElement>("volume");
  const list = part<HTMLOListElement>("tracks");

  let current: MusicView | null = null;
  let volumeTimer: number | undefined;
  /** The tracks currently rendered, to skip needless rebuilds. */
  let listed = "";

  const renderTracks = (view: MusicView): void => {
    const key = JSON.stringify(view.tracks);
    if (key !== listed) {
      listed = key;
      list.replaceChildren(
        ...view.tracks.map((info, index) => {
          const item = document.createElement("li");
          const button = document.createElement("button");
          button.type = "button";
          button.className = "music-track-item";
          button.dataset.index = String(index);
          button.title = describe(info, { artist: false });
          const number = document.createElement("span");
          number.className = "music-track-number";
          number.textContent = String(index + 1);
          const name = document.createElement("span");
          name.className = "music-track-name";
          name.textContent = info.title;
          const meta = document.createElement("span");
          meta.className = "music-track-meta";
          meta.textContent = info.album ?? "";
          const text = document.createElement("span");
          text.className = "music-track-text";
          text.append(name, meta);
          const length = document.createElement("span");
          length.className = "music-track-length";
          length.textContent = formatLength(info.durationSeconds);
          const extension = document.createElement("span");
          extension.className = "music-track-ext";
          extension.textContent = info.extension.toUpperCase();
          const side = document.createElement("span");
          side.className = "music-track-side";
          side.append(length, extension);
          button.append(number, text, side);
          item.append(button);
          return item;
        }),
      );
    }
    list.hidden = view.tracks.length === 0;
    list.toggleAttribute("data-playing", view.playing);
    for (const button of list.querySelectorAll<HTMLButtonElement>(".music-track-item")) {
      if (Number(button.dataset.index) === view.current) {
        button.setAttribute("aria-current", "true");
      } else {
        button.removeAttribute("aria-current");
      }
    }
  };

  const show = (view: MusicView): void => {
    current = view;
    folderName.textContent = view.folder ? lastSegment(view.folder) : "Choose a folder";
    folderHint.textContent = view.folder
      ? view.trackCount === 0
        ? "No music files found"
        : `${view.trackCount} ${view.trackCount === 1 ? "track" : "tracks"} · Change`
      : "Plays while you focus";
    choose.title = view.folder ?? "Choose a music folder";

    player.hidden = view.trackCount === 0;
    player.toggleAttribute("data-playing", view.playing);
    track.textContent = view.track?.title ?? "Nothing playing";
    track.title = view.track ? describe(view.track) : "";
    const state = view.playing ? "Playing" : view.enabled ? "Plays while you focus" : "Paused";
    status.textContent = [state, view.track?.artist, formatLength(view.track?.durationSeconds ?? null)]
      .filter(Boolean)
      .join(" · ");
    toggle.setAttribute("aria-pressed", String(view.enabled));
    const label = view.enabled ? "Pause music" : "Play music";
    toggle.setAttribute("aria-label", label);
    toggle.title = label;
    toggle.innerHTML = icon(view.enabled ? "pause" : "play");
    if (document.activeElement !== volume) {
      volume.value = String(view.volume);
    }
    renderTracks(view);
  };

  const run = (request: Promise<MusicView>): void => {
    request.then(show).catch((error: unknown) => {
      onError(isAppError(error) ? error.message : "Music is unavailable.");
    });
  };

  choose.addEventListener("click", () => run(chooseMusicFolder()));
  toggle.addEventListener("click", () => {
    if (current) {
      run(setMusicEnabled(!current.enabled));
    }
  });
  next.addEventListener("click", () => run(nextTrack()));
  list.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>(".music-track-item");
    if (button) {
      run(selectTrack(Number(button.dataset.index)));
    }
  });
  volume.addEventListener("input", () => {
    window.clearTimeout(volumeTimer);
    volumeTimer = window.setTimeout(() => {
      run(setMusicVolume(Number(volume.value)));
    }, VOLUME_DEBOUNCE_MS);
  });

  await onMusicState(show);
  run(getMusic());
}

/** Seconds as m:ss (or h:mm:ss), or "" when unknown. */
function formatLength(seconds: number | null): string {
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
function describe(info: TrackInfo, { artist = true } = {}): string {
  const details = [
    artist ? info.artist : null,
    info.album,
    info.extension.toUpperCase(),
    formatLength(info.durationSeconds),
  ].filter(Boolean);
  return details.length > 0 ? `${info.title}\n${details.join(" · ")}` : info.title;
}

function lastSegment(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}
