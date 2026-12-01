import { describe, expect, it } from "vitest";
import { textoDelPaso, textoDelSi } from "./asistente";

describe("textoDelPaso", () => {
  it("dice qué está haciendo según la herramienta", () => {
    expect(textoDelPaso({ tipo: "herramienta", nombre: "crear_evento" })).toBe("Anotando el evento…");
    expect(textoDelPaso({ tipo: "herramienta", nombre: "listar_eventos" })).toBe("Mirando tu agenda…");
  });

  it("vuelve a pensar entre vueltas o con herramientas desconocidas", () => {
    expect(textoDelPaso({ tipo: "pensando" })).toBe("Pensando…");
    expect(textoDelPaso({ tipo: "herramienta", nombre: "volar" })).toBe("Pensando…");
  });
});

describe("textoDelSi", () => {
  it("dice qué se va a hacer", () => {
    expect(textoDelSi("¿Borro «Dentista» del jueves 19 de noviembre a las 16:00?", null)).toBe("Sí, borralo");
    expect(textoDelSi("No encontré nada confiable. ¿Lo busco en el navegador?", null)).toBe("Sí, buscalo");
    expect(textoDelSi("¿Dejo este borrador para Prof. Pérez en Gmail?", null)).toBe("Sí, dejalo en Borradores");
    expect(textoDelSi("¿Cierro Chrome? Si tenés algo sin guardar, te va a preguntar.", null)).toBe("Sí, cerralo");
    expect(textoDelSi("No hay ningún Spotify abierto. ¿Lo abro y pongo la playlist «Lo-Fi»?", null)).toBe("Sí, abrilo");
    expect(textoDelSi("¿Cambio notas.txt así?", { archivo: "notas.txt", carpeta: "Documentos", accion: "cambiar", lineas: [], mas: 0, nota: null })).toBe(
      "Sí, cambialo",
    );
    expect(textoDelSi("¿Algo nuevo?", null)).toBe("Sí");
  });
});
