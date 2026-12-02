import { useEffect, useState } from "react";
import { BotonTexto, Interruptor } from "../components/Formulario";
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
