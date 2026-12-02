import { type KeyboardEvent, useEffect, useState } from "react";
import { BotonTexto, Campo, Interruptor } from "../components/Formulario";
import { api, mensajeDelAsistente } from "../lib/api";
import type { VistaApp } from "../lib/tipos";

/** La vista se pide una vez y la comparten las dos secciones. */
function useVistaApp() {
  const [vista, setVista] = useState<VistaApp | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);
  useEffect(() => {
    api.obtenerApp().then(setVista, (e: unknown) => setAviso(mensajeDelAsistente(e)));
  }, []);
  return { vista, setVista, aviso, setAviso };
}

/**
 * Ajustes > General (v0.9): arrancar con Windows. Se guarda en el momento,
 * como Calendar, porque lo que manda es el registro de Windows.
 */
export function AjustesArranque() {
  const { vista, setVista, aviso, setAviso } = useVistaApp();
  if (!vista) return aviso ? <p className="text-[13px] text-tinta-3">{aviso}</p> : null;

  async function cambiar(activo: boolean) {
    setAviso(null);
    try {
      const quedo = await api.guardarArranque(activo);
      setVista((v) => (v ? { ...v, arranque: quedo } : v));
    } catch (e) {
      setAviso(mensajeDelAsistente(e));
    }
  }

  return (
    <section className="mt-2 flex flex-col gap-1.5">
      <h3 className="text-[13px] text-tinta-3">Al prender la compu</h3>
      {vista.instalada ? (
        <Interruptor texto="Abrir Nova al iniciar Windows" valor={vista.arranque} alCambiar={(v) => void cambiar(v)} />
      ) : (
        <p className="text-[15px] text-tinta-2">Se elige en la versión instalada. Mientras desarrollás no se toca el inicio de Windows.</p>
      )}
      <p className="text-[13px] text-tinta-3">
        {aviso ?? "Arranca oculta, en la bandeja: el panel se abre con el atajo o diciendo «Oye Nova»."}
      </p>
    </section>
  );
}

/** Ajustes > Datos (v0.9): la versión y las carpetas, para no abrir la terminal. */
export function AjustesSobreNova() {
  const { vista, aviso, setAviso } = useVistaApp();
  if (!vista) return null;

  const abrir = (cual: "datos" | "registro") => {
    setAviso(null);
    api.abrirCarpetaApp(cual).catch((e: unknown) => setAviso(mensajeDelAsistente(e)));
  };

  return (
    <section className="mt-2 flex flex-col gap-1.5">
      <h3 className="font-display text-[17px] italic text-tinta-2">Sobre Nova</h3>
      <p className="text-[15px] text-tinta-2">
        Versión {vista.version}
        {vista.instalada ? "" : " · de desarrollo"}
      </p>
      <div className="flex flex-wrap items-baseline gap-4">
        <BotonTexto onClick={() => abrir("datos")}>Abrir la carpeta de datos</BotonTexto>
        <BotonTexto onClick={() => abrir("registro")}>Ver el registro de errores</BotonTexto>
      </div>
      <p className="text-[13px] text-tinta-3">{aviso ?? "Tus datos quedan ahí aunque actualices Nova."}</p>
    </section>
  );
}

type Paso = { tipo: "nada" } | { tipo: "exportar" } | { tipo: "cargar"; ruta: string; confirmar: boolean };

/** El nombre del archivo, sin la carpeta (para mostrar). */
const nombreDeArchivo = (ruta: string) => ruta.split(/[\\/]/).pop() ?? ruta;

/**
 * Ajustes > Datos (v0.9): llevar Nova a otra compu. Un archivo `.nova` con
 * todo (base, keys y conexiones) cifrado con una contraseña. Se hace en el
 * momento, como Calendar: no espera al "Guardar" de Ajustes.
 */
export function AjustesRespaldo() {
  const [paso, setPaso] = useState<Paso>({ tipo: "nada" });
  const [contrasena, setContrasena] = useState("");
  const [repetida, setRepetida] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);

  function volver(mensaje: string | null = null) {
    setPaso({ tipo: "nada" });
    setContrasena("");
    setRepetida("");
    setAviso(mensaje);
  }

  async function hacer(accion: () => Promise<void>) {
    setAviso(null);
    setOcupado(true);
    try {
      await accion();
    } catch (e) {
      setAviso(mensajeDelAsistente(e));
    } finally {
      setOcupado(false);
    }
  }

  const exportar = () =>
    hacer(async () => {
      if (contrasena !== repetida) throw { tipo: "validacion", mensaje: "Las dos contraseñas no son iguales." };
      const ruta = await api.elegirRutaRespaldo();
      if (!ruta) return;
      await api.exportarDatos(ruta, contrasena);
      volver(`Listo: guardé ${nombreDeArchivo(ruta)}. Sin la contraseña no se abre, y si la olvidás no se recupera.`);
    });

  const elegirArchivo = () =>
    hacer(async () => {
      const ruta = await api.elegirRespaldo();
      if (ruta) setPaso({ tipo: "cargar", ruta, confirmar: false });
    });

  const cargar = (ruta: string) =>
    hacer(async () => {
      const r = await api.cargarDatos(ruta, contrasena);
      volver(`Cargué ${r.eventos} eventos, ${r.responsabilidades} responsabilidades y ${r.keys} keys. Reinicio Nova…`);
      setTimeout(() => void api.reiniciarNova(), 1800);
    });

  // Ajustes es un formulario: Enter acá no guarda todo Ajustes.
  const sinEnter = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") e.preventDefault();
  };

  return (
    <section className="mt-2 flex flex-col gap-1.5">
      <h3 className="font-display text-[17px] italic text-tinta-2">Llevar Nova a otra compu</h3>
      <p className="text-[13px] leading-snug text-tinta-3">
        Un archivo con todo lo tuyo: agenda, responsabilidades, ajustes, keys y las conexiones de Google y Spotify, cifrado con
        una contraseña.
      </p>

      {paso.tipo === "nada" && (
        <div className="flex flex-wrap items-baseline gap-4">
          <BotonTexto onClick={() => setPaso({ tipo: "exportar" })}>Exportar mis datos</BotonTexto>
          <BotonTexto onClick={() => void elegirArchivo()} disabled={ocupado}>
            Cargar datos
          </BotonTexto>
        </div>
      )}

      {paso.tipo === "exportar" && (
        <div className="flex flex-col gap-3">
          <Campo etiqueta="Contraseña (al menos 8 letras)" type="password" valor={contrasena} alCambiar={setContrasena} onKeyDown={sinEnter} />
          <Campo etiqueta="Otra vez" type="password" valor={repetida} alCambiar={setRepetida} onKeyDown={sinEnter} />
          <div className="flex flex-wrap items-baseline gap-4">
            <BotonTexto onClick={() => void exportar()} disabled={ocupado || !contrasena}>
              {ocupado ? "Exportando…" : "Elegir dónde guardarlo"}
            </BotonTexto>
            <BotonTexto onClick={() => volver()}>Cancelar</BotonTexto>
          </div>
        </div>
      )}

      {paso.tipo === "cargar" && (
        <div className="flex flex-col gap-3">
          <p className="text-[15px] text-tinta-2">{nombreDeArchivo(paso.ruta)}</p>
          <Campo etiqueta="Su contraseña" type="password" valor={contrasena} alCambiar={setContrasena} onKeyDown={sinEnter} />
          {paso.confirmar ? (
            <div className="flex flex-wrap items-baseline gap-4">
              <span className="text-[15px] text-tinta-2">Reemplaza todo lo de esta Nova. ¿Seguro?</span>
              <BotonTexto onClick={() => void cargar(paso.ruta)} disabled={ocupado}>
                {ocupado ? "Cargando…" : "Sí, cargarlo"}
              </BotonTexto>
              <BotonTexto onClick={() => volver()}>Cancelar</BotonTexto>
            </div>
          ) : (
            <div className="flex flex-wrap items-baseline gap-4">
              <BotonTexto onClick={() => setPaso({ ...paso, confirmar: true })} disabled={!contrasena}>
                Cargar
              </BotonTexto>
              <BotonTexto onClick={() => volver()}>Cancelar</BotonTexto>
            </div>
          )}
        </div>
      )}

      <p aria-live="polite" className="text-[13px] text-tinta-3">
        {aviso ?? "Los modelos de voz no van en el archivo: en la otra compu se bajan desde Ajustes > Voz (o vienen en el paquete)."}
      </p>
    </section>
  );
}
