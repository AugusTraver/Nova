import { describe, expect, it } from "vitest";
import { ESTILOS, INTERFAZ_POR_DEFECTO, bocaActivo, cambiarPieza, elegirEstilo, estiloDe, piezasDe } from "./interfaz";

describe("estilos de interfaz", () => {
  it("elegir un estilo trae sus piezas", () => {
    const atmosfera = elegirEstilo("atmosfera");
    expect(atmosfera).toMatchObject({ estilo: "atmosfera", fondo: "cielo", centro: "esferaLuz", letra: "fraunces" });
  });

  it("cambiar una pieza lo vuelve personalizado", () => {
    const cambiada = cambiarPieza(INTERFAZ_POR_DEFECTO, "acento", "verde");
    expect(cambiada.estilo).toBe("personalizado");
    expect(cambiada.acento).toBe("verde");
  });

  it("si al cambiar queda igual a otro estilo, toma ese nombre", () => {
    const casiBoca = cambiarPieza(INTERFAZ_POR_DEFECTO, "acento", "oro");
    expect(cambiarPieza(casiBoca, "boca", "siempre").estilo).toBe("boca");
  });

  it("cada estilo se reconoce por sus piezas", () => {
    for (const [id, estilo] of Object.entries(ESTILOS)) expect(estiloDe(estilo.piezas)).toBe(id);
    expect(piezasDe(INTERFAZ_POR_DEFECTO)).not.toHaveProperty("estilo");
  });
});

it("el día de Boca respeta lo elegido", () => {
  expect(bocaActivo("auto", true)).toBe(true);
  expect(bocaActivo("auto", false)).toBe(false);
  expect(bocaActivo("siempre", false)).toBe(true);
  expect(bocaActivo("nunca", true)).toBe(false);
});
