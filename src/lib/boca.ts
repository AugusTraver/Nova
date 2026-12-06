/*
 * El día de Boca (v0.9.1): los días que juega, el panel pasa a azul y oro
 * con tus fotos de fondo (una distinta cada vez que lo abrís).
 */

import { esHoy } from "./futbol";
import type { VistaFutbol } from "./tipos";

/** Juega hoy, está jugando o jugó hoy. */
export function esDiaDeBoca(vista: VistaFutbol | null, ahora: Date): boolean {
  const boca = vista?.equipos.find((e) => e.clave === "boca");
  if (!boca) return false;
  if (boca.enVivo) return true;
  return [boca.proximo, boca.ultimo].some((p) => p !== null && esHoy(p.fecha, ahora));
}

/** La foto que toca en esta apertura y lo que queda guardado para la próxima. */
export function siguienteFoto(guardado: number, cantidad: number): { indice: number; proximo: number } {
  if (cantidad <= 0) return { indice: -1, proximo: 0 };
  const indice = (((Number.isFinite(guardado) ? Math.floor(guardado) : 0) % cantidad) + cantidad) % cantidad;
  return { indice, proximo: (indice + 1) % cantidad };
}
