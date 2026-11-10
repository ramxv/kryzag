import { startApp } from "./app/app";

window.addEventListener("DOMContentLoaded", () => {
  const root = document.querySelector<HTMLElement>("#app");
  if (!root) {
    throw new Error("Kryos root element #app not found");
  }
  startApp(root).catch((error: unknown) => {
    console.error("Kryos failed to start", error);
  });
});
