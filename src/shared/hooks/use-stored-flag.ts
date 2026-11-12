import { useCallback, useState } from "react";

/**
 * A boolean remembered in localStorage (best effort). For per-device view
 * conveniences such as a collapsed sidebar; real preferences live in Rust.
 */
export function useStoredFlag(key: string): [boolean, () => void] {
  const [value, setValue] = useState(() => {
    try {
      return window.localStorage.getItem(key) === "true";
    } catch {
      return false;
    }
  });

  const toggle = useCallback(() => {
    setValue((current) => {
      const next = !current;
      try {
        window.localStorage.setItem(key, String(next));
      } catch {
        // Not remembered; the toggle still works for this run.
      }
      return next;
    });
  }, [key]);

  return [value, toggle];
}
