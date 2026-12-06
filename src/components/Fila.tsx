import type { KeyboardEvent, ReactNode } from "react";
import { opcionVecina } from "../lib/pestanas";

/*
 * Filas de Ajustes (v0.9.1): el nombre a la izquierda y el valor a la
 * derecha, con `◀ valor ▶` para las opciones cortas. La fila con el mouse o
 * el foco se resalta, y su `ayuda` aparece en el panel de la derecha
 * (Ajustes lee `data-ayuda`).
 */

export interface Opcion<T> {
  valor: T;
  texto: string;
}

interface FilaProps {
  titulo: string;
  /** Lo que explica el panel de la derecha. */
  ayuda: string;
  children: ReactNode;
}

export function Fila({ titulo, ayuda, children }: FilaProps) {
  return (
    <div
      data-ayuda={ayuda}
      data-titulo={titulo}
      className="fila-ajuste grid min-h-12 grid-cols-[minmax(0,1fr)_minmax(0,17rem)] items-center gap-4 rounded-lg px-4"
    >
      <span className="truncate text-[15px] font-medium">{titulo}</span>
      <div className="flex justify-end">{children}</div>
    </div>
  );
}

/** El título de un grupo de filas. */
export function GrupoFilas({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-1">
      <h3 className="mb-1 px-4 text-[13px] font-medium text-tinta-2">{titulo}</h3>
      {children}
    </section>
  );
}

interface SelectorProps<T> {
  /** Para lectores de pantalla ("Fondo"). */
  etiqueta: string;
  opciones: readonly Opcion<T>[];
  valor: T;
  alCambiar: (valor: T) => void;
}

/**
 * `◀ valor ▶` con una marquita por opción debajo. Las flechas del teclado
 * también cambian el valor cuando tiene el foco. No da la vuelta en las puntas.
 */
export function Selector<T>({ etiqueta, opciones, valor, alCambiar }: SelectorProps<T>) {
  const valores = opciones.map((o) => o.valor);
  const indice = Math.max(0, valores.indexOf(valor));
  const mover = (paso: -1 | 1) => {
    const nuevo = opcionVecina(valores, valor, paso);
    if (nuevo !== valor) alCambiar(nuevo);
  };
  const alTeclear = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "ArrowLeft") mover(-1);
    else if (e.key === "ArrowRight") mover(1);
    else return;
    e.preventDefault();
  };
  const flecha = "grid h-9 w-9 shrink-0 place-items-center rounded-md text-tinta-2 transition-colors duration-150 hover:bg-tinta-4 hover:text-tinta disabled:opacity-25 disabled:hover:bg-transparent";

  return (
    <div
      role="group"
      aria-label={etiqueta}
      tabIndex={0}
      onKeyDown={alTeclear}
      className="flex w-full items-center gap-1 rounded-lg outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-acento"
    >
      <button type="button" tabIndex={-1} aria-label="Anterior" disabled={indice === 0} onClick={() => mover(-1)} className={flecha}>
        <Flecha izquierda />
      </button>
      <div className="flex min-w-0 flex-1 flex-col items-center gap-1.5">
        <span aria-live="polite" className="truncate text-[14px] font-medium">
          {opciones[indice]?.texto}
        </span>
        <span aria-hidden className="flex w-full max-w-36 gap-1">
          {opciones.map((o, i) => (
            <i key={String(o.valor)} className={`h-[2px] flex-1 rounded-full ${i === indice ? "bg-tinta" : "bg-tinta-4"}`} />
          ))}
        </span>
      </div>
      <button
        type="button"
        tabIndex={-1}
        aria-label="Siguiente"
        disabled={indice === opciones.length - 1}
        onClick={() => mover(1)}
        className={flecha}
      >
        <Flecha />
      </button>
    </div>
  );
}

const SI_NO: Opcion<boolean>[] = [
  { valor: false, texto: "No" },
  { valor: true, texto: "Sí" },
];

/** Un selector de dos opciones: No / Sí. */
export function SelectorSiNo({ etiqueta, valor, alCambiar }: { etiqueta: string; valor: boolean; alCambiar: (v: boolean) => void }) {
  return <Selector etiqueta={etiqueta} opciones={SI_NO} valor={valor} alCambiar={alCambiar} />;
}

function Flecha({ izquierda = false }: { izquierda?: boolean }) {
  return (
    <svg width="10" height="14" viewBox="0 0 10 14" fill="none" aria-hidden className={izquierda ? "rotate-180" : ""}>
      <path d="M2 1.5 7.5 7 2 12.5" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}
