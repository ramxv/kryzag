import { icon } from "../../shared/ui/icons";
import type { StartTimerRequest } from "./timer.types";

type Block = "focus" | "break";
type Field = "name" | Block;

export interface SetupOptions {
  /** The user ticked "Save as a preset". */
  save: boolean;
}

export interface SetupController {
  /** Replaces the form values, e.g. when a preset is picked. */
  fill(values: StartTimerRequest): void;
  /** Shows or hides "Save as a preset"; hiding also unticks it. */
  setSaveAllowed(allowed: boolean): void;
}

export type Validation =
  | { ok: true; request: StartTimerRequest }
  | { ok: false; message: string; fields: Field[] };

const BLOCKS: Block[] = ["focus", "break"];

/** Keeps durations well inside Rust's `u32` seconds. */
const MAX_MINUTES = 999;
const MINUTE = 60;
const LARGE_STEP = 5 * MINUTE;

const DEFAULTS: Record<Block, number> = {
  focus: 50 * MINUTE,
  break: 10 * MINUTE,
};

function durationField(block: Block, label: string): string {
  return `
    <div class="duration" data-block="${block}">
      <label class="duration-label" for="duration-${block}">${label}</label>
      <div class="duration-control">
        <button type="button" class="stepper" data-block="${block}" data-step="-1"
          tabindex="-1" aria-label="Decrease ${label.toLowerCase()} by one minute">${icon("minus")}</button>
        <input id="duration-${block}" name="${block}" class="duration-input"
          type="text" inputmode="numeric" pattern="[0-9]{1,3}(:[0-9]{1,2})?" maxlength="6"
          autocomplete="off" spellcheck="false" role="spinbutton" aria-describedby="setup-hint"
          title="Type minutes or mm:ss. Use ↑ ↓ to adjust, Shift for 5 minutes."
          value="${formatDuration(DEFAULTS[block])}" />
        <button type="button" class="stepper" data-block="${block}" data-step="1"
          tabindex="-1" aria-label="Increase ${label.toLowerCase()} by one minute">${icon("plus")}</button>
      </div>
    </div>`;
}

export const SETUP_TEMPLATE = `
  <form class="setup" data-ref="setup" novalidate>
    <label class="setup-name">
      <span class="visually-hidden">Session name</span>
      <input name="name" type="text" maxlength="80" value="Study"
        placeholder="What are you studying?" autocomplete="off" spellcheck="false" />
    </label>
    <div class="setup-blocks">
      ${durationField("focus", "Focus")}
      ${durationField("break", "Break")}
    </div>
    <p class="setup-hint" id="setup-hint" aria-live="polite"></p>
    <label class="setup-save">
      <input type="checkbox" name="save" />
      <span>Save as a preset</span>
    </label>
    <button type="submit" class="button-primary">Start session</button>
  </form>
`;

/** Wires the setup form: live validation, steppers, and submit. */
export function bindSetup(
  form: HTMLFormElement,
  onStart: (request: StartTimerRequest, options: SetupOptions) => void,
  onChange?: (request: StartTimerRequest | null) => void,
): SetupController {
  const name = query<HTMLInputElement>(form, 'input[name="name"]');
  const inputs: Record<Block, HTMLInputElement> = {
    focus: query<HTMLInputElement>(form, 'input[name="focus"]'),
    break: query<HTMLInputElement>(form, 'input[name="break"]'),
  };
  const hint = query<HTMLElement>(form, ".setup-hint");
  const submit = query<HTMLButtonElement>(form, 'button[type="submit"]');
  const save = query<HTMLInputElement>(form, 'input[name="save"]');

  const update = (): Validation => {
    const result = validate(name.value, inputs.focus.value, inputs.break.value);
    const invalid = (field: Field): boolean =>
      !result.ok && result.fields.includes(field);

    name.setAttribute("aria-invalid", String(invalid("name")));
    for (const block of BLOCKS) {
      const input = inputs[block];
      input.setAttribute("aria-invalid", String(invalid(block)));
      input.closest(".duration")?.toggleAttribute("data-invalid", invalid(block));
      const seconds = parseDuration(input.value);
      if (seconds === null) {
        input.removeAttribute("aria-valuenow");
        input.removeAttribute("aria-valuetext");
      } else {
        input.setAttribute("aria-valuenow", String(seconds));
        input.setAttribute("aria-valuetext", describeSpan(seconds));
      }
    }

    if (result.ok) {
      const { focusSeconds, breakSeconds } = result.request;
      hint.textContent = `${describeSpan(focusSeconds + breakSeconds)} per cycle`;
      hint.dataset.tone = "info";
    } else {
      hint.textContent = result.message;
      hint.dataset.tone = "error";
    }
    submit.disabled = !result.ok;
    onChange?.(result.ok ? result.request : null);
    return result;
  };

  const step = (block: Block, direction: 1 | -1, large: boolean): void => {
    const input = inputs[block];
    input.value = formatDuration(
      stepDuration(parseDuration(input.value), direction, large),
    );
    update();
  };

  form.addEventListener("input", update);

  for (const block of BLOCKS) {
    const input = inputs[block];
    input.addEventListener("keydown", (event) => {
      if (event.key === "ArrowUp" || event.key === "ArrowDown") {
        event.preventDefault();
        step(block, event.key === "ArrowUp" ? 1 : -1, event.shiftKey);
      }
    });
    // Only digits and one ":" separator. Block typed characters up front, and
    // clean anything that still gets in (paste, drop, IME) after the fact.
    input.addEventListener("beforeinput", (event) => {
      if (event.data && /[^0-9:]/.test(event.data) && event.inputType.startsWith("insertText")) {
        event.preventDefault();
      }
    });
    input.addEventListener("input", () => {
      const cleaned = sanitizeDuration(input.value);
      if (cleaned !== input.value) {
        const caret = input.selectionStart ?? input.value.length;
        const kept = sanitizeDuration(input.value.slice(0, caret)).length;
        input.value = cleaned;
        input.setSelectionRange(kept, kept);
      }
    });
    input.addEventListener("blur", () => {
      const seconds = parseDuration(input.value);
      if (seconds !== null) {
        input.value = formatDuration(seconds);
      }
    });
  }

  for (const button of form.querySelectorAll<HTMLButtonElement>(".stepper")) {
    // Keep focus where it is so the steppers never steal it from the inputs.
    button.addEventListener("mousedown", (event) => event.preventDefault());
    button.addEventListener("click", (event) => {
      const block = button.dataset.block as Block;
      step(block, button.dataset.step === "1" ? 1 : -1, event.shiftKey);
    });
  }

  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const result = update();
    if (result.ok) {
      onStart(result.request, { save: !save.disabled && save.checked });
    }
  });

  update();

  return {
    fill(values: StartTimerRequest): void {
      name.value = values.name;
      inputs.focus.value = formatDuration(values.focusSeconds);
      inputs.break.value = formatDuration(values.breakSeconds);
      save.checked = false;
      update();
    },
    setSaveAllowed(allowed: boolean): void {
      save.disabled = !allowed;
      if (!allowed) {
        save.checked = false;
      }
      const label = save.closest<HTMLElement>(".setup-save");
      if (label) {
        label.hidden = !allowed;
      }
    },
  };
}

/** Basic checks for instant feedback; Rust revalidates authoritatively. */
export function validate(
  nameRaw: string,
  focusRaw: string,
  breakRaw: string,
): Validation {
  const fail = (message: string, fields: Field[]): Validation => ({
    ok: false,
    message,
    fields,
  });
  const name = nameRaw.trim();
  const focusSeconds = parseDuration(focusRaw);
  const breakSeconds = parseDuration(breakRaw);

  if (!name) {
    return fail("Give this session a name.", ["name"]);
  }
  if (focusSeconds === null) {
    return fail("Enter focus as minutes or mm:ss.", ["focus"]);
  }
  if (breakSeconds === null) {
    return fail("Enter break as minutes or mm:ss.", ["break"]);
  }
  if (focusSeconds === 0) {
    return fail("Focus must be longer than zero.", ["focus"]);
  }
  if (breakSeconds === 0) {
    return fail("Break must be longer than zero.", ["break"]);
  }
  if (focusSeconds <= breakSeconds) {
    return fail("Focus must be longer than the break.", ["focus", "break"]);
  }
  return { ok: true, request: { name, focusSeconds, breakSeconds } };
}

/**
 * Keeps only what a duration can contain: up to 3 minute digits, then an
 * optional ":" and up to 2 second digits. Letters and other symbols are dropped.
 */
export function sanitizeDuration(raw: string): string {
  const allowed = raw.replace(/[^0-9:]/g, "");
  const separator = allowed.indexOf(":");
  if (separator === -1) {
    return allowed.slice(0, 3);
  }
  const minutes = allowed.slice(0, separator).slice(0, 3);
  const seconds = allowed.slice(separator + 1).replace(/:/g, "").slice(0, 2);
  return `${minutes}:${seconds}`;
}

/** Accepts `m`, `mm` or `mm:ss` (up to 999 minutes); returns seconds. */
function parseDuration(raw: string): number | null {
  const match = /^(\d{1,3})(?::(\d{1,2}))?$/.exec(raw.trim());
  if (!match) {
    return null;
  }
  const minutes = Number(match[1]);
  const seconds = match[2] === undefined ? 0 : Number(match[2]);
  if (seconds > 59) {
    return null;
  }
  return minutes * MINUTE + seconds;
}

/** Steps to the next whole minute (or 5 minutes), never below one minute. */
function stepDuration(
  current: number | null,
  direction: 1 | -1,
  large: boolean,
): number {
  const size = large ? LARGE_STEP : MINUTE;
  const value = current ?? 0;
  if (direction > 0) {
    return Math.min(MAX_MINUTES * MINUTE, (Math.floor(value / size) + 1) * size);
  }
  if (value <= MINUTE) {
    return value;
  }
  return Math.max(MINUTE, (Math.ceil(value / size) - 1) * size);
}

export function formatDuration(total: number): string {
  const minutes = Math.floor(total / MINUTE);
  const seconds = total % MINUTE;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

function describeSpan(total: number): string {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / MINUTE);
  const seconds = total % MINUTE;
  const parts: string[] = [];
  if (hours) parts.push(`${hours} h`);
  if (minutes) parts.push(`${minutes} min`);
  if (seconds) parts.push(`${seconds} s`);
  return parts.join(" ") || "0 s";
}

function query<T extends Element>(root: ParentNode, selector: string): T {
  const element = root.querySelector<T>(selector);
  if (!element) {
    throw new Error(`Setup element ${selector} not found`);
  }
  return element;
}
