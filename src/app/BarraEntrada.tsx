import { useEffect, useRef, useState } from "react";
import { api } from "../lib/api";
import { useAsistente } from "../store/asistente";

/** Escribir pausa la escucha (SPEC 5.1); vaciar la barra la retoma. */
function avisarEscritura(antes: string, ahora: string) {
  const pausar = antes.trim() === "" && ahora.trim() !== "";
  const reanudar = antes.trim() !== "" && ahora.trim() === "";
  if (pausar) void api.pausarEscucha().catch(() => {});
  if (reanudar) void api.reanudarEscucha().catch(() => {});
}

/**
 * Donde le escribís a Nova. Sin botón de micrófono: desde v0.5 Nova escucha
 * sola al abrir el panel (ver SPEC 5.1). Enter manda el mensaje; mientras
 * responde se puede seguir escribiendo el próximo, pero no mandarlo.
 */
export function BarraEntrada({ abierto }: { abierto: boolean }) {
  const [texto, setTexto] = useState("");
  const campo = useRef<HTMLInputElement>(null);
  const enviar = useAsistente((s) => s.enviar);
  const ocupado = useAsistente((s) => s.paso !== null);

  // Cada vez que se abre el panel, el foco va directo a la barra.
  useEffect(() => {
    if (abierto) campo.current?.focus();
  }, [abierto]);

  return (
    <form
      onClick={(e) => {
        e.stopPropagation();
        campo.current?.focus();
      }}
      onSubmit={(e) => {
        e.preventDefault();
        if (enviar(texto)) {
          avisarEscritura(texto, "");
          setTexto("");
        }
      }}
      className="flex h-[52px] w-full cursor-text items-center rounded-2xl bg-campo px-[18px] shadow-[inset_0_0_0_1px_var(--color-tinta-4),0_10px_30px_rgb(0_0_0/0.25)] transition-shadow duration-200 focus-within:shadow-[inset_0_0_0_1px_var(--color-acento),0_0_0_4px_var(--color-acento-suave)]"
    >
      <input
        ref={campo}
        value={texto}
        onChange={(e) => {
          avisarEscritura(texto, e.target.value);
          setTexto(e.target.value);
        }}
        aria-label="Pedile algo a Nova"
        aria-busy={ocupado}
        maxLength={2000}
        enterKeyHint="send"
        placeholder="Pedile algo a Nova"
        spellCheck={false}
        className="w-full bg-transparent text-[16px] text-tinta caret-acento outline-none placeholder:text-tinta-2 focus-visible:outline-none"
      />
    </form>
  );
}
