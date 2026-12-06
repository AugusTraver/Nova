import { useEffect, useRef, useState } from "react";
import { Fila, GrupoFilas, type Opcion, Selector, SelectorSiNo } from "../components/Fila";
import {
  type Acento,
  type Centro,
  cambiarPieza,
  elegirEstilo,
  ESTILOS,
  type EstiloWidgets,
  type Fondo,
  type IdEstilo,
  type Interfaz,
  type Letra,
  type ModoBoca,
  type Piezas,
} from "../lib/interfaz";
import { type IdOrden, ORDENES } from "../lib/ordenes";
import { Panel } from "./Panel";

const ESTILO_OPCIONES: Opcion<Interfaz["estilo"]>[] = [
  ...(Object.keys(ESTILOS) as IdEstilo[]).map((id) => ({ valor: id, texto: ESTILOS[id].nombre })),
  { valor: "personalizado", texto: "Personalizado" },
];
const FONDOS: Opcion<Fondo>[] = [
  { valor: "vidrio", texto: "Vidrio oscuro" },
  { valor: "negro", texto: "Negro" },
  { valor: "cielo", texto: "Cielo según la hora" },
  { valor: "reticula", texto: "Retícula" },
  { valor: "plano", texto: "Plano azul" },
];
const CENTROS: Opcion<Centro>[] = [
  { valor: "esferaRio", texto: "Esfera de partículas" },
  { valor: "esferaLuz", texto: "Esfera de luz" },
  { valor: "reactor", texto: "Reactor" },
  { valor: "onda", texto: "Onda" },
  { valor: "pulsar", texto: "Púlsar" },
  { valor: "polvo", texto: "Polvo de luz" },
  { valor: "nada", texto: "Nada" },
];
const ORDENES_OPCIONES: Opcion<IdOrden>[] = (Object.keys(ORDENES) as IdOrden[]).map((id) => ({
  valor: id,
  texto: ORDENES[id].nombre,
}));
const WIDGETS: Opcion<EstiloWidgets>[] = [
  { valor: "sueltos", texto: "Sueltos" },
  { valor: "tarjetas", texto: "En tarjetas" },
  { valor: "paneles", texto: "En paneles" },
];
const LETRAS: Opcion<Letra>[] = [
  { valor: "geist", texto: "Geist" },
  { valor: "fraunces", texto: "Fraunces" },
  { valor: "mono", texto: "Mono" },
];
const ACENTOS: Opcion<Acento>[] = [
  { valor: "azul", texto: "Azul" },
  { valor: "violeta", texto: "Violeta" },
  { valor: "verde", texto: "Verde" },
  { valor: "naranja", texto: "Naranja" },
  { valor: "oro", texto: "Oro" },
  { valor: "cian", texto: "Cian" },
  { valor: "blanco", texto: "Blanco" },
];
const MODOS_BOCA: Opcion<ModoBoca>[] = [
  { valor: "nunca", texto: "Nunca" },
  { valor: "auto", texto: "Los días que juega" },
  { valor: "siempre", texto: "Siempre" },
];

interface Props {
  interfaz: Interfaz;
  alCambiar: (interfaz: Interfaz) => void;
}

/**
 * Ajustes > Interfaz (v0.9.1): elegir un estilo y cambiarle piezas. Nada se
 * aplica hasta "Guardar"; mientras, la vista previa (VistaPrevia) lo muestra.
 */
export function AjustesInterfaz({ interfaz, alCambiar }: Props) {
  const pieza = <K extends keyof Piezas>(clave: K) => ({
    valor: interfaz[clave],
    alCambiar: (valor: Piezas[K]) => alCambiar(cambiarPieza(interfaz, clave, valor)),
  });
  const descripcionEstilo =
    interfaz.estilo === "personalizado"
      ? "Cambiaste alguna pieza: es tu propia combinación. Elegí un estilo para volver a uno de los armados."
      : ESTILOS[interfaz.estilo].descripcion;

  return (
    <div className="flex flex-col gap-8">
      <GrupoFilas titulo="Estilo">
        <Fila titulo="Estilo" ayuda={`Una combinación ya armada de todas las piezas de abajo. ${descripcionEstilo}`}>
          <Selector
            etiqueta="Estilo"
            opciones={interfaz.estilo === "personalizado" ? ESTILO_OPCIONES : ESTILO_OPCIONES.slice(0, -1)}
            valor={interfaz.estilo}
            alCambiar={(id) => id !== "personalizado" && alCambiar(elegirEstilo(id))}
          />
        </Fila>
      </GrupoFilas>

      <GrupoFilas titulo="Piezas">
        <Fila titulo="Fondo" ayuda="Lo que hay detrás de todo. El cielo cambia de color según la hora, como en Atmósfera; la retícula es la de Jarvis y el plano azul, el de Plano.">
          <Selector etiqueta="Fondo" opciones={FONDOS} {...pieza("fondo")} />
        </Fila>
        <Fila titulo="Centro" ayuda="Cómo se ve Nova: la esfera de partículas con su río, la esfera de luz de Atmósfera, el reactor de Jarvis, la onda de Datamática, el púlsar, el polvo de luz de Horizonte o nada. Todos se mueven con tu voz.">
          <Selector etiqueta="Centro" opciones={CENTROS} {...pieza("centro")} />
        </Fila>
        <Fila
          titulo="Orden de los widgets"
          ayuda={`Dónde va cada widget. ${ORDENES[interfaz.orden].descripcion} Si lo cambiás, lo que habías arrastrado vuelve a su lugar.`}
        >
          <Selector etiqueta="Orden de los widgets" opciones={ORDENES_OPCIONES} {...pieza("orden")} />
        </Fila>
        <Fila titulo="Widgets" ayuda="Sueltos sobre el fondo, cada uno sobre una tarjeta de vidrio (se leen mejor sobre fondos con fotos) o en paneles de borde fino, como un tablero.">
          <Selector etiqueta="Widgets" opciones={WIDGETS} {...pieza("widgets")} />
        </Fila>
        <Fila titulo="Letra" ayuda="Geist es la de ahora. Fraunces es la de Atmósfera, con títulos más clásicos. Mono es de ancho fijo, como una terminal.">
          <Selector etiqueta="Letra" opciones={LETRAS} {...pieza("letra")} />
        </Fila>
        <Fila titulo="Color de acento" ayuda="El color de lo que se puede tocar, del foco y del «ahora».">
          <Selector etiqueta="Color de acento" opciones={ACENTOS} {...pieza("acento")} />
        </Fila>
      </GrupoFilas>

      <GrupoFilas titulo="Qué se muestra">
        <Fila titulo="Río de partículas" ayuda="El río que cruza la pantalla y alimenta a la esfera. Sin él queda la esfera sola.">
          <SelectorSiNo etiqueta="Río de partículas" {...pieza("rio")} />
        </Fila>
        <Fila titulo="Movimiento" ayuda="Si la esfera y el río se mueven. Apagado queda un cuadro quieto (gasta menos).">
          <SelectorSiNo etiqueta="Movimiento" {...pieza("movimiento")} />
        </Fila>
        <Fila titulo="Isla de arriba" ayuda="La pastilla de arriba con lo que suena, el estado de la compu y los avisos.">
          <SelectorSiNo etiqueta="Isla de arriba" {...pieza("isla")} />
        </Fila>
        <Fila titulo="Azul y oro de Boca" ayuda="Cuándo se pone todo azul y oro: los días que juega Boca, siempre o nunca.">
          <Selector etiqueta="Azul y oro de Boca" opciones={MODOS_BOCA} {...pieza("boca")} />
        </Fila>
        <Fila titulo="Fotos de Boca" ayuda="Tus fotos de fondo cuando está en azul y oro. Van en la carpeta fotos-boca de los datos de Nova.">
          <SelectorSiNo etiqueta="Fotos de Boca" {...pieza("fotosBoca")} />
        </Fila>
      </GrupoFilas>
    </div>
  );
}

/**
 * El panel en chico con la interfaz que se está eligiendo: se dibuja al
 * tamaño de la pantalla y se achica, así se ve igual que de verdad.
 */
export function VistaPrevia({ interfaz }: { interfaz: Interfaz }) {
  const caja = useRef<HTMLDivElement>(null);
  const [escala, setEscala] = useState(0.4);
  const ancho = window.innerWidth;
  const alto = window.innerHeight;

  useEffect(() => {
    const el = caja.current;
    if (!el) return;
    const medir = () => setEscala(el.clientWidth / ancho);
    medir();
    const observador = new ResizeObserver(medir);
    observador.observe(el);
    return () => observador.disconnect();
  }, [ancho]);

  return (
    <figure className="flex flex-col gap-3">
      <div
        ref={caja}
        aria-hidden
        className="relative w-full overflow-hidden rounded-xl shadow-[0_0_0_1px_var(--color-tinta-4),0_20px_50px_rgb(0_0_0/0.4)]"
        style={{ aspectRatio: `${ancho} / ${alto}` }}
      >
        <div className="absolute left-0 top-0 origin-top-left" style={{ width: ancho, height: alto, transform: `scale(${escala})` }}>
          <Panel abierto previa={interfaz} onCerrar={() => {}} onSalidaCompleta={() => {}} />
        </div>
      </div>
      <figcaption className="text-[13px] text-tinta-2">Vista previa con tus datos. Se aplica al tocar «Guardar».</figcaption>
    </figure>
  );
}
