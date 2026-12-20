import { defaultSession, formatClock, type Session } from "../session";

/** Opens Zen mode from its button or the Z key, as the app does. */
export function startZenMode() {
  const zen = document.querySelector<HTMLDialogElement>("#zen-mode");
  const clock = zen?.querySelector(".clock");
  const opener = document.querySelector<HTMLButtonElement>("[data-open-zen]");
  if (!zen || !clock || !opener) return;

  let focusSeconds = defaultSession.focus * 60;
  let timer: number | undefined;

  document.addEventListener("session-change", (event) => {
    focusSeconds = (event as CustomEvent<Session>).detail.focus * 60;
  });

  const open = () => {
    const startedAt = performance.now();
    const tick = () => {
      const elapsed = Math.floor((performance.now() - startedAt) / 1000);
      clock.textContent = formatClock(Math.max(focusSeconds - elapsed, 0));
    };
    tick();
    timer = window.setInterval(tick, 250);
    zen.showModal();
  };

  zen.addEventListener("close", () => window.clearInterval(timer));
  zen.addEventListener("click", () => zen.close());
  opener.addEventListener("click", open);
  opener.hidden = false;

  document.addEventListener("keydown", (event) => {
    if (event.key.toLowerCase() !== "z" || event.repeat) return;
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    if (zen.open) zen.close();
    else open();
  });
}
