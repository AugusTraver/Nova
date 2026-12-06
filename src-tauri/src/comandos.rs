//! Comandos que el frontend llama con `invoke` (ver src/lib/api.ts).
//!
//! Cada uno es una capa finita: toma la conexión, llama al repositorio y
//! devuelve el resultado. `State<'_, Db>` es la base que guardamos con
//! `app.manage(...)` al arrancar; Tauri se la pasa a cada comando.

use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::asistente::ciclo::{self, Asistente, Avisos, Progreso, Turno};
use crate::asistente::herramientas::Fuente;
use crate::asistente::mensajes::{Mensaje, RespuestaModelo};
use crate::asistente::cadena::CadenaIa;
use crate::asistente::proveedor::{AjustesIa, ProveedorIa, TipoProveedor};
use crate::busqueda::tavily;
use crate::compu::{self, AjustesCompu};
use crate::clima::{AjustesClima, CiudadEncontrada, ClienteClima, VistaClima};
use crate::db::Db;
use crate::noticias::{self, AjustesNoticias, Noticia};
use crate::voz::motor::Orden;
use crate::voz::nube::{Proveedor, VozNube};
use crate::voz::{AjustesVoz, Voz, elevenlabs, modelos as modelos_voz};
use crate::fondo::Fondo;
use crate::futbol::{self, JugadorEncontrado, JugadorSeguido};
use crate::futbol::espn::ClienteEspn;
use crate::futbol::proveedor::ProveedorFutbol;
use crate::futbol::vista::VistaFutbol;
use crate::google::{self, Google, oauth, sincronizar as sincro_google};
use crate::repos::cache::Cacheado;
use crate::repos::mensajes;
use crate::{atajos, llavero};
use crate::dominio::avisos::AjustesAvisos;
use crate::dominio::disposicion::{self, Disposicion};
use crate::dominio::perfil::Perfil;
use crate::dominio::reglas::Reglas;
use crate::dominio::texto::OrigenResponsabilidad;
use crate::error::{Error, Resultado, invalido};
use crate::repos::eventos::{self, DatosEvento, Evento, Ocurrencia};
use crate::repos::materias::{self, DatosMateria, Materia};
use crate::repos::responsabilidades::{self, DatosResponsabilidad, Responsabilidad};
use crate::repos::{Ahora, automaticas, fecha, preferencias};

// ---------- Materias ----------

#[tauri::command]
pub fn listar_materias(db: State<'_, Db>) -> Resultado<Vec<Materia>> {
    materias::listar(&db.conexion())
}

#[tauri::command]
pub fn crear_materia(db: State<'_, Db>, datos: DatosMateria) -> Resultado<Materia> {
    materias::crear(&db.conexion(), datos, &Ahora::del_sistema())
}

#[tauri::command]
pub fn editar_materia(db: State<'_, Db>, id: i64, datos: DatosMateria) -> Resultado<Materia> {
    let mut conexion = db.conexion();
    let materia = materias::editar(&conexion, id, datos)?;
    // El nombre de la materia aparece en "Estudiar para {materia}".
    automaticas::sincronizar_todo(&mut conexion, &Ahora::del_sistema())?;
    Ok(materia)
}

#[tauri::command]
pub fn borrar_materia(db: State<'_, Db>, id: i64) -> Resultado<()> {
    let mut conexion = db.conexion();
    materias::borrar(&conexion, id)?;
    automaticas::sincronizar_todo(&mut conexion, &Ahora::del_sistema())
}

// ---------- Eventos ----------

/// Repeticiones entre dos fechas ("2026-11-17"), ambas incluidas.
#[tauri::command]
pub fn listar_ocurrencias(db: State<'_, Db>, desde: String, hasta: String) -> Resultado<Vec<Ocurrencia>> {
    let (Some(desde), Some(hasta)) = (fecha(&desde), fecha(&hasta)) else {
        return invalido("Rango de fechas inválido.");
    };
    if hasta < desde || (hasta - desde).num_days() > 400 {
        return invalido("El rango tiene que ir hacia adelante y durar como mucho 400 días.");
    }
    eventos::ocurrencias(&db.conexion(), desde, hasta)
}

// Cada cambio en la agenda despierta la tarea de fondo: si Google Calendar
// está conectado, se sube enseguida (v0.7.2).

#[tauri::command]
pub fn crear_evento(db: State<'_, Db>, fondo: State<'_, Fondo>, datos: DatosEvento) -> Resultado<Evento> {
    let evento = eventos::crear(&mut db.conexion(), datos, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(evento)
}

#[tauri::command]
pub fn editar_evento(db: State<'_, Db>, fondo: State<'_, Fondo>, id: i64, datos: DatosEvento) -> Resultado<Evento> {
    let evento = eventos::editar(&mut db.conexion(), id, datos, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(evento)
}

#[tauri::command]
pub fn borrar_evento(db: State<'_, Db>, fondo: State<'_, Fondo>, id: i64) -> Resultado<()> {
    eventos::borrar(&mut db.conexion(), id, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(())
}

/// Saltea una fecha de una serie (`saltear: true`) o la vuelve a poner.
#[tauri::command]
pub fn saltear_fecha(db: State<'_, Db>, fondo: State<'_, Fondo>, id: i64, fecha: String, saltear: bool) -> Resultado<Evento> {
    let evento = eventos::cambiar_excepcion(&mut db.conexion(), id, &fecha, saltear, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(evento)
}

// ---------- Responsabilidades ----------

#[tauri::command]
pub fn listar_responsabilidades(db: State<'_, Db>) -> Resultado<Vec<Responsabilidad>> {
    responsabilidades::listar(&db.conexion())
}

#[tauri::command]
pub fn crear_responsabilidad(db: State<'_, Db>, datos: DatosResponsabilidad) -> Resultado<Responsabilidad> {
    responsabilidades::crear(&db.conexion(), datos, OrigenResponsabilidad::Manual, &Ahora::del_sistema())
}

#[tauri::command]
pub fn editar_responsabilidad(db: State<'_, Db>, id: i64, datos: DatosResponsabilidad) -> Resultado<Responsabilidad> {
    responsabilidades::editar(&db.conexion(), id, datos, &Ahora::del_sistema())
}

#[tauri::command]
pub fn marcar_responsabilidad(db: State<'_, Db>, id: i64, hecha: bool) -> Resultado<Responsabilidad> {
    responsabilidades::marcar(&db.conexion(), id, hecha, &Ahora::del_sistema())
}

#[tauri::command]
pub fn borrar_responsabilidad(db: State<'_, Db>, id: i64) -> Resultado<()> {
    responsabilidades::borrar(&db.conexion(), id)
}

/// Pone al día las automáticas. El panel lo llama cada vez que se abre.
#[tauri::command]
pub fn sincronizar_automaticas(db: State<'_, Db>) -> Resultado<()> {
    automaticas::sincronizar_todo(&mut db.conexion(), &Ahora::del_sistema())
}

// ---------- Ajustes ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ajustes {
    /// Ej. "Ctrl+Shift+Space" (modificadores + código de tecla del navegador).
    pub atajo: String,
    pub reglas: Reglas,
}

#[tauri::command]
pub fn obtener_ajustes(db: State<'_, Db>) -> Resultado<Ajustes> {
    let conexion = db.conexion();
    Ok(Ajustes { atajo: preferencias::atajo(&conexion)?, reglas: preferencias::reglas(&conexion)? })
}

/// Guarda los ajustes. El atajo se registra primero: si otra app lo tiene
/// tomado, no se guarda nada y se avisa.
#[tauri::command]
pub fn guardar_ajustes(app: AppHandle, db: State<'_, Db>, ajustes: Ajustes) -> Resultado<Ajustes> {
    ajustes.reglas.validar().map_err(Error::Validacion)?;
    let mut conexion = db.conexion();

    let actual = preferencias::atajo(&conexion)?;
    let atajo = atajos::cambiar(&app, &actual, &ajustes.atajo).map_err(Error::Validacion)?;

    preferencias::guardar(&conexion, preferencias::ATAJO, &atajo)?;
    preferencias::guardar(&conexion, preferencias::REGLAS, &ajustes.reglas)?;
    automaticas::sincronizar_todo(&mut conexion, &Ahora::del_sistema())?;
    Ok(Ajustes { atajo, reglas: ajustes.reglas })
}

// ---------- Asistente ----------

/// Avisos del turno hacia la interfaz. El progreso va por un `Channel` (un
/// caño directo al `invoke` que lo pidió); los cambios de datos van como
/// evento global `datos-cambiados`, así los escucha cualquier ventana, aunque
/// el cambio no venga de la barra de texto.
struct AvisosTauri {
    app: AppHandle,
    canal: Channel<Progreso>,
}

pub const EVENTO_DATOS_CAMBIADOS: &str = "datos-cambiados";

impl Avisos for AvisosTauri {
    fn progreso(&self, progreso: Progreso) {
        // Si la ventana ya no escucha, no pasa nada.
        let _ = self.canal.send(progreso);
    }

    fn cambios(&self, fuentes: &[Fuente]) {
        let _ = self.app.emit(EVENTO_DATOS_CAMBIADOS, fuentes);
        // Lo que el asistente cambió en la agenda se sube ya a Google.
        if fuentes.contains(&Fuente::Agenda) {
            self.app.state::<Fondo>().despertar();
        }
    }
}

/// El proveedor elegido y su respaldo (v0.7.3), con las keys del llavero.
fn cliente_ia(db: &Db) -> Resultado<CadenaIa> {
    let ajustes = preferencias::ajustes_ia(&db.conexion())?;
    ajustes.cadena(llavero::leer)
}

/// Un turno con el asistente. Es `async`: mientras se espera al modelo, el
/// resto de los comandos (los widgets) siguen andando.
#[tauri::command]
pub async fn enviar_mensaje(
    app: AppHandle,
    db: State<'_, Db>,
    asistente: State<'_, Asistente>,
    texto: String,
    por_voz: Option<bool>,
    progreso: Channel<Progreso>,
) -> Resultado<Turno> {
    let avisos = AvisosTauri { app, canal: progreso };
    let ahora = Ahora::del_sistema();
    let por_voz = por_voz.unwrap_or(false);
    // Un "sí" a un borrado pendiente no necesita al modelo (ni la key).
    if asistente.responde_al_pendiente(&texto) {
        return ciclo::responder_con(&SinModelo, &db, &asistente, &texto, por_voz, &avisos, &ahora).await;
    }
    let cliente = cliente_ia(&db)?;
    let turno = ciclo::responder_con(&cliente, &db, &asistente, &texto, por_voz, &avisos, &ahora).await;
    // Si el turno puso un temporizador, la tarea de fondo tiene que
    // recalcular cuánto dormir (si no, podría avisar hasta un minuto tarde).
    avisos.app.state::<Fondo>().despertar();
    turno
}

/// Los botones "Sí, borralo" / "No" debajo de la esfera.
/// Es `async` desde v0.8: dejar un borrador espera a Gmail.
#[tauri::command]
pub async fn confirmar_accion(
    app: AppHandle,
    db: State<'_, Db>,
    asistente: State<'_, Asistente>,
    aceptar: bool,
    progreso: Channel<Progreso>,
) -> Resultado<Turno> {
    let avisos = AvisosTauri { app, canal: progreso };
    ciclo::resolver_pendiente(&db, &asistente, aceptar, &avisos, &Ahora::del_sistema()).await
}

#[tauri::command]
pub fn borrar_historial(db: State<'_, Db>) -> Resultado<()> {
    mensajes::borrar_todo(&db.conexion())
}

/// Lo que ve Ajustes: los ajustes y qué proveedores tienen key guardada
/// (nunca las keys).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaAjustesIa {
    pub ajustes: AjustesIa,
    pub con_key: Vec<TipoProveedor>,
}

fn vista_ia(ajustes: AjustesIa) -> Resultado<VistaAjustesIa> {
    let mut con_key = Vec::new();
    for tipo in [TipoProveedor::Groq, TipoProveedor::Gemini] {
        if let Some(cuenta) = tipo.cuenta_llavero()
            && llavero::leer(cuenta)?.is_some()
        {
            con_key.push(tipo);
        }
    }
    Ok(VistaAjustesIa { ajustes, con_key })
}

#[tauri::command]
pub fn obtener_ajustes_ia(db: State<'_, Db>) -> Resultado<VistaAjustesIa> {
    vista_ia(preferencias::ajustes_ia(&db.conexion())?)
}

#[tauri::command]
pub fn guardar_ajustes_ia(db: State<'_, Db>, ajustes: AjustesIa) -> Resultado<VistaAjustesIa> {
    let ajustes = ajustes.validar().map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::IA, &ajustes)?;
    vista_ia(ajustes)
}

/// Guarda la API key de un proveedor de IA en el llavero (Groq si no se
/// dice). Vacía = borrarla.
#[tauri::command]
pub fn guardar_api_key(key: String, proveedor: Option<TipoProveedor>) -> Resultado<bool> {
    let tipo = proveedor.unwrap_or(TipoProveedor::Groq);
    let Some(cuenta) = tipo.cuenta_llavero() else {
        return invalido(format!("{} no usa key.", tipo.nombre()));
    };
    let key = key.trim();
    if key.is_empty() {
        llavero::borrar(cuenta)?;
        return Ok(false);
    }
    if !tipo.key_valida(key) {
        return invalido(format!("Esa key no parece de {}: revisá que esté completa.", tipo.nombre()));
    }
    llavero::guardar(cuenta, key)?;
    Ok(true)
}

// ---------- Compu (v0.7.1) ----------

/// Lo que ve Ajustes: el interruptor, las carpetas, las páginas y si hay una
/// key de YouTube guardada (nunca la key).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaAjustesCompu {
    pub ajustes: AjustesCompu,
    pub tiene_key_youtube: bool,
    /// Para el botón "volver a las de siempre".
    pub carpetas_por_defecto: Vec<String>,
}

fn vista_compu(ajustes: AjustesCompu) -> Resultado<VistaAjustesCompu> {
    Ok(VistaAjustesCompu {
        ajustes,
        tiene_key_youtube: llavero::leer(compu::youtube::CUENTA_LLAVERO)?.is_some(),
        carpetas_por_defecto: AjustesCompu::por_defecto().carpetas,
    })
}

#[tauri::command]
pub fn obtener_ajustes_compu(db: State<'_, Db>) -> Resultado<VistaAjustesCompu> {
    vista_compu(preferencias::compu(&db.conexion())?)
}

/// Las carpetas se validan acá (no en la interfaz): tienen que existir y no
/// pueden ser del sistema.
#[tauri::command]
pub fn guardar_ajustes_compu(db: State<'_, Db>, ajustes: AjustesCompu) -> Resultado<VistaAjustesCompu> {
    let ajustes = ajustes.validar(&compu::sistema::carpetas_del_sistema()).map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::COMPU, &ajustes)?;
    vista_compu(ajustes)
}

/// La key de la API de YouTube, al llavero. Vacía = borrarla.
#[tauri::command]
pub fn guardar_key_youtube(key: String) -> Resultado<bool> {
    let key = key.trim();
    if key.is_empty() {
        llavero::borrar(compu::youtube::CUENTA_LLAVERO)?;
        return Ok(false);
    }
    if key.len() > 100 || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return invalido("Esa key no parece de Google.");
    }
    llavero::guardar(compu::youtube::CUENTA_LLAVERO, key)?;
    Ok(true)
}

// ---------- Google Calendar (v0.7.2) ----------

/// Lo que ven Ajustes y el widget del calendario. Nunca el ID, el secreto ni
/// el permiso: solo si están.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaGoogle {
    pub tiene_cliente: bool,
    pub conectado: bool,
    /// Esperando que aceptes en el navegador.
    pub conectando: bool,
    /// El último error (sin internet, permiso vencido…), si lo hubo.
    pub error: Option<String>,
    /// La última vez que sincronizó bien (ISO 8601).
    pub sincronizado_en: Option<String>,
    pub primera_vez: Option<sincro_google::Resumen>,
    /// Conectado con el permiso de Gmail (v0.8). Conectado sin esto = hay
    /// que reconectar una vez para sumar Gmail.
    pub gmail: bool,
}

fn vista_google(db: &Db, google: &Google) -> Resultado<VistaGoogle> {
    let conectado = google::conectado();
    let cache = crate::repos::cache::leer::<sincro_google::EstadoCalendar>(&db.conexion(), sincro_google::CLAVE)?;
    Ok(VistaGoogle {
        tiene_cliente: oauth::Cliente::del_llavero()?.is_some(),
        conectado,
        conectando: google.conectando(),
        error: if conectado { cache.error } else { None },
        sincronizado_en: if conectado { cache.obtenido_en } else { None },
        primera_vez: cache.datos.and_then(|d| d.primera_vez),
        gmail: crate::google::mails::conectado(&db.conexion()),
    })
}

// ---------- Spotify (v0.8) ----------

/// Lo que ve Ajustes de Spotify. El ID del cliente y el permiso nunca salen del llavero.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaSpotify {
    pub tiene_cliente: bool,
    pub conectado: bool,
    pub conectando: bool,
    /// La dirección que hay que registrar en el panel de desarrolladores.
    pub redireccion: String,
}

fn vista_spotify(asistente: &Asistente) -> Resultado<VistaSpotify> {
    Ok(VistaSpotify {
        tiene_cliente: llavero::leer(crate::spotify::oauth::CUENTA_CLIENTE_ID)?.is_some(),
        conectado: crate::spotify::conectado(),
        conectando: asistente.spotify.conectando(),
        redireccion: crate::spotify::oauth::REDIRECCION.into(),
    })
}

#[tauri::command]
pub fn obtener_spotify(asistente: State<'_, Asistente>) -> Resultado<VistaSpotify> {
    vista_spotify(&asistente)
}

/// El ID del cliente de la app de Spotify, al llavero. Vacío = borrarlo.
/// Cambiarlo borra el permiso viejo (era de otra app).
#[tauri::command]
pub fn guardar_cliente_spotify(asistente: State<'_, Asistente>, id: String) -> Resultado<VistaSpotify> {
    let id = id.trim();
    let anterior = llavero::leer(crate::spotify::oauth::CUENTA_CLIENTE_ID)?;
    if id.is_empty() {
        llavero::borrar(crate::spotify::oauth::CUENTA_CLIENTE_ID)?;
        llavero::borrar(crate::spotify::oauth::CUENTA_PERMISO)?;
    } else {
        crate::dominio::musica::validar_cliente_id(id).map_err(Error::Validacion)?;
        if anterior.as_deref().is_some_and(|a| a != id) {
            llavero::borrar(crate::spotify::oauth::CUENTA_PERMISO)?;
        }
        llavero::guardar(crate::spotify::oauth::CUENTA_CLIENTE_ID, id)?;
    }
    if let Some(c) = asistente.spotify.cliente() {
        c.olvidar_acceso();
    }
    vista_spotify(&asistente)
}

/// Las fotos del día de Boca (v0.9.1): las que pongas en la carpeta
/// `fotos-boca` de los datos de Nova (nunca en el repo). Si no existe, la crea
/// vacía. Devuelve las rutas completas, ordenadas; el panel las abre por el
/// protocolo `asset`, que solo deja leer esa carpeta (tauri.conf.json).
#[tauri::command]
pub fn fotos_boca(app: AppHandle) -> Resultado<Vec<String>> {
    let carpeta = app.path().app_data_dir().map_err(|e| Error::Sistema(e.to_string()))?.join("fotos-boca");
    std::fs::create_dir_all(&carpeta).map_err(|e| Error::Sistema(e.to_string()))?;
    let mut fotos: Vec<String> = std::fs::read_dir(&carpeta)
        .map_err(|e| Error::Sistema(e.to_string()))?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter(|e| crate::dominio::fotos::es_foto(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.path().to_str().map(String::from))
        .collect();
    fotos.sort();
    Ok(fotos)
}

/// Lo que muestra la isla de arriba del panel (v0.9.1). Cada parte puede faltar
/// sin romper la otra.
#[derive(Serialize)]
pub struct EstadoIsla {
    compu: Option<crate::dominio::estado_compu::ResumenCompu>,
    sonando: Option<crate::dominio::musica::Sonando>,
}

/// El panel lo pide cada pocos segundos mientras está abierto. Liviano: no
/// recorre los procesos. Corre aparte (`spawn_blocking`) porque preguntarle
/// a Windows qué suena espera una respuesta.
#[tauri::command]
pub async fn estado_isla() -> Resultado<EstadoIsla> {
    tauri::async_runtime::spawn_blocking(|| EstadoIsla {
        compu: compu::estado::resumen().map_err(|e| registro!("isla: {e}")).ok(),
        sonando: compu::medios::que_suena().map_err(|e| registro!("isla: {e}")).ok().flatten(),
    })
    .await
    .map_err(|e| Error::Sistema(e.to_string()))
}

/// Abre el navegador para que aceptes y espera la vuelta (hasta 5 minutos).
#[tauri::command]
pub async fn conectar_spotify(app: AppHandle) -> Resultado<VistaSpotify> {
    let cliente_id = llavero::leer(crate::spotify::oauth::CUENTA_CLIENTE_ID)?
        .ok_or_else(|| Error::Validacion("Primero cargá el ID del cliente de Spotify.".into()))?;
    if !app.state::<Asistente>().spotify.empezar_conexion() {
        return invalido("Ya hay una conexión en curso: terminala en el navegador.");
    }
    let resultado = conectar_con_spotify(&app, &cliente_id).await;
    let asistente = app.state::<Asistente>();
    asistente.spotify.terminar_conexion();
    resultado?;
    vista_spotify(&asistente)
}

async fn conectar_con_spotify(app: &AppHandle, cliente_id: &str) -> Resultado<()> {
    let intento = crate::spotify::oauth::Intento::nuevo(cliente_id)?;
    compu::sistema::abrir(std::ffi::OsStr::new(&intento.direccion), None).map_err(Error::Sistema)?;
    let app_hilo = app.clone();
    let (intento, codigo) = tauri::async_runtime::spawn_blocking(move || {
        let asistente = app_hilo.state::<Asistente>();
        let codigo = intento.esperar_codigo(&|| asistente.spotify.cancelado());
        (intento, codigo)
    })
    .await
    .map_err(|e| Error::Sistema(format!("Se cortó la espera de Spotify: {e}")))?;
    let codigo = codigo?;
    let asistente = app.state::<Asistente>();
    let cliente = asistente.spotify.cliente().ok_or_else(|| Error::Sistema("No hay cliente de Spotify.".into()))?;
    let tokens = crate::spotify::oauth::cambiar_codigo(cliente.http(), cliente_id, &codigo, &intento.verificador).await?;
    let permiso = tokens.refresh_token.ok_or_else(|| Error::Validacion("Spotify no mandó un permiso duradero. Probá de nuevo.".into()))?;
    llavero::guardar(crate::spotify::oauth::CUENTA_PERMISO, &permiso)?;
    cliente.recordar_acceso(tokens.access_token, tokens.expires_in);
    Ok(())
}

#[tauri::command]
pub fn cancelar_conexion_spotify(asistente: State<'_, Asistente>) {
    asistente.spotify.cancelar_conexion();
}

/// Borra el permiso del llavero. Spotify no tiene cómo revocarlo desde una
/// app: si querés, se saca en spotify.com/account/apps.
#[tauri::command]
pub fn desconectar_spotify(asistente: State<'_, Asistente>) -> Resultado<VistaSpotify> {
    llavero::borrar(crate::spotify::oauth::CUENTA_PERMISO)?;
    if let Some(c) = asistente.spotify.cliente() {
        c.olvidar_acceso();
    }
    vista_spotify(&asistente)
}

// ---------- Gmail (v0.8) ----------

#[tauri::command]
pub fn obtener_ajustes_gmail(db: State<'_, Db>) -> Resultado<crate::dominio::gmail::AjustesGmail> {
    preferencias::gmail(&db.conexion())
}

/// Los remitentes de la facu y los importantes. Devuelve lo guardado (limpio).
#[tauri::command]
pub fn guardar_ajustes_gmail(
    db: State<'_, Db>,
    fondo: State<'_, Fondo>,
    ajustes: crate::dominio::gmail::AjustesGmail,
) -> Resultado<crate::dominio::gmail::AjustesGmail> {
    let ajustes = ajustes.validar().map_err(Error::Validacion)?;
    let conexion = db.conexion();
    preferencias::guardar(&conexion, preferencias::GMAIL, &ajustes)?;
    // Lo importante puede haber cambiado: se revisa de nuevo.
    crate::repos::cache::vencer(&conexion, crate::google::mails::CLAVE, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(ajustes)
}

#[tauri::command]
pub fn obtener_google(db: State<'_, Db>, google: State<'_, Google>) -> Resultado<VistaGoogle> {
    vista_google(&db, &google)
}

/// El ID y el secreto del cliente de Google Cloud, al llavero. Los dos
/// vacíos = borrarlos. Si cambia el cliente, el permiso viejo ya no sirve.
#[tauri::command]
pub fn guardar_cliente_google(db: State<'_, Db>, google: State<'_, Google>, id: String, secreto: String) -> Resultado<VistaGoogle> {
    let (id, secreto) = (id.trim(), secreto.trim());
    if id.is_empty() && secreto.is_empty() {
        llavero::borrar(oauth::CUENTA_CLIENTE_ID)?;
        llavero::borrar(oauth::CUENTA_CLIENTE_SECRETO)?;
        return vista_google(&db, &google);
    }
    validar_cliente_google(id, secreto).map_err(Error::Validacion)?;
    let anterior = llavero::leer(oauth::CUENTA_CLIENTE_ID)?;
    if anterior.as_deref().is_some_and(|a| a != id) {
        llavero::borrar(oauth::CUENTA_PERMISO)?;
        google.api.olvidar_acceso();
    }
    llavero::guardar(oauth::CUENTA_CLIENTE_ID, id)?;
    llavero::guardar(oauth::CUENTA_CLIENTE_SECRETO, secreto)?;
    vista_google(&db, &google)
}

fn validar_cliente_google(id: &str, secreto: &str) -> Result<(), String> {
    if !id.ends_with(".apps.googleusercontent.com") || id.len() > 200 || id.chars().any(char::is_whitespace) {
        return Err("Ese ID no parece de Google: termina en «.apps.googleusercontent.com».".into());
    }
    if secreto.len() < 10 || secreto.len() > 200 || secreto.chars().any(char::is_whitespace) {
        return Err("Ese secreto no parece válido.".into());
    }
    Ok(())
}

/// Abre el navegador para que aceptes y espera la vuelta (hasta 5 minutos).
/// Es `async`: mientras espera, Nova sigue andando.
#[tauri::command]
pub async fn conectar_google(app: AppHandle) -> Resultado<VistaGoogle> {
    let cliente = oauth::Cliente::del_llavero()?
        .ok_or_else(|| Error::Validacion("Primero cargá el ID y el secreto del cliente.".into()))?;
    if !app.state::<Google>().empezar_conexion() {
        return invalido("Ya hay una conexión en curso: terminala en el navegador.");
    }
    let resultado = conectar(&app, &cliente).await;
    let google = app.state::<Google>();
    google.terminar_conexion();
    resultado?;
    app.state::<Fondo>().despertar();
    vista_google(&app.state::<Db>(), &google)
}

async fn conectar(app: &AppHandle, cliente: &oauth::Cliente) -> Resultado<()> {
    let intento = oauth::Intento::nuevo(&cliente.id)?;
    compu::sistema::abrir(std::ffi::OsStr::new(&intento.direccion), None).map_err(Error::Sistema)?;

    // Esperar la vuelta bloquea: va a un hilo aparte (`spawn_blocking`). El
    // `move` le pasa el intento a ese hilo y lo devuelve al terminar.
    let app_hilo = app.clone();
    let (intento, codigo) = tauri::async_runtime::spawn_blocking(move || {
        let google = app_hilo.state::<Google>();
        let codigo = intento.esperar_codigo(&|| google.cancelado());
        (intento, codigo)
    })
    .await
    .map_err(|e| Error::Sistema(format!("Se cortó la espera de Google: {e}")))?;
    let codigo = codigo?;

    let google = app.state::<Google>();
    let tokens = oauth::cambiar_codigo(google.api.http(), cliente, &codigo, &intento).await?;
    let permiso = tokens.refresh_token.ok_or_else(|| {
        Error::Validacion("Google no mandó un permiso duradero. Quitá Nova en myaccount.google.com/permissions y probá de nuevo.".into())
    })?;
    llavero::guardar(oauth::CUENTA_PERMISO, &permiso)?;
    // Qué permisos diste de verdad (Gmail se puede destildar al aceptar).
    preferencias::guardar(&app.state::<Db>().conexion(), preferencias::GOOGLE_ALCANCES, &tokens.scope.clone().unwrap_or_default())?;
    google.api.recordar_acceso(tokens.access_token, tokens.expires_in);
    // Se empieza de cero: la primera vuelta trae todo y junta por id, sin duplicar.
    sincro_google::olvidar(&app.state::<Db>().conexion())?;
    Ok(())
}

#[tauri::command]
pub fn cancelar_conexion_google(google: State<'_, Google>) {
    google.cancelar_conexion();
}

/// Le saca el permiso a Nova. No borra eventos de ningún lado.
#[tauri::command]
pub async fn desconectar_google(app: AppHandle) -> Resultado<VistaGoogle> {
    let google = app.state::<Google>();
    if let Some(permiso) = llavero::leer(oauth::CUENTA_PERMISO)? {
        // Si no hay internet, igual se borra del llavero.
        if let Err(e) = oauth::revocar(google.api.http(), &permiso).await {
            crate::registro!("Google Calendar: {e}");
        }
    }
    llavero::borrar(oauth::CUENTA_PERMISO)?;
    google.api.olvidar_acceso();
    let db = app.state::<Db>();
    sincro_google::olvidar(&db.conexion())?;
    preferencias::guardar(&db.conexion(), preferencias::GOOGLE_ALCANCES, &String::new())?;
    crate::repos::cache::borrar(&db.conexion(), crate::google::mails::CLAVE)?;
    let _ = app.emit(EVENTO_DATOS_CAMBIADOS, [Fuente::Agenda]);
    vista_google(&db, &google)
}

/// "Sincronizar ahora": vence la espera y despierta la tarea de fondo.
#[tauri::command]
pub fn sincronizar_google(db: State<'_, Db>, fondo: State<'_, Fondo>) -> Resultado<()> {
    crate::repos::cache::vencer(&db.conexion(), sincro_google::CLAVE, &Ahora::del_sistema())?;
    fondo.despertar();
    Ok(())
}

// ---------- Disposición de los widgets (v0.7.1) ----------

#[tauri::command]
pub fn obtener_disposicion(db: State<'_, Db>) -> Resultado<Disposicion> {
    preferencias::disposicion(&db.conexion())
}

/// Guarda dónde quedó cada widget. Devuelve lo guardado (ya validado).
#[tauri::command]
pub fn guardar_disposicion(db: State<'_, Db>, disposicion: Disposicion) -> Resultado<Disposicion> {
    let disposicion = disposicion::validar(disposicion).map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::DISPOSICION, &disposicion)?;
    Ok(disposicion)
}

// ---------- Interfaz (v0.9.1) ----------

/// `None` la primera vez (todavía no se eligió nada).
#[tauri::command]
pub fn obtener_interfaz(db: State<'_, Db>) -> Resultado<Option<crate::dominio::interfaz::Interfaz>> {
    preferencias::interfaz(&db.conexion())
}

/// Guarda cómo se ve el panel. Devuelve lo guardado.
#[tauri::command]
pub fn guardar_interfaz(
    db: State<'_, Db>,
    interfaz: crate::dominio::interfaz::Interfaz,
) -> Resultado<crate::dominio::interfaz::Interfaz> {
    let interfaz = crate::dominio::interfaz::validar(interfaz).map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::INTERFAZ, &interfaz)?;
    Ok(interfaz)
}

/// "Probar conexión" en Ajustes: un pedido mínimo al proveedor elegido.
#[tauri::command]
pub async fn probar_conexion(db: State<'_, Db>) -> Resultado<()> {
    let cliente = cliente_ia(&db)?;
    cliente.probar().await
}

// ---------- Buscar en internet (v0.7.4) ----------

/// Lo que ve Ajustes: si hay una key de Tavily guardada (nunca la key).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaBusqueda {
    pub tiene_key: bool,
}

#[tauri::command]
pub fn obtener_busqueda() -> Resultado<VistaBusqueda> {
    Ok(VistaBusqueda { tiene_key: llavero::leer(tavily::CUENTA_LLAVERO)?.is_some() })
}

/// La key de Tavily, al llavero. Vacía = borrarla. No se mira cómo empieza
/// (lo aprendido con Gemini en v0.7.3): solo que parezca una key.
#[tauri::command]
pub fn guardar_key_busqueda(key: String) -> Resultado<VistaBusqueda> {
    let key = key.trim();
    if key.is_empty() {
        llavero::borrar(tavily::CUENTA_LLAVERO)?;
    } else if key.len() > 120 || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return invalido("Esa key no parece de Tavily.");
    } else {
        llavero::guardar(tavily::CUENTA_LLAVERO, key)?;
    }
    obtener_busqueda()
}

/// "Probar conexión": pregunta cuánto se usó en el mes (no gasta búsquedas).
#[tauri::command]
pub async fn probar_busqueda() -> Resultado<String> {
    let key = llavero::leer(tavily::CUENTA_LLAVERO)?;
    match tavily::uso(key.as_deref()).await {
        Ok(uso) => Ok(tavily::texto_del_uso(&uso)),
        Err(motivo) => {
            if let tavily::SinBusqueda::SinInternet(detalle) = &motivo {
                crate::registro!("Búsqueda: {detalle}");
            }
            invalido(&tavily::con_mayuscula(motivo.explicacion()))
        }
    }
}

// ---------- Datos de internet ----------

/// Lo que muestra el widget de fútbol (siempre desde la caché).
#[tauri::command]
pub fn obtener_futbol(db: State<'_, Db>) -> Resultado<Cacheado<VistaFutbol>> {
    futbol::vista::vista(&db.conexion(), &Ahora::del_sistema())
}

/// El panel se abrió: que la tarea de fondo mire si algo venció.
#[tauri::command]
pub fn refrescar_externos(fondo: State<'_, Fondo>) {
    fondo.despertar();
}

/// El buscador de jugadores de Ajustes.
#[tauri::command]
pub async fn buscar_jugadores(texto: String) -> Resultado<Vec<JugadorEncontrado>> {
    let texto = texto.trim();
    if texto.chars().count() < 3 {
        return Ok(Vec::new());
    }
    ClienteEspn::nuevo()?.buscar_jugadores(texto).await
}

#[tauri::command]
pub fn obtener_jugadores(db: State<'_, Db>) -> Resultado<Vec<JugadorSeguido>> {
    preferencias::jugadores(&db.conexion())
}

#[tauri::command]
pub fn guardar_jugadores(
    app: AppHandle,
    db: State<'_, Db>,
    fondo: State<'_, Fondo>,
    jugadores: Vec<JugadorSeguido>,
) -> Resultado<Vec<JugadorSeguido>> {
    if jugadores.len() > 20 {
        return invalido("Seguí como mucho 20 jugadores.");
    }
    let mut limpios: Vec<JugadorSeguido> = Vec::new();
    for j in jugadores {
        let nombre = j.nombre.trim().to_string();
        let id = j.id.trim().to_string();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) || nombre.is_empty() {
            return invalido("Hay un jugador sin datos válidos.");
        }
        if !limpios.iter().any(|l| l.id == id) {
            limpios.push(JugadorSeguido { id, nombre });
        }
    }
    preferencias::guardar(&db.conexion(), preferencias::JUGADORES, &limpios)?;
    fondo.despertar(); // los nuevos se descargan ya
    let _ = app.emit(EVENTO_DATOS_CAMBIADOS, [Fuente::Futbol]);
    Ok(limpios)
}

// ---------- Noticias ----------

#[tauri::command]
pub fn obtener_noticias(db: State<'_, Db>) -> Resultado<Cacheado<Vec<Noticia>>> {
    noticias::vista(&db.conexion())
}

#[tauri::command]
pub fn obtener_ajustes_noticias(db: State<'_, Db>) -> Resultado<AjustesNoticias> {
    preferencias::noticias(&db.conexion())
}

/// Guarda intereses y feeds, y fuerza a elegir de nuevo (con lo nuevo).
#[tauri::command]
pub fn guardar_ajustes_noticias(
    app: AppHandle,
    db: State<'_, Db>,
    fondo: State<'_, Fondo>,
    ajustes: AjustesNoticias,
) -> Resultado<AjustesNoticias> {
    let ajustes = ajustes.validar().map_err(Error::Validacion)?;
    {
        let conexion = db.conexion();
        let ahora = Ahora::del_sistema();
        let anteriores = preferencias::noticias(&conexion)?;
        preferencias::guardar(&conexion, preferencias::NOTICIAS, &ajustes)?;
        // Feeds distintos: hay que bajarlos. Intereses distintos: alcanza con
        // volver a elegir entre lo que ya está.
        if anteriores.feeds != ajustes.feeds {
            crate::repos::cache::vencer(&conexion, noticias::CLAVE_TITULARES, &ahora)?;
        }
        crate::repos::cache::borrar(&conexion, noticias::CLAVE_ELEGIDAS)?;
    }
    fondo.despertar();
    let _ = app.emit(EVENTO_DATOS_CAMBIADOS, [Fuente::Noticias]);
    Ok(ajustes)
}

/// Abre una nota en el navegador. Solo direcciones web: un feed no puede
/// hacer que se abra un programa o un archivo.
#[tauri::command]
pub fn abrir_enlace(app: AppHandle, url: String) -> Resultado<()> {
    use tauri_plugin_opener::OpenerExt;
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return invalido("Esa dirección no se puede abrir.");
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| Error::Sistema(format!("No pude abrir el navegador: {e}")))
}

// ---------- Clima ----------

#[tauri::command]
pub fn obtener_clima(db: State<'_, Db>) -> Resultado<VistaClima> {
    let conexion = db.conexion();
    let ajustes = preferencias::clima(&conexion)?;
    Ok(VistaClima { mostrar: ajustes.mostrar, clima: crate::repos::cache::leer(&conexion, crate::clima::CLAVE)? })
}

#[tauri::command]
pub fn obtener_ajustes_clima(db: State<'_, Db>) -> Resultado<AjustesClima> {
    preferencias::clima(&db.conexion())
}

#[tauri::command]
pub fn guardar_ajustes_clima(
    app: AppHandle,
    db: State<'_, Db>,
    fondo: State<'_, Fondo>,
    ajustes: AjustesClima,
) -> Resultado<AjustesClima> {
    let ajustes = ajustes.validar().map_err(Error::Validacion)?;
    {
        let conexion = db.conexion();
        let anteriores = preferencias::clima(&conexion)?;
        preferencias::guardar(&conexion, preferencias::CLIMA, &ajustes)?;
        if anteriores.latitud != ajustes.latitud || anteriores.longitud != ajustes.longitud {
            // Otra ciudad: lo guardado ya no sirve.
            crate::repos::cache::borrar(&conexion, crate::clima::CLAVE)?;
        }
    }
    fondo.despertar();
    let _ = app.emit(EVENTO_DATOS_CAMBIADOS, [Fuente::Clima]);
    Ok(ajustes)
}

/// Los micrófonos conectados, para elegir en Ajustes.
#[tauri::command]
pub async fn listar_microfonos() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(crate::voz::dispositivos::microfonos).await.unwrap_or_default()
}

// ---------- Avisos ----------

#[tauri::command]
pub fn obtener_avisos(db: State<'_, Db>) -> Resultado<AjustesAvisos> {
    preferencias::avisos(&db.conexion())
}

#[tauri::command]
pub fn guardar_avisos(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, avisos: AjustesAvisos) -> Resultado<AjustesAvisos> {
    let avisos = avisos.validar().map_err(Error::Validacion)?;
    let ajustes_voz = {
        let conexion = db.conexion();
        preferencias::guardar(&conexion, preferencias::AVISOS, &avisos)?;
        preferencias::voz(&conexion)?
    };
    // "No molestar" puede pausar "Oye Nova".
    voz.mandar(&app, &ajustes_voz, Orden::ConfigurarAvisos(avisos.clone()));
    Ok(avisos)
}

/// Un aviso de muestra, para ver cómo se ve (botón en Ajustes).
#[tauri::command]
pub fn probar_aviso(app: AppHandle) {
    crate::notificaciones::mostrar(
        &app,
        &crate::dominio::avisos::Aviso {
            clave: "prueba".into(),
            titulo: "Así te aviso".into(),
            cuerpo: "Tocame y se abre el panel.".into(),
        },
    );
}

// ---------- Perfil ----------

#[tauri::command]
pub fn obtener_perfil(db: State<'_, Db>) -> Resultado<Perfil> {
    preferencias::perfil(&db.conexion())
}

#[tauri::command]
pub fn guardar_perfil(db: State<'_, Db>, perfil: Perfil) -> Resultado<Perfil> {
    let perfil = perfil.validar().map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::PERFIL, &perfil)?;
    Ok(perfil)
}

// ---------- Voz ----------

/// Lo que ve Ajustes de la voz.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaVoz {
    pub ajustes: AjustesVoz,
    pub modelos_listos: bool,
    /// Cuánto falta bajar (MB aproximados).
    pub megas_faltantes: u64,
    pub hay_gpu: bool,
    /// Los proveedores que tienen key en el llavero (las keys nunca viajan
    /// a la interfaz).
    pub con_key: Vec<Proveedor>,
}

fn proveedores_con_key() -> Resultado<Vec<Proveedor>> {
    let mut con_key = Vec::new();
    for p in Proveedor::CON_KEY {
        if let Some(cuenta) = p.cuenta_llavero()
            && llavero::leer(cuenta)?.is_some()
        {
            con_key.push(p);
        }
    }
    Ok(con_key)
}

#[tauri::command]
pub async fn estado_voz(db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<VistaVoz> {
    let ajustes = preferencias::voz(&db.conexion())?;
    // `nvidia-smi` tarda un poco: en un hilo aparte, sin trabar la interfaz.
    let hay_gpu = tauri::async_runtime::spawn_blocking(modelos_voz::hay_gpu_nvidia).await.unwrap_or(false);
    let faltan = modelos_voz::faltantes(&voz.rutas, hay_gpu && ajustes.usar_gpu);
    Ok(VistaVoz {
        modelos_listos: voz.modelos_listos(),
        megas_faltantes: faltan.iter().map(|d| d.megas).sum(),
        ajustes,
        hay_gpu,
        con_key: proveedores_con_key()?,
    })
}

/// Guarda la key de un proveedor de voz en el llavero (vacía = borrarla)
/// y el motor la empieza a usar. Devuelve si quedó una.
#[tauri::command]
pub fn guardar_key_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, proveedor: Proveedor, key: String) -> Resultado<bool> {
    let Some(cuenta) = proveedor.cuenta_llavero() else {
        return invalido("La voz local no usa key.");
    };
    let key = key.trim();
    let queda = if key.is_empty() {
        llavero::borrar(cuenta)?;
        false
    } else {
        if !proveedor.key_valida(key) {
            return invalido(format!("Esa key no parece de {}: revisá que esté completa.", proveedor.nombre()));
        }
        llavero::guardar(cuenta, key)?;
        true
    };
    let ajustes = preferencias::voz(&db.conexion())?;
    voz.mandar(&app, &ajustes, Orden::Configurar(ajustes.clone()));
    Ok(queda)
}

/// La frase del comparador: voseo, una hora y una pregunta, para escuchar
/// el acento y la entonación.
const FRASE_DE_PRUEBA: &str = "Hola, soy Nova. Mañana a las nueve tenés el parcial de Análisis. ¿Querés que te lo recuerde esta noche?";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PruebaVoz {
    /// Cuánto tardó en tener el audio (sin contar lo que dura la frase).
    pub milisegundos: u64,
}

/// El comparador de Ajustes: con lo guardado, sintetiza la frase de prueba
/// con `proveedor` y Nova la dice. Si falla, vuelve el porqué. No cambia
/// con qué voz habla Nova: para eso está "Usar esta".
#[tauri::command]
pub async fn probar_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, proveedor: Proveedor) -> Resultado<PruebaVoz> {
    let ajustes = preferencias::voz(&db.conexion())?;
    let (audio, tardo) = match VozNube::armar(proveedor, &ajustes)? {
        Some(cliente) => {
            let inicio = std::time::Instant::now();
            let audio = cliente.sintetizar(FRASE_DE_PRUEBA).await?;
            (audio, inicio.elapsed())
        }
        None => {
            // Piper tarda en cargar la voz la primera vez; eso no se cuenta.
            let rutas = voz.rutas.clone();
            let velocidad = ajustes.velocidad;
            tauri::async_runtime::spawn_blocking(move || -> Resultado<_> {
                let mut piper = crate::voz::piper::Piper::abrir(&rutas, velocidad)?;
                let inicio = std::time::Instant::now();
                let audio = piper.sintetizar(FRASE_DE_PRUEBA)?;
                Ok((audio, inicio.elapsed()))
            })
            .await
            .map_err(|e| Error::Sistema(e.to_string()))??
        }
    };
    voz.mandar(&app, &ajustes, Orden::Sonar(audio));
    Ok(PruebaVoz { milisegundos: tardo.as_millis() as u64 })
}

/// Las voces de la cuenta de ElevenLabs, para elegir en Ajustes.
#[tauri::command]
pub async fn voces_elevenlabs() -> Resultado<Vec<elevenlabs::VozDeCuenta>> {
    let Some(key) = llavero::leer(elevenlabs::CUENTA_LLAVERO)? else {
        return invalido("Falta la key de ElevenLabs.");
    };
    elevenlabs::ElevenLabs::voces(&key).await
}

#[tauri::command]
pub fn guardar_ajustes_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, ajustes: AjustesVoz) -> Resultado<AjustesVoz> {
    let ajustes = ajustes.validar().map_err(Error::Validacion)?;
    preferencias::guardar(&db.conexion(), preferencias::VOZ, &ajustes)?;
    crate::bandeja::marcar_tilde(&app, ajustes.activada && ajustes.palabra_clave);
    voz.mandar(&app, &ajustes, Orden::Configurar(ajustes.clone()));
    Ok(ajustes)
}

pub const EVENTO_DESCARGA_VOZ: &str = "voz:descarga";

/// Baja lo que falte (avisa el progreso con `voz:descarga`). Al terminar,
/// si el panel está abierto, empieza a escuchar.
#[tauri::command]
pub async fn bajar_modelos_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    let ajustes = preferencias::voz(&db.conexion())?;
    let gpu = ajustes.usar_gpu && tauri::async_runtime::spawn_blocking(modelos_voz::hay_gpu_nvidia).await.unwrap_or(false);
    let faltan = modelos_voz::faltantes(&voz.rutas, gpu);
    let total: u64 = faltan.iter().map(|d| d.megas).sum();
    // Sin límite de tiempo total (son cientos de MB), pero sí para conectar.
    let http = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .user_agent("Nova/0.5 (app de escritorio personal)")
        .build()
        .map_err(|e| Error::Sistema(e.to_string()))?;
    let mut antes: u64 = 0;
    for d in &faltan {
        let mut ultimo_aviso = 0u64;
        let resultado = modelos_voz::bajar(&http, d, |bytes| {
            let megas = antes + bytes / 1_048_576;
            if megas != ultimo_aviso {
                ultimo_aviso = megas;
                let _ = app.emit(
                    EVENTO_DESCARGA_VOZ,
                    modelos_voz::ProgresoDescarga {
                        nombre: d.nombre.into(),
                        megas_bajados: megas.min(total),
                        megas_totales: total,
                        terminado: false,
                        error: None,
                    },
                );
            }
        })
        .await;
        if let Err(e) = resultado {
            let _ = app.emit(
                EVENTO_DESCARGA_VOZ,
                modelos_voz::ProgresoDescarga {
                    nombre: d.nombre.into(),
                    megas_bajados: antes,
                    megas_totales: total,
                    terminado: true,
                    error: Some(e.to_string()),
                },
            );
            return Err(e);
        }
        antes += d.megas;
    }
    let _ = app.emit(
        EVENTO_DESCARGA_VOZ,
        modelos_voz::ProgresoDescarga { nombre: "Listo".into(), megas_bajados: total, megas_totales: total, terminado: true, error: None },
    );
    if crate::ventana::abierto(&app) {
        voz.mandar(&app, &ajustes, Orden::Activar);
    }
    Ok(())
}

/// Se abrió el panel: empieza a escuchar. Si es la primera vez en el día
/// (y está activado), lee el resumen del día y devuelve su texto.
#[tauri::command]
pub fn activar_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<Option<String>> {
    let ahora = Ahora::del_sistema();
    let (ajustes, resumen) = {
        let conexion = db.conexion();
        let ajustes = preferencias::voz(&conexion)?;
        let hoy = crate::repos::texto_fecha(ahora.hoy);
        let leido: Option<String> = preferencias::leer(&conexion, preferencias::RESUMEN_LEIDO)?;
        // Si lo abrió "Oye Nova", estás por pedir algo: el resumen queda para la próxima.
        let por_palabra = voz.tomar_despertado();
        let toca = ajustes.activada
            && ajustes.leer_resumen
            && !por_palabra
            && voz.modelos_listos()
            && leido.as_deref() != Some(hoy.as_str());
        let resumen = if toca {
            preferencias::guardar(&conexion, preferencias::RESUMEN_LEIDO, &hoy)?;
            crate::asistente::consultas::datos_resumen(&conexion, &ahora).ok().map(|d| crate::dominio::resumen::texto(&d))
        } else {
            None
        };
        (ajustes, resumen)
    };
    voz.mandar(&app, &ajustes, Orden::Activar);
    if let Some(texto) = &resumen {
        voz.mandar(&app, &ajustes, Orden::Hablar(texto.clone()));
    }
    Ok(resumen)
}

/// Manda una orden simple al motor (con los ajustes guardados).
fn orden_voz(app: &AppHandle, db: &Db, voz: &Voz, orden: Orden) -> Resultado<()> {
    let ajustes = preferencias::voz(&db.conexion())?;
    voz.mandar(app, &ajustes, orden);
    Ok(())
}

#[tauri::command]
pub fn desactivar_voz(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Desactivar)
}

/// Estás escribiendo: deja de escuchar.
#[tauri::command]
pub fn pausar_escucha(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Pausar)
}

#[tauri::command]
pub fn reanudar_escucha(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Reanudar)
}

/// Se abrió o cerró Ajustes (v0.8): abierto, no escucha ni espera "Oye Nova".
/// Al cerrarse el panel la pausa se levanta sola (`Orden::Desactivar`).
#[tauri::command]
pub fn pausa_por_ajustes(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, abierto: bool) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::PausaAjustes(abierto))
}

/// El asistente está pensando (pedido escrito): no escuchar mientras tanto.
#[tauri::command]
pub fn esperar_respuesta(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Esperar)
}

#[tauri::command]
pub fn hablar(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>, texto: String) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Hablar(texto))
}

#[tauri::command]
pub fn callar(app: AppHandle, db: State<'_, Db>, voz: State<'_, Voz>) -> Resultado<()> {
    orden_voz(&app, &db, &voz, Orden::Callar)
}

#[tauri::command]
pub async fn buscar_ciudades(texto: String) -> Resultado<Vec<CiudadEncontrada>> {
    if texto.trim().chars().count() < 2 {
        return Ok(Vec::new());
    }
    ClienteClima::nuevo()?.buscar(&texto).await
}

/// Para el "sí" a una confirmación: nunca llega a llamar al modelo.
struct SinModelo;

impl ProveedorIa for SinModelo {
    async fn completar(&self, _: &[Mensaje], _: &serde_json::Value) -> Resultado<RespuestaModelo> {
        Err(Error::Sistema("No hay modelo configurado.".into()))
    }
}

// ---------- La app (v0.9) ----------

/// Lo que muestra Ajustes de la app misma: la versión, si es la instalada y
/// si arranca con Windows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VistaApp {
    version: String,
    instalada: bool,
    arranque: bool,
}

#[tauri::command]
pub fn obtener_app(app: AppHandle) -> VistaApp {
    VistaApp {
        version: app.package_info().version.to_string(),
        instalada: crate::arranque::es_instalada(),
        arranque: crate::arranque::es_instalada() && crate::arranque::activo(),
    }
}

/// Prende o apaga el arranque con Windows (se guarda en el momento, como
/// Calendar). Devuelve cómo quedó.
#[tauri::command]
pub fn guardar_arranque(db: State<'_, Db>, activo: bool) -> Resultado<bool> {
    crate::arranque::cambiar(&db.conexion(), activo).map_err(Error::Sistema)?;
    Ok(crate::arranque::activo())
}

/// Abre en el Explorador la carpeta de datos o el registro de errores. Las
/// rutas las arma Rust: la interfaz solo dice cuál.
#[tauri::command]
pub fn abrir_carpeta_app(app: AppHandle, cual: String) -> Resultado<()> {
    let ruta = match cual.as_str() {
        "datos" => app.path().app_data_dir().map_err(|e| Error::Sistema(e.to_string()))?,
        "registro" => {
            let carpeta = crate::registro::carpeta().ok_or(Error::NoEncontrado("el registro"))?;
            let archivo = carpeta.join(crate::registro::ARCHIVO);
            if archivo.exists() { archivo } else { carpeta }
        }
        _ => return Err(Error::Validacion("No conozco esa carpeta.".into())),
    };
    compu::sistema::abrir(ruta.as_os_str(), None).map_err(Error::Sistema)
}

// ---------- Respaldo (v0.9) ----------

/// Exporta todo (base y keys) cifrado con la contraseña. Va en otro hilo:
/// Argon2 y la copia de la base tardan un momento.
#[tauri::command]
pub async fn exportar_datos(app: AppHandle, ruta: String, contrasena: String) -> Resultado<()> {
    let version = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        crate::respaldo::exportar(&app.state::<Db>(), std::path::Path::new(&ruta), &contrasena, &version)
    })
    .await
    .map_err(|e| Error::Sistema(e.to_string()))?
}

/// Carga un respaldo ENCIMA de lo que hay (la interfaz ya pidió confirmación).
/// Después la interfaz llama a `reiniciar_nova`.
#[tauri::command]
pub async fn cargar_datos(app: AppHandle, ruta: String, contrasena: String) -> Resultado<crate::respaldo::ResumenCarga> {
    tauri::async_runtime::spawn_blocking(move || crate::respaldo::cargar(&app.state::<Db>(), std::path::Path::new(&ruta), &contrasena))
        .await
        .map_err(|e| Error::Sistema(e.to_string()))?
}

/// Cierra y vuelve a abrir Nova (después de cargar un respaldo, para que nada
/// quede con lo de antes en memoria). Cierra Whisper y Piper antes.
#[tauri::command]
pub fn reiniciar_nova(app: AppHandle) {
    app.state::<Voz>().apagar();
    app.restart();
}

/// Contrato con el frontend: los JSON que arma `src/lib/api.ts` (con los
/// nombres en camelCase de `src/lib/tipos.ts`) tienen que leerse bien acá, y lo
/// que devolvemos tiene que traer esos mismos nombres. Si alguien renombra un
/// campo de un lado solo, falla este test.
#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::db;
    use crate::dominio::texto::{Prioridad, Recurrencia, TipoEvento};

    fn claves(valor: &serde_json::Value) -> Vec<String> {
        let mut c: Vec<String> = valor.as_object().unwrap().keys().cloned().collect();
        c.sort();
        c
    }

    #[test]
    fn lee_lo_que_manda_la_interfaz() {
        let evento: DatosEvento = serde_json::from_value(json!({
            "titulo": "Parcial", "tipo": "examen", "inicio": "2026-11-20T09:00:00-03:00",
            "fin": null, "todoElDia": false, "materiaId": 1, "persona": null, "notas": null,
            "recurrencia": "ninguna", "repetirHasta": null
        }))
        .unwrap();
        assert_eq!(evento.tipo, TipoEvento::Examen);
        assert_eq!(evento.materia_id, Some(1));
        assert_eq!(evento.recurrencia, Recurrencia::Ninguna);

        let resp: DatosResponsabilidad = serde_json::from_value(json!({
            "titulo": "x", "descripcion": null, "fechaLimite": "2026-11-20",
            "prioridad": "alta", "materiaId": null, "eventoId": 3
        }))
        .unwrap();
        assert_eq!(resp.prioridad, Prioridad::Alta);
        assert_eq!(resp.evento_id, Some(3));

        let materia: DatosMateria = serde_json::from_value(json!({ "nombre": "Física", "color": "menta" })).unwrap();
        assert_eq!(materia.color, "menta");

        let ajustes: Ajustes = serde_json::from_value(json!({
            "atajo": "Ctrl+Shift+Space",
            "reglas": {
                "examen": { "activa": true, "diasAntes": 1, "plantilla": "Estudiar para {materia}" },
                "entrega": { "activa": false, "diasAntes": 2, "plantilla": "Terminar {entrega}" },
                "cumpleanos": { "activa": true, "diasAntes": 3, "plantilla": "Comprar regalo para {persona}" }
            }
        }))
        .unwrap();
        assert_eq!(ajustes.reglas.entrega.dias_antes, 2);

        let ia: AjustesIa = serde_json::from_value(json!({
            "proveedor": "ollama", "modeloGroq": "openai/gpt-oss-120b", "modeloOllama": "qwen3:8b",
            "urlOllama": "http://localhost:11434"
        }))
        .unwrap();
        assert_eq!(ia.proveedor, TipoProveedor::Ollama);
        assert_eq!(ia.modelo_ollama, "qwen3:8b");
    }

    #[test]
    fn devuelve_los_nombres_que_espera_la_interfaz() {
        let mut base = db::en_memoria();
        let ahora = Ahora::fijo("2026-11-17");
        let fisica = materias::crear(&base, DatosMateria { nombre: "Física".into(), color: "menta".into() }, &ahora).unwrap();
        let mut datos = crate::repos::eventos::tests::datos("Parcial", TipoEvento::Examen, "2026-11-20T09:00:00-03:00");
        datos.materia_id = Some(fisica.id);
        eventos::crear(&mut base, datos, &ahora).unwrap();

        let ocurrencia = serde_json::to_value(
            &eventos::ocurrencias(&base, fecha("2026-11-17").unwrap(), fecha("2026-11-30").unwrap()).unwrap()[0],
        )
        .unwrap();
        assert_eq!(claves(&ocurrencia), ["evento", "fecha", "fin", "inicio"]);
        assert_eq!(
            claves(&ocurrencia["evento"]),
            [
                "deGoogle", "excepciones", "fin", "id", "inicio", "materiaId", "notas", "persona",
                "recurrencia", "repetirHasta", "soloLectura", "tipo", "titulo", "todoElDia"
            ]
        );

        let resp = serde_json::to_value(&responsabilidades::listar(&base).unwrap()[0]).unwrap();
        assert_eq!(
            claves(&resp),
            [
                "creadoEn", "descripcion", "estado", "eventoId", "fechaLimite", "hechaEn", "id", "materiaId",
                "origen", "prioridad", "titulo"
            ]
        );
        assert_eq!(resp["origen"], "auto");

        assert_eq!(claves(&serde_json::to_value(&fisica).unwrap()), ["color", "id", "nombre"]);

        // Asistente (src/lib/tipos.ts: Turno, Progreso, Fuente, VistaAjustesIa).
        let turno = Turno { respuesta: "Listo.".into(), confirmacion: Some("¿Borro?".into()), cambio: None, borrador: None };
        assert_eq!(claves(&serde_json::to_value(&turno).unwrap()), ["borrador", "cambio", "confirmacion", "respuesta"]);
        assert_eq!(serde_json::to_value(Progreso::Pensando).unwrap(), json!({ "tipo": "pensando" }));
        assert_eq!(
            serde_json::to_value(Progreso::Herramienta { nombre: "crear_evento".into() }).unwrap(),
            json!({ "tipo": "herramienta", "nombre": "crear_evento" })
        );
        assert_eq!(
            serde_json::to_value([Fuente::Agenda, Fuente::Responsabilidades, Fuente::Materias]).unwrap(),
            json!(["agenda", "responsabilidades", "materias"])
        );
        let vista = serde_json::to_value(VistaAjustesIa { ajustes: AjustesIa::default(), con_key: vec![TipoProveedor::Gemini] }).unwrap();
        assert_eq!(claves(&vista), ["ajustes", "conKey"]);
        assert_eq!(
            claves(&vista["ajustes"]),
            ["modeloGemini", "modeloGroq", "modeloOllama", "proveedor", "respaldo", "urlOllama"]
        );
        assert_eq!(vista["ajustes"]["proveedor"], "groq");
        assert_eq!(vista["ajustes"]["respaldo"], "gemini");
        assert_eq!(vista["conKey"], json!(["gemini"]));

        // AjustesAvisos (src/lib/tipos.ts)
        let avisos = serde_json::to_value(AjustesAvisos::default()).unwrap();
        assert_eq!(
            claves(&avisos),
            [
                "desde", "eventos", "hablarSola", "hasta", "horaVencimientos", "mails", "minutosAntes", "minutosViaje",
                "noMolestar", "noMolestarPausaPalabra", "partidos", "salir", "vencimientos"
            ]
        );

        // Perfil, Tono (src/lib/tipos.ts)
        let perfil = serde_json::to_value(Perfil::default()).unwrap();
        assert_eq!(claves(&perfil), ["chistes", "comoLlamarte", "sobreVos", "tono"]);
        assert_eq!(perfil["tono"], "con_onda");

        let error =serde_json::to_value(Error::Validacion("Ponele un título.".into())).unwrap();
        assert_eq!(error, json!({ "tipo": "validacion", "mensaje": "Ponele un título." }));
    }

    /// Compu (src/lib/tipos.ts: VistaCambio, LineaCambio, AjustesCompu, VistaAjustesCompu).
    #[test]
    fn contrato_de_la_compu() {
        use crate::compu::archivos::VistaCambio;
        use crate::dominio::compu::antes_y_despues;
        let ayd = antes_y_despues("el martes
", "el jueves
");
        let vista = VistaCambio { archivo: "notas.txt".into(), carpeta: "Documentos".into(), accion: "cambiar", lineas: ayd.lineas, mas: 0, nota: None };
        let v = serde_json::to_value(&vista).unwrap();
        assert_eq!(claves(&v), ["accion", "archivo", "carpeta", "lineas", "mas", "nota"]);
        assert_eq!(v["lineas"][0], json!({ "tipo": "sale", "inicio": "el ", "marca": "martes", "fin": "" }));
        let turno = serde_json::to_value(Turno { respuesta: "¿Cambio?".into(), confirmacion: None, cambio: Some(vista), borrador: None }).unwrap();
        assert_eq!(turno["cambio"]["accion"], "cambiar");

        let ajustes = AjustesCompu {
            activa: true,
            carpetas: vec![r"C:\Docs".into()],
            paginas: vec![compu::PaginaGuardada { nombre: "Facu".into(), direccion: "https://x.com/".into() }],
        };
        let v = serde_json::to_value(VistaAjustesCompu { ajustes, tiene_key_youtube: false, carpetas_por_defecto: vec![] }).unwrap();
        assert_eq!(claves(&v), ["ajustes", "carpetasPorDefecto", "tieneKeyYoutube"]);
        assert_eq!(claves(&v["ajustes"]), ["activa", "carpetas", "paginas"]);
        assert_eq!(claves(&v["ajustes"]["paginas"][0]), ["direccion", "nombre"]);
        // Lo que manda la interfaz (sin campos: los de por defecto).
        let leido: AjustesCompu = serde_json::from_value(json!({ "activa": false })).unwrap();
        assert!(!leido.activa);
    }

    /// Google Calendar (src/lib/tipos.ts: VistaGoogle, ResumenGoogle).
    #[test]
    fn contrato_de_google() {
        let vista = VistaGoogle {
            tiene_cliente: true,
            conectado: true,
            conectando: false,
            error: None,
            sincronizado_en: Some("2026-11-17T12:00:00-03:00".into()),
            primera_vez: Some(sincro_google::Resumen { traidos: 3, subidos: 2, juntados: 1, borrados: 0 }),
            gmail: true,
        };
        let v = serde_json::to_value(&vista).unwrap();
        assert_eq!(claves(&v), ["conectado", "conectando", "error", "gmail", "primeraVez", "sincronizadoEn", "tieneCliente"]);
        assert_eq!(claves(&v["primeraVez"]), ["borrados", "juntados", "subidos", "traidos"]);
    }

    /// Spotify (src/lib/tipos.ts: VistaSpotify).
    #[test]
    fn contrato_de_spotify() {
        let v = serde_json::to_value(VistaSpotify { tiene_cliente: true, conectado: false, conectando: false, redireccion: "x".into() }).unwrap();
        assert_eq!(claves(&v), ["conectado", "conectando", "redireccion", "tieneCliente"]);
    }

    /// Gmail (src/lib/tipos.ts: AjustesGmail, VistaBorrador).
    #[test]
    fn contrato_de_gmail() {
        let v = serde_json::to_value(crate::dominio::gmail::AjustesGmail::default()).unwrap();
        assert_eq!(claves(&v), ["facu", "importantes"]);
        let vista = crate::dominio::gmail::VistaBorrador { para: "a".into(), asunto: "b".into(), texto: "c".into() };
        let turno = serde_json::to_value(Turno { respuesta: "¿Lo dejo?".into(), confirmacion: None, cambio: None, borrador: Some(vista) }).unwrap();
        assert_eq!(claves(&turno), ["borrador", "cambio", "confirmacion", "respuesta"]);
        assert_eq!(claves(&turno["borrador"]), ["asunto", "para", "texto"]);
    }

    #[test]
    fn valida_el_cliente_de_google() {
        assert!(validar_cliente_google("123-abc.apps.googleusercontent.com", "GOCSPX-abcdefghij").is_ok());
        assert!(validar_cliente_google("123-abc", "GOCSPX-abcdefghij").is_err());
        assert!(validar_cliente_google("123 abc.apps.googleusercontent.com", "GOCSPX-abcdefghij").is_err());
        assert!(validar_cliente_google("123-abc.apps.googleusercontent.com", "corto").is_err());
    }

    #[test]
    fn contrato_de_internet() {
        use crate::clima::{AjustesClima, Clima};
        use crate::dominio::futbol::tests::partido;
        use crate::futbol::{EstadoJugador, EstadoPartido, EventoPartido, TipoEventoPartido};

        // Cacheado<T>, Partido, EventoPartido, EstadoPartido (src/lib/tipos.ts)
        let mut p = partido("1", "2026-11-17T23:30:00Z", EstadoPartido::EnJuego, Some((1, 0)));
        p.eventos.push(EventoPartido { minuto: "12'".into(), tipo: TipoEventoPartido::GolEnContra, equipo_id: "5".into(), jugador: None });
        let c = Cacheado { datos: Some(p), obtenido_en: None, error: None };
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(claves(&v), ["datos", "error", "obtenidoEn"]);
        assert_eq!(
            claves(&v["datos"]),
            [
                "competencia", "estado", "eventos", "fase", "fecha", "golesLocal", "golesVisitante", "id", "liga", "local",
                "minuto", "penalesLocal", "penalesVisitante", "visitante"
            ]
        );
        assert_eq!(v["datos"]["estado"], "en_juego");
        assert_eq!(claves(&v["datos"]["local"]), ["abreviatura", "escudo", "id", "nombre"]);
        assert_eq!(v["datos"]["eventos"][0], json!({ "minuto": "12'", "tipo": "gol_en_contra", "equipoId": "5", "jugador": null }));

        // VistaFutbol, ResumenEquipo, EstadoJugador
        let vista = VistaFutbol {
            equipos: vec![crate::dominio::futbol::ResumenEquipo {
                clave: "boca".into(),
                id: "5".into(),
                nombre: "Boca".into(),
                proximo: None,
                ultimo: None,
                en_vivo: None,
                posicion: None,
            }],
            jugadores: vec![EstadoJugador { id: "1".into(), nombre: "M".into(), club: None, ultimo: None, partidos: 1, goles: 0, asistencias: 0 }],
        };
        let v = serde_json::to_value(&vista).unwrap();
        assert_eq!(claves(&v["equipos"][0]), ["clave", "enVivo", "id", "nombre", "posicion", "proximo", "ultimo"]);
        assert_eq!(claves(&v["jugadores"][0]), ["asistencias", "club", "goles", "id", "nombre", "partidos", "ultimo"]);

        // Noticia, AjustesNoticias, VistaClima, AjustesClima, AvisoGol, Fuente
        let n = Noticia { id: "a".into(), titulo: "T".into(), resumen: "".into(), fuente: "Olé".into(), url: "https://x".into(), publicado: None };
        assert_eq!(claves(&serde_json::to_value(&n).unwrap()), ["fuente", "id", "publicado", "resumen", "titulo", "url"]);
        let a = serde_json::to_value(AjustesNoticias::default()).unwrap();
        assert_eq!(claves(&a), ["feeds", "intereses"]);
        assert_eq!(claves(&a["feeds"][0]), ["nombre", "url"]);
        let clima = Clima {
            ciudad: "BA".into(), temperatura: 20.0, sensacion: None, codigo: 0, descripcion: "despejado".into(),
            es_de_dia: true, maxima: None, minima: None, lluvia: None,
        };
        let v = serde_json::to_value(VistaClima { mostrar: true, clima: Cacheado { datos: Some(clima), obtenido_en: None, error: None } }).unwrap();
        assert_eq!(claves(&v), ["clima", "mostrar"]);
        assert_eq!(
            claves(&v["clima"]["datos"]),
            ["ciudad", "codigo", "descripcion", "esDeDia", "lluvia", "maxima", "minima", "sensacion", "temperatura"]
        );
        assert_eq!(claves(&serde_json::to_value(AjustesClima::default()).unwrap()), ["ciudad", "latitud", "longitud", "mostrar"]);
        let gol = serde_json::to_value(crate::fondo::AvisoGol { equipo: "boca".into(), goles: 1 }).unwrap();
        assert_eq!(gol, json!({ "equipo": "boca", "goles": 1 }));
        assert_eq!(serde_json::to_value([Fuente::Futbol, Fuente::Noticias, Fuente::Clima]).unwrap(), json!(["futbol", "noticias", "clima"]));
    }
}
