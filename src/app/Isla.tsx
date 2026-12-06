import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { golesDe, nombreCorto } from "../lib/futbol";
import { type EstadoIsla, type ResumenCompu, type Sonando, textoMinutos, vistaIsla } from "../lib/isla";
import { useAhora } from "../lib/useAhora";
import { useDatos } from "../store/datos";
import { usePanel } from "../store/panel";

/** Cada cuánto se le pregunta a la compu (solo con el panel abierto). */
const CADA_MS = 4000;
/** Cuánto dura el festejo de un gol en la isla. */
const GOL_MS = 8000;

/** Pregunta el estado cada pocos segundos mientras el panel está abierto. */
function useEstadoIsla(abierto: boolean): EstadoIsla | null {
  const [estado, setEstado] = useState<EstadoIsla | null>(null);
  useEffect(() => {
    if (!abierto) return;
    let vivo = true;
    const pedir = () =>
      api
        .estadoIsla()
        .then((e) => vivo && setEstado(e))
        .catch((error: unknown) => console.error(error));
    void pedir();
    const intervalo = setInterval(() => void pedir(), CADA_MS);
    return () => {
      vivo = false;
      clearInterval(intervalo);
    };
  }, [abierto]);
  return estado;
}

function useEnLinea(): boolean {
  const [enLinea, setEnLinea] = useState(() => navigator.onLine);
  useEffect(() => {
    const cambiar = () => setEnLinea(navigator.onLine);
    window.addEventListener("online", cambiar);
    window.addEventListener("offline", cambiar);
    return () => {
      window.removeEventListener("online", cambiar);
      window.removeEventListener("offline", cambiar);
    };
  }, []);
  return enLinea;
}

/** Hasta cuándo se festeja el último gol; vuelve a null cuando termina. */
function useGolHasta(): number | null {
  const goles = usePanel((s) => s.goles);
  const [hasta, setHasta] = useState<number | null>(null);
  useEffect(() => {
    if (goles === 0) return;
    setHasta(Date.now() + GOL_MS);
    const t = setTimeout(() => setHasta(null), GOL_MS);
    return () => clearTimeout(t);
  }, [goles]);
  return hasta;
}

/**
 * La isla de arriba del panel (v0.9.1): lo que suena o el estado de la compu
 * y, cuando hace falta, un aviso (un evento que se viene, sin internet, un
 * gol de Boca). Si falla, queda la compu o nada: nunca rompe el panel.
 */
export function Isla({ abierto }: { abierto: boolean }) {
  const ahora = useAhora();
  const estado = useEstadoIsla(abierto);
  const enLinea = useEnLinea();
  const golHasta = useGolHasta();
  const ocurrencias = useDatos((s) => s.ocurrencias);
  const vista = vistaIsla({ ahora, golHasta, enLinea, ocurrencias, estado });

  return (
    <div className="pointer-events-none absolute inset-x-0 top-3 z-30 flex justify-center">
      <div
        data-isla={vista.tipo}
        // Con la música se puede abrir con el teclado para ver la compu.
        tabIndex={vista.tipo === "musica" ? 0 : -1}
        aria-label={vista.tipo === "musica" ? "Lo que suena y el estado de la compu" : undefined}
        onClick={(e) => e.stopPropagation()}
        className="isla pointer-events-auto relative overflow-hidden text-[13px] text-tinta"
      >
        <div role="status" className="absolute inset-0 flex items-center gap-2.5 px-4">
          {vista.tipo === "gol" && <VistaGol />}
          {vista.tipo === "sinRed" && (
            <>
              <i aria-hidden className="size-2 shrink-0 rounded-full bg-aviso" />
              <b className="font-medium">Sin internet</b>
              <span className="ml-auto text-tinta-2">uso lo último que guardé</span>
            </>
          )}
          {vista.tipo === "proximo" && (
            <>
              <i aria-hidden className="size-2 shrink-0 rounded-full bg-acento" />
              <b className="min-w-0 truncate font-medium">{vista.titulo}</b>
              <span className="ml-auto shrink-0 text-tinta-2">{textoMinutos(vista.minutos)}</span>
            </>
          )}
          {vista.tipo === "musica" && <VistaMusica sonando={vista.sonando} compu={estado?.compu ?? null} />}
          {vista.tipo === "compu" && <Medidas compu={estado?.compu ?? null} />}
        </div>
      </div>
    </div>
  );
}

function VistaGol() {
  const vivo = useDatos((s) => s.futbol?.datos?.equipos.find((e) => e.clave === "boca")?.enVivo ?? null);
  return (
    <div className="flex w-full items-center justify-between px-2">
      <strong className="text-[22px] font-semibold tracking-[-0.01em] text-gol-oro">¡Gol de Boca!</strong>
      {vivo && (
        <span className="text-[20px] font-semibold tabular-nums">
          {nombreCorto(vivo.local)} {golesDe(vivo, vivo.local.id)} – {golesDe(vivo, vivo.visitante.id)} {nombreCorto(vivo.visitante)}
          {vivo.minuto && <small className="ml-2 text-[13px] font-normal text-tinta-2">{vivo.minuto}</small>}
        </span>
      )}
    </div>
  );
}

function VistaMusica({ sonando, compu }: { sonando: Sonando; compu: ResumenCompu | null }) {
  const detalle = [sonando.artistas.join(", "), sonando.donde].filter(Boolean).join(" · ");
  return (
    <>
      <Ondas pausa={!sonando.sonando} />
      <div className="min-w-0 flex-1 self-center whitespace-nowrap leading-4">
        <b className="block truncate font-medium">{sonando.titulo}</b>
        <div className="desplegable">
          {detalle && <span className="mt-1 block truncate text-tinta-2">{detalle}</span>}
          {compu && (
            <div className="mt-3">
              <Medidas compu={compu} sinBateria />
            </div>
          )}
        </div>
      </div>
      {compu?.bateria && <Bateria porcentaje={compu.bateria.porcentaje} />}
    </>
  );
}

function Ondas({ pausa }: { pausa: boolean }) {
  return (
    <span aria-hidden className={`ondas flex h-4 shrink-0 items-center gap-0.5 ${pausa ? "pausa" : ""}`}>
      <i className="h-1.5" />
      <i className="h-3.5 [animation-delay:-0.4s]" />
      <i className="h-[9px] [animation-delay:-0.7s]" />
    </span>
  );
}

function Medidas({ compu, sinBateria = false }: { compu: ResumenCompu | null; sinBateria?: boolean }) {
  if (!compu) return <span className="text-tinta-2">Nova</span>;
  return (
    <span className="flex items-center gap-4 text-[12px] text-tinta-2 tabular-nums">
      <span>
        Procesador <b className="font-medium text-tinta">{Math.round(compu.cpu)} %</b>
      </span>
      <span>
        Memoria <b className="font-medium text-tinta">{Math.round(compu.memoria)} %</b>
      </span>
      {compu.bateria && (
        <span>
          Batería <b className="font-medium text-tinta">{compu.bateria.porcentaje} %</b>
          {!sinBateria && compu.bateria.enchufada && " (cargando)"}
        </span>
      )}
    </span>
  );
}

function Bateria({ porcentaje }: { porcentaje: number }) {
  return (
    <span className="flex shrink-0 items-center gap-1 self-center text-[12px] text-tinta-2 tabular-nums">
      <svg width="20" height="10" viewBox="0 0 20 10" fill="none" stroke="currentColor" aria-hidden>
        <rect x=".5" y=".5" width="16" height="9" rx="2.5" />
        <rect x="2" y="2" width={(13 * porcentaje) / 100} height="6" rx="1.2" fill="currentColor" stroke="none" />
        <path d="M18.5 3.5v3" strokeLinecap="round" />
      </svg>
      <span className="sr-only">Batería</span>
      {porcentaje}
    </span>
  );
}
