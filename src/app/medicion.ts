// Mediciones de rendimiento (v0.9, SPEC 8). Solo corren si Nova arrancó con
// NOVA_MEDIR=1 (lo decide Rust, src-tauri/src/medicion.rs): sin eso no se
// escucha nada ni se cuentan cuadros.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { resumirCuadros, textoCuadros } from "../lib/cuadros";
import { EVENTOS, enTauri } from "./puenteTauri";

/** Junta los momentos de cada cuadro durante `ms`. */
function contarCuadros(ms: number): Promise<number[]> {
  return new Promise((listo) => {
    const momentos: number[] = [];
    const inicio = performance.now();
    const paso = (t: number) => {
      momentos.push(t);
      if (t - inicio < ms) requestAnimationFrame(paso);
      else listo(momentos);
    };
    requestAnimationFrame(paso);
  });
}

async function medirApertura(): Promise<void> {
  // Dos cuadros: el primero es el que React prepara con el panel visible; el
  // segundo confirma que ya se pintó.
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  await invoke("medicion_pintado");
  const entrada = resumirCuadros(await contarCuadros(1200));
  if (entrada) await invoke("medicion_anotar", { texto: textoCuadros("animación de entrada", entrada) });
  const reposo = resumirCuadros(await contarCuadros(3000));
  if (reposo) await invoke("medicion_anotar", { texto: textoCuadros("esfera en reposo", reposo) });
}

export async function iniciarMedicion(): Promise<void> {
  if (!enTauri || !(await invoke<boolean>("medicion_activa"))) return;
  let midiendo = false;
  await listen(EVENTOS.abrir, () => {
    if (midiendo) return;
    midiendo = true;
    void medirApertura().finally(() => (midiendo = false));
  });
}
