import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/app";
import "./styles.css";

const root = document.querySelector<HTMLElement>("#app");
if (!root) {
  throw new Error("Kryzag root element #app not found");
}

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
