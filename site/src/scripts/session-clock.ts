import {
  defaultSession,
  describeSession,
  dialMinutes,
  fitSession,
  type Session,
  type SessionText,
} from "../session";

/** Makes the session clock adjustable and keeps the page in step with it. */
export function startSessionClock() {
  const clock = document.querySelector<HTMLElement>("#session-clock");
  const dial = clock?.querySelector("svg");
  const focusInput = clock?.querySelector<HTMLInputElement>("[name=focus]");
  const restInput = clock?.querySelector<HTMLInputElement>("[name=rest]");
  if (!clock || !dial || !focusInput || !restInput) return;

  let session: Session = { ...defaultSession };

  const render = () => {
    const text = describeSession(session);
    for (const element of document.querySelectorAll<HTMLElement>("[data-session-text]")) {
      element.textContent = text[element.dataset.sessionText as SessionText];
    }

    clock.style.setProperty("--focus", String(session.focus));
    clock.style.setProperty("--rest-minutes", String(session.rest));
    focusInput.value = String(session.focus);
    focusInput.setAttribute("aria-valuetext", text.focusMinutes);
    restInput.max = String(Math.min(session.focus - 1, dialMinutes - session.focus));
    restInput.value = String(session.rest);
    restInput.setAttribute("aria-valuetext", text.breakMinutes);
  };

  const update = (wanted: Session, changed: keyof Session) => {
    const next = fitSession(wanted, changed);
    if (next.focus === session.focus && next.rest === session.rest) return;
    session = next;
    render();
    document.dispatchEvent(new CustomEvent<Session>("session-change", { detail: session }));
  };

  focusInput.addEventListener("input", () =>
    update({ ...session, focus: focusInput.valueAsNumber }, "focus"),
  );
  restInput.addEventListener("input", () =>
    update({ ...session, rest: restInput.valueAsNumber }, "rest"),
  );

  const minuteAt = (event: PointerEvent) => {
    const box = dial.getBoundingClientRect();
    const x = event.clientX - (box.left + box.width / 2);
    const y = event.clientY - (box.top + box.height / 2);
    const turns = Math.atan2(x, -y) / (2 * Math.PI);
    return ((turns + 1) % 1) * dialMinutes;
  };
  // Signed distance around the dial, so crossing the top doesn't jump an hour.
  const distance = (from: number, to: number) => {
    const half = dialMinutes / 2;
    return ((((to - from + half) % dialMinutes) + dialMinutes) % dialMinutes) - half;
  };

  dial.addEventListener("pointerdown", (event) => {
    if (event.button !== 0 || !(event.target instanceof Element)) return;
    if (!event.target.closest(".handle")) return;
    event.preventDefault();

    // The targets overlap when the break is short, so take the nearer handle.
    const start = { ...session };
    let previous = minuteAt(event);
    const toFocus = Math.abs(distance(previous, start.focus));
    const toRest = Math.abs(distance(previous, start.focus + start.rest));
    const changed: keyof Session = toFocus <= toRest ? "focus" : "rest";
    let wanted = start[changed];

    const move = (moved: PointerEvent) => {
      if (moved.pointerId !== event.pointerId) return;
      const current = minuteAt(moved);
      wanted += distance(previous, current);
      previous = current;
      update({ ...start, [changed]: wanted }, changed);
    };
    const stop = (ended: PointerEvent) => {
      if (ended.pointerId !== event.pointerId) return;
      dial.removeEventListener("pointermove", move);
      dial.removeEventListener("pointerup", stop);
      dial.removeEventListener("pointercancel", stop);
      clock.classList.remove("dragging");
    };

    dial.setPointerCapture(event.pointerId);
    dial.addEventListener("pointermove", move);
    dial.addEventListener("pointerup", stop);
    dial.addEventListener("pointercancel", stop);
    clock.classList.add("dragging");
  });

  // Stops a drag from scrolling the page. `touch-action` on the handles isn't
  // enough, since browsers don't all honour it inside an SVG.
  dial.addEventListener(
    "touchstart",
    (event) => {
      if (event.target instanceof Element && event.target.closest(".handle")) event.preventDefault();
    },
    { passive: false },
  );

  clock.classList.add("interactive");
  clock.querySelector(".title")?.toggleAttribute("hidden", true);
  clock.querySelector(".hint")?.toggleAttribute("hidden", false);
  clock.querySelector("[data-sliders]")?.toggleAttribute("hidden", false);
  render();
}
