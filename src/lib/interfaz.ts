/*
 * Cómo se ve el panel (v0.9.1, Ajustes > Interfaz). Un estilo es una
 * combinación de piezas (fondo, centro, orden de los widgets, letra...);
 * cualquier pieza se puede cambiar y entonces queda "Personalizado".
 * Rust valida y guarda (src-tauri/src/dominio/interfaz.rs).
 */

import type { IdOrden } from "./ordenes";

export type Fondo = "vidrio" | "cielo" | "negro" | "reticula" | "plano";
export type Centro = "esferaRio" | "esferaLuz" | "reactor" | "onda" | "pulsar" | "polvo" | "nada";
export type EstiloWidgets = "sueltos" | "tarjetas" | "paneles";
export type Letra = "geist" | "fraunces" | "mono";
export type Acento = "azul" | "violeta" | "verde" | "naranja" | "oro" | "cian" | "blanco";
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

export type IdEstilo =
  | "esferaRio"
  | "boca"
  | "atmosfera"
  | "jarvis"
  | "combinacion"
  | "datamatica"
  | "plano"
  | "pulsar"
  | "horizonte"
  | "lateral"
  | "foco";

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
  jarvis: {
    nombre: "Jarvis",
    descripcion: "Un tablero de película: retícula oscura, un reactor de luz cian en el medio y paneles con letra mono.",
    piezas: { ...BASE, fondo: "reticula", centro: "reactor", orden: "tablero", widgets: "paneles", letra: "mono", acento: "cian", rio: false },
  },
  combinacion: {
    nombre: "Combinación",
    descripcion: "Vidrio oscuro con la esfera de luz azul en el medio y los widgets en tablero alrededor.",
    piezas: { ...BASE, centro: "esferaLuz", orden: "tablero", rio: false },
  },
  datamatica: {
    nombre: "Datamática",
    descripcion: "Negro y blanco, todo en letra mono, con Nova como una onda de líneas que se mueve con la voz.",
    piezas: { ...BASE, fondo: "negro", centro: "onda", orden: "tablero", widgets: "paneles", letra: "mono", acento: "blanco", rio: false },
  },
  plano: {
    nombre: "Plano",
    descripcion: "Azul de plano técnico con su retícula, un reactor claro en el centro y paneles finos.",
    piezas: { ...BASE, fondo: "plano", centro: "reactor", orden: "tablero", widgets: "paneles", acento: "blanco", rio: false },
  },
  pulsar: {
    nombre: "Púlsar",
    descripcion: "Negro puro y una franja de luz vertical que late cuando escucha o habla.",
    piezas: { ...BASE, fondo: "negro", centro: "pulsar", orden: "tablero", acento: "blanco", rio: false },
  },
  horizonte: {
    nombre: "Horizonte",
    descripcion: "Los widgets en columnas arriba y Nova como una franja de polvo de luz abajo, sobre la barra.",
    piezas: { ...BASE, centro: "polvo", orden: "horizonte", acento: "naranja", rio: false },
  },
  lateral: {
    nombre: "Lateral",
    descripcion: "Nova en una columna a la izquierda, con lo que dice y la barra; los widgets ocupan el resto.",
    piezas: { ...BASE, centro: "nada", orden: "lateral", rio: false },
  },
  foco: {
    nombre: "Foco",
    descripcion: "Como un buscador: la barra arriba, al medio, bajo una nube de luz, y los widgets en tarjetas al pie.",
    piezas: { ...BASE, centro: "polvo", orden: "foco", widgets: "tarjetas", rio: false },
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
