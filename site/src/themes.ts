// Copied from the app's tokens in ../../src/styles.css. Igui uses its default accent.
export const themes = [
  { id: "eos", name: "Eos", scheme: "dark", background: "#1b1420", card: "#251b2b", foreground: "#f4e6e1", muted: "#b39aa3", border: "#37293d", strong: "#5c465f", primary: "#f4a089", onPrimary: "#1b1420" },
  { id: "gruvbox", name: "Gruvbox", scheme: "dark", background: "#000000", card: "#1d2021", foreground: "#ebdbb2", muted: "#a89984", border: "#32302f", strong: "#665c54", primary: "#fabd2f", onPrimary: "#1d2021" },
  { id: "helios", name: "Helios", scheme: "light", background: "#f6f1e7", card: "#fffcf5", foreground: "#2b261d", muted: "#6e6555", border: "#e6ddcb", strong: "#c4b89f", primary: "#2b261d", onPrimary: "#f6f1e7" },
  { id: "igui", name: "Igui", scheme: "dark", background: "#060907", card: "#0e1511", foreground: "#e3eee4", muted: "#8a9f8f", border: "#22332a", strong: "#c9dccd", primary: "#b4e35b", onPrimary: "#060907" },
  { id: "kryeohs", name: "Kryeohs", scheme: "dark", background: "#161e19", card: "#29392f", foreground: "#dfe4cf", muted: "#8eaa9c", border: "#465840", strong: "#697c45", primary: "#9bae65", onPrimary: "#161e19" },
  { id: "selene", name: "Selene", scheme: "dark", background: "#11131a", card: "#191c25", foreground: "#e4e7f0", muted: "#9097a8", border: "#272b37", strong: "#454c5f", primary: "#e4e7f0", onPrimary: "#11131a" },
] as const;

/** Page tokens for each theme, applied while its radio button is checked. */
export const themeCss = themes
  .map(
    (theme) => `:root:has([name="theme"][value="${theme.id}"]:checked) {
  color-scheme: ${theme.scheme};
  --bg: ${theme.background};
  --panel: ${theme.card};
  --fg: ${theme.foreground};
  --muted: ${theme.muted};
  --rule: ${theme.border};
  --rail: color-mix(in oklab, ${theme.muted} 75%, ${theme.background});
  --rest: ${theme.id === "igui" ? theme.border : theme.strong};
  --active: ${theme.primary};
  --on-active: ${theme.onPrimary};
  --dark-icon: ${theme.scheme === "dark" ? "block" : "none"};
  --light-icon: ${theme.scheme === "light" ? "block" : "none"};
}`,
  )
  .join("\n");
