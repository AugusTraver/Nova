// Moverse entre pestañas con el teclado (patrón "tabs" de WAI-ARIA):
// flechas para el costado (dan la vuelta), Inicio y Fin para los extremos.

/** A qué pestaña ir con una tecla, o `null` si la tecla no mueve nada. */
export function pestanaPorTecla(tecla: string, actual: number, cantidad: number): number | null {
  if (cantidad <= 0) return null;
  switch (tecla) {
    case "ArrowRight":
    case "ArrowDown":
      return (actual + 1) % cantidad;
    case "ArrowLeft":
    case "ArrowUp":
      return (actual - 1 + cantidad) % cantidad;
    case "Home":
      return 0;
    case "End":
      return cantidad - 1;
    default:
      return null;
  }
}

/**
 * Q y E cambian de pestaña desde cualquier lado de Ajustes (como en los
 * juegos), salvo mientras se escribe en un campo.
 */
export function pestanaPorAtajo(tecla: string, actual: number, cantidad: number): number | null {
  if (cantidad <= 0) return null;
  const t = tecla.toLowerCase();
  if (t === "e") return (actual + 1) % cantidad;
  if (t === "q") return (actual - 1 + cantidad) % cantidad;
  return null;
}

/** La opción anterior o siguiente de un selector `◀ valor ▶` (no da la vuelta). */
export function opcionVecina<T>(opciones: readonly T[], actual: T, paso: -1 | 1): T {
  const i = opciones.indexOf(actual);
  const destino = Math.min(opciones.length - 1, Math.max(0, (i < 0 ? 0 : i) + paso));
  return opciones[destino];
}
