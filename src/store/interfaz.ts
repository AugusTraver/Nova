import { create } from "zustand";
import { api } from "../lib/api";
import { INTERFAZ_POR_DEFECTO, type Interfaz } from "../lib/interfaz";
import { useDisposicion } from "./disposicion";

/**
 * Cómo se ve el panel (v0.9.1). `previa` es lo que se está probando en
 * Ajustes > Interfaz: mientras existe, manda sobre lo guardado.
 */
interface EstadoInterfaz {
  guardada: Interfaz;
  previa: Interfaz | null;
  cargar: () => Promise<void>;
  probar: (interfaz: Interfaz | null) => void;
  /** Guarda y la deja puesta. Si Rust la rechaza, tira el error. */
  aplicar: (interfaz: Interfaz) => Promise<void>;
}

export const useInterfaz = create<EstadoInterfaz>()((set, get) => ({
  guardada: INTERFAZ_POR_DEFECTO,
  previa: null,
  cargar: async () => {
    try {
      const guardada = await api.obtenerInterfaz();
      if (guardada) {
        set({ guardada: { ...INTERFAZ_POR_DEFECTO, ...guardada } });
        return;
      }
      // La primera vez con interfaces (v0.9.1): lo que se había arrastrado era
      // para otro orden de widgets, así que todos vuelven a su lugar.
      await useDisposicion.getState().restablecer();
      set({ guardada: await api.guardarInterfaz(INTERFAZ_POR_DEFECTO) });
    } catch (e) {
      console.error("No se pudo leer la interfaz", e);
    }
  },
  probar: (previa) => set({ previa }),
  aplicar: async (interfaz) => {
    const antes = get().guardada;
    set({ guardada: await api.guardarInterfaz(interfaz), previa: null });
    // Con otro orden, lo arrastrado ya no tiene sentido: cada uno a su lugar.
    if (interfaz.orden !== antes.orden) await useDisposicion.getState().restablecer();
  },
}));

/** La que se ve ahora: la que se está probando o la guardada. */
export const useInterfazActual = () => useInterfaz((s) => s.previa ?? s.guardada);
