import { type KeyboardEvent, useEffect, useState } from "react";
import { BotonTexto, Campo } from "../components/Formulario";
import { api, mensajeDelAsistente } from "../lib/api";
import type { VistaBusqueda } from "../lib/tipos";

/**
 * Sección "Buscar en internet" de Ajustes (v0.7.4, SPEC 5.11). Va por su
 * cuenta, como la de Google Calendar: la key se guarda en el llavero de
 * Windows al tocar "Guardar" y nunca vuelve a la interfaz.
 */
export function AjustesBusqueda() {
  const [vista, setVista] = useState<VistaBusqueda | null>(null);
  const [editando, setEditando] = useState(false);
  const [key, setKey] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const [resultado, setResultado] = useState<{ bien: boolean; texto: string } | null>(null);

  useEffect(() => {
    api.obtenerBusqueda().then(setVista, (e: unknown) => setResultado({ bien: false, texto: mensajeDelAsistente(e) }));
  }, []);

  if (!vista) return null;

  async function hacer(paso: () => Promise<void>) {
    setResultado(null);
    setOcupado(true);
    try {
      await paso();
    } catch (e) {
      setResultado({ bien: false, texto: mensajeDelAsistente(e) });
    } finally {
      setOcupado(false);
    }
  }

  const guardar = () =>
    hacer(async () => {
      setVista(await api.guardarKeyBusqueda(key));
      setKey("");
      setEditando(false);
    });

  const probar = () => hacer(async () => setResultado({ bien: true, texto: await api.probarBusqueda() }));

  // Ajustes es un formulario: Enter en este campo guarda la key, no todo Ajustes.
  const alApretar = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (key.trim() && !ocupado) void guardar();
    }
  };

  const pedirKey = !vista.tieneKey || editando;

  return (
    <section className="mt-2 flex flex-col gap-4">
      <div>
        <h3 className="font-display text-[17px] italic text-tinta-2">Buscar en internet</h3>
        <p className="mt-1 text-[13px] leading-snug text-tinta-3">
          Para lo que Nova no sabe («¿quién ganó anoche River?», «¿a qué hora abre…?»): busca, lee unos pocos
          resultados y te contesta diciendo de dónde lo sacó, sin abrir el navegador.
        </p>
      </div>

      {pedirKey ? (
        <div className="flex flex-col gap-3">
          <Campo
            etiqueta="Key de Tavily"
            type="password"
            valor={key}
            alCambiar={setKey}
            placeholder={vista.tieneKey ? "Pegá la nueva" : "tvly-…"}
            maxLength={120}
            onKeyDown={alApretar}
          />
          <p className="text-[13px] leading-snug text-tinta-3">
            Es gratis y sin tarjeta: en app.tavily.com creá una cuenta y copiá la key. Alcanza para 1.000 búsquedas por
            mes. Va al llavero de Windows, nunca a un archivo.
          </p>
          <div className="flex items-baseline gap-4">
            <BotonTexto tono="principal" disabled={ocupado || !key.trim()} onClick={() => void guardar()}>
              Guardar
            </BotonTexto>
            {editando && (
              <BotonTexto
                onClick={() => {
                  setEditando(false);
                  setKey("");
                }}
              >
                Dejar la que estaba
              </BotonTexto>
            )}
          </div>
        </div>
      ) : (
        <div className="flex flex-col gap-1">
          <span className="text-[13px] text-tinta-3">Key de Tavily</span>
          <div className="flex flex-wrap items-baseline gap-4 text-[15px]">
            <span className="text-tinta-2">Guardada en el llavero de Windows</span>
            <BotonTexto disabled={ocupado} onClick={() => void probar()}>
              {ocupado ? "Probando…" : "Probar conexión"}
            </BotonTexto>
            <BotonTexto onClick={() => setEditando(true)}>Cambiar</BotonTexto>
            <BotonTexto
              tono="peligro"
              disabled={ocupado}
              onClick={() =>
                void hacer(async () => {
                  setVista(await api.guardarKeyBusqueda(""));
                })
              }
            >
              Borrar
            </BotonTexto>
          </div>
        </div>
      )}

      {resultado && (
        <p aria-live="polite" className={`text-[13px] ${resultado.bien ? "text-tinta-2" : "text-aviso"}`}>
          {resultado.texto}
        </p>
      )}
    </section>
  );
}
