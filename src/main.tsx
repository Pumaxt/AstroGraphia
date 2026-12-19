import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

const appearance = window.matchMedia("(prefers-color-scheme: light)");
function applyTheme() {
  document.documentElement.dataset.theme = appearance.matches ? "celestial-dawn" : "deep-space";
}
applyTheme();
appearance.addEventListener("change", applyTheme);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);

