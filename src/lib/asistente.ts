import type { AccionArchivo, Progreso, VistaCambio } from "./tipos";

/** Qué dice debajo de la esfera mientras el asistente usa cada herramienta. */
const PASOS: Record<string, string> = {
  crear_evento: "Anotando el evento…",
  editar_evento: "Cambiando el evento…",
  borrar_evento: "Buscando el evento…",
  listar_eventos: "Mirando tu agenda…",
  crear_responsabilidad: "Anotándolo…",
  completar_responsabilidad: "Tachándolo de la lista…",
  listar_responsabilidades: "Mirando tus pendientes…",
  crear_materia: "Agregando la materia…",
  listar_materias: "Mirando tus materias…",
  // La compu (v0.7.1)
  abrir_pagina: "Abriendo la página…",
  buscar_en_google: "Abriendo Google…",
  poner_video: "Buscando el video…",
  abrir_programa: "Abriendo el programa…",
  abrir_archivo: "Abriéndolo…",
  leer_archivo: "Leyendo el archivo…",
  cambiar_archivo: "Preparando el cambio…",
  crear_archivo: "Preparando el archivo…",
  borrar_archivo: "Buscando el archivo…",
  deshacer_cambio: "Buscando el último cambio…",
  controlar_musica: "Tocando la música…",
  poner_temporizador: "Poniendo el temporizador…",
  // Internet (v0.7.4)
  buscar_en_internet: "Buscando en internet…",
  buscar_mails: "Mirando tus mails…",
  estado_compu: "Mirando cómo anda la compu…",
  poner_musica: "Buscando en Spotify…",
  que_suena: "Fijándome qué suena…",
  cerrar_programa: "Buscando el programa…",
  leer_mail: "Leyendo el mail…",
  crear_borrador: "Escribiendo el borrador…",
  consultar_formacion: "Mirando la formación…",
};

export function textoDelPaso(progreso: Progreso): string {
  if (progreso.tipo === "herramienta") return PASOS[progreso.nombre] ?? "Pensando…";
  return "Pensando…";
}

/** El botón del "sí" de un cambio de archivo. */
const SI_ARCHIVO: Record<AccionArchivo, string> = {
  cambiar: "Sí, cambialo",
  crear: "Sí, crealo",
  borrar: "Sí, a la Papelera",
  deshacer: "Sí, deshacelo",
};

/** El botón del "sí" según lo que espera: un archivo, abrir una búsqueda (v0.7.4) o un borrado de la agenda. */
export function textoDelSi(pregunta: string, cambio: VistaCambio | null): string {
  if (cambio) return SI_ARCHIVO[cambio.accion];
  if (pregunta.endsWith("en el navegador?")) return "Sí, buscalo";
  if (pregunta.startsWith("¿Borro")) return "Sí, borralo";
  if (pregunta.startsWith("¿Dejo este borrador")) return "Sí, dejalo en Borradores";
  if (pregunta.startsWith("¿Cierro")) return "Sí, cerralo";
  if (pregunta.includes("¿Lo abro y pongo")) return "Sí, abrilo";
  return "Sí";
}

/** Cuánto queda la esfera en "error" antes de volver al reposo. */
export const DURACION_ERROR_MS = 1600;
