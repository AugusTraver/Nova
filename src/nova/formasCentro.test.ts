import { describe, expect, it } from "vitest";
import { agitacion, alturasOnda, anchoPulsar, azar, crearPolvo, moverMota } from "./formasCentro";

describe("centros nuevos", () => {
  it("el azar con semilla siempre da lo mismo y queda entre 0 y 1", () => {
    const a = azar(3);
    const b = azar(3);
    for (let i = 0; i < 50; i++) {
      const n = a();
      expect(n).toBe(b());
      expect(n).toBeGreaterThanOrEqual(0);
      expect(n).toBeLessThan(1);
    }
  });

  it("se agita más cuando escucha fuerte que en reposo", () => {
    expect(agitacion("escuchando", 1)).toBeGreaterThan(agitacion("escuchando", 0));
    expect(agitacion("escuchando", 0)).toBeGreaterThan(agitacion("reposo", 0));
  });

  it("la onda es más alta al medio y crece con la voz", () => {
    const quieta = alturasOnda(41, 0.3, 0.1);
    const viva = alturasOnda(41, 0.3, 1);
    expect(quieta[20]).toBeGreaterThan(quieta[1]);
    const suma = (v: number[]) => v.reduce((a, b) => a + b, 0);
    expect(suma(viva)).toBeGreaterThan(suma(quieta));
    expect(Math.max(...viva)).toBeLessThanOrEqual(1);
  });

  it("el púlsar es más ancho al medio que en las puntas", () => {
    expect(anchoPulsar(0.5, 0, 0.5)).toBeGreaterThan(anchoPulsar(0.05, 0, 0.5));
  });

  it("el polvo se junta al medio y las motas no se escapan de la caja", () => {
    const motas = crearPolvo(600);
    const alMedio = motas.filter((m) => m.y > 0.3 && m.y < 0.7).length;
    expect(alMedio).toBeGreaterThan(motas.length * 0.6);
    for (const m of motas) moverMota(m, 30, 1);
    expect(motas.every((m) => m.x >= 0 && m.x <= 1)).toBe(true);
  });
});
