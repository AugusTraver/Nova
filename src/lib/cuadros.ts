/**
 * Resumen de cuadros por segundo (v0.9, mediciones de rendimiento). Recibe
 * los momentos (en ms) de cada cuadro que pintó el navegador.
 */
export interface ResumenCuadros {
  /** Cuadros por segundo en promedio. */
  fps: number;
  /** El cuadro más largo, en ms. */
  peor: number;
  /** Cuadros que tardaron más de 25 ms (se nota el salto a 60 Hz). */
  lentos: number;
  cuadros: number;
}

export function resumirCuadros(momentos: number[]): ResumenCuadros | null {
  if (momentos.length < 2) return null;
  const duraciones = momentos.slice(1).map((t, i) => t - momentos[i]);
  const total = momentos[momentos.length - 1] - momentos[0];
  return {
    fps: Math.round((duraciones.length / total) * 1000 * 10) / 10,
    peor: Math.round(Math.max(...duraciones) * 10) / 10,
    lentos: duraciones.filter((d) => d > 25).length,
    cuadros: duraciones.length,
  };
}

export function textoCuadros(que: string, r: ResumenCuadros): string {
  return `${que}: ${r.fps} fps, el más largo ${r.peor} ms, ${r.lentos} de ${r.cuadros} cuadros lentos`;
}
