import { useCallback, useMemo, useState } from "react";
import {
  formatDuration,
  parseDuration,
  sanitizeDuration,
  stepDuration,
  validate,
  type Block,
  type Validation,
} from "./duration";
import type { StartTimerRequest } from "./timer.types";

interface Values {
  name: string;
  focus: string;
  break: string;
}

const DEFAULTS: Values = {
  name: "Study",
  focus: formatDuration(50 * 60),
  break: formatDuration(10 * 60),
};

export interface SetupForm {
  /** The raw text in each field. */
  values: Values;
  /** "Save as a preset" is ticked. */
  save: boolean;
  validation: Validation;
  setName(name: string): void;
  /** Sets a duration from typed text, dropping anything but digits and ":". */
  setDuration(block: Block, raw: string): void;
  /** Steps a duration by one minute, or five when `large`. */
  step(block: Block, direction: 1 | -1, large: boolean): void;
  /** Rewrites a valid duration as mm:ss, e.g. "5" becomes "05:00". */
  normalize(block: Block): void;
  setSave(save: boolean): void;
  /** Replaces the form values, e.g. when a preset is picked. */
  fill(values: StartTimerRequest): void;
  /** Starts over: an empty name and the default durations. */
  reset(): void;
}

/** The setup form's state. It lives above the form so presets can fill it. */
export function useSetupForm(): SetupForm {
  const [values, setValues] = useState(DEFAULTS);
  const [save, setSave] = useState(false);

  const validation = useMemo(
    () => validate(values.name, values.focus, values.break),
    [values],
  );

  const setName = useCallback((name: string) => {
    setValues((current) => ({ ...current, name }));
  }, []);

  const setDuration = useCallback((block: Block, raw: string) => {
    setValues((current) => ({ ...current, [block]: sanitizeDuration(raw) }));
  }, []);

  const step = useCallback((block: Block, direction: 1 | -1, large: boolean) => {
    setValues((current) => ({
      ...current,
      [block]: formatDuration(stepDuration(parseDuration(current[block]), direction, large)),
    }));
  }, []);

  const normalize = useCallback((block: Block) => {
    setValues((current) => {
      const seconds = parseDuration(current[block]);
      return seconds === null ? current : { ...current, [block]: formatDuration(seconds) };
    });
  }, []);

  const fill = useCallback((request: StartTimerRequest) => {
    setValues({
      name: request.name,
      focus: formatDuration(request.focusSeconds),
      break: formatDuration(request.breakSeconds),
    });
    setSave(false);
  }, []);

  const reset = useCallback(() => {
    setValues({ ...DEFAULTS, name: "" });
    setSave(false);
  }, []);

  return { values, save, validation, setName, setDuration, step, normalize, setSave, fill, reset };
}
