/*
 * La matemática de los centros nuevos de v0.9.1 (Onda, Púlsar y Polvo). Lo
 * que se dibuja está en Centros.tsx; acá solo números, para poder testearlos.
 */

import type { EstadoEsfera } from "../store/panel";

/** Un generador de números pseudoaleatorios con semilla (siempre da lo mismo). */
export function azar(semilla: number): () => number {
  let s = semilla >>> 0 || 1;
  return () => {
    // xorshift32
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return (s >>> 0) / 4294967296;
  };
}

/** Cuánto se agita un centro según lo que hace Nova (0 en reposo, hasta ~1). */
export function agitacion(estado: EstadoEsfera, nivel: number): number {
  switch (estado) {
    case "escuchando":
    case "hablando":
      return 0.35 + Math.min(1, nivel) * 0.65;
    case "pensando":
      return 0.45;
    case "error":
      return 0.2;
    default:
      return 0.12;
  }
}

/**
 * Onda (Datamática): la altura de cada línea, de 0 a 1. Dos senos que se
 * cruzan, con más amplitud cuanto más se agita, y siempre un poquito vivas.
 */
export function alturasOnda(cantidad: number, t: number, agite: number): number[] {
  const alturas: number[] = [];
  for (let i = 0; i < cantidad; i++) {
    const x = i / Math.max(1, cantidad - 1);
    // Más alta al medio, se apaga en las puntas.
    const ventana = Math.sin(Math.PI * x) ** 1.4;
    const ola = 0.5 + 0.5 * Math.sin(x * 9 + t * 1.7) * Math.cos(x * 4 - t * 0.9);
    const altura = ventana * (0.08 + ola * (0.25 + agite * 0.7));
    alturas.push(Math.min(1, Math.max(0.02, altura)));
  }
  return alturas;
}

/**
 * Púlsar: el ancho de la franja (en fracción del ancho de su caja) a una
 * altura `y` de 0 a 1. Más ancha al medio y late con el tiempo.
 */
export function anchoPulsar(y: number, t: number, agite: number): number {
  const centro = Math.exp(-(((y - 0.5) / 0.28) ** 2));
  const latido = 0.75 + 0.25 * Math.sin(t * (2 + agite * 6) + y * 18);
  return Math.min(1, centro * latido * (0.18 + agite * 0.55));
}

export interface Mota {
  /** Posición de 0 a 1 en la caja. */
  x: number;
  y: number;
  /** Velocidad hacia los costados (fracción del ancho por segundo). */
  vx: number;
  tamano: number;
  fase: number;
}

/** Polvo (Horizonte, Foco): una franja de motas más densa al medio. */
export function crearPolvo(cantidad: number, semilla = 7): Mota[] {
  const r = azar(semilla);
  const motas: Mota[] = [];
  for (let i = 0; i < cantidad; i++) {
    // Suma de tres al azar: se junta al medio (casi una campana).
    const y = (r() + r() + r()) / 3;
    motas.push({ x: r(), y, vx: (r() - 0.5) * 0.012, tamano: 0.5 + r() * 1.3, fase: r() * Math.PI * 2 });
  }
  return motas;
}

/** Mueve una mota y la hace volver por el otro lado si se sale. */
export function moverMota(mota: Mota, delta: number, agite: number): void {
  mota.x += mota.vx * delta * (1 + agite * 3);
  if (mota.x < 0) mota.x += 1;
  if (mota.x > 1) mota.x -= 1;
}
