import "./styles/hud.css";

import React from "react";
import ReactDOM from "react-dom/client";
import { HudPill } from "./components/HudPill";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <HudPill />
  </React.StrictMode>,
);
