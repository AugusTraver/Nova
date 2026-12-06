import { AnimatePresence, motion } from "framer-motion";
import { useState } from "react";
import { api } from "../lib/api";
import { estadoExterno } from "../lib/externos";
import { Seccion } from "../components/Seccion";
import { useDatos } from "../store/datos";
import { cambioDeVista } from "./animacionWidget";

/** Una por vez en la esquina (más abajo pasa el río); "Más" muestra la siguiente. */
const POR_TANDA = 1;

/** Los titulares elegidos según tus intereses. Clic → navegador. */
export function Noticias({ ahora }: { ahora: Date }) {
  const noticias = useDatos((s) => s.noticias);
  const [tanda, setTanda] = useState(0);
  const estado = estadoExterno(noticias, ahora);
  const todas = noticias?.datos ?? [];
  const tandas = Math.max(1, Math.ceil(todas.length / POR_TANDA));
  // Si llegan menos noticias que antes, se vuelve a la primera tanda.
  const actual = tanda % tandas;
  const lista = todas.slice(actual * POR_TANDA, actual * POR_TANDA + POR_TANDA);

  return (
    <Seccion
      titulo="Noticias"
      accion={
        tandas > 1 && (
          <button
            type="button"
            onClick={() => setTanda(actual + 1)}
            className="rounded-md text-[13px] text-tinta-3 transition-colors duration-150 hover:text-tinta-2"
          >
            {actual + 1 < tandas ? "Más" : "Volver"}
          </button>
        )
      }
    >
      {estado.tipo === "cargando" && <p className="text-[15px] text-tinta-3">Buscando noticias…</p>}
      {estado.tipo === "sin_datos" && <p className="text-[15px] text-tinta-3">{estado.mensaje}</p>}
      {estado.tipo === "listo" && todas.length === 0 && (
        <p className="text-[15px] text-tinta-3">Nada nuevo en tus feeds por ahora.</p>
      )}
      <AnimatePresence mode="wait" initial={false}>
        <motion.ul key={actual} {...cambioDeVista} className="flex flex-col gap-1">
          {lista.map((n) => (
            <li key={n.id} className="min-w-0">
              <a
                href={n.url}
                title={n.resumen || n.titulo}
                onClick={(e) => {
                  e.preventDefault();
                  void api.abrirEnlace(n.url).catch((error: unknown) => console.error(error));
                }}
                className="fila -mx-2 block px-2 py-1.5 outline-none focus-visible:bg-tinta-4"
              >
                <p className="line-clamp-2 text-[15px] leading-[22px]">{n.titulo}</p>
                <p className="mt-0.5 text-[13px] text-tinta-2">{n.fuente}</p>
              </a>
            </li>
          ))}
        </motion.ul>
      </AnimatePresence>
      {estado.tipo === "listo" && estado.aviso && <p className="mt-1 text-[13px] text-aviso">{estado.aviso}</p>}
    </Seccion>
  );
}
