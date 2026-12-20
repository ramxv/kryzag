import type { Session } from "../session";

/** Turns the first example row into the visitor's session once they set one. */
export function followSessionInHistory() {
  const row = document.querySelector<HTMLElement>("#session-row");
  const name = row?.querySelector(".name");
  const date = row?.querySelector("time");
  if (!row || !name || !date) return;

  document.addEventListener("session-change", (event) => {
    const { focus, rest } = (event as CustomEvent<Session>).detail;
    const today = new Date();
    const pad = (value: number) => String(value).padStart(2, "0");

    name.textContent = "Your session";
    date.textContent = "Today";
    date.dateTime = `${today.getFullYear()}-${pad(today.getMonth() + 1)}-${pad(today.getDate())}`;
    row.style.setProperty("--focus", String(focus));
    row.style.setProperty("--rest-minutes", String(rest));
  });
}
