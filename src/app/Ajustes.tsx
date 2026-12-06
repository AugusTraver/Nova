import { type SyntheticEvent, useEffect, useId, useRef, useState } from "react";
import { BotonTexto, Interruptor } from "../components/Formulario";
import { pestanaPorAtajo, pestanaPorTecla } from "../lib/pestanas";
import type { Interfaz } from "../lib/interfaz";
import { useInterfaz } from "../store/interfaz";
import { AjustesInterfaz, VistaPrevia } from "./AjustesInterfaz";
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

type ClavePestana = "general" | "interfaz" | "asistente" | "voz" | "conexiones" | "compu" | "avisos" | "datos";

interface Pestana {
  clave: ClavePestana;
  texto: string;
  /** Lo que dice el panel de la derecha cuando no hay ninguna fila elegida. */
  descripcion: string;
  contenido: React.ReactNode;
}

/** Lo que explica el panel de la derecha: la fila con el mouse o el foco. */
interface Ayuda {
  titulo: string;
  texto: string;
}

/** Sube la fila (o el grupo) con `data-ayuda` más cercana al elemento. */
function ayudaDe(objetivo: EventTarget | null): Ayuda | null {
  const el = objetivo instanceof Element ? objetivo.closest<HTMLElement>("[data-ayuda]") : null;
  if (!el?.dataset.ayuda) return null;
  return { titulo: el.dataset.titulo ?? "", texto: el.dataset.ayuda };
}

/** Escribiendo en un campo, Q y E son letras, no atajos. */
function escribiendo(el: EventTarget | null): boolean {
  return el instanceof HTMLElement && (el.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName));
}

interface AjustesProps {
  alTerminar: () => void;
  /** El panel está a la vista (si se cierra con Ajustes abierto, al volver siguen ahí). */
  abierto: boolean;
}

/**
 * Ajustes a pantalla completa (v0.9.1): las pestañas arriba (también con Q y
 * E), los ajustes a la izquierda y a la derecha la explicación de lo que
 * tenés seleccionado (o la vista previa, en Interfaz). Abajo, "Descartar
 * cambios", "Volver" (Esc) y un solo "Guardar" para todo. Calendar y
 * Búsqueda se guardan solas, como antes.
 */
export function Ajustes(props: AjustesProps) {
  // "Descartar cambios" vuelve a armar todo desde lo guardado.
  const [vuelta, setVuelta] = useState(0);
  return <ContenidoAjustes key={vuelta} {...props} alDescartar={() => setVuelta((v) => v + 1)} />;
}

function ContenidoAjustes({ alTerminar, abierto, alDescartar }: AjustesProps & { alDescartar: () => void }) {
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
  const [interfaz, setInterfaz] = useState<Interfaz>(() => useInterfaz.getState().guardada);
  const [ayuda, setAyuda] = useState<Ayuda | null>(null);
  const base = useId();
  const botones = useRef<(HTMLButtonElement | null)[]>([]);
  // Los widgets vuelven a su lugar en el momento (no esperan a "Guardar").
  const widgetsMovidos = useDisposicion((s) => Object.keys(s.disposicion).length > 0);
  const restablecerWidgets = useDisposicion((s) => s.restablecer);

  // Mientras Ajustes está a la vista Nova no escucha (ni "Oye Nova"). Si se
  // cierra el panel con Ajustes abierto, Rust levanta la pausa; al volver a
  // abrirlo, Ajustes sigue ahí y la pausa se vuelve a pedir.
  useEffect(() => {
    if (!abierto) return;
    void api.pausaPorAjustes(true).catch(() => {});
    return () => void api.pausaPorAjustes(false).catch(() => {});
  }, [abierto]);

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
      if (interfaz !== useInterfaz.getState().guardada) await useInterfaz.getState().aplicar(interfaz);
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
      <div className="ajustes grid h-full place-items-center">
        <p className="text-[15px] text-tinta-2">
          {error ?? "Cargando ajustes…"}{" "}
          {error && <BotonTexto onClick={alTerminar}>Volver</BotonTexto>}
        </p>
      </div>
    );
  }

  const general = (
    <>
      {perfil && <AjustesPerfil perfil={perfil} alCambiar={setPerfil} />}

      <section className="mt-2 flex flex-col gap-1.5">
        <h3 className="text-[13px] text-tinta-3">Atajo para abrir y cerrar Nova</h3>
        <div className="flex items-baseline gap-4">
          <span aria-live="polite" className="font-display text-[22px] font-medium">
            {capturando ? <span className="text-tinta-2">Apretá la combinación…</span> : nombreAtajo(ajustes.atajo)}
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
        <h3 className="font-display text-[17px] text-tinta-2">Responsabilidades automáticas</h3>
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

  const pestanas: Pestana[] = [
    {
      clave: "general",
      texto: "General",
      descripcion: "Cómo te llama Nova, el atajo para abrirla, el arranque con Windows y los widgets.",
      contenido: general,
    },
    {
      clave: "interfaz",
      texto: "Interfaz",
      descripcion: "Cómo se ve el panel. Elegí un estilo o cambiale piezas; la vista previa lo muestra antes de guardarlo.",
      contenido: <AjustesInterfaz interfaz={interfaz} alCambiar={setInterfaz} />,
    },
    {
      clave: "asistente",
      texto: "Asistente",
      descripcion: "Qué inteligencia artificial usa Nova para contestarte, y sus keys (van al llavero de Windows).",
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
      descripcion: "Cómo te escucha y con qué voz te habla, y la palabra «Oye Nova».",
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
      descripcion: "Google Calendar, Gmail, Spotify y el buscador de internet.",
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
      descripcion: "Qué carpetas y programas puede usar Nova en la compu.",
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
      descripcion: "Cuándo te avisa Nova y las responsabilidades que anota sola.",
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
      descripcion: "Fútbol, noticias y clima, y cómo llevar Nova a otra compu.",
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

  const indice = Math.max(
    0,
    pestanas.findIndex((p) => p.clave === pestana),
  );
  const irA = (destino: number, enfocar: boolean) => {
    setPestana(pestanas[destino].clave);
    setAyuda(null);
    if (enfocar) botones.current[destino]?.focus();
  };

  return (
    <AjustesPantalla
      pestanas={pestanas}
      indice={indice}
      irA={irA}
      base={base}
      botones={botones}
      ayuda={ayuda}
      alAyuda={setAyuda}
      derecha={pestana === "interfaz" ? <VistaPrevia interfaz={interfaz} /> : null}
      error={error}
      guardando={guardando}
      alGuardar={() => void guardar()}
      alVolver={alTerminar}
      alDescartar={alDescartar}
    />
  );
}

interface PantallaProps {
  pestanas: Pestana[];
  indice: number;
  irA: (destino: number, enfocar: boolean) => void;
  base: string;
  botones: React.RefObject<(HTMLButtonElement | null)[]>;
  ayuda: Ayuda | null;
  alAyuda: (ayuda: Ayuda | null) => void;
  /** Lo que va arriba del panel de la derecha (la vista previa en Interfaz). */
  derecha: React.ReactNode;
  error: string | null;
  guardando: boolean;
  alGuardar: () => void;
  alVolver: () => void;
  alDescartar: () => void;
}

/** El armado de la pantalla de Ajustes: pestañas, dos columnas y la barra de abajo. */
function AjustesPantalla({
  pestanas,
  indice,
  irA,
  base,
  botones,
  ayuda,
  alAyuda,
  derecha,
  error,
  guardando,
  alGuardar,
  alVolver,
  alDescartar,
}: PantallaProps) {
  const elegida = pestanas[indice];

  // Al entrar, el foco va a la pestaña (si no, queda en la barra de Nova, que está debajo).
  const montado = useRef(false);
  useEffect(() => {
    if (montado.current) return;
    montado.current = true;
    botones.current[indice]?.focus();
  }, [botones, indice]);

  // Q y E cambian de pestaña desde cualquier lado (salvo escribiendo).
  useEffect(() => {
    const alTeclear = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.altKey || e.metaKey || escribiendo(e.target)) return;
      const destino = pestanaPorAtajo(e.key, indice, pestanas.length);
      if (destino === null) return;
      e.preventDefault();
      // Si el foco estaba en una pestaña, pasa a la nueva.
      irA(destino, botones.current.some((b) => b === document.activeElement));
    };
    window.addEventListener("keydown", alTeclear);
    return () => window.removeEventListener("keydown", alTeclear);
  }, [indice, pestanas.length, irA]);

  // No es un <form>: adentro va la vista previa, que tiene su propia barra
  // (un form no puede ir dentro de otro). Enter en un campo guarda igual.
  const alTeclearEnter = (e: React.KeyboardEvent) => {
    const el = e.target;
    if (e.key !== "Enter" || !(el instanceof HTMLInputElement) || ["checkbox", "radio", "button"].includes(el.type)) return;
    e.preventDefault();
    if (!guardando) alGuardar();
  };
  const mirar = (e: SyntheticEvent) => {
    const nueva = ayudaDe(e.target);
    if (nueva) alAyuda(nueva);
  };

  return (
    <div role="region" aria-label="Ajustes" onKeyDown={alTeclearEnter} className="ajustes flex h-full flex-col">
      <header className="flex h-16 shrink-0 items-center gap-8 border-b border-tinta-4 px-[var(--spacing-margen)]">
        <h1 className="w-40 shrink-0 text-[20px] font-semibold tracking-[-0.01em]">{elegida.texto}</h1>
        <div
          role="tablist"
          aria-label="Secciones de Ajustes"
          onKeyDown={(e) => {
            const destino = pestanaPorTecla(e.key, indice, pestanas.length);
            if (destino === null) return;
            e.preventDefault();
            irA(destino, true);
          }}
          className="flex h-full flex-1 items-stretch justify-center gap-1"
        >
          <span aria-hidden className="tecla self-center">
            Q
          </span>
          {pestanas.map((p, i) => {
            const activa = i === indice;
            return (
              <button
                key={p.clave}
                ref={(el) => {
                  botones.current[i] = el;
                }}
                type="button"
                role="tab"
                id={`${base}-pestana-${p.clave}`}
                aria-selected={activa}
                aria-controls={`${base}-panel-${p.clave}`}
                tabIndex={activa ? 0 : -1}
                onClick={() => irA(i, false)}
                className={`relative px-4 text-[15px] font-medium transition-colors duration-150 ${
                  activa ? "bg-tinta-4 text-tinta" : "text-tinta-2 hover:bg-tinta-4/60 hover:text-tinta"
                }`}
              >
                {p.texto}
                {activa && <span aria-hidden className="absolute inset-x-0 bottom-0 h-[2px] bg-acento" />}
              </button>
            );
          })}
          <span aria-hidden className="tecla self-center">
            E
          </span>
        </div>
        <span className="w-40 shrink-0" />
      </header>

      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
        <div
          className="min-h-0 overflow-y-auto border-r border-tinta-4 px-[var(--spacing-margen)] py-8"
          onPointerOver={mirar}
          onFocus={mirar}
        >
          {pestanas.map((p, i) => (
            <div
              key={p.clave}
              role="tabpanel"
              id={`${base}-panel-${p.clave}`}
              aria-labelledby={`${base}-pestana-${p.clave}`}
              hidden={i !== indice}
              className="mx-auto flex max-w-[720px] flex-col gap-3.5"
            >
              {p.contenido}
            </div>
          ))}
        </div>

        <aside aria-live="polite" className="flex min-h-0 flex-col gap-6 overflow-y-auto px-12 py-10">
          {derecha}
          <div>
            <h2 className="text-[24px] font-semibold leading-tight tracking-[-0.01em]">{ayuda?.titulo || elegida.texto}</h2>
            <p className="mt-3 max-w-[52ch] text-[15px] leading-[24px] text-tinta-2">{ayuda?.texto ?? elegida.descripcion}</p>
          </div>
        </aside>
      </div>

      <footer className="flex h-16 shrink-0 items-center gap-3 border-t border-tinta-4 px-[var(--spacing-margen)]">
        <p aria-live="polite" className="min-w-0 flex-1 truncate text-[14px] text-aviso">
          {error}
        </p>
        <button type="button" onClick={alDescartar} className="boton-ajustes">
          Descartar cambios
        </button>
        <button type="button" onClick={alVolver} className="boton-ajustes">
          <span aria-hidden className="tecla">
            Esc
          </span>
          Volver
        </button>
        <button type="button" onClick={alGuardar} disabled={guardando} className="boton-ajustes principal">
          {guardando ? "Guardando…" : "Guardar"}
        </button>
      </footer>
    </div>
  );
}
