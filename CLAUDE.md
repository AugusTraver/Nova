# Instrucciones para Claude Code — proyecto Nova

## Contexto
- Nova es una app de escritorio personal: un panel que se abre con un atajo, con un asistente de IA con voz en el centro y widgets alrededor.
- La especificación completa está en `SPEC.md` y el plan por versiones en `PLAN.md`. **Leelos antes de cada tarea importante.**
- Stack: Tauri 2 (Rust) + React + TypeScript + Vite + Tailwind + Framer Motion + Three.js (@react-three/fiber) + Zustand + SQLite.
- El dueño del proyecto estudia informática y maneja bien web, pero no Rust. Cuando escribas Rust, explicá brevemente las partes no obvias.

## Cómo trabajar
- Trabajar **una versión a la vez**, en el orden de `PLAN.md`. No adelantar funcionalidades de versiones futuras salvo que te lo pida.
- Al empezar una versión: crear la rama `vX.Y`, listar las tareas y confirmar el plan conmigo.
- Commits chicos y descriptivos, en español (ej: `feat(responsabilidades): marcar como hecha con animación`).
- Al terminar una versión: verificar su criterio de "terminado", actualizar el estado abajo y avisarme antes de fusionar a `main`.
- Si una decisión no está en la especificación y cambia algo importante (arquitectura, dependencias pesadas, datos), **preguntá antes**.
- Si la especificación tiene algo que no conviene, decímelo y proponé una alternativa en vez de hacerlo igual.

## Reglas de código
- TypeScript estricto. Nada de `any` salvo justificado.
- Lógica de negocio (reglas de responsabilidades automáticas, resolución de fechas, herramientas del asistente) separada de los componentes y con **tests**.
- Todo lo que toca el sistema (atajos, ventanas, audio, SQLite, llavero, procesos sidecar) va en Rust, expuesto con comandos de Tauri tipados.
- Colores, espaciados y tipografía en tokens o variables de tema. Nada de colores sueltos en los componentes.
- Cada widget es independiente: si sus datos fallan, muestra un estado de error o caché sin romper el panel.
- Textos de la interfaz en español rioplatense.

## Seguridad
- **Nunca** guardar API keys, tokens o datos personales en el código ni en el repo.
- Secretos en el llavero del sistema. `.env`, bases de datos locales y modelos descargados en `.gitignore`.
- Los modelos de Whisper y Piper se descargan en una carpeta de datos de la app, no dentro del repo.

## Estado actual
- Versión en curso: ninguna. Sigue **v0.9.2** (Nova en el celular con una página web) y después v1.0. Falta volver a armar el instalador con lo de v0.9.1.
- Completadas: v0.9.1 (una interfaz mejor: estilos en Ajustes > Interfaz, Ajustes a pantalla completa, isla, día de Boca), v0.9 (instalable, arranque con Windows y llevar Nova a otra compu), v0.1 (esqueleto y panel), v0.1.1 (rediseño "Atmósfera" y escucha sin botón), v0.2 (datos reales locales), v0.3 (asistente por texto con Groq u Ollama), v0.4 (fútbol, noticias, resumen del día y clima), v0.5 (voz local con Whisper y Piper), v0.6 (palabra clave "Oye Nova" y avisos), v0.6.1 (gastar menos tokens de Groq), v0.7.1 (Nova usa la compu y widgets que se arrastran), v0.7.2 (Google Calendar en los dos sentidos), v0.7.3 (Gemini de respaldo cuando Groq se queda sin cupo), v0.7.4 (buscar información en internet con Tavily y la formación de Boca), v0.8 (Ajustes con pestañas, Gmail, estado de la compu, Spotify y Nova que habla sola)
- Notas:
  - Estética (v0.9.1, detalle en SPEC 3.5): se elige en Ajustes > Interfaz. Un estilo es una combinación de piezas (`src/lib/interfaz.ts`, validado en `dominio/interfaz.rs`); por defecto "Esfera y río" (vidrio oscuro, Geist, esfera de partículas en `src/nova/`). Atmósfera (cielo, esfera de luz de three.js en `src/esfera/`, Fraunces) es un estilo más. Cada panel lleva `.tema` y atributos `data-*` que redefinen los tokens: los widgets nuevos tienen que usar tokens para verse bien en todos los estilos.
  - Órdenes de los widgets en `src/lib/ordenes.ts` (qué va en cada zona) y la geometría en `src/app/Panel.tsx` (`GEOMETRIAS`). Centros nuevos en `src/nova/CentrosNova.tsx` (la cuenta, en `formasCentro.ts`).
  - Ajustes a pantalla completa por pestañas (Q y E), con filas `components/Fila.tsx` y la ayuda a la derecha. Queda abierto aunque se cierre el panel.
  - Día de Boca: fotos en `%APPDATA%\com.augustraver.nova\fotos-boca` (fuera del repo). En el navegador, `?boca` y `?sinboca`; las fotos de prueba salen de `.impeccable/mocks/silencio/fotos-boca`.
  - En Windows dos archivos que difieren solo en mayúsculas (`Centros.tsx` y `centros.ts`) rompen TypeScript y la caché de Vite: usar nombres distintos.
  - Voz: sin botón de micrófono. Nova escucha sola al abrir el panel (SPEC 5.1, en v0.5).
  - Para ver otro momento del día en el navegador: `http://localhost:1420/?cielo=tarde`.
  - En PowerShell, `npm.ps1` está bloqueado por la política de ejecución: usar `npm.cmd` (ej. `npm.cmd run tauri dev`).
  - Decisiones de v0.2 (detalle en SPEC 4.2 y 6): SQLite desde Rust con `rusqlite`; recurrencia semanal/anual con excepciones; las automáticas siguen al evento salvo que estén hechas, editadas o descartadas; eventos de todo el día como fecha sola.
  - Estructura de Rust: `dominio/` (lógica pura con tests), `repos/` (consultas, testeadas con base en memoria), `comandos.rs` (capa de Tauri). En el frontend, `src/lib/api.ts` espeja los comandos y en el navegador usa `src/mocks/apiMemoria.ts`.
  - Los formularios se abren dentro de cada widget; mientras se edita, el resto del panel se apaga (`edicion` en `src/store/panel.ts`).
  - En PowerShell 5.1 no reescribir archivos con `Get-Content`/`Set-Content`: rompen los acentos (leen como ANSI).
  - La ventana del panel se crea una vez y se muestra u oculta; el frontend nunca se desmonta (para abrir en menos de 300 ms).
  - Asistente (v0.3, detalle en SPEC 5.5): el ciclo, las herramientas y el proveedor están en `src-tauri/src/asistente/`; el historial, en `repos/mensajes.rs`; las fechas relativas, en `dominio/fechas_relativas.rs`. En el frontend están `store/asistente.ts` y `app/Respuesta.tsx`, que va debajo de la esfera. En el navegador, `apiMemoria` trae un asistente de prueba que entiende "parcial" y "borrá".
  - Para correr los tests de Rust con `tauri dev` abierto: `CARGO_TARGET_DIR` en otra carpeta, así no se pisan los builds.
  - Datos de internet (v0.4, detalle en SPEC 4.8): `src-tauri/src/futbol/` (ESPN), `noticias/` (RSS), `clima/` (Open-Meteo); la caché en `repos/cache.rs` y la tarea de fondo en `fondo.rs`. En el navegador, `src/mocks/externos.ts` trae datos de ejemplo: `?vivo` pone a Boca jugando, `?sinred` muestra los avisos y `?gol` festeja un gol a los 3 segundos.
  - Voz (v0.5, detalle en SPEC 5.6): `src-tauri/src/voz/`. Lo puro (`audio`, `vad`, `texto`) tiene tests comunes. Los que usan el micrófono, la GPU o Groq están marcados `#[ignore]`: `cargo test -- --ignored`, con los modelos bajados. En el navegador, `src/mocks/vozDePrueba.ts` simula los estados (`?voz=no` arranca sin modelos).
  - Para hablar usa la voz que se elija en Ajustes, con un comparador: Azure (`voz/azure.rs`), ElevenLabs (`voz/elevenlabs.rs`) u OpenAI (`voz/openai.rs`), cada una con su key en el llavero. Sin eso o sin internet habla Piper. La síntesis corre en su propio hilo (`voz/sintetizador.rs`). Los tests reales son `cargo test -- --ignored azure|elevenlabs|openai`; el de Azure necesita `NOVA_AZURE_REGION`.
  - Palabra clave y avisos (v0.6, detalle en SPEC 5.7): "Oye Nova" en `voz/palabra.rs` (modelo `oye_nova.onnx` en la carpeta de modelos de voz, no en el repo), pausas en `voz/sistema.rs`, bandeja en `bandeja.rs`. Los avisos: lógica en `dominio/avisos.rs`, lo ya mandado en `repos/avisos.rs`, las notificaciones en `notificaciones.rs` y la revisión cada minuto en `fondo.rs`. En el navegador, `?despertar` hace el pulso de la esfera a los 2 segundos.
  - Para probar la palabra clave con una grabación: `NOVA_GRABACION_PALABRA=archivo.wav NOVA_VECES_PALABRA=11 cargo test --release -- --ignored detecta_en_una_grabacion --nocapture` (WAV mono de 16 kHz).
  - "Sobre vos" (perfil) en `dominio/perfil.rs`: cómo llamarte, tono y chistes, y un texto libre que va al prompt.
  - Tokens (v0.6.1, detalle en SPEC 5.8): las herramientas se eligen según el pedido en `asistente/seleccion.rs` y el historial no repite las llamadas viejas. Cada pedido escribe en la consola cuántos tokens gastó. Para medir con Groq de verdad: `cargo test tokens_por_pedido -- --ignored --nocapture`. Ojo: gasta del límite diario (200.000 tokens).
  - Compu (v0.7.1, detalle en SPEC 5.9): `src-tauri/src/compu/` (Windows en `sistema.rs`, `programas.rs`, `archivos.rs`, `youtube.rs` y las herramientas en `herramientas.rs`). Lo puro está en `dominio/compu.rs`; las copias para deshacer, en `repos/cambios_archivos.rs`, y los temporizadores, en `dominio/temporizadores.rs` y `repos/temporizadores.rs`. Toda ruta pasa por `archivos::verificar` (`canonicalize` y después las carpetas permitidas). El antes y después se ve en `app/AntesYDespues.tsx` y la sección de Ajustes es `app/AjustesCompu.tsx`. En el navegador, `apiMemoria` entiende "en notas.txt cambiá martes por jueves", "deshacé eso", "abrí…", "buscame en Google…" y "avisame en 10 minutos que…".
  - Tests de la compu que abren cosas o usan la red (marcados `#[ignore]`): `abre_la_calculadora`, `borra_a_la_papelera_y_lo_vuelve_a_poner`, `encuentra_los_de_esta_compu` y `busca_en_youtube` (gasta 1 de las 100 búsquedas del día). Para medir los pedidos de la compu con Groq: `cargo test tokens_de_la_compu -- --ignored --nocapture`.
  - Widgets que se arrastran (v0.7.1, SPEC 5.9): la capa `Arrastrable` en `app/Orbita.tsx`, el imán en `lib/disposicion.ts` y lo guardado en `store/disposicion.ts` (preferencia `disposicion_widgets`). Lo que no se puede tapar lleva `data-obstaculo`. Para probar el arrastre en el navegador, el mouse tiene que moverse de a poco: un salto directo no llega a empezarlo.
  - Google Calendar (v0.7.2, detalle en SPEC 4.9): `src-tauri/src/google/` (`oauth.rs` con PKCE y el puerto local, `calendario.rs` con la API detrás del trait `ApiCalendar`, `sincronizar.rs` con la vuelta y un Google de mentira en los tests). Lo puro (traducción, RRULE, tipo por el título, quién gana) en `dominio/google.rs`; lo guardado en `repos/google.rs` (migración 7). Lo que llega de Google entra por `repos::google::guardar_de_google`, que no marca `cambiado_local`; lo que cambia en Nova pasa por `repos::eventos`, que sí. En el frontend, `app/AjustesCalendar.tsx` y `lib/google.ts`. En el navegador, `?calendar` y `?calendarsinred`.
  - Gemini de respaldo (v0.7.3, detalle en SPEC 5.10): `asistente/cadena.rs` decide si un pedido va al principal o al respaldo y `asistente/cupo.rs` recuerda cuánto le queda a cada proveedor. Gemini usa el mismo cliente (`openai.rs`); su key va en el llavero como `gemini-api-key`. Test real (marcado `#[ignore]`, gasta 2 o 3 pedidos del día de Gemini): `cargo test con_gemini -- --ignored --nocapture`.
  - Buscar en internet (v0.7.4, detalle en SPEC 5.11): `src-tauri/src/busqueda/` (`tavily.rs` con la API, `herramientas.rs` con `buscar_en_internet` y `consultar_formacion`, `Red` en `mod.rs`). Lo puro (qué resultados quedan, el nombre del sitio, el recorte) en `dominio/busqueda.rs`. Key en el llavero como `tavily`; Ajustes en `app/AjustesBusqueda.tsx`. Si no encuentra, queda `AccionPendiente::AbrirBusqueda` y el "sí" abre Google. La formación de Boca sale de ESPN (`espn::leer_formaciones`). En el navegador, `?sinbuscar` simula que no hay key.
  - Tests reales de v0.7.4 (marcados `#[ignore]`): `busca_en_tavily` (1 crédito de Tavily), `busca_como_nova` (lo mismo que hace Nova, con `NOVA_BUSQUEDA`; 1 o 2 créditos), `formacion_de_verdad` (ESPN, gratis) y `tokens_con_busqueda` (Groq y 2 créditos de Tavily).
  - La página pública con la política de privacidad (la pide Google para publicar la app) está en la rama `gh-pages`, que no comparte historia con `main`: no fusionarla.
  - Ajustes por pestañas (v0.8, SPEC 3.4): `components/Pestanas.tsx` (teclado en `lib/pestanas.ts`). Con Ajustes abierto el motor de voz no escucha (`Orden::PausaAjustes`, comando `pausa_por_ajustes`); cerrar el panel levanta la pausa.
  - Gmail (v0.8, SPEC 5.12): `google/gmail.rs` (API detrás de `ApiGmail`, con `GmailDePrueba`), `google/mails.rs` (herramientas y revisión de fondo), `google/sesion.rs` (permiso corto compartido con Calendar). Lo puro en `dominio/gmail.rs`. Los permisos que diste quedan en la preferencia `google_alcances`. Nunca se manda un mail: solo borradores (`AccionPendiente::Borrador`). En el navegador, `?singmail`.
  - Estado de la compu (v0.8, SPEC 5.13): `compu/estado.rs` (`sysinfo` y `WM_CLOSE`) y `dominio/estado_compu.rs` (qué no se cierra nunca). `Manos` suma `medir`, `cerrar` y `que_suena`.
  - Spotify (v0.8, SPEC 5.14): `src-tauri/src/spotify/` (`oauth.rs` con PKCE sin secreto y vuelta a `127.0.0.1:43821/callback`, `api.rs` detrás de `ApiSpotify`, `herramientas.rs`). "¿Qué suena?" de respaldo en `compu/medios.rs` (librería `windows` 0.61). En el navegador, `?spotify` y `?sinspotify`.
  - Nova habla sola (v0.8, SPEC 5.15): la regla en `dominio/hablar.rs` y `hablar_si_corresponde` en `fondo.rs`. Reemplaza al "en voz" de v0.6. En el navegador, `?hablasola`.
  - Tests de v0.8 que leen tu cuenta o tu compu (`#[ignore]`, solo leen): `lee_mis_mails`, `lee_mi_spotify`, `mide_esta_compu`, `lee_que_suena_en_windows`. `tokens_con_gmail` gasta unos 12.000 tokens de Groq.
  - Compilación rápida: `src-tauri/.cargo/config.toml` usa el linker de Rust (`rust-lld`) y el perfil de desarrollo guarda poca información de depuración. Un cambio chico en Rust tarda unos 25 s en vez de casi 3 minutos.
  - Instalable (v0.9, detalle en SPEC 10): `npm.cmd run instalador` arma `src-tauri\target\release\bundle\nsis\Nova_<versión>_x64-setup.exe` (NSIS para tu usuario, con "Oye Nova" como recurso desde `src-tauri/recursos-locales/`, ignorada). Ganchos en `src-tauri/windows/hooks.nsh`. La del dueño está instalada en `C:\Users\Augusto\Documents\Nova`. **Antes de instalar encima, cerrar la Nova instalada** (bandeja > Salir) y verificar que no quede `nova.exe` corriendo: si no, el programa no se reemplaza.
  - Instalada y `tauri dev` usan los mismos datos y no pueden correr a la vez (`tauri-plugin-single-instance`: la segunda muestra el panel de la primera y se cierra). La de desarrollo dice "Nova (desarrollo)" en la bandeja.
  - Registro de errores (v0.9): `registro!` en vez de `eprintln!`; va a `%LOCALAPPDATA%\com.augustraver.nova\registro\nova.log`. Release con `panic = "unwind"`; la tarea de fondo se relanza si se rompe.
  - Arranque con Windows en `arranque.rs` (valor "Nova" en `HKCU\...\Run`, solo en release). Apps de la Microsoft Store en `compu/programas.rs` (`shell:AppsFolder`).
  - Respaldo (v0.9, SPEC 10.7): `dominio/respaldo.rs` (formato y cifrado, Argon2id + ChaCha20-Poly1305) y `respaldo.rs` (base y llavero). Ajustes > Datos > "Llevar Nova a otra compu". `npm.cmd run paquete` arma un .zip opcional con el instalador y la voz.
  - Mediciones (v0.9): con `NOVA_MEDIR=1` la app anota apertura, fps y vueltas de fondo en el registro; el reposo se mide con `scripts/medir-reposo.ps1`.
