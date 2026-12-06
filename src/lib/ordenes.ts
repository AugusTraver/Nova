/*
 * Dónde va cada widget (v0.9.1). El panel tiene zonas fijas alrededor de la
 * esfera y cada "orden" dice qué widgets van en cada zona, de arriba abajo.
 * Se elige en Ajustes > Interfaz; después cada widget se puede arrastrar.
 */

import type { IdWidget } from "./tipos";

export type Zona =
  | "arribaCentro"
  | "izquierdaArriba"
  | "izquierdaAbajo"
  | "derechaArriba"
  | "derechaAbajo"
  | "abajoCentro"
  /** Una tira a lo ancho, al pie. */
  | "pie";

export type IdOrden = "nova" | "esquinas" | "orbita" | "tablero" | "horizonte" | "lateral" | "foco";

export interface Orden {
  nombre: string;
  descripcion: string;
  zonas: Partial<Record<Zona, IdWidget[]>>;
}

export const ORDENES: Record<IdOrden, Orden> = {
  nova: {
    nombre: "Por lo que mirás primero",
    descripcion:
      "El saludo arriba, al medio. A la izquierda lo de hoy (agenda y pendientes), a la derecha la facu, Boca y las noticias.",
    zonas: {
      arribaCentro: ["resumen"],
      izquierdaArriba: ["calendario"],
      izquierdaAbajo: ["responsabilidades"],
      derechaArriba: ["facu"],
      derechaAbajo: ["futbol", "noticias"],
    },
  },
  esquinas: {
    nombre: "Esquinas",
    descripcion: "Un grupo en cada esquina: el saludo y Boca, los pendientes y las noticias, la agenda y la facu.",
    zonas: {
      izquierdaArriba: ["resumen", "futbol"],
      derechaArriba: ["responsabilidades", "noticias"],
      izquierdaAbajo: ["calendario"],
      derechaAbajo: ["facu"],
    },
  },
  orbita: {
    nombre: "Órbita",
    descripcion: "El de Atmósfera: los widgets rodean la esfera en arco y las noticias van al pie.",
    zonas: {
      arribaCentro: ["resumen"],
      izquierdaArriba: ["calendario"],
      izquierdaAbajo: ["facu"],
      derechaArriba: ["futbol"],
      derechaAbajo: ["responsabilidades"],
      abajoCentro: ["noticias"],
    },
  },
  tablero: {
    nombre: "Tablero",
    descripcion: "Como un tablero de mando: la agenda y la facu a la izquierda, Boca y los pendientes a la derecha y las noticias al pie.",
    zonas: {
      arribaCentro: ["resumen"],
      izquierdaArriba: ["calendario"],
      izquierdaAbajo: ["facu"],
      derechaArriba: ["futbol"],
      derechaAbajo: ["responsabilidades"],
      pie: ["noticias"],
    },
  },
  horizonte: {
    nombre: "Horizonte",
    descripcion: "El saludo a la izquierda y la agenda, la facu y los pendientes en columnas arriba; Boca y las noticias debajo.",
    zonas: {
      izquierdaArriba: ["resumen"],
      arribaCentro: ["calendario", "facu", "responsabilidades"],
      abajoCentro: ["futbol", "noticias"],
    },
  },
  lateral: {
    nombre: "Lateral",
    descripcion: "Nova en una columna a la izquierda. A la derecha el saludo, después la agenda, la facu y los pendientes en columnas y al pie Boca y las noticias.",
    zonas: {
      arribaCentro: ["resumen"],
      derechaArriba: ["calendario", "facu", "responsabilidades"],
      derechaAbajo: ["futbol", "noticias"],
    },
  },
  foco: {
    nombre: "Foco",
    descripcion: "La barra arriba como un buscador; la agenda, la facu, los pendientes y Boca en una fila al pie y las noticias debajo.",
    zonas: {
      izquierdaArriba: ["resumen"],
      abajoCentro: ["calendario", "facu", "responsabilidades", "futbol"],
      pie: ["noticias"],
    },
  },
};

export const ZONAS: Zona[] = ["arribaCentro", "izquierdaArriba", "izquierdaAbajo", "derechaArriba", "derechaAbajo", "abajoCentro", "pie"];

export function esOrden(valor: unknown): valor is IdOrden {
  return typeof valor === "string" && valor in ORDENES;
}

/** En qué zona quedó un widget con ese orden. */
export function zonaDe(orden: IdOrden, widget: IdWidget): Zona | null {
  for (const zona of ZONAS) if (ORDENES[orden].zonas[zona]?.includes(widget)) return zona;
  return null;
}
