import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { siguienteFoto } from "../lib/boca";
import { ubicarFoto } from "./particulas";

/** Dónde queda guardada la foto que toca la próxima vez. */
const CLAVE = "nova-foto-boca";
/** Si una foto no carga, se prueban unas pocas más antes de quedarse sin foto. */
const INTENTOS = 4;

interface Foto {
  url: string;
  /** Las verticales van a un costado, alternando el lado. */
  costado: null | { ancho: number; lado: "izq" | "der" };
}

function cargarImagen(url: string): Promise<HTMLImageElement> {
  return new Promise((resolver, rechazar) => {
    const imagen = new Image();
    imagen.onload = () => resolver(imagen);
    imagen.onerror = rechazar;
    imagen.src = url;
  });
}

/**
 * Las fotos del día de Boca detrás de todo, translúcidas sobre el azul (v0.9.1).
 * Cada vez que se abre el panel pasa a la siguiente. Las que no llenan la
 * pantalla van a un costado y se funden con el fondo. Sin fotos o si fallan,
 * queda el azul solo.
 */
export function FondoBoca({ abierto, boca, fija = false }: { abierto: boolean; boca: boolean; fija?: boolean }) {
  const [fotos, setFotos] = useState<string[] | null>(null);
  const [foto, setFoto] = useState<Foto | null>(null);
  const [lista, setLista] = useState(false);

  // La lista se pide una vez, el primer día de partido.
  useEffect(() => {
    if (!boca || fotos !== null) return;
    api
      .fotosBoca()
      .then(setFotos)
      .catch((error: unknown) => {
        console.error(error);
        setFotos([]);
      });
  }, [boca, fotos]);

  // Cada apertura, la siguiente.
  useEffect(() => {
    if (!abierto || !boca || !fotos || fotos.length === 0) return;
    let vigente = true;
    setLista(false);
    void (async () => {
      for (let intento = 0; intento < Math.min(INTENTOS, fotos.length); intento++) {
        // La vista previa de Ajustes muestra una sin correr la cuenta.
        const guardado = Number(localStorage.getItem(CLAVE) ?? 0) + (fija ? intento : 0);
        const { indice, proximo } = siguienteFoto(guardado, fotos.length);
        if (!fija) localStorage.setItem(CLAVE, String(proximo));
        const url = fotos[indice];
        try {
          const imagen = await cargarImagen(url);
          if (!vigente) return;
          const lugar = ubicarFoto(imagen.naturalWidth, imagen.naturalHeight, window.innerWidth, window.innerHeight);
          setFoto({ url, costado: lugar.costado ? { ancho: lugar.ancho, lado: indice % 2 ? "izq" : "der" } : null });
          // Un cuadro después, para que la transición de entrada arranque.
          requestAnimationFrame(() => vigente && setLista(true));
          return;
        } catch {
          // Esa no cargó: se prueba con la siguiente.
        }
      }
    })();
    return () => {
      vigente = false;
    };
  }, [abierto, boca, fotos, fija]);

  if (!boca) return null;
  return (
    <div aria-hidden className="pointer-events-none absolute inset-0">
      {foto && (
        <div
          className={`foto-boca ${foto.costado ? `costado ${foto.costado.lado}` : ""} ${lista ? "lista" : ""}`}
          style={{ backgroundImage: `url("${foto.url}")`, width: foto.costado ? `${foto.costado.ancho}px` : undefined }}
        />
      )}
      <div className="velo-boca" />
    </div>
  );
}
