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
