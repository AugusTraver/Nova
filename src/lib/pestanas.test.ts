import { describe, expect, it } from "vitest";
import { opcionVecina, pestanaPorAtajo, pestanaPorTecla } from "./pestanas";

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

describe("atajos de Ajustes", () => {
  it("Q y E cambian de pestaña y dan la vuelta", () => {
    expect(pestanaPorAtajo("e", 0, 3)).toBe(1);
    expect(pestanaPorAtajo("E", 2, 3)).toBe(0);
    expect(pestanaPorAtajo("q", 0, 3)).toBe(2);
    expect(pestanaPorAtajo("w", 0, 3)).toBeNull();
  });

  it("el selector se frena en las puntas", () => {
    const o = ["a", "b", "c"] as const;
    expect(opcionVecina(o, "b", 1)).toBe("c");
    expect(opcionVecina(o, "c", 1)).toBe("c");
    expect(opcionVecina(o, "a", -1)).toBe("a");
  });
});
