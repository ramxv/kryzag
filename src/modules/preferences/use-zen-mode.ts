import { useCallback, useEffect, useRef, useState } from "react";
import { setWindowFullscreen } from "./window.api";

/** How long revealed controls stay visible in Zen mode after activity. */
const REVEAL_MS = 3000;

interface ZenModeOptions {
  enabled: boolean;
  /** A session is on screen (anything but the setup form). */
  sessionShown: boolean;
  onToggle(): void;
}

/**
 * Zen mode's behaviour around the view: the window goes fullscreen while Zen
 * is on and a session is shown, and Z toggles Zen. Returns whether the
 * controls are revealed: activity shows them for a few seconds. The timer
 * itself is never affected.
 */
export function useZenMode({ enabled, sessionShown, onToggle }: ZenModeOptions): boolean {
  const [revealed, setRevealed] = useState(false);
  const hideTimer = useRef<number | undefined>(undefined);
  const fullscreen = useRef(false);

  const reveal = useCallback(() => {
    setRevealed(true);
    window.clearTimeout(hideTimer.current);
    hideTimer.current = window.setTimeout(() => setRevealed(false), REVEAL_MS);
  }, []);

  useEffect(() => {
    const wanted = enabled && sessionShown;
    if (wanted === fullscreen.current) {
      return;
    }
    fullscreen.current = wanted;
    setWindowFullscreen(wanted).catch((error: unknown) => {
      console.error("Could not change fullscreen", error);
    });
  }, [enabled, sessionShown]);

  useEffect(() => {
    if (!enabled) {
      return;
    }
    reveal();
    window.addEventListener("pointermove", reveal);
    window.addEventListener("pointerdown", reveal);
    window.addEventListener("keydown", reveal);
    return () => {
      window.removeEventListener("pointermove", reveal);
      window.removeEventListener("pointerdown", reveal);
      window.removeEventListener("keydown", reveal);
      window.clearTimeout(hideTimer.current);
    };
  }, [enabled, reveal]);

  useEffect(() => {
    if (!sessionShown) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent): void => {
      const target = event.target;
      const typing =
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        target instanceof HTMLSelectElement;
      const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
      if (!typing && plain && event.key.toLowerCase() === "z") {
        event.preventDefault();
        onToggle();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [sessionShown, onToggle]);

  return revealed;
}
