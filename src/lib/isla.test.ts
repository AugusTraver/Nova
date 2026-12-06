import { describe, expect, it } from "vitest";
import { type EstadoIsla, proximoEvento, textoMinutos, vistaIsla } from "./isla";
import type { Ocurrencia } from "./tipos";

const ahora = new Date("2026-12-06T14:50:00-03:00");

function ocurrencia(titulo: string, inicio: string, todoElDia = false): Ocurrencia {
  return {
    evento: { titulo, todoElDia } as Ocurrencia["evento"],
    fecha: inicio.slice(0, 10),
    inicio,
    fin: null,
  };
}

const musica: EstadoIsla = {
  compu: { cpu: 20, memoria: 50, bateria: null },
  sonando: { titulo: "Canción", artistas: ["Alguien"], sonando: true, donde: "Spotify" },
};

const base = { ahora, golHasta: null, enLinea: true, ocurrencias: [], estado: null };

describe("próximo evento", () => {
  it("avisa del que empieza en menos de 15 minutos", () => {
    const lista = [ocurrencia("Más tarde", "2026-12-06T16:00:00-03:00"), ocurrencia("Análisis II", "2026-12-06T15:00:00-03:00")];
    expect(proximoEvento(lista, ahora)).toEqual({ titulo: "Análisis II", minutos: 10 });
  });

  it("no cuenta los de todo el día ni los que ya pasaron", () => {
    const lista = [ocurrencia("Feriado", "2026-12-06", true), ocurrencia("Pasó", "2026-12-06T14:30:00-03:00")];
    expect(proximoEvento(lista, ahora)).toBeNull();
  });
});

describe("qué muestra la isla", () => {
  it("el gol le gana a todo mientras dura", () => {
    expect(vistaIsla({ ...base, golHasta: ahora.getTime() + 1000, enLinea: false }).tipo).toBe("gol");
    expect(vistaIsla({ ...base, golHasta: ahora.getTime() - 1, estado: musica }).tipo).toBe("musica");
  });

  it("sin internet lo dice antes que la música", () => {
    expect(vistaIsla({ ...base, enLinea: false, estado: musica }).tipo).toBe("sinRed");
  });

  it("un evento que se viene le gana a la música", () => {
    const ocurrencias = [ocurrencia("Análisis II", "2026-12-06T15:00:00-03:00")];
    expect(vistaIsla({ ...base, ocurrencias, estado: musica })).toEqual({ tipo: "proximo", titulo: "Análisis II", minutos: 10 });
  });

  it("si no suena nada, muestra la compu", () => {
    expect(vistaIsla({ ...base, estado: { compu: musica.compu, sonando: null } }).tipo).toBe("compu");
    expect(vistaIsla(base).tipo).toBe("compu");
  });
});

it("cuenta los minutos en castellano", () => {
  expect(textoMinutos(0)).toBe("ahora");
  expect(textoMinutos(1)).toBe("en 1 minuto");
  expect(textoMinutos(12)).toBe("en 12 minutos");
});
