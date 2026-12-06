/*
 * La matemática de Nova (esfera y río), sin nada de dibujo: se puede probar sola.
 *
 * - La esfera son puntos repartidos parejo sobre una esfera (espiral de
 *   Fibonacci). En reposo se sueltan y forman una nube; al hablar se arma.
 * - El río son partículas que corren de izquierda a derecha de borde a borde.
 *   Por la izquierda se angostan hacia la esfera y entran (se apagan: ella las
 *   absorbe); por la derecha nacen de ella y se van abriendo.
 */

import type { EstadoEsfera } from "../store/panel";

export interface PuntoEsfera {
  /** Posición sobre la esfera unidad. */
  x: number;
  y: number;
  z: number;
  /** Tamaño en px (antes de la profundidad). */
  tam: number;
  /** Fase propia (para que no se muevan todos juntos). */
  fase: number;
  /** Qué tan lejos queda cuando está suelta (0 a 1). */
  soltura: number;
  /** Usa el segundo color. */
  segundo: boolean;
}

export interface GotaRio {
  /** Posición horizontal en px. */
  x: number;
  /** Desvío vertical (gaussiano, más o menos entre -1 y 1). */
  desvio: number;
  /** Velocidad propia (multiplica a la base). */
  velocidad: number;
  tam: number;
  /** Brillo propio (0 a 1). */
  brillo: number;
  fase: number;
  segundo: boolean;
}

/** Un número al azar entre 0 y 1 (inyectable en los tests). */
export type Azar = () => number;

/** Más o menos gaussiano entre -1 y 1: la mayoría cerca del centro. */
export function desvioGaussiano(azar: Azar): number {
  return (azar() + azar() + azar() - 1.5) / 1.5;
}

/** Puntos parejos sobre la esfera. Los del primer color van primero (se dibujan en tandas). */
export function crearEsfera(cantidad: number, azar: Azar = Math.random): PuntoEsfera[] {
  const puntos: PuntoEsfera[] = [];
  for (let i = 0; i < cantidad; i++) {
    const y = 1 - (2 * (i + 0.5)) / cantidad;
    const r = Math.sqrt(1 - y * y);
    const angulo = i * 2.39996; // ángulo de oro
    puntos.push({
      x: Math.cos(angulo) * r,
      y,
      z: Math.sin(angulo) * r,
      tam: azar() * 1.2 + 1,
      fase: azar() * Math.PI * 2,
      soltura: azar(),
      segundo: azar() < 0.4,
    });
  }
  return puntos.sort((a, b) => Number(a.segundo) - Number(b.segundo));
}

export function crearRio(cantidad: number, ancho: number, azar: Azar = Math.random): GotaRio[] {
  const gotas: GotaRio[] = [];
  for (let i = 0; i < cantidad; i++) {
    gotas.push({
      x: azar() * ancho,
      desvio: desvioGaussiano(azar),
      velocidad: 0.9 + azar() * 1.1,
      tam: azar() * 1.3 + 0.9,
      brillo: azar(),
      fase: azar() * Math.PI * 2,
      segundo: azar() < 0.35,
    });
  }
  return gotas.sort((a, b) => Number(a.segundo) - Number(b.segundo));
}

/** Acerca `actual` a `objetivo` de forma suave e independiente de los cuadros por segundo. */
export function acercar(actual: number, objetivo: number, velocidad: number, delta: number): number {
  return actual + (objetivo - actual) * (1 - Math.exp(-velocidad * delta));
}

/**
 * Cuánto se angosta el río según la distancia (horizontal) al centro de la esfera:
 * 0 justo en su borde (entra o sale en un punto), 1 lejos.
 */
export function embudo(distancia: number, radio: number): number {
  const t = Math.min(1, Math.max(0, (distancia - radio * 0.85) / (radio * 2.4)));
  return t ** 0.8;
}

/**
 * Medio ancho del río en px. Fino en reposo; mientras habla se ensancha
 * (`ensanche` de 0 a 1), más hacia los bordes de la pantalla.
 */
export function anchoRio(lejos: number, angosto: number, ensanche: number): number {
  return (2 + 5 * lejos + ensanche * (10 + 28 * lejos)) * (0.15 + 0.85 * angosto);
}

/** Visibilidad de una gota según la distancia al centro: adentro de la esfera se apaga. */
export function alfaAbsorcion(distancia: number, radio: number): number {
  return Math.min(1, Math.max(0, (distancia - radio * 0.55) / (radio * 0.4)));
}

/** Tamaño de la esfera según la pantalla: grande, pero sin pisar los widgets. */
export function radioEsfera(ancho: number, alto: number): number {
  return Math.round(Math.min(130, Math.max(64, Math.min(alto * 0.13, ancho * 0.085))));
}

/** Hacia dónde va cada parte de la animación según el estado de Nova. */
export interface Metas {
  /** 0 = nube suelta, 1 = esfera armada. */
  forma: number;
  /** 0 = río fino, 1 = río ancho. */
  ensanche: number;
  /** Multiplica la velocidad del río. */
  ritmo: number;
}

export function metasSegun(estado: EstadoEsfera, nivel: number): Metas {
  switch (estado) {
    case "hablando":
      return { forma: 1, ensanche: 1, ritmo: 1.4 };
    case "pensando":
      return { forma: 0.65, ensanche: 0.35, ritmo: 2.2 };
    case "escuchando":
      // Mientras le hablás, la nube se va juntando con tu voz.
      return { forma: Math.min(0.8, 0.25 + nivel * 0.9), ensanche: Math.min(0.6, nivel), ritmo: 1.1 };
    case "error":
    case "reposo":
      return { forma: 0, ensanche: 0, ritmo: 1 };
  }
}

/**
 * Tamaño de una foto del día de Boca. Si al alto de la pantalla no llega a
 * cubrir casi todo el ancho (las verticales), va a un costado.
 */
export function ubicarFoto(
  anchoFoto: number,
  altoFoto: number,
  anchoPantalla: number,
  altoPantalla: number,
): { costado: false } | { costado: true; ancho: number } {
  const anchoAlAlto = altoPantalla * (anchoFoto / altoFoto);
  if (anchoAlAlto >= anchoPantalla * 0.9) return { costado: false };
  return { costado: true, ancho: Math.round(Math.max(anchoAlAlto * 1.15, 560)) };
}
