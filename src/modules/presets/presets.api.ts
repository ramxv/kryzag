import { invokeCommand } from "../../shared/utils/invoke";
import type { Preset } from "./presets.types";

export function listPresets(): Promise<Preset[]> {
  return invokeCommand<Preset[]>("presets_list");
}

export function savePreset(values: {
  name: string;
  focusSeconds: number;
  breakSeconds: number;
}): Promise<Preset> {
  return invokeCommand<Preset>("presets_save", {
    name: values.name,
    focusSeconds: values.focusSeconds,
    breakSeconds: values.breakSeconds,
  });
}

export function updatePreset(
  id: number,
  values: { name: string; focusSeconds: number; breakSeconds: number },
): Promise<Preset> {
  return invokeCommand<Preset>("presets_update", {
    id,
    name: values.name,
    focusSeconds: values.focusSeconds,
    breakSeconds: values.breakSeconds,
  });
}

export function deletePreset(id: number): Promise<void> {
  return invokeCommand<void>("presets_delete", { id });
}
