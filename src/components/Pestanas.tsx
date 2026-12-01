// Pestañas en estética "Atmósfera": nombres como texto sobre el cielo, la
// elegida en tinta plena con una línea de la luz de la esfera debajo. Sin
// cajas. Teclado según WAI-ARIA: solo la elegida está en el orden de Tab y las
// flechas, Inicio y Fin cambian de pestaña.
import { motion, useReducedMotion } from "framer-motion";
import { type KeyboardEvent, type ReactNode, useId, useRef } from "react";
import { pestanaPorTecla } from "../lib/pestanas";

export interface Pestana<C extends string> {
  clave: C;
  texto: string;
  contenido: ReactNode;
}

interface PestanasProps<C extends string> {
  etiqueta: string;
  pestanas: readonly Pestana<C>[];
  elegida: C;
  alElegir: (clave: C) => void;
}

/**
 * Muestra una pestaña a la vez. Las otras quedan montadas pero ocultas
 * (`hidden`), así lo que se estaba editando en una no se pierde al cambiar.
 */
export function Pestanas<C extends string>({ etiqueta, pestanas, elegida, alElegir }: PestanasProps<C>) {
  const base = useId();
  const reducido = useReducedMotion() ?? false;
  const botones = useRef<(HTMLButtonElement | null)[]>([]);
  const indice = Math.max(
    0,
    pestanas.findIndex((p) => p.clave === elegida),
  );

  const alTeclear = (e: KeyboardEvent<HTMLDivElement>) => {
    const destino = pestanaPorTecla(e.key, indice, pestanas.length);
    if (destino === null) return;
    e.preventDefault();
    alElegir(pestanas[destino].clave);
    botones.current[destino]?.focus();
  };

  return (
    <div className="flex flex-col gap-4">
      <div
        role="tablist"
        aria-label={etiqueta}
        onKeyDown={alTeclear}
        className="flex flex-wrap gap-x-4 gap-y-2 border-b border-tinta-4 pb-2"
      >
        {pestanas.map((p, i) => {
          const activa = i === indice;
          return (
            <button
              key={p.clave}
              ref={(el) => {
                botones.current[i] = el;
              }}
              type="button"
              role="tab"
              id={`${base}-pestana-${p.clave}`}
              aria-selected={activa}
              aria-controls={`${base}-panel-${p.clave}`}
              tabIndex={activa ? 0 : -1}
              onClick={() => alElegir(p.clave)}
              className={`relative rounded-md pb-1 text-[15px] transition-colors duration-150 focus-visible:outline focus-visible:outline-[1.5px] focus-visible:outline-offset-4 focus-visible:outline-tinta-2 ${
                activa ? "text-tinta" : "text-tinta-3 hover:text-tinta-2"
              }`}
            >
              {p.texto}
              {activa && (
                <motion.span
                  aria-hidden
                  layoutId={reducido ? undefined : `${base}-marca`}
                  transition={{ type: "spring", stiffness: 520, damping: 40 }}
                  className="absolute inset-x-0 -bottom-[9px] h-[1.5px] rounded-full bg-luz-borde"
                />
              )}
            </button>
          );
        })}
      </div>
      {pestanas.map((p, i) => (
        <div
          key={p.clave}
          role="tabpanel"
          id={`${base}-panel-${p.clave}`}
          aria-labelledby={`${base}-pestana-${p.clave}`}
          hidden={i !== indice}
          className="flex flex-col gap-3.5"
        >
          {p.contenido}
        </div>
      ))}
    </div>
  );
}
