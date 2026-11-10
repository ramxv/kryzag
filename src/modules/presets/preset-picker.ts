import type { Preset } from "./presets.types";

/**
 * Renders presets as buttons. Picking one calls `onPick`; the caller decides
 * what to do with it (the setup form fills itself in).
 */
export function renderPresetPicker(
  container: HTMLElement,
  presets: Preset[],
  selectedId: number | null,
  onPick: (preset: Preset) => void,
): void {
  container.hidden = presets.length === 0;
  const list = container.querySelector<HTMLElement>(".preset-list");
  if (!list) {
    throw new Error("Preset list element .preset-list not found");
  }
  list.replaceChildren(
    ...presets.map((preset) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "preset-chip";
      button.setAttribute("aria-pressed", String(preset.id === selectedId));
      button.dataset.source = preset.source;
      button.title = `${describe(preset)}${preset.source === "suggested" ? " · suggested" : ""}`;
      button.textContent = preset.name;
      const detail = document.createElement("span");
      detail.className = "preset-chip-detail";
      detail.textContent = describe(preset);
      button.append(detail);
      button.addEventListener("click", () => onPick(preset));
      item.append(button);
      return item;
    }),
  );
}

function describe(preset: Preset): string {
  return `${minutes(preset.focusSeconds)} / ${minutes(preset.breakSeconds)}`;
}

function minutes(seconds: number): string {
  const whole = Math.floor(seconds / 60);
  const rest = seconds % 60;
  return rest === 0 ? `${whole}m` : `${whole}m ${rest}s`;
}
