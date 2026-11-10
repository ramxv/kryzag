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
