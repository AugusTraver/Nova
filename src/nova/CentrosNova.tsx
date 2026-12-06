import { useEffect, useRef } from "react";
import type { EstadoEsfera } from "../store/panel";
import { nivelVoz } from "../store/voz";
import { agitacion, alturasOnda, anchoPulsar, azar, crearPolvo, moverMota } from "./formasCentro";
import { acercar } from "./particulas";

/*
 * Los centros nuevos de Ajustes > Interfaz (v0.9.1), cada uno en su caja:
 * Reactor (SVG con anillos), y Onda, Púlsar y Polvo (canvas). Todos se
 * agitan con la voz y se quedan quietos con "reducir movimiento" o con
 * "Movimiento: no". Con el panel cerrado no dibujan.
 */

interface CentroProps {
  activa: boolean;
  estado: EstadoEsfera;
  quieta: boolean;
  /** Cambia cuando cambian los colores del tema (para volver a leerlos). */
  colores: string;
}

/** "120, 160, 255" de una variable del tema del panel donde está el elemento. */
function rgbDe(el: Element, nombre: string): string {
  const valor = getComputedStyle(el).getPropertyValue(nombre).trim();
  if (valor.startsWith("#")) {
    const n = Number.parseInt(valor.slice(1, 7), 16);
    return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`;
  }
  return valor || "255, 255, 255";
}

function sinMovimiento(quieta: boolean): boolean {
  return quieta || window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/**
 * El bucle de dibujo de un canvas que llena su caja: mide, escala por la
 * densidad de la pantalla y llama a `dibujar` en cada cuadro (o una sola vez
 * si está quieto).
 */
function useLienzo(
  props: CentroProps,
  dibujar: (ctx: CanvasRenderingContext2D, medidas: { ancho: number; alto: number; t: number; delta: number; agite: number; color: string; acento: string }) => void,
) {
  const lienzo = useRef<HTMLCanvasElement>(null);
  const estado = useRef(props.estado);
  estado.current = props.estado;
  const dibujo = useRef(dibujar);
  dibujo.current = dibujar;
  const colores = useRef({ color: "255, 255, 255", acento: "10, 132, 255" });

  useEffect(() => {
    const el = lienzo.current;
    if (!el) return;
    colores.current = { color: rgbDe(el, "--particula-1"), acento: rgbDe(el, "--color-acento") };
  }, [props.colores]);

  useEffect(() => {
    const canvas = lienzo.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx || !props.activa) return;
    const quieto = sinMovimiento(props.quieta);
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    let ancho = 0;
    let alto = 0;
    const medir = () => {
      ancho = canvas.clientWidth;
      alto = canvas.clientHeight;
      canvas.width = Math.max(1, ancho * dpr);
      canvas.height = Math.max(1, alto * dpr);
    };
    medir();
    const observador = new ResizeObserver(medir);
    observador.observe(canvas);

    let t = 0;
    let agite = 0;
    let anterior = performance.now();
    let cuadro = 0;
    const paso = (ahora: number) => {
      const delta = Math.min(0.05, (ahora - anterior) / 1000);
      anterior = ahora;
      const est = estado.current;
      const meta = agitacion(est, est === "escuchando" || est === "hablando" ? nivelVoz.valor : 0);
      agite = acercar(agite, quieto ? 0.15 : meta, 6, delta);
      t += quieto ? 0 : delta;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, ancho, alto);
      dibujo.current(ctx, { ancho, alto, t, delta: quieto ? 0 : delta, agite, ...colores.current });
      if (!quieto) cuadro = requestAnimationFrame(paso);
    };
    cuadro = requestAnimationFrame(paso);
    return () => {
      cancelAnimationFrame(cuadro);
      observador.disconnect();
    };
  }, [props.activa, props.quieta]);

  return lienzo;
}

const LINEAS_ONDA = 72;

/** Datamática: líneas verticales que suben y bajan con la voz, y una curva que las cruza. */
export function Onda(props: CentroProps) {
  const lienzo = useLienzo(props, (ctx, { ancho, alto, t, agite, color }) => {
    const alturas = alturasOnda(LINEAS_ONDA, t, agite);
    const medio = alto / 2;
    const separacion = ancho / LINEAS_ONDA;
    ctx.lineWidth = 1;
    alturas.forEach((h, i) => {
      const x = (i + 0.5) * separacion;
      const largo = h * alto * 0.48;
      ctx.strokeStyle = `rgba(${color}, ${0.25 + h * 0.6})`;
      ctx.beginPath();
      ctx.moveTo(x, medio - largo);
      ctx.lineTo(x, medio + largo);
      ctx.stroke();
    });
    // La curva que cruza
    ctx.strokeStyle = `rgba(${color}, 0.7)`;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    for (let x = 0; x <= ancho; x += 4) {
      const f = x / ancho;
      const y = medio + Math.sin(f * Math.PI * 2.2 + t * 1.3) * alto * (0.06 + agite * 0.16) * Math.sin(Math.PI * f);
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  });
  return <canvas ref={lienzo} aria-hidden className="h-full w-full" />;
}

const RAYAS_PULSAR = 220;

/** Púlsar: una franja vertical de rayitas horizontales que late. */
export function Pulsar(props: CentroProps) {
  const filas = useRef(Array.from({ length: RAYAS_PULSAR }, (_, i) => ({ y: i / RAYAS_PULSAR, semilla: azar(i + 11) })));
  const lienzo = useLienzo(props, (ctx, { ancho, alto, t, agite, color }) => {
    const cx = ancho / 2;
    for (const fila of filas.current) {
      const r = fila.semilla();
      const media = anchoPulsar(fila.y, t, agite) * ancho * 0.5 * (0.4 + r * 0.9);
      if (media < 0.5) continue;
      ctx.fillStyle = `rgba(${color}, ${0.15 + r * 0.6})`;
      ctx.fillRect(cx - media, fila.y * alto, media * 2, 1);
    }
    // El brillo del medio
    const brillo = ctx.createRadialGradient(cx, alto / 2, 0, cx, alto / 2, ancho * 0.35);
    brillo.addColorStop(0, `rgba(${color}, ${0.12 + agite * 0.2})`);
    brillo.addColorStop(1, `rgba(${color}, 0)`);
    ctx.fillStyle = brillo;
    ctx.fillRect(0, 0, ancho, alto);
  });
  return <canvas ref={lienzo} aria-hidden className="h-full w-full" />;
}

const MOTAS = 1400;

/** Horizonte y Foco: una franja de polvo de luz que deriva y brilla más al hablar. */
export function Polvo(props: CentroProps) {
  const motas = useRef(crearPolvo(MOTAS));
  const lienzo = useLienzo(props, (ctx, { ancho, alto, t, delta, agite, color }) => {
    for (const mota of motas.current) {
      moverMota(mota, delta, agite);
      // Al hablar, la franja se abre un poco hacia arriba y abajo.
      const y = 0.5 + (mota.y - 0.5) * (0.7 + agite * 0.6);
      const titila = 0.55 + 0.45 * Math.sin(t * 2 + mota.fase);
      // Más tenue en las puntas de la franja.
      const borde = Math.sin(Math.PI * mota.x);
      ctx.fillStyle = `rgba(${color}, ${Math.min(1, (0.45 + agite * 0.55) * titila * borde)})`;
      ctx.fillRect(mota.x * ancho, y * alto, mota.tamano * 1.4, mota.tamano * 1.4);
    }
  });
  return <canvas ref={lienzo} aria-hidden className="h-full w-full" />;
}

/**
 * Jarvis y Plano: anillos de luz con marcas que giran despacio y un núcleo
 * que crece con la voz. Es SVG; el giro es CSS (index.css, `.reactor`).
 */
export function Reactor({ activa, estado, quieta }: CentroProps) {
  const raiz = useRef<SVGSVGElement>(null);
  const estadoActual = useRef(estado);
  estadoActual.current = estado;

  // El núcleo sigue a la voz: se escribe una variable CSS, sin renders.
  useEffect(() => {
    const el = raiz.current;
    if (!el || !activa || sinMovimiento(quieta)) return;
    let agite = 0;
    let anterior = performance.now();
    let cuadro = 0;
    const paso = (ahora: number) => {
      const delta = Math.min(0.05, (ahora - anterior) / 1000);
      anterior = ahora;
      const est = estadoActual.current;
      agite = acercar(agite, agitacion(est, est === "escuchando" || est === "hablando" ? nivelVoz.valor : 0), 8, delta);
      el.style.setProperty("--agite", agite.toFixed(3));
      cuadro = requestAnimationFrame(paso);
    };
    cuadro = requestAnimationFrame(paso);
    return () => cancelAnimationFrame(cuadro);
  }, [activa, quieta]);

  const marcas = Array.from({ length: 72 }, (_, i) => i * 5);
  return (
    <svg
      ref={raiz}
      viewBox="-100 -100 200 200"
      aria-hidden
      className="reactor h-full w-full overflow-visible"
      data-estado={estado}
      data-quieto={sinMovimiento(quieta) || !activa || undefined}
    >
      <defs>
        <radialGradient id="nucleo-reactor">
          <stop offset="0%" stopColor="var(--color-tinta)" stopOpacity="0.95" />
          <stop offset="35%" stopColor="currentColor" stopOpacity="0.8" />
          <stop offset="100%" stopColor="currentColor" stopOpacity="0" />
        </radialGradient>
      </defs>
      <g className="anillo lento">
        {marcas.map((angulo) => (
          <line
            key={angulo}
            x1="0"
            y1={-96}
            x2="0"
            y2={angulo % 30 === 0 ? -86 : -91}
            transform={`rotate(${angulo})`}
            stroke="currentColor"
            strokeOpacity={angulo % 30 === 0 ? 0.8 : 0.35}
            strokeWidth="0.8"
          />
        ))}
      </g>
      <circle r="80" fill="none" stroke="currentColor" strokeOpacity="0.25" strokeWidth="0.6" />
      <g className="anillo inverso">
        <circle r="70" fill="none" stroke="currentColor" strokeOpacity="0.6" strokeWidth="1.2" strokeDasharray="38 12 6 12" />
      </g>
      <g className="anillo medio">
        <circle r="56" fill="none" stroke="currentColor" strokeOpacity="0.35" strokeWidth="0.6" strokeDasharray="2 4" />
      </g>
      <circle className="nucleo" r="44" fill="url(#nucleo-reactor)" />
    </svg>
  );
}
