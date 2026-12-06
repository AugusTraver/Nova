import { describe, expect, it } from "vitest";
import { ORDENES, ZONAS, esOrden, zonaDe } from "./ordenes";
import type { IdWidget } from "./tipos";

const TODOS: IdWidget[] = ["resumen", "calendario", "facu", "futbol", "responsabilidades", "noticias"];

describe("órdenes de los widgets", () => {
  it("cada orden pone todos los widgets, una sola vez", () => {
    for (const orden of Object.values(ORDENES)) {
      const puestos = ZONAS.flatMap((z) => orden.zonas[z] ?? []);
      expect([...puestos].sort()).toEqual([...TODOS].sort());
    }
  });

  it("dice en qué zona quedó cada uno", () => {
    expect(zonaDe("nova", "resumen")).toBe("arribaCentro");
    expect(zonaDe("esquinas", "facu")).toBe("derechaAbajo");
  });

  it("reconoce los órdenes que existen", () => {
    expect(esOrden("nova")).toBe(true);
    expect(esOrden("otro")).toBe(false);
  });
});
