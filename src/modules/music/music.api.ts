import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { invokeCommand } from "../../shared/utils/invoke";
import type { MusicView } from "./music.types";

const MUSIC_STATE_EVENT = "music://state";

export function getMusic(): Promise<MusicView> {
  return invokeCommand<MusicView>("music_get");
}

/** Opens the system folder picker; cancelling keeps the current folder. */
export function chooseMusicFolder(): Promise<MusicView> {
  return invokeCommand<MusicView>("music_choose_folder");
}

export function setMusicEnabled(enabled: boolean): Promise<MusicView> {
  return invokeCommand<MusicView>("music_set_enabled", { enabled });
}

export function setMusicVolume(volume: number): Promise<MusicView> {
  return invokeCommand<MusicView>("music_set_volume", { volume });
}

export function nextTrack(): Promise<MusicView> {
  return invokeCommand<MusicView>("music_next");
}

/** Jumps to a track (an index into `MusicView.tracks`) and switches music on. */
export function selectTrack(index: number): Promise<MusicView> {
  return invokeCommand<MusicView>("music_select", { index });
}

/** Fires when the track changes or playback starts or stops. */
export function onMusicState(
  handler: (view: MusicView) => void,
): Promise<UnlistenFn> {
  return listen<MusicView>(MUSIC_STATE_EVENT, (event) => handler(event.payload));
}
