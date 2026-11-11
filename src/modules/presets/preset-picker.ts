import { bindConfirm } from "../../shared/ui/confirm";
import { icon } from "../../shared/ui/icons";
import {
  formatDuration,
  sanitizeDuration,
  validate,
} from "../timer/timer-setup";
import type { StartTimerRequest } from "../timer/timer.types";
import type { Preset } from "./presets.types";

export interface PresetPickerState {
  selectedId: number | null;
  /** The preset being edited inline, if any. */
  editingId: number | null;
}

export interface PresetPickerHandlers {
  onPick(preset: Preset): void;
  onEdit(preset: Preset): void;
  onCancelEdit(): void;
  /** Resolves to an error message, or `null` when saved. */
  onSave(preset: Preset, values: StartTimerRequest): Promise<string | null>;
  /** Resolves to an error message, or `null` when deleted. */
  onDelete(preset: Preset): Promise<string | null>;
}

/**
 * Renders presets as a list of rows inside `container`, which holds a
 * `.preset-list` and a `.preset-empty` message. Your own presets can be
 * picked, edited and deleted; suggested presets can be picked and deleted.
 */
export function renderPresetPicker(
  container: HTMLElement,
  presets: Preset[],
  state: PresetPickerState,
  handlers: PresetPickerHandlers,
): void {
  const list = query<HTMLElement>(container, ".preset-list");
  const empty = query<HTMLElement>(container, ".preset-empty");
  empty.hidden = presets.length > 0;
  list.replaceChildren(
    ...presets.map((preset) =>
      preset.id === state.editingId && preset.source === "user"
        ? editorRow(preset, handlers)
        : presetRow(preset, preset.id === state.selectedId, handlers),
    ),
  );
}

function presetRow(
  preset: Preset,
  selected: boolean,
  handlers: PresetPickerHandlers,
): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "preset-row";

  const button = document.createElement("button");
  button.type = "button";
  button.className = "preset-item";
  button.setAttribute("aria-pressed", String(selected));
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
  button.addEventListener("click", () => handlers.onPick(preset));

  const actions = document.createElement("div");
  actions.className = "preset-actions";
  const error = document.createElement("p");
  error.className = "preset-row-error";
  error.setAttribute("role", "alert");

  // Suggested presets can be deleted but not edited (user decision, P13).
  if (preset.source === "user") {
    const edit = iconButton("pencilSimple", `Edit ${preset.name}`);
    edit.addEventListener("click", () => handlers.onEdit(preset));
    actions.append(edit);
  }
  const remove = iconButton("trash", `Delete ${preset.name}`);
  remove.classList.add("preset-delete");
  bindConfirm(remove, "Delete?", () => {
    void handlers.onDelete(preset).then((message) => {
      error.textContent = message ?? "";
    });
  });
  actions.append(remove);

  item.append(button, actions, error);
  return item;
}

function editorRow(preset: Preset, handlers: PresetPickerHandlers): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "preset-row preset-row-editing";

  const form = document.createElement("form");
  form.className = "preset-editor";
  form.noValidate = true;
  form.setAttribute("aria-label", `Edit ${preset.name}`);
  form.innerHTML = `
    <label class="preset-editor-field preset-editor-name">
      <span>Name</span>
      <input name="name" type="text" maxlength="80" autocomplete="off" spellcheck="false" />
    </label>
    <label class="preset-editor-field">
      <span>Focus</span>
      <input name="focus" type="text" inputmode="numeric" autocomplete="off" />
    </label>
    <label class="preset-editor-field">
      <span>Break</span>
      <input name="break" type="text" inputmode="numeric" autocomplete="off" />
    </label>
    <p class="preset-row-error" role="alert"></p>
    <div class="preset-editor-actions">
      <button type="button" class="preset-editor-cancel">Cancel</button>
      <button type="submit" class="button-primary">Save</button>
    </div>
  `;
  const name = query<HTMLInputElement>(form, 'input[name="name"]');
  const focus = query<HTMLInputElement>(form, 'input[name="focus"]');
  const brk = query<HTMLInputElement>(form, 'input[name="break"]');
  const error = query<HTMLElement>(form, ".preset-row-error");
  const save = query<HTMLButtonElement>(form, 'button[type="submit"]');
  name.value = preset.name;
  focus.value = formatDuration(preset.focusSeconds);
  brk.value = formatDuration(preset.breakSeconds);

  for (const input of [focus, brk]) {
    input.addEventListener("input", () => {
      input.value = sanitizeDuration(input.value);
    });
  }
  form.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      handlers.onCancelEdit();
    }
  });
  query<HTMLButtonElement>(form, ".preset-editor-cancel").addEventListener(
    "click",
    () => handlers.onCancelEdit(),
  );
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const result = validate(name.value, focus.value, brk.value);
    if (!result.ok) {
      error.textContent = result.message;
      return;
    }
    save.disabled = true;
    void handlers.onSave(preset, result.request).then((message) => {
      save.disabled = false;
      error.textContent = message ?? "";
    });
  });

  item.append(form);
  queueMicrotask(() => name.focus());
  return item;
}

function iconButton(name: "pencilSimple" | "trash", label: string): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "icon-button preset-action";
  button.setAttribute("aria-label", label);
  button.title = label;
  button.innerHTML = icon(name);
  return button;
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
