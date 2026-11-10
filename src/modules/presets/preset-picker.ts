import type { Preset } from "./presets.types";

/**
 * Renders presets as a list of rows inside `container`, which holds a
 * `.preset-list` and a `.preset-empty` message. Picking one calls `onPick`;
 * the caller decides what to do with it (the setup form fills itself in).
 */
export function renderPresetPicker(
  container: HTMLElement,
  presets: Preset[],
  selectedId: number | null,
  onPick: (preset: Preset) => void,
): void {
  const list = query<HTMLElement>(container, ".preset-list");
  const empty = query<HTMLElement>(container, ".preset-empty");
  empty.hidden = presets.length > 0;
  list.replaceChildren(
    ...presets.map((preset) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "preset-item";
      button.setAttribute("aria-pressed", String(preset.id === selectedId));
      button.dataset.source = preset.source;

      const name = document.createElement("span");
      name.className = "preset-item-name";
      name.textContent = preset.name;
      const detail = document.createElement("span");
      detail.className = "preset-item-detail";
      detail.textContent = describe(preset);
      button.append(name, detail);

      if (preset.source === "suggested") {
        const tag = document.createElement("span");
        tag.className = "preset-item-tag";
        tag.textContent = "Suggested";
        button.append(tag);
      }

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

function query<T extends Element>(root: ParentNode, selector: string): T {
  const element = root.querySelector<T>(selector);
  if (!element) {
    throw new Error(`Preset element ${selector} not found`);
  }
  return element;
}
