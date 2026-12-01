import type { VistaBorrador } from "../lib/tipos";

/**
 * Un borrador de Gmail (v0.8) debajo de la esfera mientras espera el "sí":
 * para quién, el asunto y el texto, sin recuadros. Nova nunca lo manda:
 * queda en Borradores y lo mandás vos desde Gmail.
 */
export function Borrador({ vista }: { vista: VistaBorrador }) {
  return (
    <figure className="mt-2.5 w-full text-left">
      <figcaption className="mb-2 text-center text-[13px] text-tinta-3">
        Para {vista.para}
        {vista.asunto && <> · {vista.asunto}</>}
      </figcaption>
      <p className="max-h-[13rem] overflow-y-auto whitespace-pre-wrap break-words border-l-2 border-resalte pl-3 text-[14.5px] leading-snug text-tinta-2">
        {vista.texto}
      </p>
      <p className="mt-1.5 text-center text-[13px] text-tinta-3">Queda en Borradores: lo mandás vos desde Gmail.</p>
    </figure>
  );
}
