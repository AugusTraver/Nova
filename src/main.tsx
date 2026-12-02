import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/fraunces/full.css";
import "@fontsource-variable/fraunces/full-italic.css";
import "@fontsource-variable/instrument-sans/index.css";
import { App } from "./app/App";
import { iniciarMedicion } from "./app/medicion";
import "./index.css";

// v0.9: solo hace algo si Nova arrancó con NOVA_MEDIR=1.
void iniciarMedicion().catch(() => {});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
