import "@fontsource/instrument-serif/400.css";
import "@fontsource/plus-jakarta-sans/500.css";
import "@fontsource/plus-jakarta-sans/600.css";
import "@fontsource/jetbrains-mono/500.css";
import "./styles/hud.css";

import React from "react";
import ReactDOM from "react-dom/client";
import { HudPill } from "./components/HudPill";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <HudPill />
  </React.StrictMode>,
);
