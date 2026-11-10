import { isAppError } from "../../shared/types/app-error";
import { listSessions } from "./history.api";
import type { SessionSummary } from "./history.types";

export const HISTORY_TEMPLATE = `
  <section class="history" data-ref="history" aria-label="Past study sessions">
    <p class="sidebar-empty history-empty" hidden>No saved sessions yet. Sessions you save appear here.</p>
    <ol class="history-list"></ol>
    <p class="history-error" role="alert"></p>
  </section>
`;

export interface HistoryView {
  /** Reloads the saved sessions, newest first. */
  refresh(): Promise<void>;
}

/** History of saved study sessions, shown in the sidebar. */
export function mountHistory(section: HTMLElement): HistoryView {
  const list = query<HTMLOListElement>(section, ".history-list");
  const empty = query<HTMLElement>(section, ".history-empty");
  const error = query<HTMLElement>(section, ".history-error");

  return {
    refresh: async (): Promise<void> => {
      error.textContent = "";
      try {
        const sessions = await listSessions();
        empty.hidden = sessions.length > 0;
        list.replaceChildren(...sessions.map(row));
      } catch (failure: unknown) {
        list.replaceChildren();
        empty.hidden = true;
        error.textContent = isAppError(failure)
          ? failure.message
          : "Could not load your history.";
      }
    },
  };
}

function row(session: SessionSummary): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "history-item";

  const head = document.createElement("div");
  head.className = "history-item-head";
  const name = document.createElement("span");
  name.className = "history-name";
  name.textContent = session.name;
  const status = document.createElement("span");
  status.className = "history-status";
  status.dataset.completed = String(session.completed);
  status.textContent = session.completed ? "Completed" : "Incomplete";
  head.append(name, status);

  const when = document.createElement("time");
  when.className = "history-when";
  when.dateTime = session.startedAt;
  when.textContent = formatDate(session.startedAt);

  const details = document.createElement("p");
  details.className = "history-details";
  const cycles = `${session.completedCycles} ${session.completedCycles === 1 ? "cycle" : "cycles"}`;
  details.textContent = [
    `${span(session.focusSeconds)} / ${span(session.breakSeconds)}`,
    cycles,
    `${span(session.focusTimeSeconds)} focused`,
  ].join(" · ");

  item.append(head, when, details);
  return item;
}

/** Local date and time, e.g. "Mon, Nov 10, 12:03 PM". */
function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  return date.toLocaleString(undefined, {
    weekday: "short",
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
  });
}

/** Compact duration: "25 min", "1 h 40 min", "20 s". */
function span(total: number): string {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  const parts: string[] = [];
  if (hours) parts.push(`${hours} h`);
  if (minutes) parts.push(`${minutes} min`);
  if (seconds && !hours) parts.push(`${seconds} s`);
  return parts.join(" ") || "0 s";
}

function query<T extends Element>(root: ParentNode, selector: string): T {
  const element = root.querySelector<T>(selector);
  if (!element) {
    throw new Error(`History element ${selector} not found`);
  }
  return element;
}
