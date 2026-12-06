import { describe, expect, it } from "vitest";
import { esDiaDeBoca, siguienteFoto } from "./boca";
import type { Partido, ResumenEquipo, VistaFutbol } from "./tipos";

const ahora = new Date("2026-12-06T15:00:00-03:00");
const partido = (fecha: string) => ({ fecha }) as Partido;

function vista(boca: Partial<ResumenEquipo>): VistaFutbol {
  const equipo: ResumenEquipo = {
    clave: "boca",
    id: "5",
    nombre: "Boca Juniors",
    proximo: null,
    ultimo: null,
    enVivo: null,
    posicion: null,
    ...boca,
  };
  return { equipos: [equipo], jugadores: [] } as unknown as VistaFutbol;
}

describe("día de Boca", () => {
  it("juega hoy, más tarde", () => {
    expect(esDiaDeBoca(vista({ proximo: partido("2026-12-06T21:30:00-03:00") }), ahora)).toBe(true);
  });

  it("está jugando o ya jugó hoy", () => {
    expect(esDiaDeBoca(vista({ enVivo: partido("2026-12-06T14:00:00-03:00") }), ahora)).toBe(true);
    expect(esDiaDeBoca(vista({ ultimo: partido("2026-12-06T13:00:00-03:00") }), ahora)).toBe(true);
  });

  it("un día sin partido es un día común", () => {
    expect(esDiaDeBoca(vista({ proximo: partido("2026-12-09T21:00:00-03:00"), ultimo: partido("2026-12-02T19:00:00-03:00") }), ahora)).toBe(false);
    expect(esDiaDeBoca(null, ahora)).toBe(false);
  });
});

describe("las fotos", () => {
  it("van pasando y vuelven a empezar", () => {
    expect(siguienteFoto(0, 3)).toEqual({ indice: 0, proximo: 1 });
    expect(siguienteFoto(2, 3)).toEqual({ indice: 2, proximo: 0 });
    expect(siguienteFoto(7, 3)).toEqual({ indice: 1, proximo: 2 });
  });

  it("aguanta lo guardado roto o sin fotos", () => {
    expect(siguienteFoto(Number.NaN, 3).indice).toBe(0);
    expect(siguienteFoto(-1, 3).indice).toBe(2);
    expect(siguienteFoto(4, 0).indice).toBe(-1);
  });
});
