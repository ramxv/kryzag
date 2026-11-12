import { useCallback, useEffect, useRef, useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import {
  chooseMusicFolder,
  getMusic,
  nextTrack,
  onMusicState,
  selectTrack,
  setMusicEnabled,
  setMusicVolume,
} from "./music.api";
import type { MusicView } from "./music.types";

/** Volume changes are saved after the slider rests this long. */
const VOLUME_DEBOUNCE_MS = 120;

export interface Music {
  /** The player's state from Rust; `null` until it loads. */
  view: MusicView | null;
  chooseFolder(): void;
  /** Pauses or plays; a paused player stays paused until Play. */
  toggle(): void;
  next(): void;
  select(index: number): void;
  /** Saves the volume (0–100) once the slider rests. */
  setVolume(volume: number): void;
}

/**
 * Mirrors the music player that Rust owns. Rust decides when music plays
 * (only during a running focus). `onError` must be stable between renders.
 */
export function useMusic(onError: (message: string) => void): Music {
  const [view, setView] = useState<MusicView | null>(null);
  const volumeTimer = useRef<number | undefined>(undefined);

  const run = useCallback(
    (request: Promise<MusicView>) => {
      request.then(setView).catch((error: unknown) => {
        onError(errorMessage(error, "Music is unavailable."));
      });
    },
    [onError],
  );

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onMusicState((next) => {
      if (active) {
        setView(next);
      }
    })
      .then((stop) => {
        if (active) {
          unlisten = stop;
          run(getMusic());
        } else {
          stop();
        }
      })
      .catch((error: unknown) => {
        onError(errorMessage(error, "Music is unavailable."));
      });
    return () => {
      active = false;
      unlisten?.();
      window.clearTimeout(volumeTimer.current);
    };
  }, [run, onError]);

  const enabled = view?.enabled ?? false;

  return {
    view,
    chooseFolder: useCallback(() => run(chooseMusicFolder()), [run]),
    toggle: useCallback(() => run(setMusicEnabled(!enabled)), [run, enabled]),
    next: useCallback(() => run(nextTrack()), [run]),
    select: useCallback((index) => run(selectTrack(index)), [run]),
    setVolume: useCallback(
      (volume) => {
        window.clearTimeout(volumeTimer.current);
        volumeTimer.current = window.setTimeout(() => {
          run(setMusicVolume(volume));
        }, VOLUME_DEBOUNCE_MS);
      },
      [run],
    ),
  };
}
