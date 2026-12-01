import { type KeyboardEvent, useEffect, useState } from "react";
import { BotonTexto, Campo } from "../components/Formulario";
import { api, mensajeDelAsistente } from "../lib/api";
import type { VistaSpotify } from "../lib/tipos";

/**
 * Sección "Spotify" de Ajustes (v0.8, SPEC 5.14). Va por su cuenta, como la
 * de Google: el ID del cliente y el permiso van al llavero de Windows y
 * nunca vuelven a la interfaz. Manejar la música pide Premium.
 */
export function AjustesSpotify() {
  const [vista, setVista] = useState<VistaSpotify | null>(null);
  const [editando, setEditando] = useState(false);
  const [id, setId] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);

  useEffect(() => {
    api.obtenerSpotify().then(setVista, (e: unknown) => setAviso(mensajeDelAsistente(e)));
  }, []);

  if (!vista) return null;

  async function hacer(paso: () => Promise<VistaSpotify>) {
    setAviso(null);
    setOcupado(true);
    try {
      setVista(await paso());
    } catch (e) {
      setAviso(mensajeDelAsistente(e));
      setVista(await api.obtenerSpotify().catch(() => vista));
    } finally {
      setOcupado(false);
    }
  }

  const guardarCliente = () =>
    hacer(async () => {
      const nueva = await api.guardarClienteSpotify(id);
      setId("");
      setEditando(false);
      return nueva;
    });

  const conectar = () =>
    hacer(async () => {
      setVista((v) => (v ? { ...v, conectando: true } : v));
      return api.conectarSpotify();
    });

  const pedirCliente = !vista.tieneCliente || editando;
  // Ajustes es un formulario: Enter acá guarda el ID, no todo Ajustes.
  const alApretar = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (id.trim() && !ocupado) void guardarCliente();
    }
  };

  const estado = vista.conectando
    ? "Esperando que aceptes en el navegador…"
    : vista.conectado
      ? "Conectado. Probá «poné algo para estudiar»."
      : vista.tieneCliente
        ? "Sin conectar."
        : "Falta el ID del cliente.";

  return (
    <section className="mt-2 flex flex-col gap-3">
      <div>
        <h3 className="font-display text-[17px] italic text-tinta-2">Spotify</h3>
        <p className="mt-1 text-[13px] leading-snug text-tinta-3">
          Para poner música, pasar de tema y saber qué suena (pide Premium). Sin conectar, pausar y pasar andan igual con
          las teclas de medios.
        </p>
      </div>

      <p aria-live="polite" className="text-[15px] text-tinta-2">
        {estado}
      </p>

      {pedirCliente && !vista.conectando && (
        <div className="flex flex-col gap-3">
          <Campo etiqueta="ID del cliente" valor={id} alCambiar={setId} placeholder="32 letras y números" maxLength={64} onKeyDown={alApretar} />
          <p className="text-[13px] leading-snug text-tinta-3">
            Creá una app en developer.spotify.com (Dashboard → Create app, con «Web API») y en «Redirect URIs» poné{" "}
            <span className="text-tinta-2 [overflow-wrap:anywhere]">{vista.redireccion}</span>. El ID va al llavero de
            Windows, nunca a un archivo.
          </p>
          <div className="flex items-baseline gap-4">
            <BotonTexto tono="principal" disabled={ocupado || !id.trim()} onClick={() => void guardarCliente()}>
              Guardar
            </BotonTexto>
            {editando && <BotonTexto onClick={() => setEditando(false)}>Dejar el que estaba</BotonTexto>}
          </div>
        </div>
      )}

      {vista.conectando && (
        <div className="flex items-baseline gap-4">
          <p className="text-[13px] leading-snug text-tinta-3">Aceptá en el navegador y volvé.</p>
          <BotonTexto onClick={() => void api.cancelarConexionSpotify()}>Cancelar</BotonTexto>
        </div>
      )}

      {!pedirCliente && !vista.conectando && (
        <div className="flex items-baseline gap-4">
          {vista.conectado ? (
            <BotonTexto tono="peligro" disabled={ocupado} onClick={() => void hacer(() => api.desconectarSpotify())}>
              Desconectar
            </BotonTexto>
          ) : (
            <BotonTexto tono="principal" disabled={ocupado} onClick={() => void conectar()}>
              Conectar con Spotify
            </BotonTexto>
          )}
          <BotonTexto onClick={() => setEditando(true)}>Cambiar el cliente</BotonTexto>
        </div>
      )}

      {aviso && (
        <p aria-live="polite" className="text-[13px] text-aviso">
          {aviso}
        </p>
      )}
    </section>
  );
}
