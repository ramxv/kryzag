import { useCallback, useEffect, useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import type { StartTimerRequest } from "../timer/timer.types";
import { deletePreset, listPresets, savePreset, updatePreset } from "./presets.api";
import type { Preset } from "./presets.types";

export interface Presets {
  list: Preset[];
  /** Saves a new preset. Rejects with an `AppError` when Rust refuses it. */
  save(values: StartTimerRequest): Promise<Preset>;
  update(id: number, values: StartTimerRequest): Promise<Preset>;
  remove(id: number): Promise<void>;
}

/**
 * The saved and suggested presets, reloaded from Rust after every change.
 * `onError` must be stable between renders.
 */
export function usePresets(onError: (message: string) => void): Presets {
  const [list, setList] = useState<Preset[]>([]);

  const reload = useCallback(async (): Promise<void> => {
    try {
      setList(await listPresets());
    } catch (error: unknown) {
      onError(errorMessage(error, "Could not load presets."));
    }
  }, [onError]);

  useEffect(() => {
    void reload();
  }, [reload]);

  const save = useCallback(
    async (values: StartTimerRequest): Promise<Preset> => {
      const saved = await savePreset(values);
      void reload();
      return saved;
    },
    [reload],
  );

  const update = useCallback(
    async (id: number, values: StartTimerRequest): Promise<Preset> => {
      const updated = await updatePreset(id, values);
      await reload();
      return updated;
    },
    [reload],
  );

  const remove = useCallback(
    async (id: number): Promise<void> => {
      await deletePreset(id);
      await reload();
    },
    [reload],
  );

  return { list, save, update, remove };
}

/** True when `request` holds exactly the preset's values. */
export function matchesPreset(preset: Preset, request: StartTimerRequest): boolean {
  return (
    preset.name === request.name &&
    preset.focusSeconds === request.focusSeconds &&
    preset.breakSeconds === request.breakSeconds
  );
}
