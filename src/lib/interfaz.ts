/*
 * Cómo se ve el panel (v0.9.1, Ajustes > Interfaz). Un estilo es una
 * combinación de piezas (fondo, centro, orden de los widgets, letra...);
 * cualquier pieza se puede cambiar y entonces queda "Personalizado".
 * Rust valida y guarda (src-tauri/src/dominio/interfaz.rs).
 */

import type { IdOrden } from "./ordenes";

export type Fondo = "vidrio" | "cielo" | "negro";
export type Centro = "esferaRio" | "esferaLuz" | "nada";
export type EstiloWidgets = "sueltos" | "tarjetas";
export type Letra = "geist" | "fraunces";
export type Acento = "azul" | "violeta" | "verde" | "naranja" | "oro";
export type ModoBoca = "auto" | "siempre" | "nunca";

export interface Piezas {
  fondo: Fondo;
  centro: Centro;
  orden: IdOrden;
  widgets: EstiloWidgets;
  letra: Letra;
  acento: Acento;
  boca: ModoBoca;
  fotosBoca: boolean;
  isla: boolean;
  rio: boolean;
  movimiento: boolean;
}

export type IdEstilo = "esferaRio" | "boca" | "atmosfera";

export interface Interfaz extends Piezas {
  estilo: IdEstilo | "personalizado";
}

export interface Estilo {
  nombre: string;
  descripcion: string;
  piezas: Piezas;
}

const BASE: Piezas = {
  fondo: "vidrio",
  centro: "esferaRio",
  orden: "nova",
  widgets: "sueltos",
  letra: "geist",
  acento: "azul",
  boca: "auto",
  fotosBoca: true,
  isla: true,
  rio: true,
  movimiento: true,
};

export const ESTILOS: Record<IdEstilo, Estilo> = {
  esferaRio: {
    nombre: "Esfera y río",
    descripcion: "Vidrio oscuro, una esfera de partículas que se alimenta de un río y los widgets alrededor.",
    piezas: BASE,
  },
  boca: {
    nombre: "Día de Boca",
    descripcion: "Azul y oro todos los días, con tus fotos de fondo cambiando cada vez que abrís el panel.",
    piezas: { ...BASE, acento: "oro", boca: "siempre" },
  },
  atmosfera: {
    nombre: "Atmósfera",
    descripcion: "La de antes: un cielo que cambia con la hora, una esfera de luz y los widgets orbitándola.",
    piezas: { ...BASE, fondo: "cielo", centro: "esferaLuz", orden: "orbita", letra: "fraunces", rio: false },
  },
};

export const INTERFAZ_POR_DEFECTO: Interfaz = { estilo: "esferaRio", ...BASE };

/** Las piezas, sin el nombre del estilo. */
export function piezasDe(interfaz: Interfaz): Piezas {
  const { estilo: _, ...piezas } = interfaz;
  return piezas;
}

function iguales(a: Piezas, b: Piezas): boolean {
  return (Object.keys(a) as (keyof Piezas)[]).every((k) => a[k] === b[k]);
}

/** El estilo cuyas piezas son exactamente estas, o "personalizado". */
export function estiloDe(piezas: Piezas): Interfaz["estilo"] {
  const encontrado = (Object.keys(ESTILOS) as IdEstilo[]).find((id) => iguales(ESTILOS[id].piezas, piezas));
  return encontrado ?? "personalizado";
}

export function elegirEstilo(id: IdEstilo): Interfaz {
  return { estilo: id, ...ESTILOS[id].piezas };
}

/** Cambia una pieza; si queda igual a un estilo, toma su nombre. */
export function cambiarPieza<K extends keyof Piezas>(interfaz: Interfaz, pieza: K, valor: Piezas[K]): Interfaz {
  const piezas = { ...piezasDe(interfaz), [pieza]: valor };
  return { estilo: estiloDe(piezas), ...piezas };
}

/** Si es día de Boca según lo elegido y si juega hoy. */
export function bocaActivo(modo: ModoBoca, juegaHoy: boolean): boolean {
  return modo === "siempre" || (modo === "auto" && juegaHoy);
}
