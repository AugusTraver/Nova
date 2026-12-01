import { Campo } from "../components/Formulario";

/** Lo que se escribe en los campos: listas separadas por comas. */
export interface TextoGmail {
  facu: string;
  importantes: string;
}

/** "fi.uba.ar, campus.fi.uba.ar" → ["fi.uba.ar", "campus.fi.uba.ar"]. Rust valida cada una. */
export function aLista(texto: string): string[] {
  return texto
    .split(/[,;\s]+/)
    .map((e) => e.trim())
    .filter(Boolean);
}

/**
 * Gmail (v0.8): de quién son los mails de la facu y cuáles importan siempre.
 * Se guarda con el "Guardar" de Ajustes. La conexión está en la sección de
 * Google, arriba.
 */
export function AjustesGmail({ texto, alCambiar }: { texto: TextoGmail; alCambiar: (t: TextoGmail) => void }) {
  return (
    <section className="mt-2 flex flex-col gap-3">
      <div>
        <h3 className="font-display text-[17px] italic text-tinta-2">Mails que importan</h3>
        <p className="mt-1 text-[13px] leading-snug text-tinta-3">
          Además de los que Gmail marca como importantes. Direcciones o dominios, separados por comas.
        </p>
      </div>
      <Campo
        etiqueta="De la facu"
        valor={texto.facu}
        alCambiar={(facu) => alCambiar({ ...texto, facu })}
        placeholder="fi.uba.ar, campus.fi.uba.ar"
        maxLength={600}
      />
      <Campo
        etiqueta="Siempre importantes"
        valor={texto.importantes}
        alCambiar={(importantes) => alCambiar({ ...texto, importantes })}
        placeholder="mama@gmail.com, trabajo.com"
        maxLength={600}
      />
    </section>
  );
}
