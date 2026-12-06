import { aFecha, fechaLarga, formatearHora, horaDe } from "../lib/fechas";
import { grupoDe } from "../lib/responsabilidades";
import { climaCorto, futbolDeHoy } from "../lib/resumen";
import { useDatos } from "../store/datos";
import { saludo } from "../theme/cielo";

function plural(n: number, uno: string, varios: string, ninguno: string): string {
  if (n === 0) return ninguno;
  return `${n} ${n === 1 ? uno : varios}`;
}

/** El saludo, la fecha (con el clima) y el día contado en una oración. */
export function ResumenDelDia({ ahora, centrado = false }: { ahora: Date; centrado?: boolean }) {
  const ocurrencias = useDatos((s) => s.ocurrencias);
  const responsabilidades = useDatos((s) => s.responsabilidades);
  const futbol = useDatos((s) => s.futbol);
  const clima = useDatos((s) => s.clima);
  const hoy = aFecha(ahora);

  const eventosHoy = ocurrencias.filter((o) => o.fecha === hoy);
  const primeroConHora = eventosHoy.find((o) => !o.evento.todoElDia);
  const paraHoy = responsabilidades.filter((r) => r.estado === "pendiente" && ["vencidas", "hoy"].includes(grupoDe(r, ahora)));
  const partido = futbolDeHoy(futbol?.datos ?? null, ahora);
  const tiempo = clima?.mostrar && clima.clima.datos ? climaCorto(clima.clima.datos) : null;

  return (
    <section onClick={(e) => e.stopPropagation()} className={centrado ? "text-center" : "text-left"}>
      <h1 className="font-display text-[clamp(28px,min(2.8cqw,4.6cqh),40px)] font-semibold leading-[1.1] tracking-[-0.03em]">{saludo(ahora)}.</h1>
      <p className="mt-2 text-[15px] leading-6 text-tinta-2">
        {fechaLarga(ahora)}, {formatearHora(ahora)}
        {tiempo && <span className="text-tinta-3"> · {tiempo}</span>}
      </p>
      <p className={`mt-3 max-w-[40ch] text-[17px] leading-[26px] text-tinta-2 ${centrado ? "mx-auto" : ""}`}>
        Hoy tenés <span className="text-tinta">{plural(eventosHoy.length, "evento", "eventos", "ningún evento")}</span>
        {primeroConHora && <> desde las {horaDe(primeroConHora.inicio)}</>} y{" "}
        <span className="text-tinta">{plural(paraHoy.length, "cosa pendiente", "cosas pendientes", "nada pendiente")}</span> para hoy.
        {partido && <span className="text-aviso"> {partido}</span>}
      </p>
    </section>
  );
}
