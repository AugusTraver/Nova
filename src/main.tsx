import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/geist/index.css";
// Las de Atmósfera: el navegador baja los archivos solo si el estilo las usa.
import "@fontsource-variable/fraunces/index.css";
import "@fontsource-variable/instrument-sans/index.css";
import "@fontsource-variable/geist-mono/index.css";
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
