import { useEffect, useState } from "react";
import { BotonTexto, Formulario, Interruptor } from "../components/Formulario";
import { type Pestana, Pestanas } from "../components/Pestanas";
import { api, mensajeDeError, mensajeDelAsistente } from "../lib/api";
import { atajoDesdeTecla, nombreAtajo } from "../lib/atajo";
import type {
  AjustesAvisos as TipoAjustesAvisos,
  AjustesClima,
  AjustesIa,
  AjustesNoticias,
  JugadorSeguido,
  Perfil,
  Ajustes as TipoAjustes,
  Regla,
  Reglas,
  TipoProveedor,
  VistaAjustesCompu,
  VistaVoz,
} from "../lib/tipos";
import { useDatos } from "../store/datos";
import { useDisposicion } from "../store/disposicion";
import { AjustesArranque, AjustesRespaldo, AjustesSobreNova } from "./AjustesApp";
import { AjustesAsistente } from "./AjustesAsistente";
import { AjustesAvisos } from "./AjustesAvisos";
import { AjustesBusqueda } from "./AjustesBusqueda";
import { AjustesCalendar } from "./AjustesCalendar";
import { AjustesCompu } from "./AjustesCompu";
import { AjustesGmail, aLista, type TextoGmail } from "./AjustesGmail";
import { AjustesInternet } from "./AjustesInternet";
import { AjustesPerfil } from "./AjustesPerfil";
import { AjustesSpotify } from "./AjustesSpotify";
import { AjustesVoz } from "./AjustesVoz";

const REGLAS: { clave: keyof Reglas; texto: string; ayuda: string }[] = [
  { clave: "examen", texto: "Antes de un examen", ayuda: "{materia} es el nombre de la materia" },
  { clave: "entrega", texto: "Antes de una entrega", ayuda: "{entrega} es el título de la entrega" },
  { clave: "cumpleanos", texto: "Antes de un cumpleaños", ayuda: "{persona} es de quién es el cumple" },
];

type ClavePestana = "general" | "asistente" | "voz" | "conexiones" | "compu" | "avisos" | "datos";

/**
 * Ajustes por pestañas (v0.8): se ve una a la vez y hay un solo "Guardar" para
 * todas. Calendar y Búsqueda se guardan solas, como antes.
 */
export function Ajustes({ alTerminar }: { alTerminar: () => void }) {
  const recargar = useDatos((s) => s.recargar);
  const [ajustes, setAjustes] = useState<TipoAjustes | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);
  const [capturando, setCapturando] = useState(false);
  const [pestana, setPestana] = useState<ClavePestana>("general");
  const [ia, setIa] = useState<AjustesIa | null>(null);
  const [conKey, setConKey] = useState<TipoProveedor[]>([]);
  const [keysNuevas, setKeysNuevas] = useState<Partial<Record<TipoProveedor, string>>>({});
  const [jugadores, setJugadores] = useState<JugadorSeguido[] | null>(null);
  const [noticias, setNoticias] = useState<AjustesNoticias | null>(null);
  const [clima, setClima] = useState<AjustesClima | null>(null);
  const [voz, setVoz] = useState<VistaVoz | null>(null);
  const [perfil, setPerfil] = useState<Perfil | null>(null);
  const [avisos, setAvisos] = useState<TipoAjustesAvisos | null>(null);
  const [compu, setCompu] = useState<VistaAjustesCompu | null>(null);
  const [keyYoutube, setKeyYoutube] = useState<string | null>(null);
  const [gmail, setGmail] = useState<TextoGmail | null>(null);
  // Los widgets vuelven a su lugar en el momento (no esperan a "Guardar").
  const widgetsMovidos = useDisposicion((s) => Object.keys(s.disposicion).length > 0);
  const restablecerWidgets = useDisposicion((s) => s.restablecer);

  // Mientras Ajustes está abierto Nova no escucha (ni "Oye Nova"). Si se
  // cierra el panel con Ajustes abierto, Rust levanta la pausa igual.
  useEffect(() => {
    void api.pausaPorAjustes(true).catch(() => {});
    return () => void api.pausaPorAjustes(false).catch(() => {});
  }, []);

  useEffect(() => {
    api.obtenerAjustes().then(setAjustes, (e: unknown) => setError(mensajeDeError(e)));
    const fallo = (e: unknown) => setError(mensajeDeError(e));
    api.obtenerJugadores().then(setJugadores, fallo);
    api.obtenerAjustesNoticias().then(setNoticias, fallo);
    api.obtenerAjustesClima().then(setClima, fallo);
    api.estadoVoz().then(setVoz, fallo);
    api.obtenerPerfil().then(setPerfil, fallo);
    api.obtenerAvisos().then(setAvisos, fallo);
    api.obtenerAjustesCompu().then(setCompu, fallo);
    api.obtenerAjustesGmail().then((g) => setGmail({ facu: g.facu.join(", "), importantes: g.importantes.join(", ") }), fallo);
    api.obtenerAjustesIa().then(
      (vista) => {
        setIa(vista.ajustes);
        setConKey(vista.conKey);
      },
      (e: unknown) => setError(mensajeDelAsistente(e)),
    );
  }, []);

  /** Guarda proveedores, modelos y keys (las keys van derecho al llavero). */
  async function guardarIa() {
    if (!ia) return;
    const vista = await api.guardarAjustesIa(ia);
    setIa(vista.ajustes);
    let con = vista.conKey;
    for (const [proveedor, key] of Object.entries(keysNuevas) as [TipoProveedor, string][]) {
      const queda = await api.guardarApiKey(key, proveedor);
      con = [...con.filter((p) => p !== proveedor), ...(queda ? [proveedor] : [])];
    }
    setConKey(con);
    setKeysNuevas({});
  }

  function cambiarKey(proveedor: TipoProveedor, key: string | null) {
    setKeysNuevas(({ [proveedor]: _, ...resto }) => (key === null ? resto : { ...resto, [proveedor]: key }));
  }

  // Mientras se elige el atajo, la próxima combinación con Ctrl/Alt/Shift
  // queda como nuevo atajo. Esc cancela. Se escucha en la fase de captura y se
  // frena el evento para que no lo use nada más (ni el Esc que cierra el panel).
  useEffect(() => {
    if (!capturando) return;
    const alTeclear = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        setCapturando(false);
        return;
      }
      const atajo = atajoDesdeTecla(e);
      if (atajo) {
        setAjustes((a) => (a ? { ...a, atajo } : a));
        setCapturando(false);
      }
    };
    window.addEventListener("keydown", alTeclear, { capture: true });
    return () => window.removeEventListener("keydown", alTeclear, { capture: true });
  }, [capturando]);

  const cambiarRegla = (clave: keyof Reglas, cambios: Partial<Regla>) =>
    setAjustes((a) => (a ? { ...a, reglas: { ...a.reglas, [clave]: { ...a.reglas[clave], ...cambios } } } : a));

  async function guardar() {
    if (!ajustes) return;
    setGuardando(true);
    setError(null);
    try {
      await api.guardarAjustes(ajustes);
      if (perfil) await api.guardarPerfil(perfil);
      if (avisos) await api.guardarAvisos(avisos);
      if (gmail) await api.guardarAjustesGmail({ facu: aLista(gmail.facu), importantes: aLista(gmail.importantes) });
      await guardarIa();
      if (compu) {
        // Rust resuelve y valida las carpetas: si una no sirve, el error dice cuál.
        const vista = await api.guardarAjustesCompu(compu.ajustes);
        setCompu(vista);
        if (keyYoutube !== null) {
          const tiene = await api.guardarKeyYoutube(keyYoutube);
          setCompu({ ...vista, tieneKeyYoutube: tiene });
          setKeyYoutube(null);
        }
      }
      if (jugadores) await api.guardarJugadores(jugadores);
      if (noticias) await api.guardarAjustesNoticias(noticias);
      if (clima) await api.guardarAjustesClima(clima);
      if (voz) await api.guardarAjustesVoz(voz.ajustes);
      // Las reglas pueden haber creado o borrado automáticas
      await recargar("responsabilidades", "futbol", "noticias", "clima");
      alTerminar();
    } catch (e) {
      setError(mensajeDelAsistente(e));
    } finally {
      setGuardando(false);
    }
  }

  if (!ajustes) {
    return (
      <p className="text-[15px] text-tinta-3">
        {error ?? "Cargando ajustes…"}{" "}
        {error && <BotonTexto onClick={alTerminar}>Volver</BotonTexto>}
      </p>
    );
  }

  const general = (
    <>
      {perfil && <AjustesPerfil perfil={perfil} alCambiar={setPerfil} />}

      <section className="mt-2 flex flex-col gap-1.5">
        <h3 className="text-[13px] text-tinta-3">Atajo para abrir y cerrar Nova</h3>
        <div className="flex items-baseline gap-4">
          <span aria-live="polite" className="font-display text-[22px] font-[350]">
            {capturando ? <span className="italic text-tinta-2">Apretá la combinación…</span> : nombreAtajo(ajustes.atajo)}
          </span>
          <BotonTexto onClick={() => setCapturando((c) => !c)}>{capturando ? "Cancelar" : "Cambiar"}</BotonTexto>
        </div>
        <p className="text-[13px] text-tinta-3">Tiene que llevar Ctrl, Alt o Shift.</p>
      </section>

      <AjustesArranque />

      <section className="mt-2 flex flex-col gap-1.5">
        <h3 className="text-[13px] text-tinta-3">Widgets</h3>
        <div className="flex items-baseline gap-4">
          <p className="text-[15px] text-tinta-2">
            {widgetsMovidos ? "Algunos están donde los dejaste." : "Todos en su lugar de siempre."}
          </p>
          {widgetsMovidos && <BotonTexto onClick={() => void restablecerWidgets()}>Volver a su lugar</BotonTexto>}
        </div>
        <p className="text-[13px] text-tinta-3">Arrastralos de cualquier parte que no sea un botón.</p>
      </section>
    </>
  );

  const reglas = (
    <section className="mt-2 flex flex-col gap-4">
      <div>
        <h3 className="font-display text-[17px] italic text-tinta-2">Responsabilidades automáticas</h3>
        <p className="mt-1 text-[13px] leading-snug text-tinta-3">
          Cuando cargás un examen, una entrega o un cumpleaños, Nova te anota qué hacer antes.
        </p>
      </div>
      {REGLAS.map(({ clave, texto, ayuda }) => {
        const regla = ajustes.reglas[clave];
        return (
          <div key={clave} className="flex flex-col gap-2">
            <Interruptor texto={texto} valor={regla.activa} alCambiar={(activa) => cambiarRegla(clave, { activa })} />
            {regla.activa && (
              <div className="grid grid-cols-[1fr_auto] items-end gap-4 pl-[1.375rem]">
                <label className="flex min-w-0 flex-col gap-1">
                  <span className="text-[13px] text-tinta-3">Título · {ayuda}</span>
                  <input
                    value={regla.plantilla}
                    onChange={(e) => cambiarRegla(clave, { plantilla: e.target.value })}
                    spellCheck={false}
                    maxLength={120}
                    className="w-full border-b border-tinta-4 bg-transparent pb-1.5 text-[16px] text-tinta outline-none focus:border-tinta-2 focus-visible:outline-none"
                  />
                </label>
                <label className="flex flex-col gap-1">
                  <span className="text-[13px] text-tinta-3">Días antes</span>
                  <input
                    type="number"
                    min={0}
                    max={60}
                    value={regla.diasAntes}
                    onChange={(e) => cambiarRegla(clave, { diasAntes: Math.max(0, Math.min(60, Number(e.target.value) || 0)) })}
                    className="w-16 border-b border-tinta-4 bg-transparent pb-1.5 text-[16px] text-tinta outline-none focus:border-tinta-2 focus-visible:outline-none"
                  />
                </label>
              </div>
            )}
          </div>
        );
      })}
    </section>
  );

  const pestanas: Pestana<ClavePestana>[] = [
    { clave: "general", texto: "General", contenido: general },
    {
      clave: "asistente",
      texto: "Asistente",
      contenido: ia && (
        <AjustesAsistente
          ia={ia}
          alCambiar={setIa}
          conKey={conKey}
          keysNuevas={keysNuevas}
          alCambiarKey={cambiarKey}
          guardarIa={guardarIa}
        />
      ),
    },
    {
      clave: "voz",
      texto: "Voz",
      contenido: voz && (
        <AjustesVoz
          vista={voz}
          alCambiar={(ajustes) => setVoz({ ...voz, ajustes })}
          alBajar={() => void api.estadoVoz().then(setVoz)}
          alCambiarKey={(proveedor, tiene) =>
            setVoz((v) => (v ? { ...v, conKey: [...v.conKey.filter((p) => p !== proveedor), ...(tiene ? [proveedor] : [])] } : v))
          }
        />
      ),
    },
    {
      clave: "conexiones",
      texto: "Conexiones",
      contenido: (
        <>
          <AjustesCalendar />
          {gmail && <AjustesGmail texto={gmail} alCambiar={setGmail} />}
          <AjustesSpotify />
          <AjustesBusqueda />
        </>
      ),
    },
    {
      clave: "compu",
      texto: "Compu",
      contenido: compu && (
        <AjustesCompu
          ajustes={compu.ajustes}
          alCambiar={(ajustes) => setCompu({ ...compu, ajustes })}
          carpetasPorDefecto={compu.carpetasPorDefecto}
          tieneKeyYoutube={compu.tieneKeyYoutube}
          keyNueva={keyYoutube}
          alCambiarKey={setKeyYoutube}
        />
      ),
    },
    {
      clave: "avisos",
      texto: "Avisos",
      contenido: (
        <>
          {avisos && <AjustesAvisos avisos={avisos} alCambiar={setAvisos} />}
          {reglas}
        </>
      ),
    },
    {
      clave: "datos",
      texto: "Datos",
      contenido: (
        <>
          {jugadores && noticias && clima && (
            <AjustesInternet
              jugadores={jugadores}
              alCambiarJugadores={setJugadores}
              noticias={noticias}
              alCambiarNoticias={setNoticias}
              clima={clima}
              alCambiarClima={setClima}
            />
          )}
          <AjustesRespaldo />
          <AjustesSobreNova />
        </>
      ),
    },
  ];

  return (
    <Formulario titulo="Ajustes" error={error} guardando={guardando} alGuardar={() => void guardar()} alCancelar={alTerminar}>
      <Pestanas etiqueta="Secciones de Ajustes" pestanas={pestanas} elegida={pestana} alElegir={setPestana} />
    </Formulario>
  );
}
