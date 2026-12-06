import { useEffect, useRef } from "react";
import type { EstadoEsfera } from "../store/panel";
import { nivelVoz } from "../store/voz";
import type { Momento } from "../theme/cielo";
import {
  acercar,
  alfaAbsorcion,
  anchoRio,
  crearEsfera,
  crearRio,
  desvioGaussiano,
  embudo,
  metasSegun,
  radioEsfera,
} from "./particulas";

/** Dónde está el centro de la esfera, en fracción del alto de la pantalla. */
export const CENTRO_Y = 0.47;

const PUNTOS_ESFERA = 1900;
/** Gotas del río por cada px de ancho. */
const GOTAS_POR_PX = 1.95;

interface NovaProps {
  /** Con el panel cerrado no se dibuja nada (no gasta CPU). */
  activa: boolean;
  estado: EstadoEsfera;
  /** Sube con cada gol de Boca: se arma en azul y oro unos segundos. */
  goles: number;
  /** Sube con cada "Oye Nova": un pulso. */
  despertares: number;
  /** Cambia los colores (la hora y el día de Boca los definen en tokens.css). */
  momento: Momento;
  boca: boolean;
  /** Sin río: la esfera sola. */
  rio?: boolean;
  /** Un cuadro quieto (como con "reducir movimiento"). */
  quieta?: boolean;
  /** Para volver a leer los colores cuando cambia el acento. */
  acento?: string;
}

/** "255, 204, 26" de una variable CSS (la del tema del panel donde está el canvas). */
function leerRgb(el: Element, nombre: string): string {
  return getComputedStyle(el).getPropertyValue(nombre).trim() || "255, 255, 255";
}

/** "#ff9f0a" → "255, 159, 10" */
function hexARgb(hex: string): string {
  const h = hex.replace("#", "");
  const n = Number.parseInt(h.length === 3 ? [...h].map((c) => c + c).join("") : h, 16);
  return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`;
}

/**
 * Nova: una esfera de partículas que se alimenta de un río que cruza la
 * pantalla de izquierda a derecha (detalle en particulas.ts). Es un `<canvas>`
 * a pantalla completa, detrás de los widgets.
 *
 * En reposo la esfera es una nube suelta y el río un hilo; al hablar se arma,
 * gira, se ondula con la voz y el río se ensancha de a poco. Con "reducir
 * movimiento" de Windows queda un cuadro quieto.
 */
export function Nova({ activa, estado, goles, despertares, momento, boca, rio: conRio = true, quieta = false, acento }: NovaProps) {
  const lienzo = useRef<HTMLCanvasElement>(null);
  // Lo que cambia seguido se lee en cada cuadro sin volver a renderizar.
  const estadoActual = useRef(estado);
  estadoActual.current = estado;
  const golPendiente = useRef(0);
  const despertarPendiente = useRef(0);
  const colores = useRef({ c1: "255, 255, 255", c2: "255, 255, 255", brillo: "255, 255, 255", aviso: "255, 159, 10" });

  useEffect(() => {
    if (goles > 0) golPendiente.current = 1;
  }, [goles]);
  useEffect(() => {
    if (despertares > 0) despertarPendiente.current = 1;
  }, [despertares]);

  // Los colores dependen de la hora y del día de Boca (los atributos ya están puestos).
  useEffect(() => {
    const el = lienzo.current;
    if (!el) return;
    colores.current = {
      c1: leerRgb(el, "--particula-1"),
      c2: leerRgb(el, "--particula-2"),
      brillo: leerRgb(el, "--particula-brillo"),
      aviso: hexARgb(getComputedStyle(el).getPropertyValue("--color-aviso").trim() || "#ff9f0a"),
    };
  }, [momento, boca, acento]);

  useEffect(() => {
    const canvas = lienzo.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx || !activa) return;
    const quieto = quieta || window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    let ancho = 0;
    let alto = 0;
    let rio = crearRio(0, 0);
    const esfera = crearEsfera(PUNTOS_ESFERA);
    // Mide su propio tamaño (no el de la ventana): así también sirve en la vista previa de Ajustes.
    const medir = () => {
      ancho = canvas.clientWidth || window.innerWidth;
      alto = canvas.clientHeight || window.innerHeight;
      canvas.width = ancho * dpr;
      canvas.height = alto * dpr;
      rio = crearRio(Math.round(ancho * GOTAS_POR_PX), ancho);
    };
    medir();
    const observador = new ResizeObserver(medir);
    observador.observe(canvas);

    // Estado de la animación (todo se acerca suave a su meta).
    let t = 0;
    let voz = 0;
    let forma = 0;
    let ensanche = 0;
    let ritmo = 1;
    let nivel = 0;
    let gol = 0;
    let pulso = 0;
    let error = 0;
    // Al abrir, la nube aparece un poco más junta y se suelta (como si despertara).
    let apertura = quieto ? 0 : 1;
    let anterior = performance.now();
    let cuadro = 0;
    let espera = 0;

    const dibujar = (ahoraMs: number) => {
      const delta = Math.min(0.05, (ahoraMs - anterior) / 1000);
      anterior = ahoraMs;
      const est = estadoActual.current;
      const hablaOEscucha = est === "hablando" || est === "escuchando";
      nivel = acercar(nivel, hablaOEscucha ? nivelVoz.valor : 0, 16, delta);
      const metas = metasSegun(est, nivel);
      if (golPendiente.current) {
        gol = 1;
        golPendiente.current = 0;
      }
      if (despertarPendiente.current) {
        pulso = 1;
        despertarPendiente.current = 0;
      }
      if (est === "error" && error < 0.05) error = 1;
      const metaForma = Math.max(metas.forma, gol, apertura * 0.6);
      voz = acercar(voz, est === "hablando" ? 1 : 0, 3.7, delta);
      forma = acercar(forma, metaForma, 2.1, delta);
      // El río se ensancha de a poco (unos 3 s) y se afina despacio.
      ensanche = acercar(ensanche, Math.max(metas.ensanche, gol), metas.ensanche > ensanche ? 0.75 : 1.2, delta);
      ritmo = acercar(ritmo, metas.ritmo, 2, delta);
      gol = acercar(gol, 0, 0.5, delta);
      pulso = acercar(pulso, 0, 6, delta);
      error = acercar(error, 0, 1.6, delta);
      apertura = acercar(apertura, 0, 1.5, delta);

      const { c1, c2, brillo, aviso } = colores.current;
      const cx = ancho / 2;
      const cy = alto * CENTRO_Y;
      const radio = radioEsfera(ancho, alto);
      // Sílabas: con la voz real si llega; si no, un latido parejo mientras habla.
      const silaba = voz * (0.3 + 0.7 * Math.max(nivel, 0.45 * Math.abs(Math.sin(t * 7.3) * Math.sin(t * 2.9 + 1))));
      const respiro = 0.03 * Math.sin(t * 1.4) * (1 - voz);
      const R0 = radio * (1 + respiro + 0.14 * silaba + 0.12 * pulso);

      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      // Una franja oscura muy suave detrás del río y un pozo detrás de la esfera:
      // así se ven sobre cualquier fondo (también sobre las fotos de Boca).
      if (conRio) {
        const franja = ctx.createLinearGradient(0, cy - 150, 0, cy + 150);
        franja.addColorStop(0, "rgba(4, 14, 52, 0)");
        franja.addColorStop(0.5, `rgba(4, 14, 52, ${boca ? 0.5 : 0.22})`);
        franja.addColorStop(1, "rgba(4, 14, 52, 0)");
        ctx.fillStyle = franja;
        ctx.fillRect(0, cy - 150, ancho, 300);
      }
      let g = ctx.createRadialGradient(cx, cy, 0, cx, cy, R0 * 1.9);
      g.addColorStop(0, "rgba(3, 10, 36, 0.62)");
      g.addColorStop(0.6, "rgba(3, 10, 36, 0.4)");
      g.addColorStop(1, "rgba(3, 10, 36, 0)");
      ctx.fillStyle = g;
      ctx.fillRect(cx - R0 * 1.9, cy - R0 * 1.9, R0 * 3.8, R0 * 3.8);
      g = ctx.createRadialGradient(cx, cy, R0 * 0.8, cx, cy, R0 * 1.5);
      g.addColorStop(0, `rgba(${brillo}, 0)`);
      g.addColorStop(0.35, `rgba(${brillo}, ${0.18 + 0.25 * voz * forma + 0.3 * pulso})`);
      g.addColorStop(1, `rgba(${brillo}, 0)`);
      ctx.fillStyle = g;
      ctx.fillRect(cx - R0 * 1.5, cy - R0 * 1.5, R0 * 3, R0 * 3);

      // Colores del cuadro: en un gol, oro y azul; en un error, un destello del color de aviso.
      const p1 = gol > 0.05 ? "255, 204, 26" : c1;
      const p2 = gol > 0.05 ? "190, 214, 255" : c2;

      // Donde el río toca la esfera brilla un poco más.
      for (const [lx, f] of (conRio ? [
        [cx - R0 * 0.92, 1],
        [cx + R0 * 0.92, 0.8],
      ] : []) as [number, number][]) {
        const b = ctx.createRadialGradient(lx, cy, 0, lx, cy, 26 + 18 * ensanche);
        b.addColorStop(0, `rgba(${p1}, ${(0.18 + 0.3 * voz) * f})`);
        b.addColorStop(1, `rgba(${p1}, 0)`);
        ctx.fillStyle = b;
        ctx.fillRect(lx - 50, cy - 50, 100, 100);
      }

      // Río
      const vel = 60 * (1 + 0.4 * voz) * ritmo;
      let colorActual = "";
      for (const gota of conRio ? rio : []) {
        if (!quieto) gota.x += gota.velocidad * vel * delta;
        if (gota.x > ancho) {
          gota.x -= ancho;
          gota.desvio = desvioGaussiano(Math.random);
        }
        const dx = gota.x - cx;
        const distancia = Math.abs(dx);
        const angosto = embudo(distancia, R0);
        const lejos = Math.min(1, distancia / (ancho * 0.45));
        const medio = anchoRio(lejos, angosto, ensanche);
        const onda =
          (Math.sin(gota.x * 0.006 - t * 1.1) * 12 + Math.sin(gota.x * 0.017 + t * 1.4 + gota.fase) * 3) *
          angosto *
          (1 + 0.5 * ensanche);
        const alfa = (0.3 + 0.65 * gota.brillo) * (1 + 0.35 * voz) * alfaAbsorcion(distancia, R0);
        if (alfa <= 0) continue;
        const color = gota.segundo ? p2 : p1;
        if (color !== colorActual) {
          ctx.fillStyle = `rgb(${error > 0.05 ? aviso : color})`;
          colorActual = color;
        }
        ctx.globalAlpha = Math.min(1, alfa);
        ctx.fillRect(gota.x, cy + gota.desvio * medio + onda, gota.tam, gota.tam);
      }

      // Esfera: gira, y en reposo se suelta en una nube que respira.
      const giro = t * 0.35;
      const cg = Math.cos(giro);
      const sg = Math.sin(giro);
      const ci = Math.cos(0.35);
      const si = Math.sin(0.35);
      const suelta = 1 - forma;
      colorActual = "";
      for (const p of esfera) {
        const X = p.x * cg + p.z * sg;
        let Z = -p.x * sg + p.z * cg;
        const Y = p.y * ci - Z * si;
        Z = p.y * si + Z * ci;
        const ola =
          1 +
          silaba * 0.16 * Math.sin(p.y * 9 + t * 9 + p.fase * 0.3) +
          0.02 * Math.sin(t * 2 + p.fase) +
          suelta * ((p.soltura - 0.45) * 0.9 + 0.12 * Math.sin(t * 0.6 + p.fase));
        const r = R0 * ola;
        const deriva = suelta * R0 * 0.18;
        const px = cx + X * r + Math.sin(t * 0.45 + p.fase) * deriva;
        const py = cy + Y * r + Math.cos(t * 0.38 + p.fase * 1.7) * deriva;
        const prof = (Z + 1) / 2;
        const color = p.segundo ? p2 : p1;
        if (color !== colorActual) {
          ctx.fillStyle = `rgb(${error > 0.05 ? aviso : color})`;
          colorActual = color;
        }
        ctx.globalAlpha = Math.min(1, (0.22 + 0.85 * prof) * (0.85 + 0.3 * voz) * (0.38 + 0.62 * forma));
        const tam = p.tam * (0.6 + 0.7 * prof);
        ctx.fillRect(px, py, tam, tam);
      }
      ctx.globalAlpha = 1;
      if (!quieto) t += delta * (0.8 + 0.2 * ritmo);
    };

    const bucle = (ahoraMs: number) => {
      dibujar(ahoraMs);
      cuadro = requestAnimationFrame(bucle);
    };
    if (quieto) {
      // Un cuadro quieto, que igual cambia de forma si cambia el estado.
      const repetir = () => {
        dibujar(performance.now());
        espera = window.setTimeout(repetir, 400);
      };
      repetir();
    } else {
      cuadro = requestAnimationFrame(bucle);
    }

    return () => {
      cancelAnimationFrame(cuadro);
      window.clearTimeout(espera);
      observador.disconnect();
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
    };
  }, [activa, boca, conRio, quieta]);

  return <canvas ref={lienzo} aria-hidden className="pointer-events-none absolute inset-0 h-full w-full" />;
}
