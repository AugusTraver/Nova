import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { type CSSProperties, lazy, type ReactNode, Suspense, useEffect } from "react";
import { esDiaDeBoca } from "../lib/boca";
import { bocaActivo, type Centro, type Interfaz } from "../lib/interfaz";
import { type IdOrden, ORDENES, ZONAS, type Zona } from "../lib/ordenes";
import type { IdWidget } from "../lib/tipos";
import { useAhora } from "../lib/useAhora";
import { esferaSegun } from "../lib/voz";
import { Onda, Polvo, Pulsar, Reactor } from "../nova/CentrosNova";
import { CENTRO_Y as CENTRO_ESFERA, Nova } from "../nova/Nova";
import { FondoBoca } from "../nova/FondoBoca";
import { useAsistente } from "../store/asistente";
import { useDatos } from "../store/datos";
import { useDisposicion } from "../store/disposicion";
import { useInterfaz, useInterfazActual } from "../store/interfaz";
import { type Edicion, usePanel } from "../store/panel";
import { useVoz } from "../store/voz";
import { useCielo } from "../theme/useCielo";
import { Calendario } from "../widgets/Calendario";
import { Facu } from "../widgets/Facu";
import { Futbol } from "../widgets/Futbol";
import { Noticias } from "../widgets/Noticias";
import { Responsabilidades } from "../widgets/Responsabilidades";
import { ResumenDelDia } from "../widgets/ResumenDelDia";
import { Ajustes } from "./Ajustes";
import { varianteEsfera, varianteHalo, varianteSoloOpacidad, varianteVelo, varianteZona } from "./animaciones";
import { BarraEntrada } from "./BarraEntrada";
import { Isla } from "./Isla";
import { Orbita, usePunteroSuave } from "./Orbita";
import { enTauri } from "./puenteTauri";
import { Respuesta } from "./Respuesta";

/** La esfera de luz de Atmósfera trae three.js: se baja solo si alguien la elige. */
const Esfera = lazy(() => import("../esfera/Esfera"));

/*
 * Geometría. Las medidas son relativas al panel (unidades cq). Cada orden
 * (src/lib/ordenes.ts) dice qué widget va en cada zona; acá se dice dónde
 * queda cada zona. El radio copia a `radioEsfera` (src/nova/particulas.ts).
 */
const CENTRO_Y = `${CENTRO_ESFERA * 100}%`;
const RADIO = "min(130px, max(64px, min(13cqh, 8.5cqw)))";
/** En Órbita (Atmósfera) la esfera es más grande y los widgets la rodean. */
const RADIO_ORBITA = "min(20cqh, 230px)";
const MARGEN = "var(--spacing-margen)";
const ARRIBA = "8cqh";
const ABAJO = "62cqh";
const ANCHO_IZQUIERDA = "min(400px, 27cqw)";
const ANCHO_DERECHA = "min(350px, 24cqw)";
const ANCHO_ORBITA = "min(360px, 23cqw)";
const alCentro = (ancho: string): CSSProperties => ({ left: "50%", width: ancho, transform: "translateX(-50%)" });
const aDistancia = (extra: string) => `calc(50% + ${RADIO_ORBITA} + ${extra})`;

interface Geometria {
  radio: string;
  zonas: Partial<Record<Zona, CSSProperties>>;
  /** La barra va pegada a la respuesta (debajo de la esfera) en vez de al pie. */
  barraBajoLaEsfera: boolean;
  /** Dónde va el centro de Nova (si no, al medio). */
  centro?: { left: string; top: string };
  /** Las zonas que van en fila: cada widget, una columna. */
  filas?: Zona[];
  /** Dónde van lo que dice Nova y la barra, si no es debajo del centro y al pie. */
  respuesta?: CSSProperties;
  barra?: CSSProperties;
  /** Dónde va el botón de Ajustes (si no, abajo a la izquierda). */
  ajustes?: CSSProperties;
  /** Una columna de vidrio detrás de Nova (Lateral). */
  columna?: CSSProperties;
  /** El saludo de arriba al medio va alineado a la izquierda. */
  resumenAlCostado?: boolean;
}

/** Centrado sin `transform` (framer-motion usa el transform para animar). */
const centrado = (ancho: string): CSSProperties => ({ left: 0, right: 0, marginInline: "auto", width: ancho });

/** La caja de cada centro, según el radio del orden. */
function cajaDelCentro(centro: Centro, radio: string): { width: string; height: string } {
  switch (centro) {
    case "onda":
      return { width: `calc(${radio} * 3.4)`, height: `calc(${radio} * 2.2)` };
    case "pulsar":
      return { width: `calc(${radio} * 2.2)`, height: `calc(${radio} * 3.2)` };
    case "polvo":
      return { width: `min(calc(${radio} * 8), 84cqw)`, height: `calc(${radio} * 1.5)` };
    default:
      return { width: `calc(${radio} * 2)`, height: `calc(${radio} * 2)` };
  }
}

/** Lateral: el ancho de la columna de Nova y dónde empieza lo demás. */
const COLUMNA = "min(380px, 26cqw)";
const BORDE_COLUMNA = "1.6cqw";
const DESPUES_DE_LA_COLUMNA = `calc(${BORDE_COLUMNA} + ${COLUMNA} + 4cqw)`;
const ARRIBA_A_LA_DERECHA: CSSProperties = { top: "4cqh", right: MARGEN };

const COSTADOS: Geometria["zonas"] = {
  izquierdaArriba: { top: ARRIBA, left: MARGEN, width: ANCHO_IZQUIERDA },
  izquierdaAbajo: { top: ABAJO, left: MARGEN, width: ANCHO_IZQUIERDA },
  derechaArriba: { top: ARRIBA, right: MARGEN, width: ANCHO_DERECHA },
  derechaAbajo: { top: ABAJO, right: MARGEN, width: ANCHO_DERECHA },
};

const GEOMETRIAS: Record<IdOrden, Geometria> = {
  nova: {
    radio: RADIO,
    zonas: { ...COSTADOS, arribaCentro: { top: "9cqh", ...alCentro("min(480px, 34cqw)") } },
    barraBajoLaEsfera: false,
  },
  esquinas: { radio: RADIO, zonas: COSTADOS, barraBajoLaEsfera: false },
  orbita: {
    radio: RADIO_ORBITA,
    zonas: {
      arribaCentro: { top: "6cqh", ...alCentro("min(760px, 60cqw)") },
      izquierdaArriba: { top: "25%", right: aDistancia("3cqw"), width: ANCHO_ORBITA },
      izquierdaAbajo: { top: "58%", right: aDistancia("8cqw"), width: ANCHO_ORBITA },
      derechaArriba: { top: "19%", left: aDistancia("6cqw"), width: ANCHO_ORBITA },
      derechaAbajo: { top: "53%", left: aDistancia("3cqw"), width: ANCHO_ORBITA },
      abajoCentro: { bottom: "5cqh", ...alCentro("min(820px, 56cqw)") },
    },
    barraBajoLaEsfera: true,
  },
  tablero: {
    radio: RADIO,
    zonas: {
      arribaCentro: { top: "6cqh", ...alCentro("min(500px, 33cqw)") },
      izquierdaArriba: { top: ARRIBA, left: MARGEN, width: ANCHO_IZQUIERDA },
      izquierdaAbajo: { top: "54cqh", left: MARGEN, width: ANCHO_IZQUIERDA },
      derechaArriba: { top: ARRIBA, right: MARGEN, width: ANCHO_DERECHA },
      derechaAbajo: { top: "50cqh", right: MARGEN, width: ANCHO_DERECHA },
      pie: { bottom: "3cqh", ...alCentro("min(900px, 50cqw)") },
    },
    filas: ["pie"],
    barraBajoLaEsfera: true,
  },
  horizonte: {
    radio: RADIO,
    zonas: {
      izquierdaArriba: { top: ARRIBA, left: MARGEN, width: "min(260px, 16cqw)" },
      arribaCentro: { top: ARRIBA, left: `calc(${MARGEN} + min(260px, 16cqw) + 3cqw)`, right: MARGEN },
      abajoCentro: { top: "50cqh", left: MARGEN, right: MARGEN },
    },
    filas: ["arribaCentro", "abajoCentro"],
    resumenAlCostado: true,
    centro: { left: "50%", top: "71%" },
    respuesta: { top: "75cqh", ...centrado("min(620px, 44cqw)") },
    barraBajoLaEsfera: false,
  },
  lateral: {
    radio: RADIO,
    columna: { top: "2.5cqh", bottom: "2.5cqh", left: BORDE_COLUMNA, width: COLUMNA },
    zonas: {
      arribaCentro: { top: "10cqh", left: DESPUES_DE_LA_COLUMNA, right: MARGEN },
      derechaArriba: { top: "36cqh", left: DESPUES_DE_LA_COLUMNA, right: MARGEN },
      derechaAbajo: { top: "76cqh", left: DESPUES_DE_LA_COLUMNA, right: MARGEN },
    },
    filas: ["derechaArriba", "derechaAbajo"],
    resumenAlCostado: true,
    centro: { left: `calc(${BORDE_COLUMNA} + ${COLUMNA} / 2)`, top: "30%" },
    respuesta: { top: "52cqh", left: `calc(${BORDE_COLUMNA} + 1.6cqw)`, width: `calc(${COLUMNA} - 3.2cqw)` },
    barra: { bottom: "5cqh", left: `calc(${BORDE_COLUMNA} + 1.2cqw)`, width: `calc(${COLUMNA} - 2.4cqw)` },
    ajustes: ARRIBA_A_LA_DERECHA,
    barraBajoLaEsfera: false,
  },
  foco: {
    radio: RADIO,
    zonas: {
      izquierdaArriba: { top: "4cqh", left: MARGEN, width: "min(340px, 22cqw)" },
      abajoCentro: { top: "48cqh", left: MARGEN, right: MARGEN },
      pie: { bottom: "3cqh", left: MARGEN, right: MARGEN },
    },
    filas: ["abajoCentro"],
    centro: { left: "50%", top: "17%" },
    barra: { top: "27cqh", ...centrado("min(600px, 38cqw)") },
    respuesta: { top: "36cqh", ...centrado("min(720px, 50cqw)") },
    ajustes: ARRIBA_A_LA_DERECHA,
    barraBajoLaEsfera: false,
  },
};

/** De qué lado entra cada zona y cuánto se mueve con el mouse. */
const LADO: Record<Zona, "izquierda" | "derecha" | "arriba" | "abajo"> = {
  arribaCentro: "arriba",
  izquierdaArriba: "izquierda",
  izquierdaAbajo: "izquierda",
  derechaArriba: "derecha",
  derechaAbajo: "derecha",
  abajoCentro: "abajo",
  pie: "abajo",
};

/** Cada widget con su movimiento propio (para que no floten todos igual). */
const MOVIMIENTO: Record<IdWidget, { profundidad: number; retraso: number; vaiven: number }> = {
  resumen: { profundidad: 6, retraso: 0.04, vaiven: 11 },
  calendario: { profundidad: 14, retraso: 0.07, vaiven: 9 },
  responsabilidades: { profundidad: 12, retraso: 0.11, vaiven: 8 },
  facu: { profundidad: 10, retraso: 0.09, vaiven: 12 },
  futbol: { profundidad: 9, retraso: 0.13, vaiven: 10 },
  noticias: { profundidad: 8, retraso: 0.15, vaiven: 13 },
};

/** Los widgets que abren un formulario adentro. */
const CON_EDICION: Partial<Record<IdWidget, Edicion>> = {
  calendario: "calendario",
  responsabilidades: "responsabilidades",
  facu: "facu",
};

/** En el navegador: `?boca` fuerza el día de Boca y `?sinboca`, un día común. */
const parametros = new URLSearchParams(window.location.search);
const FORZAR_BOCA = enTauri ? null : parametros.has("boca") ? true : parametros.has("sinboca") ? false : null;

/**
 * Mientras se edita algo, el resto del panel se apaga y deja de responder al
 * mouse: un clic ahí cae en el fondo y cancela la edición.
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

interface PanelProps {
  abierto: boolean;
  onCerrar: () => void;
  /** Se llama cuando termina la animación de salida (para ocultar la ventana). */
  onSalidaCompleta: () => void;
  /**
   * Vista previa de Ajustes > Interfaz: el panel con esta interfaz, quieto
   * para el mouse (no se arrastra, no se escribe, no abre Ajustes).
   */
  previa?: Interfaz;
}

/**
 * El panel (v0.9.1): Nova en el centro y los widgets alrededor, según la
 * interfaz elegida en Ajustes (estilo, orden, fondo, letra...). Clic en el
 * fondo vacío cierra.
 *
 * Queda siempre montado (no se desmonta al cerrar) para que abrir sea
 * instantáneo. Su raíz lleva la clase `tema` y los atributos que cambian los
 * colores (tokens.css).
 */
export function Panel({ abierto, onCerrar, onSalidaCompleta, previa }: PanelProps) {
  const enPrevia = previa !== undefined;
  const actual = useInterfazActual();
  const interfaz = previa ?? actual;
  const ahora = useAhora();
  const momento = useCielo(abierto);
  // Lo del asistente (pensando, error) manda; si no, la voz (escucha o habla).
  const estadoEsfera = esferaSegun(
    usePanel((s) => s.estadoEsfera),
    useVoz((s) => s.estado),
  );
  const goles = usePanel((s) => s.goles);
  const despertares = usePanel((s) => s.despertares);
  // Día de Boca: según lo elegido y si juega hoy (está jugando o jugó hoy).
  const futbol = useDatos((s) => s.futbol?.datos ?? null);
  const boca = bocaActivo(interfaz.boca, FORZAR_BOCA ?? esDiaDeBoca(futbol, ahora));
  const reducido = useReducedMotion() ?? false;
  const quieto = reducido || enPrevia;
  const puntero = usePunteroSuave(abierto && !quieto);
  const orbita = { puntero, reducido: quieto };
  const edicion = usePanel((s) => s.edicion);
  const editar = usePanel((s) => s.editar);
  const terminarEdicion = usePanel((s) => s.terminarEdicion);
  // Un cambio de archivo o un borrador de Gmail esperando el "sí" ocupan más lugar: el resto se apaga.
  const confirmandoArchivo = useAsistente((s) => (s.cambio !== null || s.borrador !== null) && s.confirmacion !== null);
  const enAjustes = !enPrevia && edicion === "ajustes";
  /** Props para el envoltorio de cada widget según qué se está editando. */
  const estado = (propio?: Edicion) =>
    enPrevia
      ? { apagado: false, oculto: false }
      : { apagado: (edicion !== null && edicion !== propio) || confirmandoArchivo, oculto: enAjustes };
  // Dónde dejó cada widget (v0.7.1): se arrastran salvo mientras se edita algo.
  const disposicion = useDisposicion((s) => s.disposicion);
  const mover = useDisposicion((s) => s.mover);
  useEffect(() => {
    if (!enPrevia) void useDisposicion.getState().cargar();
  }, [enPrevia]);
  const arrastre = (id: IdWidget) =>
    enPrevia
      ? undefined
      : {
          id,
          corrimiento: disposicion[id],
          activo: edicion === null && !confirmandoArchivo,
          alSoltar: (widget: IdWidget, c: { x: number; y: number }) => void mover(widget, c),
        };

  // La interfaz guardada se lee una vez, al montar el panel de verdad.
  useEffect(() => {
    if (!enPrevia) void useInterfaz.getState().cargar();
  }, [enPrevia]);
  /** En la vista previa no hay obstáculos: no tienen que molestar al arrastrar en el panel de verdad. */
  const obstaculo = enPrevia ? {} : { "data-obstaculo": "" };

  const geometria = GEOMETRIAS[interfaz.orden];
  const orden = ORDENES[interfaz.orden];
  const centro = geometria.centro ?? { left: "50%", top: CENTRO_Y };
  const caja = cajaDelCentro(interfaz.centro, geometria.radio);
  /** Lo que necesitan los centros nuevos (Reactor, Onda, Púlsar, Polvo). */
  const propsCentro = {
    activa: abierto && !enAjustes,
    estado: enPrevia ? ("reposo" as const) : estadoEsfera,
    quieta: !interfaz.movimiento,
    colores: `${interfaz.acento}-${boca}-${interfaz.fondo}-${momento}`,
  };
  const widget = (id: IdWidget, zona: Zona) => {
    switch (id) {
      case "resumen":
        return <ResumenDelDia ahora={ahora} centrado={zona === "arribaCentro" && !geometria.resumenAlCostado} />;
      case "calendario":
        return <Calendario ahora={ahora} />;
      case "responsabilidades":
        return <Responsabilidades ahora={ahora} />;
      case "facu":
        return <Facu ahora={ahora} />;
      case "futbol":
        return <Futbol ahora={ahora} />;
      case "noticias":
        return <Noticias ahora={ahora} />;
    }
  };

  return (
    <motion.div
      className={`tema cielo inset-0 overflow-hidden text-tinta ${enPrevia ? "absolute" : "fixed"} ${
        abierto ? "" : "pausado pointer-events-none"
      }`}
      data-cielo={momento}
      data-fondo={interfaz.fondo}
      data-letra={interfaz.letra}
      data-acento={interfaz.acento}
      data-widgets={interfaz.widgets}
      data-boca={boca || undefined}
      variants={varianteVelo}
      initial={enPrevia ? false : "oculto"}
      animate={abierto ? "visible" : "saliendo"}
      onAnimationComplete={(variante) => {
        if (variante === "saliendo") onSalidaCompleta();
      }}
      onClick={enPrevia ? undefined : edicion ? terminarEdicion : onCerrar}
      inert={enPrevia || undefined}
      // Contenedor de tamaño: las medidas cqw/cqh son relativas al panel
      style={{ containerType: "size" }}
    >
      {/* Los días de Boca, tus fotos detrás de todo */}
      <FondoBoca abierto={abierto} boca={boca && interfaz.fotosBoca} fija={enPrevia} />
      {/* Lateral: la columna de vidrio de Nova */}
      {geometria.columna && <div aria-hidden className="columna-nova pointer-events-none absolute" style={geometria.columna} />}
      {/* Nova, a pantalla completa y detrás de los widgets */}
      {interfaz.centro === "esferaRio" && (
        <Nova
          activa={abierto && !enAjustes}
          estado={enPrevia ? "reposo" : estadoEsfera}
          goles={enPrevia ? 0 : goles}
          despertares={enPrevia ? 0 : despertares}
          momento={momento}
          boca={boca}
          rio={interfaz.rio}
          quieta={!interfaz.movimiento}
          acento={interfaz.acento}
        />
      )}
      {/* La esfera de luz de Atmósfera, con su halo que tiñe el cielo */}
      {interfaz.centro === "esferaLuz" && (
        <div
          aria-hidden
          className={`pointer-events-none absolute -translate-x-1/2 -translate-y-1/2 ${enAjustes ? "invisible" : ""}`}
          style={{ ...centro, ...caja }}
        >
          <motion.div className="halo absolute -inset-[70%]" variants={quieto ? varianteSoloOpacidad : varianteHalo} />
          <motion.div className="absolute inset-0" variants={quieto ? varianteSoloOpacidad : varianteEsfera}>
            <Suspense fallback={null}>
              <Esfera
                activa={abierto && !enAjustes}
                momento={momento}
                estado={enPrevia ? "reposo" : estadoEsfera}
                goles={enPrevia ? 0 : goles}
                despertares={enPrevia ? 0 : despertares}
                colores={`${interfaz.acento}-${boca}-${interfaz.fondo}`}
              />
            </Suspense>
          </motion.div>
        </div>
      )}
      {/* Los centros nuevos (v0.9.1), cada uno en su caja */}
      {(["reactor", "onda", "pulsar", "polvo"] as Centro[]).includes(interfaz.centro) && (
        <motion.div
          aria-hidden
          className={`centro-nova pointer-events-none absolute -translate-x-1/2 -translate-y-1/2 ${enAjustes ? "invisible" : ""}`}
          style={{ ...centro, ...caja }}
          variants={quieto ? varianteSoloOpacidad : varianteEsfera}
        >
          {interfaz.centro === "reactor" && <Reactor {...propsCentro} />}
          {interfaz.centro === "onda" && <Onda {...propsCentro} />}
          {interfaz.centro === "pulsar" && <Pulsar {...propsCentro} />}
          {interfaz.centro === "polvo" && <Polvo {...propsCentro} />}
        </motion.div>
      )}
      {/* El lugar de la esfera: ningún widget se puede soltar encima */}
      {interfaz.centro !== "nada" && (
        <div
          {...obstaculo}
          aria-hidden
          className="pointer-events-none absolute -translate-x-1/2 -translate-y-1/2"
          style={{
            ...centro,
            width: `calc(${caja.width} * 1.15)`,
            height: `calc(${caja.height} * 1.15)`,
          }}
        />
      )}

      {/* Arriba, al medio: la isla */}
      {interfaz.isla && <Isla abierto={abierto} />}

      {/* Los widgets, por zonas */}
      {ZONAS.map((zona) => {
        const ids = orden.zonas[zona];
        const lugar = geometria.zonas[zona];
        if (!ids?.length || !lugar) return null;
        return (
          <div
            key={zona}
            className={`flota absolute flex ${geometria.filas?.includes(zona) ? "flex-row items-start gap-[2.5cqw]" : "flex-col gap-6"}`}
            style={lugar}
          >
            {ids.map((id) => {
              const propio = CON_EDICION[id];
              return (
                <Orbita
                  key={id}
                  {...orbita}
                  {...MOVIMIENTO[id]}
                  arrastre={arrastre(id)}
                  className={`${geometria.filas?.includes(zona) ? "min-w-0 flex-1" : ""} ${propio && edicion === propio ? "z-10" : ""}`}
                  lado={LADO[zona]}
                  // En la columna, cada widget se apila (deja de ser absoluto).
                  posicion={{ position: "relative" }}
                >
                  <Atenuable {...estado(propio)}>
                    <div className="widget">{widget(id, zona)}</div>
                  </Atenuable>
                </Orbita>
              );
            })}
          </div>
        );
      })}

      {/* Ajustes: ocupan toda la pantalla */}
      <AnimatePresence>
        {enAjustes && (
          <motion.div
            key="ajustes"
            className="absolute inset-0 z-40"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1, transition: { duration: 0.18 } }}
            exit={{ opacity: 0, transition: { duration: 0.12 } }}
            onClick={(e) => e.stopPropagation()}
          >
            <Ajustes alTerminar={terminarEdicion} abierto={abierto} />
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
          tabIndex={enPrevia ? -1 : undefined}
          className="absolute rounded-md text-[14px] text-tinta-3 transition-colors duration-150 hover:text-tinta-2"
          style={geometria.ajustes ?? { left: MARGEN, bottom: "5cqh" }}
        >
          Ajustes
        </motion.button>
      )}

      {/* Debajo de la esfera: lo que dice Nova; la barra para escribirle, al pie o pegada */}
      <div
        {...obstaculo}
        className="pointer-events-none absolute flex flex-col items-center"
        style={
          geometria.respuesta ?? {
            top: `calc(${centro.top} + ${interfaz.centro === "nada" ? "0px" : `${caja.height} / 2`} + 28px)`,
            ...centrado("min(560px, 34cqw)"),
          }
        }
      >
        {!enPrevia && <Respuesta />}
        {geometria.barraBajoLaEsfera && (
          <motion.div className="pointer-events-auto mt-1 flex w-full justify-center" variants={reducido ? varianteSoloOpacidad : varianteZona(0.1)}>
            <BarraEntrada abierto={abierto && !enPrevia} />
          </motion.div>
        )}
      </div>
      {!geometria.barraBajoLaEsfera && (
        <motion.div
          {...obstaculo}
          className="absolute flex justify-center"
          style={geometria.barra ?? { bottom: "5cqh", ...centrado("min(540px, 34cqw)") }}
          variants={reducido ? varianteSoloOpacidad : varianteZona(0.1)}
        >
          <BarraEntrada abierto={abierto && !enPrevia} />
        </motion.div>
      )}
    </motion.div>
  );
}
