/*
 * La isla de arriba del panel (v0.9.1): qué muestra en cada momento. Lo puro,
 * sin React, para poder probarlo.
 *
 * Manda lo más urgente: un gol de Boca (unos segundos), estar sin internet,
 * un evento que empieza en menos de 15 minutos y, si no, lo que suena o el
 * estado de la compu.
 */

import type { Ocurrencia } from "./tipos";

export interface Bateria {
  porcentaje: number;
  enchufada: boolean;
}

export interface ResumenCompu {
  /** De 0 a 100. */
  cpu: number;
  /** De 0 a 100. */
  memoria: number;
  bateria: Bateria | null;
}

export interface Sonando {
  titulo: string;
  artistas: string[];
  /** `false` si está en pausa. */
  sonando: boolean;
  donde: string | null;
}

/** Lo que devuelve el comando `estado_isla`: cada parte puede faltar. */
export interface EstadoIsla {
  compu: ResumenCompu | null;
  sonando: Sonando | null;
}

export type VistaIsla =
  | { tipo: "gol" }
  | { tipo: "sinRed" }
  | { tipo: "proximo"; titulo: string; minutos: number }
  | { tipo: "musica"; sonando: Sonando }
  | { tipo: "compu" };

/** Cuánto antes de un evento aparece en la isla. */
export const MINUTOS_ANTES = 15;

/** El primer evento con hora que empieza en los próximos 15 minutos (o recién empezó). */
export function proximoEvento(ocurrencias: Ocurrencia[], ahora: Date): { titulo: string; minutos: number } | null {
  let mejor: { titulo: string; minutos: number } | null = null;
  for (const o of ocurrencias) {
    if (o.evento.todoElDia) continue;
    const minutos = Math.ceil((new Date(o.inicio).getTime() - ahora.getTime()) / 60_000);
    if (minutos < 0 || minutos > MINUTOS_ANTES) continue;
    if (!mejor || minutos < mejor.minutos) mejor = { titulo: o.evento.titulo, minutos };
  }
  return mejor;
}

export function vistaIsla(datos: {
  ahora: Date;
  /** Hasta cuándo se festeja el último gol (ms), o null. */
  golHasta: number | null;
  enLinea: boolean;
  ocurrencias: Ocurrencia[];
  estado: EstadoIsla | null;
}): VistaIsla {
  if (datos.golHasta !== null && datos.ahora.getTime() < datos.golHasta) return { tipo: "gol" };
  if (!datos.enLinea) return { tipo: "sinRed" };
  const proximo = proximoEvento(datos.ocurrencias, datos.ahora);
  if (proximo) return { tipo: "proximo", ...proximo };
  const sonando = datos.estado?.sonando;
  if (sonando) return { tipo: "musica", sonando };
  return { tipo: "compu" };
}

/** "en 10 minutos", "en 1 minuto", "ahora". */
export function textoMinutos(minutos: number): string {
  if (minutos <= 0) return "ahora";
  return `en ${minutos} ${minutos === 1 ? "minuto" : "minutos"}`;
}
