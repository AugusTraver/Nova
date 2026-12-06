import type { ReactNode } from "react";

interface SeccionProps {
  titulo: string;
  /** Dato chico al lado del título, ej. "4 pendientes". */
  detalle?: ReactNode;
  /** Acción a la derecha del título, ej. "Agregar". */
  accion?: ReactNode;
  className?: string;
  children: ReactNode;
}

/**
 * Un widget flotando sobre el vidrio: sin caja ni fondo, solo un título chico
 * y su contenido. Frena el clic para que tocar un widget no cierre el panel.
 */
export function Seccion({ titulo, detalle, accion, className = "", children }: SeccionProps) {
  return (
    <section onClick={(e) => e.stopPropagation()} className={`flex min-h-0 flex-col ${className}`}>
      <header className="mb-3 flex items-baseline gap-2">
        <h2 className="text-[13px] font-medium leading-5 text-tinta-2">{titulo}</h2>
        {detalle !== undefined && <span className="text-[13px] text-tinta-3">{detalle}</span>}
        {accion && <span className="ml-auto">{accion}</span>}
      </header>
      <div className="min-h-0 flex-1">{children}</div>
    </section>
  );
}
