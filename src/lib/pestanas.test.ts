import { describe, expect, it } from "vitest";
import { pestanaPorTecla } from "./pestanas";

describe("pestanaPorTecla", () => {
  it("las flechas avanzan y retroceden dando la vuelta", () => {
    expect(pestanaPorTecla("ArrowRight", 0, 7)).toBe(1);
    expect(pestanaPorTecla("ArrowRight", 6, 7)).toBe(0);
    expect(pestanaPorTecla("ArrowLeft", 0, 7)).toBe(6);
    expect(pestanaPorTecla("ArrowDown", 2, 7)).toBe(3);
    expect(pestanaPorTecla("ArrowUp", 2, 7)).toBe(1);
  });

  it("Inicio y Fin van a los extremos", () => {
    expect(pestanaPorTecla("Home", 4, 7)).toBe(0);
    expect(pestanaPorTecla("End", 1, 7)).toBe(6);
  });

  it("otras teclas no mueven nada", () => {
    expect(pestanaPorTecla("Enter", 3, 7)).toBeNull();
    expect(pestanaPorTecla("a", 3, 7)).toBeNull();
    expect(pestanaPorTecla("ArrowRight", 0, 0)).toBeNull();
  });
});
