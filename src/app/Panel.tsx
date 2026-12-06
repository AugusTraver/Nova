import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { type ReactNode, useEffect, useLayoutEffect } from "react";
import { enTauri } from "./puenteTauri";
import { esDiaDeBoca } from "../lib/boca";
import { useDatos } from "../store/datos";
import { useAhora } from "../lib/useAhora";
import { esferaSegun } from "../lib/voz";
import { useAsistente } from "../store/asistente";
import { useDisposicion } from "../store/disposicion";
import type { IdWidget } from "../lib/tipos";
import { useVoz } from "../store/voz";
import { type Edicion, usePanel } from "../store/panel";
import { useCielo } from "../theme/useCielo";
import { Calendario } from "../widgets/Calendario";
import { Facu } from "../widgets/Facu";
import { Futbol } from "../widgets/Futbol";
import { Noticias } from "../widgets/Noticias";
import { Responsabilidades } from "../widgets/Responsabilidades";
import { ResumenDelDia } from "../widgets/ResumenDelDia";
import { Ajustes } from "./Ajustes";
import { varianteSoloOpacidad, varianteVelo, varianteZona } from "./animaciones";
import { BarraEntrada } from "./BarraEntrada";
import { Isla } from "./Isla";
import { Respuesta } from "./Respuesta";
import { cambioDeVista } from "../widgets/animacionWidget";
import { Orbita, usePunteroSuave } from "./Orbita";
import { CENTRO_Y as CENTRO_ESFERA, Nova } from "../nova/Nova";
import { FondoBoca } from "../nova/FondoBoca";

interface PanelProps {
  abierto: boolean;
  onCerrar: () => void;
  /** Se llama cuando termina la animación de salida (para ocultar la ventana). */
  onSalidaCompleta: () => void;
}


/*
 * Geometría "esquinas": la esfera en el centro, el río cruzándola, y un
 * grupo de widgets en cada esquina. Las medidas son relativas al panel (cq).
 * El radio copia a `radioEsfera` (src/nova/particulas.ts), que usa el canvas.
 */
const CENTRO_Y = `${CENTRO_ESFERA * 100}%`;
const RADIO = "min(130px, max(64px, min(13cqh, 8.5cqw)))";
const ARRIBA = "8cqh";
const ABAJO = "62cqh";
const ANCHO_IZQUIERDA = "min(400px, 27cqw)";
const ANCHO_DERECHA = "min(350px, 24cqw)";
/** Las columnas se apilan; el widget adentro deja de ser absoluto. */
const EN_COLUMNA = { position: "relative" } as const;
/** En el navegador: `?boca` fuerza el día de Boca y `?sinboca`, un día común. */
const parametros = new URLSearchParams(window.location.search);
const FORZAR_BOCA = enTauri ? null : parametros.has("boca") ? true : parametros.has("sinboca") ? false : null;

/**
 * Mientras se edita algo, el resto del panel se apaga y deja de responder al
 * mouse: un clic ahí cae en el cielo y cancela la edición.
 */
function Atenuable({ apagado, oculto, children }: { apagado: boolean; oculto: boolean; children: ReactNode }) {
  return (
    <div
      className={`transition-opacity duration-200 ${apagado ? "pointer-events-none" : ""}`}
      style={{ opacity: oculto ? 0 : apagado ? 0.16 : 1 }}
      aria-hidden={apagado || undefined}
      inert={apagado || undefined}
    >
      {children}
    </div>
  );
}

/**
 * Layout "esfera y río" (v0.9.1): el panel es un vidrio oscuro; Nova es una
 * esfera de partículas en el centro que se alimenta de un río que cruza la
 * pantalla, y los widgets ocupan las esquinas (saludo y Boca arriba a la
 * izquierda, pendientes y noticias arriba a la derecha, agenda y facu abajo).
 * Clic en el vidrio vacío cierra.
 *
 * El panel queda siempre montado (no se desmonta al cerrar) para que abrir sea
 * instantáneo. Los días que juega Boca, todo pasa a azul y oro con tus
 * fotos de fondo (`data-boca` en `<html>`, ver tokens.css).
 */
export function Panel({ abierto, onCerrar, onSalidaCompleta }: PanelProps) {
  const ahora = useAhora();
  const momento = useCielo(abierto);
  // Lo del asistente (pensando, error) manda; si no, la voz (escucha o habla).
  const estadoEsfera = esferaSegun(
    usePanel((s) => s.estadoEsfera),
    useVoz((s) => s.estado),
  );
  const goles = usePanel((s) => s.goles);
  const despertares = usePanel((s) => s.despertares);
  // Día de Boca: juega hoy, está jugando o jugó hoy.
  const futbol = useDatos((s) => s.futbol?.datos ?? null);
  const boca = FORZAR_BOCA ?? esDiaDeBoca(futbol, ahora);
  // Antes que los efectos de los hijos: Nova lee los colores ya cambiados.
  useLayoutEffect(() => {
    document.documentElement.toggleAttribute("data-boca", boca);
  }, [boca]);
  const reducido = useReducedMotion() ?? false;
  const puntero = usePunteroSuave(abierto && !reducido);
  const orbita = { puntero, reducido };
  const edicion = usePanel((s) => s.edicion);
  const editar = usePanel((s) => s.editar);
  const terminarEdicion = usePanel((s) => s.terminarEdicion);
  // Un cambio de archivo o un borrador de Gmail esperando el "sí" ocupan más lugar: el resto se apaga.
  const confirmandoArchivo = useAsistente((s) => (s.cambio !== null || s.borrador !== null) && s.confirmacion !== null);
  /** Props para el envoltorio de cada widget según qué se está editando. */
  const estado = (propio?: Edicion) => ({
    apagado: (edicion !== null && edicion !== propio) || confirmandoArchivo,
    oculto: edicion === "ajustes",
  });
  const alFrente = (propio: Edicion) => (edicion === propio ? "z-10" : "");
  // Dónde dejó cada widget (v0.7.1): se arrastran salvo mientras se edita algo.
  const disposicion = useDisposicion((s) => s.disposicion);
  const mover = useDisposicion((s) => s.mover);
  useEffect(() => {
    void useDisposicion.getState().cargar();
  }, []);
  const arrastre = (id: IdWidget) => ({
    id,
    corrimiento: disposicion[id],
    activo: edicion === null && !confirmandoArchivo,
    alSoltar: (widget: IdWidget, c: { x: number; y: number }) => void mover(widget, c),
  });

  return (
    <motion.div
      className={`cielo fixed inset-0 overflow-hidden ${abierto ? "" : "pausado pointer-events-none"}`}
      variants={varianteVelo}
      initial="oculto"
      animate={abierto ? "visible" : "saliendo"}
      onAnimationComplete={(variante) => {
        if (variante === "saliendo") onSalidaCompleta();
      }}
      onClick={edicion ? terminarEdicion : onCerrar}
      // Contenedor de tamaño: las medidas cqw/cqh de la órbita son relativas al panel
      style={{ containerType: "size" }}
    >
      {/* Los días de Boca, tus fotos detrás de todo */}
      <FondoBoca abierto={abierto} boca={boca} />
      {/* Nova: la esfera y el río, a pantalla completa y detrás de los widgets */}
      <Nova activa={abierto} estado={estadoEsfera} goles={goles} despertares={despertares} momento={momento} boca={boca} />
      {/* El lugar de la esfera: ningún widget se puede soltar encima */}
      <div
        data-obstaculo
        aria-hidden
        className="pointer-events-none absolute left-1/2 -translate-x-1/2 -translate-y-1/2"
        style={{ top: CENTRO_Y, width: `calc(${RADIO} * 2.4)`, height: `calc(${RADIO} * 2.4)` }}
      />

      {/* Arriba, al medio: la isla */}
      <Isla abierto={abierto} />

      {/* Arriba a la izquierda: el saludo y Boca */}
      <div className="flota absolute flex flex-col gap-6" style={{ top: ARRIBA, left: "var(--spacing-margen)", width: ANCHO_IZQUIERDA }}>
        <Orbita {...orbita} arrastre={arrastre("resumen")} lado="izquierda" posicion={EN_COLUMNA} profundidad={6} retraso={0.04} vaiven={11}>
          <Atenuable {...estado()}>
            <ResumenDelDia ahora={ahora} />
          </Atenuable>
        </Orbita>
        <Orbita {...orbita} arrastre={arrastre("futbol")} lado="izquierda" posicion={EN_COLUMNA} profundidad={9} retraso={0.09} vaiven={10}>
          <Atenuable {...estado()}>
            <Futbol ahora={ahora} />
          </Atenuable>
        </Orbita>
      </div>

      {/* Arriba a la derecha: pendientes y noticias */}
      <div className="flota absolute flex flex-col gap-6" style={{ top: ARRIBA, right: "var(--spacing-margen)", width: ANCHO_DERECHA }}>
        <Orbita
          {...orbita}
          arrastre={arrastre("responsabilidades")}
          className={alFrente("responsabilidades")}
          lado="derecha"
          posicion={EN_COLUMNA}
          profundidad={12}
          retraso={0.07}
          vaiven={8}
        >
          <Atenuable {...estado("responsabilidades")}>
            <Responsabilidades ahora={ahora} />
          </Atenuable>
        </Orbita>
        <Orbita {...orbita} arrastre={arrastre("noticias")} lado="derecha" posicion={EN_COLUMNA} profundidad={8} retraso={0.13} vaiven={13}>
          <Atenuable {...estado()}>
            <Noticias ahora={ahora} />
          </Atenuable>
        </Orbita>
      </div>

      {/* Abajo a la izquierda: la agenda */}
      <Orbita
        {...orbita}
        arrastre={arrastre("calendario")}
        className={`flota ${alFrente("calendario")}`}
        lado="izquierda"
        posicion={{ top: ABAJO, left: "var(--spacing-margen)", width: ANCHO_IZQUIERDA }}
        profundidad={14}
        retraso={0.11}
        vaiven={9}
      >
        <Atenuable {...estado("calendario")}>
          <Calendario ahora={ahora} />
        </Atenuable>
      </Orbita>

      {/* Abajo a la derecha: la facu */}
      <Orbita
        {...orbita}
        arrastre={arrastre("facu")}
        className={`flota ${alFrente("facu")}`}
        lado="derecha"
        posicion={{ top: ABAJO, right: "var(--spacing-margen)", width: ANCHO_DERECHA }}
        profundidad={10}
        retraso={0.15}
        vaiven={12}
      >
        <Atenuable {...estado("facu")}>
          <Facu ahora={ahora} />
        </Atenuable>
      </Orbita>

      {/* Ajustes: ocupan la esquina izquierda mientras el resto se apaga */}
      <AnimatePresence>
        {edicion === "ajustes" && (
          <motion.div
            key="ajustes"
            {...cambioDeVista}
            className="absolute z-10 overflow-y-auto overflow-x-hidden px-2"
            style={{ top: ARRIBA, left: "var(--spacing-margen)", width: "min(440px, 30cqw)", maxHeight: "84cqh" }}
            onClick={(e) => e.stopPropagation()}
          >
            <Ajustes alTerminar={terminarEdicion} />
          </motion.div>
        )}
      </AnimatePresence>

      {edicion === null && (
        <motion.button
          type="button"
          variants={reducido ? varianteSoloOpacidad : varianteZona(0.2)}
          onClick={(e) => {
            e.stopPropagation();
            editar("ajustes");
          }}
          className="absolute rounded-md text-[14px] text-tinta-3 transition-colors duration-150 hover:text-tinta-2"
          style={{ left: "var(--spacing-margen)", bottom: "5cqh" }}
        >
          Ajustes
        </motion.button>
      )}

      {/* Debajo de la esfera: lo que dice Nova; al pie, la barra para escribirle */}
      <div
        data-obstaculo
        className="pointer-events-none absolute left-1/2 flex -translate-x-1/2 flex-col items-center"
        style={{ top: `calc(${CENTRO_Y} + ${RADIO} + 28px)`, width: "min(560px, 34cqw)" }}
      >
        <Respuesta />
      </div>
      <motion.div
        data-obstaculo
        className="absolute left-1/2 flex -translate-x-1/2 justify-center"
        style={{ bottom: "5cqh", width: "min(540px, 34cqw)" }}
        variants={reducido ? varianteSoloOpacidad : varianteZona(0.1)}
      >
        <BarraEntrada abierto={abierto} />
      </motion.div>
    </motion.div>
  );
}
