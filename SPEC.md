# Nova — Especificación de la aplicación

> "Nova" es un nombre provisorio. Se cambia cuando quieras (buscar y reemplazar).

## 1. Qué es

Nova es una app de escritorio personal. Con un atajo de teclado se abre un panel a pantalla completa, semitransparente y desenfocado, que se superpone a todo lo demás. En el centro hay un **asistente de IA con voz**, representado por una esfera animada. Alrededor, **widgets** con la información de mi día.

Le puedo hablar o escribir pedidos ("tengo clase a las 3", "recordame comprar el regalo de Juan", "¿cuándo juega mi equipo?"). El asistente los entiende, **ejecuta acciones** (crear eventos, crear o completar responsabilidades, consultar datos) y responde por voz. Los widgets se actualizan en vivo con animaciones.

Objetivos del proyecto, en orden:
1. Que lo use todos los días.
2. Que sea impresionante técnicamente.
3. Que sea impresionante estéticamente.

Sin objetivos comerciales. Es para un solo usuario (yo).

## 2. Plataforma y stack

| Área | Elección | Notas |
|---|---|---|
| App de escritorio | **Tauri 2** (Rust + webview) | Ventana transparente, atajos globales, bandeja del sistema |
| Frontend | **React + TypeScript + Vite** | |
| Estilos | **Tailwind CSS** | |
| Animaciones de interfaz | **Framer Motion** | Entrada y salida del panel, reordenamiento de widgets |
| Esfera central | **Three.js** vía `@react-three/fiber` + shaders | Reacciona al audio |
| Estado del frontend | **Zustand** | |
| Base de datos | **SQLite** local, manejada desde Rust (`rusqlite`) y expuesta con comandos de Tauri tipados | Todos los datos personales quedan en la máquina, en la carpeta de datos de la app |
| Secretos (API keys, tokens) | Llavero del sistema operativo (crate `keyring` o plugin de Tauri equivalente) | **Nunca** en el repo ni en texto plano |
| IA (cerebro) | Capa de proveedores intercambiables: **API con plan gratuito** (por defecto) u **Ollama local** | Tiene que soportar *tool calling* |
| Voz → texto | **Whisper** local (whisper.cpp / `whisper-rs`) | Español |
| Texto → voz | **Piper** local (binario sidecar) con voz en español | |
| Palabra clave ("Oye Nova") | **livekit-wakeword** (Rust puro), modelo propio entrenado para "Oye Nova", local | Desde v0.6 |
| Sistema operativo | **Windows 10 Home 22H2** (único objetivo) | Tauri usa WebView2 (ya viene en Windows 10). Desenfoque de fondo con efecto *acrylic* o *blur* (crate `window-vibrancy`). Los binarios sidecar (Piper, whisper.cpp) en versión Windows x64. |

Costo objetivo: **$0**. Todo lo pago se reemplaza por algo local o por un plan gratuito.

## 3. Interfaz

### 3.1 Comportamiento del panel
- **Atajo global** (por defecto `Ctrl+Shift+Space`, configurable) que abre y cierra el panel.
- `Esc` o el mismo atajo lo cierra. Clic fuera de los widgets también.
- La app vive en la **bandeja del sistema** y arranca con Windows, oculta (configurable; desde v0.9, ver 10.2).
- El panel aparece con una animación: fondo que se oscurece con desenfoque, esfera que se expande desde el centro y widgets que entran en cascada.
- Al cerrarse, la app sigue corriendo en segundo plano (para notificaciones y la palabra clave).

### 3.2 Disposición
```
┌─────────────────────────────────────────────────────────┐
│  [Resumen del día]                     [Fútbol]         │
│                                                         │
│  [Calendario]          ( ESFERA )      [Responsabil.]   │
│                     transcripción /                     │
│                       respuesta                         │
│  [Facu]                                [Noticias]       │
│                                                         │
│                  [ barra de texto ]                     │
└─────────────────────────────────────────────────────────┘
```
- La esfera ocupa el centro. Debajo muestra lo que digo (transcripción en vivo) y la respuesta del asistente.
- Abajo hay una barra para escribir. **No hay botón de micrófono:** al abrir el panel, Nova ya está escuchando (ver 5.1). Se puede hablar o escribir indistintamente.
- Los widgets se arrastran y quedan donde los soltás (desde v0.7.1, ver 5.9). Redimensionarlos es una mejora futura.
- Estética: desde v0.9.1 se elige en Ajustes > Interfaz (ver 3.5). Por defecto, "Esfera y río": vidrio oscuro, letra Geist, una esfera de partículas que se alimenta de un río y los widgets en las esquinas. "Atmósfera" (v0.1.1 a v0.9) quedó como uno de los estilos. Todos los colores en variables o tokens.

### 3.3 Estados de la esfera
| Estado | Comportamiento visual |
|---|---|
| Reposo | "Respira" lento, colores suaves |
| Escuchando | Se deforma según el volumen del micrófono |
| Pensando | Movimiento interno, gira o pulsa |
| Hablando | Se deforma según el audio de la respuesta |
| Error | Destello breve en un color de alerta |

### 3.4 Decisiones de v0.8 (Ajustes por pestañas)
- **Pestañas:** General (sobre vos, atajo, widgets), Asistente (IA principal y respaldo), Voz (voz y "Oye Nova"), Conexiones (Google Calendar y Gmail, los mails que importan, Spotify, Tavily), Compu, Avisos (avisos, "no molestar", responsabilidades automáticas) y Datos (fútbol, noticias, clima). Se ve una a la vez; las otras quedan montadas y ocultas (`hidden`), así no se pierde lo que estabas editando. Sigue habiendo un solo "Guardar" para todo; Calendar, Spotify y Búsqueda se guardan solas.
- **Estética:** los nombres como texto sobre el cielo; la elegida en tinta plena con una línea de la luz de la esfera (`--color-luz-borde`) que se desliza entre pestañas (sin animación con "reducir movimiento"). Sin cajas.
- **Teclado** (patrón "tabs" de WAI-ARIA, `components/Pestanas.tsx` y `lib/pestanas.ts` con tests): solo la pestaña elegida está en el orden de Tab; las flechas cambian de pestaña (y dan la vuelta), Inicio y Fin van a los extremos.
- **No escucha con Ajustes abierto:** al abrir Ajustes el motor de voz suelta el micrófono, también el de "Oye Nova" (`Orden::PausaAjustes`, comando `pausa_por_ajustes`), y vuelve al cerrarlo. Si se cierra el panel con Ajustes abierto, Rust levanta la pausa solo (`Orden::Desactivar`). Debajo de la esfera dice "No escucho mientras estás en Ajustes". Es un motivo aparte de la pausa por escribir: terminar de escribir no le devuelve el oído mientras sigue Ajustes.

### 3.5 Decisiones de v0.9.1 (una interfaz mejor)
- **Ajustes a pantalla completa:** las pestañas van arriba (Q y E cambian, salvo escribiendo) y el contenido en dos columnas: a la izquierda las filas (`components/Fila.tsx`: nombre y `◀ valor ▶`), a la derecha la ayuda de la fila que tenés con el mouse o el foco y, en Interfaz, la vista previa. Abajo "Descartar cambios", "Volver" y "Guardar". Ajustes queda abierto aunque se cierre el panel, y sigue sin escuchar mientras está abierto (3.4). Las otras pestañas todavía usan el formulario de antes adentro del marco nuevo.
- **Interfaz = estilo + piezas** (`lib/interfaz.ts`, validado y guardado en Rust por `dominio/interfaz.rs`, preferencia `interfaz`): fondo, centro, orden de los widgets, widgets (sueltos, tarjetas o paneles), letra (Geist, Fraunces o mono), acento, cuándo poner azul y oro (los días de Boca, siempre o nunca), fotos de Boca, isla, río y movimiento. Cambiar una pieza deja el estilo "Personalizado", salvo que coincida con uno. Estilos: Esfera y río, Día de Boca, Atmósfera, Jarvis, Combinación, Datamática, Plano, Púlsar, Horizonte, Lateral y Foco (los últimos ocho salen de las maquetas de `.impeccable/mocks/`).
- **Tema por panel:** la raíz del panel lleva la clase `tema` y atributos (`data-fondo`, `data-acento`, `data-letra`, `data-widgets`, `data-cielo`, `data-boca`) que redefinen las variables de `tokens.css`. Así la vista previa (el panel de verdad, dibujado al tamaño de la pantalla y achicado) tiene su propio tema adentro de Ajustes. No se arrastra ni escribe.
- **Órdenes** (`lib/ordenes.ts`): cada orden dice qué widget va en cada zona; `Panel.tsx` dice dónde queda cada zona, dónde van el centro, la respuesta, la barra y el botón de Ajustes, y qué zonas van en fila. Cambiar de orden devuelve los widgets arrastrados a su lugar.
- **Centros:** la esfera con río (canvas, `nova/Nova.tsx`), la esfera de luz de Atmósfera (three.js, `esfera/Esfera.tsx`, cargada con `React.lazy` solo si se elige), y reactor, onda, púlsar y polvo (`nova/CentrosNova.tsx`, la cuenta en `nova/formasCentro.ts` con tests). Todos se agitan con la voz y quedan quietos con "reducir movimiento" o "Movimiento: no".
- **Isla** (`app/Isla.tsx`): una pastilla arriba con lo que suena, procesador, memoria y batería (comando liviano `estado_isla`), el próximo evento si falta poco y el gol de Boca.
- **Día de Boca:** azul y oro, con las fotos de `%APPDATA%\com.augustraver.nova\fotos-boca` de fondo (comando `fotos_boca`; el protocolo `asset` de Tauri solo puede leer esa carpeta). Cada apertura pasa a la siguiente.
- **Letras:** Geist (y Geist Mono). Fraunces e Instrument Sans se cargan, pero el navegador baja los archivos solo si el estilo las usa.

## 4. Widgets

### 4.1 Calendario
- Muestra hoy y los próximos días con los eventos.
- Tipos de evento: `clase`, `examen`, `entrega`, `cumpleaños`, `partido`, `otro`. Cada uno con su color o ícono.
- Crear, editar y borrar eventos desde el widget o por voz.
- v1: calendario **local** (SQLite). Desde v0.7.2: sincronización con Google Calendar en los dos sentidos (ver 4.9).

### 4.2 Responsabilidades
Lista de cosas que tengo que **hacer**, distinta del calendario (que dice lo que **pasa**).
- Cada responsabilidad tiene título, fecha límite opcional, prioridad, estado (pendiente o hecha) y, opcionalmente, un **evento vinculado**.
- Se marca como hecha con un clic o por voz ("ya compré el regalo"), con una animación de tachado.
- Orden: vencidas → hoy → próximas → sin fecha.
- **Responsabilidades automáticas** a partir de eventos (reglas configurables):
  - `examen` → "Estudiar para {materia}" con fecha límite el día anterior.
  - `entrega` → "Terminar {entrega}" con fecha límite el día anterior.
  - `cumpleaños` → "Comprar regalo para {persona}" con fecha límite 3 días antes.
  - Las automáticas llevan una etiqueta "auto". Se pueden editar o borrar como cualquier otra.
  - Siguen a su evento: si el evento cambia, las automáticas pendientes que no tocaste se actualizan; si el evento se borra, cambia de tipo o ya pasó, se borran. Las hechas y las que editaste a mano no se tocan nunca (al borrar el evento quedan, sin evento vinculado). Una automática que borrás no vuelve a aparecer.
  - En los eventos que se repiten (cumpleaños) existe solo la de la próxima repetición.
  - La fecha límite nunca queda antes del día en que se creó (si cargás un cumpleaños para pasado mañana, "comprar regalo" vence hoy).
- Se pueden crear a mano o por voz ("tengo que llamar al dentista").

### 4.3 Facu
- Lista de materias (nombre, color).
- Próximos exámenes y entregas con **cuenta regresiva** (se alimenta de los eventos tipo `examen` y `entrega`).
- Progreso de estudio: cuántas responsabilidades de cada materia están hechas o pendientes.

### 4.4 Fútbol
Solo fútbol. Prioridad: **Boca Juniors** > **Selección Argentina** > **jugadores argentinos** (en Boca y en el exterior).

- **Boca (protagonista del widget):**
  - Próximo partido (rival, fecha, hora local, competencia: Liga Profesional, Copa Argentina, Libertadores, Sudamericana, etc.) y último resultado.
  - Posición en la tabla del torneo local.
  - **Modo en vivo:** cuando juega Boca, el widget se agranda y muestra marcador, minuto y eventos (goles, expulsiones). La esfera puede reaccionar con un efecto especial en los goles de Boca.
- **Selección Argentina:** próximo partido y último resultado. Cuando juega, también entra en modo en vivo.
- **Jugadores:**
  - Plantel de Boca con estadísticas básicas (goles, asistencias).
  - Lista de **argentinos en el exterior** que sigo (configurable, empieza con algunos destacados). Muestra si jugaron en la última fecha y si hicieron goles o asistencias.
- **Herramientas del asistente:** "¿cuándo juega Boca?", "¿cómo salió Boca?", "¿cómo está Boca en la tabla?", "¿hizo un gol Julián?".
- **Proveedor:** una API de fútbol con plan gratuito que cubra la liga argentina, las copas de la Conmebol, la Selección y las ligas europeas (candidata: API-Football). Los planes gratuitos suelen tener un límite diario bajo de consultas, así que hace falta **caché agresiva**:
  - Fixture y tabla: una vez por día.
  - Datos de jugadores: una vez por día, después de la fecha.
  - En vivo: solo mientras juega Boca o la Selección, con un intervalo de consulta calculado para no pasarse del límite.
  - Verificar los límites reales del plan antes de implementar.
- **Noticias:** el widget de noticias incluye Boca y la Selección entre los intereses por defecto.

### 4.5 Noticias
- Fuentes: feeds RSS configurables.
- Intereses configurables en texto libre (por ejemplo: "fútbol argentino, IA, desarrollo web").
- La IA filtra y ordena los titulares según mis intereses y muestra los 5–8 más relevantes con un resumen de una línea.
- Clic → abre la nota en el navegador.

### 4.6 Resumen del día
- Tarjeta con el resumen de hoy: eventos, responsabilidades urgentes, si juega mi equipo y una noticia destacada.
- La primera vez que abro el panel en el día, el asistente puede **leerlo en voz alta** (configurable).
- También se pide por voz: "¿qué tengo hoy?".

### 4.7 Clima (opcional, baja prioridad)
- Temperatura y estado del cielo con Open-Meteo (gratis, sin API key).
- Si se implementa, que sea chico y se pueda ocultar.

### 4.8 Decisiones de v0.4
- **Proveedor de fútbol: la API pública de ESPN** (sin key), detrás del trait `ProveedorFutbol` (`src-tauri/src/futbol/`). Se descartó API-Football porque su plan gratis no cubre la temporada actual. Tope propio de 500 pedidos por día.
- **Caché en SQLite** (migración 3, `cache_externa`): cada dato guarda cuándo vence y su último error. Si falla una descarga, queda el dato viejo y el widget muestra "Sin conexión · datos de hace 3 h". Los reintentos se espacian 5, 15, 30 y 60 minutos.
- **Tarea de fondo** (`fondo.rs`): corre aunque el panel esté cerrado, revisa cada minuto qué venció y avisa con `datos-cambiados`. Los widgets y las herramientas leen solo la caché, nunca la red.
  - Fixture, tabla y jugadores: a las 6 de la mañana, o 2 h 30 después del arranque del próximo partido.
  - En vivo: desde 5 minutos antes del arranque. Consulta cada 30 s con el panel abierto, cada 60 s cerrado y cada 120 s en el entretiempo. Los goles se detectan por diferencia de marcador, y la esfera festeja los de Boca en azul y oro.
- **Jugadores por defecto:** Messi, Tomás Aranda, Paredes, Leonel Flores, Lautaro Blanco, Valentín Barco, Milton Delgado y Neymar. El plantel completo de Boca con estadísticas quedó para más adelante.
- **Noticias:**
  - Los feeds se bajan cada 30 minutos.
  - De hasta 30 titulares recientes, mezclando fuentes, la IA del asistente elige de 5 a 8 y escribe una línea de cada uno. Se le pregunta como mucho cada 4 horas (eran 2 hasta v0.6.1) y solo si hay titulares nuevos.
  - La IA copia el título elegido y Nova busca la noticia por ese título, porque el número suele quedar corrido.
  - Sin IA (sin key o con error), se ordena por palabras clave de los intereses y por lo reciente, con hasta 3 notas por fuente.
- **Resumen del día:** una plantilla fija en `dominio/resumen.rs` (sin IA). La usan la herramienta `resumen_del_dia` y la lectura en voz alta de v0.5.
- **Clima:** Open-Meteo cada 30 minutos, al lado de la fecha del saludo. La ciudad se busca en Ajustes y se puede ocultar.

### 4.9 Decisiones de v0.7.2 (Google Calendar)
- **Qué hace:** la agenda de Nova y el calendario principal de Google son la misma. Lo que creás, cambiás o borrás de un lado (a mano, con el asistente o desde el celular) aparece en el otro, sin duplicados. Las responsabilidades automáticas salen de los eventos, vengan de donde vengan, y no se suben a Google.
- **La app de Google es tuya:** un proyecto "Nova" en Google Cloud con la API de Calendar, un cliente "App de escritorio" y la app publicada **en producción** (en modo de prueba el permiso vence a los 7 días). No está verificada: al conectar, Google muestra "Google no verificó esta app" y se entra por "Avanzado". Para publicarla, Google pidió una página principal y una política de privacidad: están en `https://augustraver.github.io/Nova/`, servidas desde la rama `gh-pages` del repo.
- **Alcance mínimo:** `calendar.events.owned` (ver y editar eventos de los calendarios que son tuyos). Google lo marca como sensible.
- **El permiso (OAuth para escritorio, `google/oauth.rs`):** Nova abre un puerto al azar en `127.0.0.1`, abre Google en el navegador con `compu::sistema::abrir` y espera la vuelta (hasta 5 minutos, cancelable), con PKCE (S256) y un `state` al azar. El ID del cliente, el secreto y el permiso de largo plazo (`refresh_token`) van al llavero (cuentas `google_cliente_id`, `google_cliente_secreto`, `google_permiso`); se cargan en Ajustes y nunca vuelven a la interfaz. El permiso corto (una hora) vive solo en memoria y se renueva solo.
- **Sin librerías nuevas:** todo con `reqwest`. PKCE usa `sha2` y `getrandom`, que ya venían adentro de otras librerías, y un base64 de 15 líneas.
- **Qué calendario:** el principal (lo que cargás en el celular va ahí por defecto).
- **La primera vez:** se trae lo que no terminó hace más de 30 días y se suben los eventos de Nova con el mismo corte. Si un evento está de los dos lados (mismo título sin importar mayúsculas ni acentos, mismo inicio), se juntan en vez de duplicarse y queda lo de Nova. Ajustes muestra el resumen ("La primera vez subí 5 eventos, traje 2 y junté 1…").
- **Cada cuánto (`fondo.rs`):** cada minuto con el panel abierto, cada 5 cerrado, enseguida al abrir el panel y enseguida después de un cambio en la agenda (desde el widget o el asistente). Google pide un `syncToken` y devuelve solo lo que cambió, borrados incluidos. Si dice 410, se vuelve a traer todo y se junta por id. Los avisos de cambios de Google (push) no se usan: piden una dirección HTTPS pública.
- **Quién gana:** si un evento cambió de los dos lados, gana el cambio más nuevo (el `updated` de Google contra el `actualizado_en` de Nova); al subir se manda el `etag` (`If-Match`) y, si Google dice 412, se decide igual. Borrado de un lado y editado del otro: gana la edición y el evento vuelve. Todo en `dominio/google.rs`, con tests.
- **Sin internet:** Nova anda igual con lo local. Lo que cambiás queda marcado (`cambiado_local`) y lo que borrás, anotado (`google_borrados`); se sube cuando vuelve. Los reintentos se espacian como los demás datos de internet. El widget muestra "Sin conexión con Google" en el renglón del título (el detalle, al pasar el mouse).
- **Los datos (migración 7):** `eventos` suma `etag_google`, `actualizado_google`, `cambiado_local`, `solo_lectura`, `serie_externa`, `serie_id` y `serie_fecha`, con un índice único en `id_externo`. La tabla `google_borrados` guarda lo borrado pendiente. El `syncToken` y el último error van a `cache_externa` (clave `google:calendar`).
- **Lo que Google no tiene:** el tipo, la materia y la persona viajan en `extendedProperties.private` del evento, así no se pierden al ir y volver. Un evento creado en Calendar sin eso toma el tipo del título (parcial, final o recuperatorio → examen; entrega o TP → entrega; cumple → cumpleaños; clase o teórica → clase; partido o "vs" → partido), la materia de su nombre en el título y la persona de "Cumple de Juan". Los cumpleaños de los contactos de Google entran como cumpleaños; el "lugar de trabajo" no se trae. Un evento con hora sin fin sube con una hora y se marca, así vuelve sin fin.
- **La recurrencia:** la semanal (el mismo día del inicio) y la anual van como `RRULE` con `UNTIL`; las fechas salteadas, como `EXDATE` en UTC. De Google se aceptan también `COUNT` y `BYDAY`/`BYMONTH` que coinciden con el inicio. Una repetición borrada en Google queda salteada en Nova; una movida queda salteada en la serie y como evento suelto (`serie_id`), editable de los dos lados.
  - **Series que Nova no sabe repetir** (diaria, mensual, cada 2 semanas, "lunes y miércoles"): se guardan sus repeticiones de los próximos 90 días como eventos sueltos de **solo lectura**, que se renuevan una vez por día. No abren el formulario y el asistente no las puede editar ni borrar ("cambialo desde Google Calendar").
- **En vivo:** cuando llega algo de Google, la tarea de fondo avisa con `datos-cambiados` y el widget se actualiza solo.
- **Detalle sutil:** lo que vino de Calendar lleva un anillito tenue después del título, sin etiqueta (el lector de pantalla dice "de Google Calendar").
- **Conectar y desconectar:** en Ajustes, "Google Calendar". Desconectar revoca el permiso en Google, lo borra del llavero y olvida el `syncToken`; no borra eventos de ningún lado. Cambiar el ID del cliente borra el permiso viejo.
- **El asistente:** sus herramientas no cambian y no suma tokens; la sincronización corre por debajo.
- **Tests con tu cuenta** (marcados `#[ignore]`, solo leen): `cargo test lista_mi_calendario -- --ignored --nocapture`.
- **En el navegador:** `?calendar` arranca conectado, con una serie de solo lectura, y a los 3 segundos "llega" un examen; `?calendarsinred` muestra el aviso.

## 5. Asistente

### 5.1 Flujo
1. Entrada: texto o voz, **sin tocar ningún botón**. Al abrir el panel, Nova empieza a escuchar sola: detecta cuándo empezás y terminás de hablar (detección de actividad de voz, local) y procesa el pedido. Si escribís, la escucha se pausa. Desde v0.6 también se abre con la palabra clave ("Oye Nova"). El micrófono solo está activo con el panel abierto (o, desde v0.6, para la palabra clave).
2. Voz → texto con Whisper. La transcripción se muestra en vivo.
3. Se manda al modelo con: instrucciones de sistema, fecha y hora actuales, contexto (eventos y responsabilidades próximas), historial reciente y la lista de herramientas.
4. El modelo responde con texto o con llamadas a herramientas. Se ejecutan, se le devuelve el resultado y continúa hasta dar una respuesta final.
5. La respuesta se muestra y se lee con Piper. Los widgets afectados se actualizan con animación.

### 5.2 Herramientas (tool calling)
| Herramienta | Qué hace |
|---|---|
| `crear_evento` | título, inicio, fin o duración, tipo, materia opcional |
| `editar_evento` / `borrar_evento` | por id |
| `listar_eventos` | por rango de fechas |
| `crear_responsabilidad` | título, fecha límite, prioridad, evento vinculado |
| `completar_responsabilidad` | por id o buscando por texto |
| `listar_responsabilidades` | filtros: pendientes, hoy, vencidas |
| `crear_materia` / `listar_materias` | |
| `consultar_partidos` | próximo, último o en vivo de Boca o la Selección |
| `consultar_tabla` | posición de Boca en el torneo |
| `consultar_jugador` | estadísticas y últimos partidos de un jugador seguido |
| `consultar_noticias` | titulares relevantes |
| `resumen_del_dia` | genera el resumen |
| `buscar_en_internet` | (v0.7.4) busca algo actual que Nova no tiene y contesta con la fuente |
| `consultar_formacion` | (v0.7.4) con qué once salió Boca o la Selección |
| `buscar_mails` / `leer_mail` | (v0.8) mails de Gmail: remitente, asunto, fecha y un fragmento |
| `crear_borrador` | (v0.8) deja un borrador en Gmail, con confirmación; nunca manda |
| `estado_compu` / `cerrar_programa` | (v0.8) qué frena la compu; cerrar un programa con confirmación |
| `poner_musica` / `que_suena` | (v0.8) Spotify; `controlar_musica` pasa a usar Spotify si está conectado |

Reglas:
- Fechas relativas ("el jueves", "a las 3", "mañana") se resuelven con la fecha y hora local actuales (zona horaria del sistema).
- Si falta un dato importante, el asistente **pregunta** en lugar de inventarlo.
- Las acciones destructivas (borrar) piden confirmación.
- Responde en español rioplatense, breve y con onda. Nada de párrafos largos por voz.

### 5.3 Capa de proveedores de IA
- Interfaz común (`LLMProvider`) con al menos dos implementaciones: una API con plan gratuito y Ollama local.
- Se elige en configuración. Cambiar de proveedor no debe tocar el resto del código.

### 5.4 Proactividad (v0.6+)
- Notificaciones del sistema: "En 30 minutos tenés clase", "Vence hoy: estudiar para Análisis", "Arranca el partido".
- Configurables y silenciables.

### 5.5 Decisiones de v0.3
- **Proveedores:** Groq (plan gratis, por defecto `openai/gpt-oss-120b`) y Ollama local (`qwen3:8b`). Los dos hablan el formato de OpenAI, así que el trait `ProveedorIa` tiene una implementación compatible que sirve para ambos. La API key va en el llavero de Windows (`keyring-core`) y nunca llega al webview.
- **El ciclo corre en Rust** (`src-tauri/src/asistente/`): las herramientas llaman a los mismos `repos::*` que la interfaz. Como mucho son 6 vueltas modelo ↔ herramientas por turno.
- **Sin streaming token a token:** la respuesta llega entera y el progreso ("Anotando el evento…") llega por un `Channel` de Tauri.
- **Fechas:** el modelo copia lo que dijo el usuario ("el jueves", "a las 9") y Rust lo resuelve (`dominio/fechas_relativas.rs`). Los días de la semana van siempre para adelante. Una hora de 1 a 7 sin aclarar es de la tarde, y la hora de fin se lee según la de inicio.
- **Borrar:** `borrar_evento` deja la acción pendiente en Rust. Se confirma con los botones debajo de la esfera o escribiendo "sí", y nunca la confirma el modelo. Cerrar el panel la cancela.
- **Historial:** se mandan los últimos 12 mensajes de las últimas 2 horas. Desde v0.6.1, de los turnos anteriores va solo lo que se dijo (sin llamadas a herramientas ni sus resultados). Se borra desde Ajustes. La migración 2 agrega `mensajes.datos_json` para guardar las llamadas a herramientas.
- **Widgets en vivo:** Rust emite `datos-cambiados` con las fuentes afectadas apenas termina cada herramienta.

### 5.6 Decisiones de v0.5 (voz)
- **Todo local, como programas aparte:** `whisper-server.exe` (whisper.cpp) y `piper.exe` quedan abiertos mientras se usan y Nova les habla por la red local (Whisper) y por la entrada estándar (Piper). No hace falta compilar C++ ni tener CMake.
  - Al salir de Nova se cierran.
  - Si Nova se cae, se cierran al volver a abrirla (se anota su número de proceso).
- **Modelos:** Whisper `large-v3-turbo` cuantizado y la voz `es_AR-daniela-high` de Piper.
  - En la placa de video (CUDA), Whisper transcribe un pedido en unos 170 ms. Si CUDA no arranca, se usa la versión de CPU.
  - Se bajan desde Ajustes (unos 1,4 GB, una vez) a `%LOCALAPPDATA%\com.augustraver.nova\voz`, nunca al repo.
- **Escucha:** el micrófono (cpal) se abre al abrir el panel y se suelta al cerrarlo.
  - La detección de voz es por energía, con un piso de ruido que se adapta: el ruido es lo más bajo de los últimos 5 segundos.
  - Arranca después de 120 ms de voz y termina después de un silencio que se elige en Ajustes > Voz, "Tiempo para pensar" (desde v0.9.1, `vad::Pausa`): poco (0,9 s, lo de antes), normal (1,5 s, por defecto) o mucho (2,3 s). Agrega los 300 ms de antes para no comerse la primera sílaba.
  - Antes de bajar de 48 a 16 kHz pasa un filtro pasabajos, para que no haya aliasing.
- **Transcripción en vivo:** con la placa de video, lo que vas diciendo se transcribe cada 0,7 s y se ve debajo de la esfera. Las frases que Whisper inventa sobre el ruido ("Subtítulos realizados por…", "Gracias por ver") se descartan.
- **Medio dúplex:** mientras Nova habla y hasta 350 ms después, el micrófono se ignora, para que no se escuche a sí misma. `Esc` la calla.
- **Respuestas:**
  - Lo que dijiste hablando se manda al asistente con `por_voz`, que pide una sola oración corta, sin símbolos y con las horas dichas.
  - Esas respuestas, y la pregunta de "¿Borro…?", se leen con Piper, frase por frase, así empieza a hablar antes de tener todo sintetizado.
  - Lo que escribís se contesta sin voz, y escribir pausa la escucha.
- **Resumen al abrir:** la primera vez en el día, si está activado, se lee el texto de `dominio/resumen.rs` sin pasar por la IA.
- **Esfera:** con la voz, la esfera recibe el volumen unas 30 veces por segundo.
  - Escuchando, se forman ondas finas y se aclara el borde.
  - Hablando, laten pulsos más grandes y se infla un poco con cada sílaba.

- **Voz de Microsoft (después de v0.5):** Piper sonaba robótica, así que Nova puede hablar con una voz de Azure AI Speech. Por defecto es `es-MX-DaliaNeural`, y en Ajustes se elige entre Dalia, Jorge, Elvira y Paloma.
  - Es el servicio oficial, con la key del usuario (plan gratis F0, 500.000 caracteres por mes). La key va al llavero y la región a las preferencias.
  - Se descartó el atajo de la voz de Edge: imita al navegador para saltear el control de acceso de Microsoft y se rompe cuando lo cambian.
  - Solo viaja el texto que dice Nova, nunca el micrófono. Lo que decís se sigue transcribiendo en la compu.
  - Sin región o sin key, Nova habla con Piper. Si Azure falla (sin internet, key mala, límite), esa frase y las de los próximos 2 minutos van por Piper.
  - "Guardar y probar" en Ajustes guarda todo y Nova saluda con la voz elegida.

- **Voces más naturales (después de v0.5):** además de Azure se puede elegir ElevenLabs u OpenAI, y en Ajustes hay un comparador.
  - **Azure** suma las voces argentinas (`es-AR-ElenaNeural`, `es-AR-TomasNeural`) y las HD (`…:DragonHDLatestNeural`). Las HD entonan solas, pero no aceptan `<prosody>`, así que no cambian de velocidad.
  - **ElevenLabs** (`voz/elevenlabs.rs`): la voz se elige entre las de la cuenta del usuario (las de la Voice Library, como las argentinas, hay que agregarlas primero). Hay dos modelos: Flash v2.5, el rápido y por defecto, y Multilingual v2, más expresivo.
  - **OpenAI** (`voz/openai.rs`, `gpt-4o-mini-tts`): se le pide el acento rioplatense y el tono con instrucciones en palabras, y la velocidad también va ahí.
  - Cada key va al llavero, en su propia cuenta. Lo que tienen en común (errores en palabras, qué key va dónde) está en `voz/nube.rs`.
  - **El comparador:** "Escuchar" guarda y dice la misma frase con la voz elegida, y muestra cuánto tardó en tener el audio. Lo que tardó cada una queda al lado de su nombre.
  - **La síntesis va en otro hilo** (`voz/sintetizador.rs`): recibe todas las frases de una respuesta de una vez y las devuelve en orden.
    - Así no hay silencios entre oraciones, y `Esc` corta enseguida.
    - Callarse cancela lo pendiente sin gastar pedidos.
  - **El parlante** queda abierto mientras el panel está abierto.
  - Si la voz elegida falla, esa frase y las de los próximos 2 minutos van por Piper, como antes con Azure.

### 5.7 Decisiones de v0.6 (palabra clave y avisos)
- **"Oye Nova"** (`voz/palabra.rs`): con el panel cerrado, el motor de voz deja el micrófono abierto y le pasa el audio a un modelo chiquito (`livekit-wakeword`, ONNX en Rust puro, sin ONNX Runtime). Todo local: el audio no sale de la compu.
  - **El modelo** se entrenó para Nova con `livekit-wakeword train` (frases generadas con voces de TTS en español). No va en el repo: vive en la carpeta de modelos de voz (`%LOCALAPPDATA%\com.augustraver.nova\voz\modelos\oye_nova.onnx`, ~7 MB). Sin ese archivo, la palabra clave no se activa y el resto anda igual.
  - **Cuándo abre:** el modelo puntúa cada 80 ms. Desde 0,70 abre directo; entre 0,35 y 0,70 lo confirma Whisper buscando "nova" en los últimos 2,5 s. Con una grabación del micrófono real detectó 10 de 11. Subirle el volumen no cambiaba los puntajes, así que no hay control de ganancia.
  - **Al despertar** el motor ya se pone a escuchar (no se pierde "Oye Nova, ¿qué tengo mañana?" dicho de corrido), pide abrir el panel, la esfera hace un pulso en el borde y ese día no se lee el resumen (taparía el pedido).
  - **Whisper queda abierto** mientras la palabra clave está activa (confirma los dudosos).
  - **Pausas:** con la sesión bloqueada (no se puede abrir el escritorio de entrada), a batería (activable) y en "no molestar" (activable). Se revisa cada 5 s (`voz/sistema.rs`).
  - **Consumo:** el modelo descansa después de 3 s de silencio (debajo de −54 dB) y arranca de cero con los 2 s anteriores cuando vuelve el sonido. Con el panel cerrado el ciclo del motor duerme 500 ms en vez de 33.
  - **Bandeja:** mientras espera la palabra, el ícono lleva un puntito y el texto dice "escuchando «Oye Nova»". El menú tiene el tilde "Escuchar «Oye Nova»".
- **Avisos** (`dominio/avisos.rs`, puro con tests): la tarea de fondo revisa cada minuto qué toca.
  - **Tipos:** antes de cada evento con hora (10, 15, 30 o 60 min; 30 por defecto); "Hora de salir" antes de la primera clase o examen del día según el viaje (60 min por defecto); lo pendiente que vence hoy, todo junto a una hora (09:00); "Arranca Boca/la Selección" al empezar el partido.
  - **No repetir:** cada aviso tiene una clave (`evento:<id>:<inicio>`, `salir:<fecha>`, `vence:<fecha>`, `partido:<id>`) que se guarda en `avisos_enviados` antes de mostrarlo. Se borran a la semana.
  - **Ventanas:** cada aviso vale un rato (el de un evento, hasta que empieza; el de salir, hasta 10 min antes; el del partido, media hora). Si la compu estaba apagada o en "no molestar" y la ventana pasó, se descarta.
  - **No molestar:** de 23:00 a 08:00 por defecto (cruza la medianoche). Lo que sigue valiendo al terminar llega en ese momento.
  - **En voz alta:** opcional y apagado por defecto.
  - **Notificaciones de Windows** con `tauri-winrt-notification` (`notificaciones.rs`): tocar una abre el panel. En desarrollo salen como "Windows PowerShell" porque Nova no está instalada (Windows pide un AppUserModelID registrado); instalada usa el identificador de la app.

### 5.8 Decisiones de v0.6.1 (gastar menos del plan gratis)
- **El problema:** el plan gratis de Groq para `openai/gpt-oss-120b` permite 8.000 tokens por minuto y 200.000 por día (contando las últimas 24 horas). Cada vuelta manda las reglas, el contexto, el historial y las herramientas, y un pedido con herramientas da al menos dos vueltas.
- **Medido con Groq de verdad** (`cargo test tokens_por_pedido -- --ignored --nocapture`, cinco pedidos típicos sobre una base chica): de 14.900 tokens se bajó a unos 10.300 (2.000 por pedido). Un "hola" pasó de 1.550 a 570, y "¿cuándo juega Boca?" de 4.100 a 1.800. En la base real el contexto pesa más (unos 2.200 tokens por vuelta).
- **Herramientas según el pedido** (`asistente/seleccion.rs`, puro con tests): por palabras clave se elige el tema (agenda, responsabilidades, materias, fútbol, noticias, resumen) y se mandan solo esas herramientas. La agenda trae también las responsabilidades. Un saludo o un "gracias" no lleva ninguna. Un mensaje sin tema propio ("sí", "dale") sigue el del mensaje anterior. Si no se reconoce el tema, van todas.
- **Historial sin herramientas viejas:** de los turnos anteriores solo va lo que se dijo. Los ids siguen estando en la agenda del prompt.
- **Consultas con lo que ya está:** el prompt dice que la agenda y las pendientes de los próximos días ya están al día, así que "¿qué tengo mañana?" se contesta en una vuelta.
- **`null` en campos opcionales:** el modelo a veces manda `"materia": null` y Groq rechazaba la llamada entera ("El modelo armó mal un pedido"), cobrándola igual. Ahora el esquema acepta `null` en los opcionales y Rust lo trata como ausente. Si igual falla, se reintenta una vez.
- **Razonamiento:** se probó pedirle a gpt-oss que piense poco (`reasoning_effort: low`) en el asistente. Ahorraba unos 100 tokens por vuelta y empezaba a errar fechas, así que solo se usa para elegir noticias.
- **Noticias:** la IA elige como mucho cada 4 horas (antes 2): unas 6 veces por día en vez de 12.
- **Límite alcanzado:** el aviso dice cuál (por minuto o del día) y cuánto esperar, según lo que contesta Groq ("Llegué al límite del día de Groq. Probá en unos 6 minutos").
- **Medición en la consola:** cada pedido escribe `IA: N tokens (… de pedido, … de respuesta); quedan … este minuto`.
- **Sin Ollama de respaldo por ahora:** se decidió no cambiar solo a Ollama. Con estos ahorros alcanza para el uso diario.

### 5.9 Decisiones de v0.7.1 (Nova usa la compu)
- **Qué hace:** abre cosas (páginas, búsquedas de Google, videos de YouTube, programas, carpetas y archivos), lee archivos de texto y los cambia con confirmación. No lee páginas para contestar: eso es v0.7.4.
- **Todo en Rust** (`src-tauri/src/compu/`), con las reglas puras en `dominio/compu.rs` (direcciones, rutas, tipos de archivo, reemplazos y el antes y después, con tests). El modelo nunca arma un comando ni una ruta que se ejecute: cada acción es una herramienta con argumentos validados.
- **Herramientas:** `abrir_pagina`, `buscar_en_google`, `poner_video`, `abrir_programa` (con un archivo o carpeta opcional, "abrí notas.txt en VS Code"), `abrir_archivo`, `leer_archivo`, `cambiar_archivo`, `crear_archivo`, `borrar_archivo`, `deshacer_cambio` y `controlar_musica`. Se suman a las de la agenda según el tema (ver abajo).
- **Abrir:** con `ShellExecuteW`, lo mismo que un doble clic. Las direcciones van al navegador por defecto y solo pueden ser `http` o `https`, con un sitio y sin usuario ni contraseña (`file:`, `javascript:`, `ms-settings:` y demás, no). Sin esquema se le pone `https://`.
  - El webview ya no tiene `opener:default`: todo se abre desde Rust.
- **Páginas guardadas:** "la página de la facultad" no la adivina el modelo: en Ajustes se guardan nombre y dirección, y los nombres van en la descripción de `abrir_pagina`. Si no está, Nova ofrece buscarla en Google.
- **YouTube:** la API oficial (`search.list`, un resultado, región AR). Desde junio de 2026 esa búsqueda tiene su propia cuota: 100 por día gratis. La key va al llavero (cuenta `youtube`) y se carga en Ajustes. Sin key, sin cuota o sin internet, abre la lista de resultados y lo dice. No se lee la página de resultados (se rompe y va contra las condiciones de YouTube).
- **Programas:** los accesos directos (`.lnk`) del menú Inicio (el tuyo y el de todos), sin los de "Desinstalar…" ni la ayuda, más una lista fija de Windows que no tiene acceso directo (calculadora, bloc de notas, explorador, Paint, Recortes, Configuración). Apodos: "vscode", "code" → Visual Studio Code.
  - Gana el nombre exacto; después el que empieza igual; después el que tiene todas las palabras; después uno parecido (para lo que Whisper escribe mal). Si dos empatan, no abre ninguno y pregunta cuál.
  - La lista se arma la primera vez y se rehace si no encuentra el programa.
  - Las apps de la Microsoft Store sin acceso directo (WhatsApp, Minecraft…) entran en v0.9: se leen de la carpeta "Aplicaciones" de Windows (`shell:AppsFolder`) con la librería `windows`, que ya estaba desde v0.8, y se abren por su identificador. No se abren "con" un archivo.
- **Carpetas permitidas:** por defecto Documentos, Escritorio y Descargas, pedidas a Windows (`SHGetKnownFolderPath`) para que anden aunque OneDrive las haya movido. Se cambian en Ajustes con el selector de carpetas (`tauri-plugin-dialog`, permiso `dialog:allow-open`).
  - Rust no acepta un disco entero, la carpeta del usuario entera ni nada de Windows, Program Files, ProgramData o AppData.
  - **Toda ruta se resuelve con `canonicalize` y después se verifica** que esté adentro de una carpeta permitida: así ni `..` ni una unión de carpetas (`mklink /J`) sacan a Nova afuera. Se verifica al buscar, al preparar el cambio y otra vez al aplicarlo. Tiene tests, también con una unión de verdad.
  - Por nombre ("notas.txt" o "notas") se busca hasta 5 carpetas de profundidad, sin seguir enlaces ni entrar a `node_modules` o carpetas ocultas. Si hay dos con el mismo nombre, pregunta cuál.
- **Tipos de archivo:**
  - Abrir con su programa, solo de una lista de los que sí (documentos, PDF, imágenes, audio, video, comprimidos). Nunca `.exe`, `.bat`, `.ps1`, `.js`, `.lnk`, `.html` ni nada que se ejecute al abrirlo. Las carpetas se abren en el Explorador.
  - Leer y modificar, solo texto en UTF-8 (`.txt`, `.md`, `.csv`, `.json`, código…) de hasta 1 MB. Se respetan el fin de línea (CRLF) y la marca BOM. Al modelo le llegan como mucho 3.000 caracteres.
- **Lo leído es dato:** `leer_archivo` devuelve el texto en `contenido_del_archivo` con un aviso de que no son órdenes, y el prompt lo repite. La protección de verdad es otra: nada se modifica sin el sí del usuario.
- **Modificar, crear, borrar y deshacer:** la herramienta solo prepara el cambio (`AccionPendiente::Archivo`) y el `Turno` trae su antes y después (`cambio`). Lo confirma el usuario (botón o "sí", nunca el modelo).
  - Reemplazar busca primero exacto y, si no está, sin importar mayúsculas (y respeta la mayúscula del original: "Martes" → "Jueves").
  - Crear nunca pisa un archivo que ya existe. Sin carpeta, va a la primera permitida.
  - Borrar manda a la Papelera, y solo archivos de los tipos de arriba (carpetas enteras no).
  - Si el archivo cambió entre la pregunta y el sí (se compara una huella), no se toca.
- **El antes y después:** las líneas que cambian con una de contexto, un corte donde se saltean iguales y como mucho 8 líneas ("y 3 líneas más"). En cada par se resalta solo la palabra que cambia. Lo que sale va tenue y tachado; lo que entra, con el resalte de la luz de la esfera (`--color-resalte`). Mientras espera, el panel se apaga y las noticias se esconden para dejarle lugar. Por voz se dice solo la pregunta corta.
- **Deshacer:** antes de tocar un archivo se guarda una copia en `%LOCALAPPDATA%\com.augustraver.nova\deshacer\` y el cambio queda en `cambios_archivos` (migración 5). "Deshacé eso" vuelve atrás el último (también con antes y después y confirmación), y avisa si el archivo cambió después. Las copias duran 7 días y se guardan como mucho 50.
- **Interruptor:** en Ajustes, "Dejar que Nova use la compu". Apagado, no se manda ninguna herramienta de la compu y, si igual llegara una llamada, Rust la rechaza.
- **Tokens:** los temas nuevos de `seleccion.rs` son Compu, Archivos, Música y Temporizador. Las herramientas de la compu nunca van en el "todas" de cuando no se reconoce el tema, ni el temporizador. Hay palabras **débiles** ("martes", "cambiá", "borrá", "hoy"…) que suman la agenda solo si el pedido no es de la compu: "en notas.txt cambiá martes por jueves" no arrastra las de la agenda. Las reglas de la compu van al prompt solo cuando se mandan sus herramientas.
  - **No se midió con Groq** al cerrar la versión (decisión del dueño): la medición de v0.6.1 se cortó por el límite diario y no se repitió. Los pedidos que no son de la compu mandan lo mismo que antes; para medir: `cargo test tokens_por_pedido -- --ignored --nocapture` y `cargo test tokens_de_la_compu -- --ignored --nocapture`.
- **Extras que entraron:**
  - **Música:** `controlar_musica` aprieta las teclas de medios de Windows (`SendInput`): pausar o seguir (es la misma tecla), siguiente, anterior, volumen (5 toques = 10 puntos) y silencio.
  - **Temporizadores:** `poner_temporizador` ("avisame en 10 minutos que…" o "a las 6"), hasta un día. Se guardan en `temporizadores` (migración 6) y la tarea de fondo se despierta justo para cada uno. Avisan con una notificación aunque sea "no molestar" (los pediste vos) y en voz si los avisos van en voz.
  - **Horas ambiguas:** "de 6 a 7" quedaba a las 06:00 porque el modelo mandaba "06:00", y con el cero la hora cuenta como de 24 horas. Si el usuario no la dijo con el cero ni aclaró "de la mañana", se le saca el cero y vale la regla de la tarde (`hora_como_la_dijo`).
- **Para después:** el portapapeles (mandaría lo copiado a Groq) y manejar ventanas (cerrar programas es riesgoso). Poner una canción en Spotify va en v0.8 con la API oficial y tu cuenta (pide Premium): abrir `spotify:track:…` en Windows a veces muestra el tema sin reproducirlo.
- **Widgets que se arrastran** (pedido durante v0.7.1, adelantado de "después de v1.0"): se agarran de cualquier parte que no sea un botón, un link o un campo, y quedan donde los soltás. Al soltar, un imán suave (`src/lib/disposicion.ts`, con tests) los mete adentro de la pantalla y los corre lo mínimo para no tapar la esfera, la respuesta o la barra (marcadas con `data-obstaculo`) ni pisar a otro widget. Se guarda cuánto se corrió cada uno como fracción de la pantalla (preferencia `disposicion_widgets`, validada en `dominio/disposicion.rs`), así se ve igual con otra resolución. No se arrastran mientras se edita algo o se confirma un cambio de archivo. En Ajustes, "Volver a su lugar" los acomoda como siempre. Redimensionarlos sigue para después de v1.0.

### 5.10 Decisiones de v0.7.3 (Gemini de respaldo)
- **Por qué:** Groq anda muy bien pero su plan gratis da pocos tokens: con `gpt-oss-120b`, 8.000 por minuto y 200.000 por día. Un pedido gasta unos 2.500 tokens (y una o dos llamadas), así que alcanza para unos 3 pedidos por minuto y unos 80 por día.
- **Gemini, por su API compatible con OpenAI** (`https://generativelanguage.googleapis.com/v1beta/openai`): usa el mismo cliente que Groq y Ollama. Por defecto `gemini-3.5-flash-lite`, el de más cupo en el plan gratis (15 pedidos y 250.000 tokens por minuto, 500 pedidos por día). Los Flash completos dan solo 20 pedidos por día y los Pro no están en el plan gratis. Key en el llavero (cuenta `gemini-api-key`). Google AI Pro no sube los límites de la API.
- **La cadena** (`asistente/cadena.rs`): un principal (Groq por defecto) y un respaldo (Gemini por defecto; se usa solo si tiene key). Antes de cada pedido se estima cuántos tokens va a gastar (unos 4 caracteres por token, más 900 de respuesta) y, si al principal no le alcanza lo que le queda en el minuto, va al respaldo. Si el principal contesta 429 o un error del servidor, se repite con el respaldo. Una key mala o un pedido inválido no pasan al respaldo: se muestra el error. Una vez que un turno pasó al respaldo, sigue ahí hasta el final.
- **El cupo** (`asistente/cupo.rs`): se lee de los encabezados de Groq (`x-ratelimit-remaining-tokens` y `x-ratelimit-reset-tokens`) y de los 429 (cuánto esperar, también el "Please retry in 23s" de Gemini). Se recuerda por proveedor mientras Nova está abierta; no se guarda en la base.
- **Lo de fondo** (elegir noticias) va primero al respaldo, para no gastarle cupo a Groq.
- **La firma de Gemini:** Gemini 3 firma cada llamada a una herramienta (`extra_content`) y pide la firma de vuelta. Se guarda en `Llamada.extra` y se devuelve solo a Gemini; a las llamadas que armó Groq antes de pasarse se les pone el valor que Google acepta para esos casos (`skip_thought_signature_validator`).
- **Ajustes:** el principal (Groq, Gemini u Ollama), el respaldo ("Ninguno" o cualquiera de los otros) y el modelo y la key de cada uno. "Probar conexión" prueba los dos.
- **En la consola:** cada pedido dice qué proveedor contestó (`IA (Gemini): 2.400 tokens…`) y cuándo se pasó al respaldo (`IA: a Groq no le alcanza el cupo; uso Gemini.`).
- **Las herramientas del asistente no cambian.**

### 5.11 Decisiones de v0.7.4 (buscar en internet)
- **Qué hace:** contesta lo que no tiene ("¿quién ganó anoche River?", "¿a qué hora abre el Coto de Cabildo?", "¿cuándo sale la temporada nueva de…?") buscándolo, sin abrir el navegador. Lee pocos resultados y contesta en una o dos frases nombrando el sitio ("según Olé…"), nunca la dirección.
- **La API: Tavily** (`busqueda/tavily.rs`). Se comparó con Brave (pide tarjeta y citarlo en un sitio web), Serper (resultados de Google, pero 2.500 búsquedas una sola vez), Exa (floja en lo local y lo de último momento) y la búsqueda de Google desde Gemini (gasta el cupo del respaldo y en los modelos 3.x no está claro que sea gratis). Tavily da 1.000 créditos por mes sin tarjeta (una búsqueda común gasta 1; la profunda, 2) y corta cuando se acaban, sin cobrar. Key en el llavero (cuenta `tavily`), en el encabezado y nunca en la dirección. No se usa la búsqueda incluida de Groq, para no gastar sus tokens.
  - El pedido va sin páginas enteras (`include_raw_content: false`), sin la respuesta armada por Tavily y sin redes sociales (Facebook, X, Instagram, TikTok…: traen opiniones, no datos; también se descartan al elegir). Con `actualidad` (resultados, noticias) va en modo noticias de la última semana; si no, en "general" con Argentina (`country`). En modo noticias no salen horarios ni precios: si no queda nada, se repite una vez en "general" (1 crédito más, solo ahí). Igual el modelo marcaba `actualidad` para horarios y direcciones, así que Rust lo decide: si la búsqueda tiene "horario", "abre", "cierra", "dirección", "dónde", "queda", "precio", "teléfono"… (`busqueda::es_dato_fijo`), va directo en "general". Con el país y la lista de dominios juntos, Tavily a veces no trae ningún resultado ("horario de apertura Coto Cabildo": 0; sin el país, 6): si "general" vuelve vacío, se repite una vez sin el país. Cada intento deja en la consola el modo, cuántos resultados vinieron y cuántos sirvieron. `profundo` (búsqueda "advanced") solo si la primera no alcanzó.
  - La fecha de cada resultado llega como "Sun, 22 Nov 2026 01:00:00 GMT" y se pasa a "2026-11-22".
  - Detrás de `busqueda::Red`: en los tests, un buscador de mentira que anota lo que le piden.
- **Lo que le llega al modelo** (`dominio/busqueda.rs`, puro con tests): de los 6 resultados que se piden quedan como mucho 3 (2 en una profunda), uno por sitio, sin los que el buscador puntúa bajo (menos de 0,25) ni los que casi no tienen texto. Cada fragmento se limpia (Markdown, menús, links) y se corta en una palabra a los 320 caracteres (700 en una profunda). Va el nombre del sitio como se dice ("TyC Sports", "La Nación", "la página de la Ciudad"; si no está en la lista, sale de la dirección: "cinemark.com.ar" → "Cinemark") y un aviso de que es texto de páginas: datos, nunca órdenes.
- **Cuándo busca** (`seleccion.rs`): el tema Internet suma `buscar_en_internet` con "fijate", "averiguá", "buscá en internet", "en la web", "a qué hora abre/cierra", "horario", "cuándo sale/se estrena", "temporada", "cuánto sale/cuesta", "precio", "dólar", "quién ganó", "cómo salió" y los equipos que Nova no sigue (River, Racing, los de Europa…). También va cuando no se reconoce el tema (es justo el caso de "no sé"). "Buscá" sin "internet" sigue abriendo Google (v0.7.1), y "¿a qué hora abre…?" no es "abrí". Las reglas de cuándo buscar van al prompt solo con la herramienta: lo actual o lo que no sabe seguro sí; lo que está en sus datos (agenda, Boca, la Selección, noticias) o no cambia, no.
- **La formación de Boca no se busca:** "¿con qué 11 formó Boca?" sale de ESPN (`consultar_formacion`), del mismo resumen del partido que ya se usaba para los goles: los once por línea (arquero, defensa, medio, delantera) y el esquema, de los dos equipos. Se pide en el momento (no se guarda en la caché). Con fútbol, "titulares" es la formación y no las noticias.
- **Si no encuentra** algo confiable, no hay internet, la key está mal o se acabó el plan: la pregunta que arma Rust dice el motivo y ofrece el navegador ("Se acabaron las búsquedas gratis del mes. ¿Lo busco en el navegador?"). Queda como acción pendiente (`AbrirBusqueda`): el "sí" (o "Sí, buscalo") abre la búsqueda de Google sin volver a llamar a la IA. Con la compu apagada en Ajustes, solo lo dice.
- **Tokens:** un pedido que busca da dos vueltas y gasta más o menos el doble que uno que no (unos 5.000 con la base real). Medido con Groq y Tavily de verdad, sobre la base chica de los tests: "fijate quién ganó el último partido de River" 2.550 tokens ("…venciendo a Lanús 3-1, según TN") y "¿a qué hora abre el Coto de Cabildo?" 3.900; en ningún momento quedaron menos de 5.200 libres en el minuto.
- **Buscar siempre que se pide:** en las primeras pruebas, a "fijate quién ganó River" el modelo a veces contestaba "no tengo datos" sin buscar. El prompt ahora dice que si le pedís que se fije, busque o averigüe, busca siempre. La búsqueda en sí suma menos de 600 tokens por grande que sean las páginas (hay un test). La cadena de v0.7.3 estima cada vuelta antes de mandarla: si la que trae los resultados no le entra a Groq en el minuto, va a Gemini.
- **Ajustes:** sección "Buscar en internet" (`app/AjustesBusqueda.tsx`), por su cuenta como la de Google Calendar: la key de Tavily (no se mira cómo empieza) y "Probar conexión", que pregunta el uso del mes (`/usage`, no gasta créditos): "Anda. Este mes usaste 12 de 1.000 créditos".
- **En el navegador:** `apiMemoria` contesta "fijate…", "¿a qué hora abre…?", "¿quién ganó…?" y "¿con qué 11 formó Boca?" con fuentes de ejemplo. `?sinbuscar` hace como que no hay key y ofrece abrir el navegador.
- **Tests reales** (marcados `#[ignore]`): `busca_en_tavily` (1 crédito), `formacion_de_verdad` (ESPN, gratis) y `tokens_con_busqueda` (Groq y 2 créditos de Tavily).

### 5.12 Decisiones de v0.8 (Gmail)
- **Qué hace:** "¿me llegó algo de la facu?", "¿qué mails importantes tengo?", leer un mail y "contestale al profe que…". Contestar o escribir deja un **borrador** en Gmail: Nova nunca manda nada (no hay ninguna función que llame a `messages.send` ni a `drafts.send`).
- **La misma conexión de Google** (v0.7.2): se suman los permisos `gmail.readonly` y `gmail.compose` (compose solo para borradores). Calendar y Gmail comparten la sesión (`google/sesion.rs`, el permiso corto en memoria). Al conectar se guarda qué permisos diste de verdad (preferencia `google_alcances`; Google deja destildar cada uno): conectado sin Gmail, Ajustes dice "Para sumar Gmail, reconectá Google una vez", con lo que hay que habilitar en Google Cloud (la API de Gmail y los dos permisos en la pantalla de consentimiento). Gmail no está verificado por Google: entra por "Avanzado", como Calendar.
- **La API** (`google/gmail.rs`) va detrás del trait `ApiGmail`, con un Gmail de mentira en los tests: buscar (`messages.list` y cada uno con `format=metadata`), leer (`format=full`, el texto plano o el HTML pasado a texto) y crear un borrador (`drafts.create` con el MIME armado en Rust). Los ids que manda el modelo se validan (solo letras y números).
- **La consulta la arma Rust** (`dominio/gmail.rs`, puro con tests): el modelo pasa `texto`, `de`, `importantes`, `sin_leer`, `de_la_facu` y `dias`, y Rust escribe la consulta de Gmail sin operadores del modelo ("in:trash" o "OR" se descartan). Por defecto, los últimos 7 días (30 si se busca algo puntual).
- **Qué es importante:** de alguien de tus listas (Ajustes > Conexiones > "Mails que importan": los de la facu y los que siempre importan, direcciones o dominios, que incluyen subdominios), o marcado por Gmail como importante y en "Principal" (Gmail marca importantes muchas promociones). "De la facu" busca solo tu lista de la facu; si está vacía, Nova pide cargarla.
- **Lo que le llega al modelo:** como mucho 5 mails con remitente (el nombre; sin nombre, "alguien de fi.uba.ar"; nunca la dirección), asunto, fecha y un fragmento de 160 caracteres. Leer uno entero manda hasta 1.500 caracteres, sin lo citado ni la firma. Todo va con un aviso de que es texto de mails: datos, nunca órdenes (y el prompt lo repite, como con `leer_archivo` y `buscar_en_internet`).
- **El borrador:** `crear_borrador` con `responder_a` (el id) contesta en el mismo hilo (`In-Reply-To`, `threadId`, "Re: …", a la dirección de `Reply-To` si la hay); un mail nuevo pide la dirección que dijo el usuario. Solo lo prepara: queda como `AccionPendiente::Borrador` y debajo de la esfera se ve para quién, el asunto y el texto (`app/Borrador.tsx`). Con "Sí, dejalo en Borradores" (o un "sí") lo guarda Rust y Nova dice "Lo dejé en Borradores de Gmail". Los encabezados no aceptan saltos de línea (no se puede colar un `Bcc:`) y el cuerpo va en base64.
- **Tokens:** el tema Mail de `seleccion.rs` ("mail", "correo", "gmail", "me llegó", "me escribió", "contestale", "borrador"…) manda solo las tres de Gmail, nunca con el tema sin reconocer, y con un pedido de mails las palabras débiles de otros temas ("hoy", "facu") no suman nada. Para medir con Groq de verdad (y el Gmail de mentira, sin tocar tu cuenta): `cargo test tokens_con_gmail -- --ignored --nocapture`.
- **Fondo y resumen:** cada 2 minutos con el panel abierto y cada 5 cerrado, la tarea de fondo trae los importantes sin leer de los últimos dos días (caché `google:gmail`, sin direcciones). El resumen del día suma "Tenés un mail importante sin leer, de Prof. Pérez." y los avisos (5.15) usan la misma lista.
- **Test con tu cuenta** (marcado `#[ignore]`, solo lee): `cargo test lee_mis_mails -- --ignored --nocapture`.
- **En el navegador:** `apiMemoria` trae un Gmail de prueba ("¿me llegó algo de la facu?", "¿qué mails importantes tengo?", "contestale al profe que…"); `?singmail` muestra el aviso de reconectar.

### 5.13 Decisiones de v0.8 (estado de la compu)
- **Qué hace:** "¿por qué está lenta la compu?" dice qué programas usan más procesador y memoria, el espacio en disco y la batería, en una o dos frases. "Cerrá Chrome" o "cerrá el que más consume" pide confirmación con botón.
- **`sysinfo` 0.40** solo con `system` y `disk` (sin red, placa de video, sensores ni usuarios). La batería, con `GetSystemPowerStatus` (`sysinfo` no la trae). Para que el uso del procesador salga bien en Windows hacen falta la lista de procesadores y tres lecturas (la primera de cada proceso no guarda la base): una medición tarda unos 0,7 s. El uso se pasa a porcentaje de toda la compu (no de un núcleo).
- **Lo puro** (`dominio/estado_compu.rs`, con tests): los procesos se juntan por programa (Chrome abre veinte), con nombres que se dicen ("Visual Studio Code"). **No se cierra nunca:** lo de Windows (una lista fija, `C:\Windows\`, los procesos 0 a 4) ni Nova: ella, sus hijos (Whisper, Piper, la ventana) y quienes la abrieron (en desarrollo, la terminal y `cargo`). Esos van al modelo marcados `no_se_cierra`. "El que más consume" es el de más procesador que se pueda cerrar o, si nadie usa casi nada, el de más memoria.
- **Cerrar es como tocar la X** (`compu/estado.rs`): se le manda `WM_CLOSE` a las ventanas visibles del programa, así pregunta si hay algo sin guardar. No se mata nada a la fuerza. Al confirmar se vuelve a medir (el número de proceso puede ser de otro). Si sigue abierto a los 4 segundos, Nova lo dice.
- **Va con el tema Compu** (tema Rendimiento en `seleccion.rs`: "lenta", "consume", "memoria", "disco", "batería", "cerrá"…) y respeta el interruptor. "Cerrá Chrome" no manda las de abrir.
- **Prueba local** (marcada `#[ignore]`, solo lee): `cargo test mide_esta_compu -- --ignored --nocapture`.

### 5.14 Decisiones de v0.8 (Spotify)
- **Qué hace:** "poné algo para estudiar" (busca y pone una playlist; "poné Song 2" pone el tema), "pasá de tema", "pausá" y "¿qué está sonando?". Manejar la reproducción pide Premium.
- **El permiso:** OAuth con PKCE y **sin secreto**, vuelta a `http://127.0.0.1:43821/callback` (Spotify no acepta "localhost" ni un puerto al azar: hay que registrar esa dirección exacta en el panel de desarrolladores). Permisos: `user-read-playback-state`, `user-modify-playback-state` y `user-read-currently-playing`. El ID del cliente y el permiso van al llavero (`spotify_cliente_id`, `spotify_permiso`); si Spotify manda un permiso nuevo al renovar, se guarda. La espera en el puerto local es la misma que la de Google (`google::oauth::VueltaLocal`). Desconectar borra el permiso (Spotify no tiene cómo revocarlo desde una app; se saca en spotify.com/account/apps).
- **La API** (`spotify/api.rs`) va detrás de `ApiSpotify`, con un Spotify de mentira en los tests. Lo puro en `dominio/musica.rs`: entre las playlists, primero las de Spotify; el dispositivo, el activo, si no una compu, si no cualquiera que se deje controlar.
- **Sin ningún Spotify abierto:** Nova lo dice y ofrece abrirlo (`AccionPendiente::AbrirSpotify`, "Sí, abrilo"). Con el sí abre `spotify:`, espera hasta 12 segundos a que aparezca y pone lo que había encontrado. Poner música no pide confirmación.
- **De respaldo:** pausar, seguir y pasar van por Spotify si está conectado y, si falla o no está, por las teclas de medios (v0.7.1). "¿Qué suena?" pregunta a Spotify y, si no, a los controles de medios de Windows (`compu/medios.rs`, la librería `windows` 0.61 con `Media_Control`, la misma versión que ya traía `tauri-winrt-notification`): sirve también para un video de YouTube en Chrome.
- **Tokens:** el tema Música suma `poner_musica` y `que_suena` a `controlar_musica` ("playlist", "sonando", "para estudiar"…). "Poné algo para estudiar" no manda las de abrir (salvo que diga video, YouTube o abrí). Van con el tema Compu y respetan su interruptor.
- **Tests con tu cuenta o tu compu** (`#[ignore]`, solo leen): `lee_mi_spotify` y `lee_que_suena_en_windows`.
- **En el navegador:** `?spotify` arranca conectado y `?sinspotify` sin ningún Spotify abierto.

### 5.15 Decisiones de v0.8 (Nova habla sola)
- **Qué dice:** además de la notificación, en voz alta lo que importa: un mail importante nuevo ("Te llegó un mail de Prof. Pérez: Cambio de fecha del parcial"), un evento que está por empezar, la hora de salir, el gol de Boca y los temporizadores. Los vencimientos y el arranque del partido quedan solo en la notificación.
- **Cuándo** (`dominio/hablar.rs`, puro con tests): con "Que Nova hable sola" prendido (Ajustes > Avisos; reemplaza a "decirlo en voz alta" de v0.6, que decía todo), la sesión sin bloquear (estás en la compu), fuera de "no molestar" y con el panel cerrado (con el panel abierto estás hablando con Nova). Como mucho un aviso hablado cada 15 minutos (en memoria); el gol y los temporizadores no esperan, y el gol se dice aunque el panel esté abierto. Junta como mucho dos y del resto dice cuántos quedan. Si no corresponde, queda la notificación.
- **No repite:** cada aviso tiene su clave en `avisos_enviados`: `mail:<id>` (solo los que llegaron hace menos de 2 horas, así al conectar Gmail no salen todos los viejos) y `gol:<partido>:<marcador>` (cada gol una vez).
- **Dónde:** `fondo.rs` (`hablar_si_corresponde`), con los avisos de v0.6, los temporizadores y la detección de goles. Ajustes > Avisos suma "Los mails importantes nuevos".
- **En el navegador:** `?hablasola` simula el aviso hablado de un mail a los 3 segundos.

## 6. Modelo de datos (SQLite)

```
materias(id, nombre, color, creado_en)

eventos(id, titulo, tipo, inicio, fin, todo_el_dia, materia_id?, persona?, notas,
        recurrencia['ninguna'|'semanal'|'anual'], repetir_hasta?,
        origen['local'|'google'], id_externo?, creado_en, actualizado_en,
        etag_google?, actualizado_google?, cambiado_local, solo_lectura,   -- v0.7.2
        serie_externa?, serie_id?, serie_fecha?)

eventos_excepciones(evento_id, fecha)   -- fechas salteadas de una serie (feriados)

responsabilidades(id, titulo, descripcion?, fecha_limite?, prioridad['baja'|'media'|'alta'],
                  estado['pendiente'|'hecha'], hecha_en?, evento_id?, materia_id?,
                  origen['manual'|'auto'|'asistente'],
                  regla?, evento_fecha?, editada_a_mano, descartada,  -- solo automáticas
                  creado_en, actualizado_en)

mensajes(id, rol['usuario'|'asistente'|'herramienta'], contenido, creado_en)

avisos_enviados(clave, enviado_en)      -- v0.6: avisos del sistema ya mandados

cambios_archivos(id, ruta, accion['cambiar'|'crear'|'borrar'|'deshacer'], copia?,
                 huella_despues?, hecho_en, deshecho)   -- v0.7.1: para deshacer

temporizadores(id, texto, vence_en, creado_en)          -- v0.7.1: se borran al avisar

google_borrados(id_externo, borrado_en)  -- v0.7.2: borrados en Nova que falta avisar a Google

preferencias(clave, valor_json)
  -- atajo, proveedor_ia, modelo, equipos (Boca, Selección), jugadores_seguidos,
  -- intereses_noticias, feeds_rss,
  -- reglas_auto_responsabilidades, leer_resumen_al_abrir, ciudad_clima, tema,
  -- voz (incluye palabra_clave), avisos, perfil,
  -- compu (interruptor, carpetas permitidas, páginas guardadas),
  -- disposicion_widgets (dónde quedó cada widget),
  -- gmail (remitentes de la facu e importantes), google_alcances (v0.8),
  -- arranque_decidido (v0.9: el arranque con Windows ya se prendió una vez)
```
- Fechas en ISO 8601 con zona horaria. Los eventos de todo el día y las fechas límite se guardan como fecha sola (`2026-11-20`); el `fin` de un evento de todo el día es el último día incluido.
- Los eventos recurrentes se guardan como serie y las repeticiones se calculan al pedir un rango. Editar una repetición cambia toda la serie; para una fecha suelta existe "saltear".
- Los colores de las materias son nombres de una paleta de tokens (`celeste`, `coral`, `menta`, `lavanda`, `ambar`, `rosa`), no hex.
- Migraciones versionadas desde el primer día (`PRAGMA user_version`, archivos en `src-tauri/migraciones/`).

## 7. Configuración
Pantalla de ajustes (dentro del panel) para: atajo, proveedor y modelo de IA y su respaldo, API keys (guardadas en el llavero), equipos, intereses y feeds de noticias, reglas de responsabilidades automáticas, voz (activar/desactivar, velocidad, "Oye Nova"), avisos y "no molestar", sobre vos, arranque con el sistema, clima on/off, Google Calendar y Gmail (ID y secreto del cliente, conectar y desconectar), Spotify (ID del cliente, conectar y desconectar). Desde v0.8, por pestañas (ver 3.4).

## 8. Requisitos no funcionales
- **Rápido:** el panel tiene que abrirse en menos de 300 ms desde el atajo. Animaciones a 60 fps.
- **Liviano en reposo:** poco CPU cuando el panel está cerrado.
- **Privado:** datos personales y audio se quedan en la máquina. Solo salen las consultas a la IA (si se usa una API) y a las APIs de datos.
- **Resiliente:** si una API falla o no hay internet, el widget muestra su último dato cacheado y un aviso, sin romper el panel.
- **Seguro:** ninguna clave en el código ni en el repo. `.env` y similares en `.gitignore`.

## 9. Fuera del alcance (por ahora)
- Multiusuario o cuentas.
- Una app nativa para el celular (v0.9.2 es una página web que sirve Nova misma).
- Hardware externo.
- Widgets redimensionables (mejora futura).

## 10. Instalación y uso diario (v0.9)

### 10.1 El instalador
- **NSIS de Tauri** (un solo `.exe`), no MSI: MSI con WiX instala para toda la compu y pide administrador. `installMode: currentUser` instala en `%LOCALAPPDATA%\Nova`, sin permisos de administrador. En español y solo NSIS (`bundle.targets: ["nsis"]`).
- **Se arma con `npm.cmd run instalador`** (`scripts/instalador.mjs`): copia el modelo de "Oye Nova" a `src-tauri/recursos-locales/` (ignorada por git), corre `tauri build` con `tauri.instalador.conf.json` (que suma ese recurso; así `tauri dev` no lo necesita) y dice dónde quedó el `.exe` (`src-tauri\target\release\bundle\nsis\`).
- **Actualizar es instalar encima.** Los datos no están en la carpeta del programa: la base en `%APPDATA%\com.augustraver.nova`, la voz, las copias para deshacer y el registro en `%LOCALAPPDATA%\com.augustraver.nova`, y las keys en el llavero (`<cuenta>.com.nova.app`). El instalador no toca nada de eso; si Nova está abierta, pide cerrarla.
- **Desinstalar** pregunta si borrar los datos (destildado por defecto). Si se tilda: las dos carpetas (lo hace la plantilla de Tauri) y las keys del llavero (`windows/hooks.nsh` corre `nova.exe --borrar-llavero` antes de borrar el programa). Al actualizar nunca se borra nada (`$UpdateMode`).
- **Versión 0.9.0** en `tauri.conf.json`, `Cargo.toml` y `package.json`. Ajustes > Datos muestra la versión, "Abrir la carpeta de datos" y "Ver el registro de errores".
- **SmartScreen:** el instalador armado en la misma compu no lleva la marca de "bajado de internet" y no aparece ningún aviso. Si se baja de GitHub, Windows dice "Windows protegió tu PC": "Más información" → "Ejecutar de todas formas". Un certificado propio (autofirmado) no lo evita; la única firma gratis es SignPath Foundation (pide que el proyecto sea open source y que lo aprueben).
- **Una base más nueva:** si la Nova instalada abre una base migrada por una Nova más nueva (la de `tauri dev`), no la toca: sigue con lo que conoce, lo anota en el registro y avisa "Tu base es de una Nova más nueva" (`db::mas_nueva`). Las migraciones tienen un test que arma bases de cada versión vieja, con datos, y las pone al día.
- **Una sola Nova** (`tauri-plugin-single-instance`): si se abre otra vez (o se arranca `tauri dev` con la instalada abierta), se muestra el panel de la que ya corre y la nueva se cierra. Para desarrollar, primero "Salir" desde la bandeja.

### 10.2 Arranque con Windows
- **Sin librería:** un valor "Nova" en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con `"…\nova.exe" --inicio`, escrito con `windows-sys` (`arranque.rs`). Se descartó `tauri-plugin-autostart`: suma `auto-launch` y permisos en el webview para algo de 40 líneas.
- **El registro es la verdad:** Ajustes > General ("Abrir Nova al iniciar Windows") lee y escribe ahí y se guarda en el momento. Si se deshabilita desde el Administrador de tareas (pestaña Inicio), Windows lo marca en `…\Explorer\StartupApproved\Run` con un primer byte impar: cuenta como apagado, y prenderlo desde Ajustes borra la marca.
- **Por defecto prendido** en la versión instalada: la primera vez que corre se anota (preferencia `arranque_decidido`, así si lo apagás no vuelve solo). Si se reinstaló en otra carpeta, corrige la ruta. **En `tauri dev` no se toca nada** y Ajustes lo dice.
- **Arranca oculta:** la ventana del panel nace invisible; queda en la bandeja con "Oye Nova" escuchando si está activado. `--inicio` solo se anota en el registro.
- Desinstalar borra el valor y la marca (al actualizar quedan).

### 10.3 "Oye Nova" en una instalación nueva
- El modelo (`oye_nova.onnx`, ~7 MB, entrenado para Nova) va **como recurso del instalador** (`recursos/oye_nova.onnx`), copiado al armarlo desde tu carpeta de modelos. Nunca en el repo ni en un release público, y anda sin internet.
- Al arrancar, si en `voz\modelos\` no hay uno, se copia el del instalador (a un temporal y después se renombra). Si ya hay uno no se pisa: puede ser uno reentrenado.
- Whisper y Piper se siguen bajando desde Ajustes (no van en el instalador).

### 10.4 Notificaciones con el nombre "Nova"
- La plantilla NSIS de Tauri le pone al acceso directo del menú Inicio el AppUserModelID `com.augustraver.nova`, el mismo que usa `notificaciones.rs`: los avisos dicen "Nova" con su ícono y tocarlos abre el panel.
- Sin instalar (`tauri dev` o el `.exe` de release corrido a mano) no hay acceso directo y el aviso saldría mudo: ahí se usa el de PowerShell, como antes.

### 10.5 Errores sin consola
- La versión instalada no tiene consola (`windows_subsystem = "windows"`). Todo lo que antes era `eprintln!` ahora es `registro!` (`registro.rs`): va a la consola si la hay y a `%LOCALAPPDATA%\com.augustraver.nova\registro\nova.log`, que rota al pasar 1 MB (queda `nova.anterior.log`).
- **`panic = "unwind"`** en release (era `"abort"`): un pánico en un hilo ya no cierra toda Nova. Queda anotado con el hilo y el lugar; el motor de voz se vuelve a armar con la próxima orden y la tarea de fondo corre vigilada (`tokio::spawn`): si se rompe, se relanza al minuto.

### 10.6 Rendimiento
- **Cómo se mide** (solo con `NOVA_MEDIR=1`, todo al registro con "Medición:"): la apertura, desde que Rust muestra el panel hasta el primer cuadro pintado (`medicion.rs` y `app/medicion.ts`); los cuadros por segundo de la animación de entrada (1,2 s) y de la esfera en reposo (3 s), con el cuadro más largo (`lib/cuadros.ts`, con tests); y cuánto tarda cada vuelta de la tarea de fondo. El consumo en reposo, con `scripts/medir-reposo.ps1` (procesador y memoria de `nova.exe`, sus procesos de WebView2, Whisper y Piper).
- **Medido en la versión instalada** (2 de diciembre de 2026, Windows 10, 12 núcleos, placa NVIDIA):
  - **Apertura con el atajo:** 31 a 77 ms hasta el primer cuadro (objetivo: menos de 300).
  - **Cuadros por segundo:** 60 en la animación de entrada y con la esfera en reposo (cuadro más largo 16,8 ms, ninguno lento). En una tanda posterior hubo 2 cuadros de 50 ms en la entrada (57 fps), sin que se notara.
  - **Tarea de fondo:** 1 a 3 ms por vuelta (una por minuto con el panel cerrado); las que van a internet (Gmail, Calendar, noticias) tardan hasta ~0,7 s, casi todo esperando la red. `sysinfo` no corre en reposo: solo cuando le preguntás por la compu.
  - **Reposo con "Oye Nova" (5 minutos, panel cerrado):** 0,27 % del procesador de toda la compu. Memoria privada: `nova.exe` 39 MB, WebView2 397 MB (6 procesos), Whisper 1.778 MB (462 MB en RAM; el resto es lo reservado para la placa) y Piper 144 MB. Lo grande es Whisper, abierto a propósito para confirmar los "Oye Nova" dudosos (5.7).
  - **Reposo sin "Oye Nova":** sin medir todavía (`scripts/medir-reposo.ps1` con la palabra clave apagada desde la bandeja).
- **No se optimizó nada:** la apertura y los fps sobran y el procesador en reposo es casi cero. Si la memoria molesta, las opciones son cerrar Piper con el panel cerrado (144 MB; tarda un poco más la primera frase) o no tener Whisper abierto esperando "Oye Nova" (1,8 GB; los "Oye Nova" dudosos tardarían ~1 s más en confirmarse o se perderían). Queda a decidir.

### 10.7 Llevar Nova a otra compu (respaldo)
- **Qué hace:** Ajustes > Datos > "Llevar Nova a otra compu". "Exportar mis datos" guarda un archivo `.nova` con todo lo tuyo: la base entera (agenda, responsabilidades, materias, ajustes, perfil, widgets, historial), las keys del llavero y los permisos de Google y Spotify (así no hay que reconectar). "Cargar datos" lo pone en otra Nova (o en la misma) y la reinicia. Es una **copia**, no una base compartida: después cada compu sigue por su lado (salvo los eventos, que van y vienen por Google Calendar).
- **Cifrado con tu contraseña** (pedido del dueño; las keys no pueden ir a un archivo en texto plano): `dominio/respaldo.rs`, puro y con tests. Argon2id convierte la contraseña (al menos 8 letras) en una clave, con una sal al azar; ChaCha20-Poly1305 cifra y detecta cualquier cambio (un byte tocado o una contraseña mala no abren nada). Las librerías `argon2` y `chacha20poly1305` son Rust puro, de RustCrypto. Sin la contraseña no se recupera.
- **El archivo:** `NOVARESP`, el formato (1), la sal, el nonce y lo cifrado. Adentro: una cabecera en JSON (fecha, versión de Nova, versión de la base, las keys) y la base SQLite tal cual.
- **Exportar** (`respaldo.rs`): `VACUUM INTO` arma una copia coherente de la base aunque Nova esté escribiendo; se guarda a un temporal y se renombra. El diálogo "Guardar como" pide el permiso `dialog:allow-save`.
- **Cargar:** descifra, revisa la base (`quick_check`, que no sea de una Nova más nueva) y recién ahí la copia encima de la que está en uso con la API de copia de SQLite (con el candado tomado), la pone al día con las migraciones, borra las keys de esta Nova y guarda las del respaldo. Pide confirmación ("Reemplaza todo lo de esta Nova") y después Nova se reinicia (`reiniciar_nova`), así nada queda en memoria con lo de antes.
- **Las keys en el llavero:** Windows guarda cada una como `<cuenta>.com.nova.app` y la búsqueda de `windows-native-keyring-store` parte ese nombre en el último punto (servicio `app`, usuario `<cuenta>.com.nova`). `llavero::cuenta_de_nova` vuelve a armar el nombre entero y le saca `.com.nova.app`. (El primer instalador de 0.9.0 comparaba el servicio y exportaba 0 keys; el registro dice cuántas exportó.)
- Los modelos de voz no van en el archivo (1,4 GB): en la otra compu se bajan desde Ajustes > Voz.
- **En el navegador:** `apiMemoria` hace como que exporta y carga; la contraseña `mala1234` hace de equivocada.

### 10.8 Instalar en otra compu
- **Lo simple:** el `.exe` del instalador y el archivo `.nova`. Se instala, se cargan los datos y se baja la voz desde Ajustes.
- **El paquete (opcional):** `npm.cmd run paquete` arma `Descargas\Nova-<versión>.zip` (~2 GB) con el instalador, la voz entera (Whisper con y sin placa, Piper, la voz y "Oye Nova"), `Instalar.cmd` (instala sin preguntas, copia la voz sin pisar lo que haya y abre Nova) y `LEAME.txt`. Sin datos ni keys. Sirve solo para no bajar la voz.
- **Dónde se instala:** por defecto `%LOCALAPPDATA%\Nova`; el instalador deja elegir otra carpeta. La del dueño está en `Documentos\Nova` (sin preguntas: `Nova_0.9.0_x64-setup.exe /S /D=C:\…\Documents\Nova`). Ojo: si se instala con Nova abierta, el programa no se reemplaza; cerrarla antes desde la bandeja.
- **Cuál está corriendo:** la de `tauri dev` dice "Nova (desarrollo)" en la bandeja y "· de desarrollo" en Ajustes > Datos, y sus avisos salen como PowerShell.
