export interface Tabs {
  select(id: string): void;
  current(): string;
}

/**
 * Wires an ARIA tab list. Each `[role="tab"]` needs `data-tab` and
 * `aria-controls` pointing at its panel. Arrow keys, Home and End move
 * between tabs; `onSelect` runs whenever the selected tab changes.
 */
export function bindTabs(
  tablist: HTMLElement,
  onSelect: (id: string) => void,
): Tabs {
  const tabs = Array.from(
    tablist.querySelectorAll<HTMLButtonElement>('[role="tab"]'),
  );
  if (tabs.length === 0) {
    throw new Error("Tab list has no tabs");
  }
  const panel = (tab: HTMLButtonElement): HTMLElement => {
    const id = tab.getAttribute("aria-controls") ?? "";
    const element = document.getElementById(id);
    if (!element) {
      throw new Error(`Tab panel #${id} not found`);
    }
    return element;
  };

  let active = tabs.find((tab) => tab.getAttribute("aria-selected") === "true") ?? tabs[0];

  const show = (next: HTMLButtonElement, focus: boolean): void => {
    for (const tab of tabs) {
      const selected = tab === next;
      tab.setAttribute("aria-selected", String(selected));
      tab.tabIndex = selected ? 0 : -1;
      panel(tab).hidden = !selected;
    }
    if (focus) {
      next.focus();
    }
    const changed = next !== active;
    active = next;
    if (changed) {
      onSelect(next.dataset.tab ?? "");
    }
  };

  for (const tab of tabs) {
    tab.addEventListener("click", () => show(tab, false));
    tab.addEventListener("keydown", (event) => {
      const index = tabs.indexOf(tab);
      const target =
        event.key === "ArrowRight"
          ? tabs[(index + 1) % tabs.length]
          : event.key === "ArrowLeft"
            ? tabs[(index - 1 + tabs.length) % tabs.length]
            : event.key === "Home"
              ? tabs[0]
              : event.key === "End"
                ? tabs[tabs.length - 1]
                : null;
      if (target) {
        event.preventDefault();
        show(target, true);
      }
    });
  }

  show(active, false);

  return {
    select: (id) => {
      const tab = tabs.find((candidate) => candidate.dataset.tab === id);
      if (tab) {
        show(tab, false);
      }
    },
    current: () => active.dataset.tab ?? "",
  };
}
