import { useSyncExternalStore } from "react";

/** Debajo de este alto, los widgets de las esquinas muestran menos (pasa el río). */
const CONSULTA = "(max-height: 820px)";

function suscribir(avisar: () => void) {
  const medios = window.matchMedia(CONSULTA);
  medios.addEventListener("change", avisar);
  return () => medios.removeEventListener("change", avisar);
}

/** `true` en pantallas bajas (ej. 1366×768). */
export function usePantallaBaja(): boolean {
  return useSyncExternalStore(suscribir, () => window.matchMedia(CONSULTA).matches);
}
