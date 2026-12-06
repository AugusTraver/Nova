import { describe, expect, it } from "vitest";
import {
  acercar,
  alfaAbsorcion,
  anchoRio,
  crearEsfera,
  crearRio,
  embudo,
  metasSegun,
  radioEsfera,
  ubicarFoto,
} from "./particulas";

/** Azar repetible para los tests. */
function azarFijo(semilla = 1) {
  let s = semilla;
  return () => {
    s = (s * 16807) % 2147483647;
    return s / 2147483647;
  };
}

describe("esfera", () => {
  it("reparte los puntos sobre la esfera unidad", () => {
    const puntos = crearEsfera(500, azarFijo());
    expect(puntos).toHaveLength(500);
    for (const p of puntos) expect(Math.hypot(p.x, p.y, p.z)).toBeCloseTo(1, 6);
  });

  it("deja los del primer color antes que los del segundo", () => {
    const puntos = crearEsfera(300, azarFijo(7));
    const primeroDelSegundo = puntos.findIndex((p) => p.segundo);
    expect(puntos.slice(primeroDelSegundo).every((p) => p.segundo)).toBe(true);
  });
});

describe("río", () => {
  it("arranca con las gotas repartidas en todo el ancho", () => {
    const gotas = crearRio(1000, 1440, azarFijo(3));
    expect(Math.min(...gotas.map((g) => g.x))).toBeLessThan(50);
    expect(Math.max(...gotas.map((g) => g.x))).toBeGreaterThan(1390);
  });

  it("se angosta hasta un punto en el borde de la esfera", () => {
    expect(embudo(100, 100)).toBeLessThan(0.15);
    expect(embudo(85, 100)).toBe(0);
    expect(embudo(1000, 100)).toBe(1);
    expect(embudo(200, 100)).toBeGreaterThan(embudo(150, 100));
  });

  it("es fino en reposo y más ancho mientras habla, sobre todo lejos de la esfera", () => {
    const quieto = anchoRio(1, 1, 0);
    const hablando = anchoRio(1, 1, 1);
    expect(quieto).toBeLessThan(10);
    expect(hablando).toBeGreaterThan(quieto * 4);
    expect(anchoRio(0.2, 1, 1)).toBeLessThan(anchoRio(1, 1, 1));
  });

  it("se apaga adentro de la esfera y se ve afuera", () => {
    expect(alfaAbsorcion(0, 100)).toBe(0);
    expect(alfaAbsorcion(50, 100)).toBe(0);
    expect(alfaAbsorcion(95, 100)).toBeCloseTo(1, 6);
    expect(alfaAbsorcion(75, 100)).toBeGreaterThan(0);
  });
});

describe("estado de Nova", () => {
  it("arma la esfera y ensancha el río al hablar", () => {
    expect(metasSegun("hablando", 0)).toMatchObject({ forma: 1, ensanche: 1 });
  });

  it("en reposo es una nube suelta con el río fino", () => {
    expect(metasSegun("reposo", 0)).toMatchObject({ forma: 0, ensanche: 0 });
  });

  it("mientras escucha, se junta según tu voz pero nunca del todo", () => {
    expect(metasSegun("escuchando", 0).forma).toBeLessThan(metasSegun("escuchando", 0.5).forma);
    expect(metasSegun("escuchando", 1).forma).toBeLessThan(1);
  });

  it("pensando, el río corre más rápido", () => {
    expect(metasSegun("pensando", 0).ritmo).toBeGreaterThan(metasSegun("reposo", 0).ritmo);
  });
});

describe("acercar", () => {
  it("llega igual con cuadros chicos o grandes", () => {
    let a = 0;
    for (let i = 0; i < 60; i++) a = acercar(a, 1, 3, 1 / 60);
    let b = 0;
    for (let i = 0; i < 30; i++) b = acercar(b, 1, 3, 1 / 30);
    expect(a).toBeCloseTo(b, 6);
  });
});

describe("tamaños", () => {
  it("la esfera crece con la pantalla pero tiene tope", () => {
    expect(radioEsfera(1366, 768)).toBeLessThan(radioEsfera(1920, 1080));
    expect(radioEsfera(3840, 2160)).toBe(130);
    expect(radioEsfera(800, 400)).toBe(64);
  });

  it("las fotos horizontales llenan la pantalla y las verticales van a un costado", () => {
    expect(ubicarFoto(1776, 1080, 1440, 900)).toEqual({ costado: false });
    const vertical = ubicarFoto(736, 1308, 1440, 900);
    expect(vertical.costado).toBe(true);
    if (vertical.costado) expect(vertical.ancho).toBeGreaterThanOrEqual(560);
  });
});
