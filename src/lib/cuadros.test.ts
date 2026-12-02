import { describe, expect, it } from "vitest";
import { resumirCuadros, textoCuadros } from "./cuadros";

describe("resumirCuadros", () => {
  it("a 60 Hz parejo da 60 fps y ningún cuadro lento", () => {
    const momentos = Array.from({ length: 61 }, (_, i) => i * (1000 / 60));
    const r = resumirCuadros(momentos);
    expect(r).toEqual({ fps: 60, peor: 16.7, lentos: 0, cuadros: 60 });
  });

  it("cuenta los saltos", () => {
    const r = resumirCuadros([0, 16, 32, 82, 98]);
    expect(r?.peor).toBe(50);
    expect(r?.lentos).toBe(1);
    expect(textoCuadros("entrada", r!)).toBe("entrada: 40.8 fps, el más largo 50 ms, 1 de 4 cuadros lentos");
  });

  it("sin cuadros suficientes no hay resumen", () => {
    expect(resumirCuadros([])).toBeNull();
    expect(resumirCuadros([5])).toBeNull();
  });
});
