//! Las herramientas de música (v0.8):
//!
//! - `poner_musica`: busca en Spotify y pone una playlist o un tema. Si no
//!   hay ningún Spotify abierto, ofrece abrirlo (`AccionPendiente::AbrirSpotify`)
//!   y, con el "sí", lo abre y pone lo que encontró.
//! - `que_suena`: de Spotify o, si no, de los controles de medios de Windows.
//! - `controlar_musica` (la de v0.7.1): pausar, seguir y pasar van por
//!   Spotify si está conectado; si falla, por las teclas de medios.
//!
//! Poner música no pide confirmación (no cambia ni manda nada afuera).

use std::ffi::OsStr;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::Spotify;
use super::api::{ApiSpotify, FallaSpotify};
use crate::asistente::herramientas::{AccionPendiente, Salida, funcion};
use crate::compu::Compu;
use crate::db::Db;
use crate::dominio::musica::{self, Reproducible};
use crate::repos::{Ahora, preferencias};

pub const PONER: &str = "poner_musica";
pub const QUE_SUENA: &str = "que_suena";
pub const CONTROLAR: &str = "controlar_musica";
/// Las del tema Música.
pub const MUSICA: [&str; 3] = [CONTROLAR, PONER, QUE_SUENA];

/// Cuánto se espera a que Spotify aparezca después de abrirlo.
const ESPERA_AL_ABRIR: u32 = 12;

/// Las nuevas de v0.8 (`controlar_musica` sigue siendo de la compu).
pub fn es_de_spotify(nombre: &str) -> bool {
    nombre == PONER || nombre == QUE_SUENA
}

pub fn definiciones(nombres: &[&str]) -> Vec<Value> {
    let todas = [
        funcion(
            PONER,
            "Pone música en Spotify: una playlist (\"algo para estudiar\") o un tema puntual.",
            json!({
                "busqueda": { "type": "string", "description": "Qué buscar, ej. 'lofi para estudiar' o 'Song 2 Blur'." },
                "tema": { "type": "boolean", "description": "true si pidió una canción puntual." }
            }),
            &["busqueda"],
        ),
        funcion(QUE_SUENA, "Qué canción está sonando.", json!({}), &[]),
    ];
    todas.into_iter().filter(|d| d["function"]["name"].as_str().is_some_and(|n| nombres.contains(&n))).collect()
}

type Paso<T> = Result<T, String>;

fn leer<T: DeserializeOwned>(argumentos: &str) -> Paso<T> {
    let texto = if argumentos.trim().is_empty() { "{}" } else { argumentos };
    let mut valor: Value = serde_json::from_str(texto).map_err(|e| format!("Argumentos inválidos: {e}"))?;
    if let Some(campos) = valor.as_object_mut() {
        campos.retain(|_, v| !v.is_null());
    }
    serde_json::from_value(valor).map_err(|e| format!("Argumentos inválidos: {e}"))
}

fn salida(valor: Value) -> Salida {
    Salida { para_modelo: valor.to_string(), ..Default::default() }
}

/// Ejecuta una herramienta de música. Nunca falla: los errores vuelven como
/// texto para el modelo.
pub async fn ejecutar(spotify: &Spotify, compu: &Compu, db: &Db, nombre: &str, argumentos: &str, ahora: &Ahora) -> Salida {
    let activa = preferencias::compu(&db.conexion()).map(|a| a.activa).unwrap_or(false);
    if !activa {
        return salida(json!({ "error": "El acceso a la compu está apagado en Ajustes." }));
    }
    let resultado = match nombre {
        PONER => match leer::<ArgsPoner>(argumentos) {
            Ok(a) => poner(spotify, a).await,
            Err(e) => Err(e),
        },
        QUE_SUENA => Ok(que_suena(spotify, compu).await),
        CONTROLAR => return controlar(spotify, compu, db, argumentos, ahora).await,
        otro => Err(format!("No existe la herramienta «{otro}».")),
    };
    resultado.unwrap_or_else(|mensaje| salida(json!({ "error": mensaje })))
}

#[derive(Deserialize)]
struct ArgsPoner {
    busqueda: String,
    #[serde(default)]
    tema: bool,
}

async fn poner(spotify: &Spotify, a: ArgsPoner) -> Paso<Salida> {
    if !spotify.listo() {
        return Err("Spotify no está conectado: conectalo en Ajustes > Conexiones. Mientras, puedo poner un video de YouTube.".into());
    }
    let busqueda = a.busqueda.split_whitespace().collect::<Vec<_>>().join(" ");
    if busqueda.is_empty() {
        return Err("¿Qué querés escuchar?".into());
    }
    let resultados = spotify.api.buscar(&busqueda).await.map_err(|f| f.explicar())?;
    let elegido = musica::elegir(&resultados, a.tema).ok_or_else(|| format!("No encontré nada en Spotify con «{busqueda}»."))?;
    let dispositivos = spotify.api.dispositivos().await.map_err(|f| f.explicar())?;
    let Some(dispositivo) = musica::dispositivo_para(&dispositivos) else {
        return Ok(ofrecer_abrir(elegido));
    };
    match spotify.api.reproducir(Some(&elegido), Some(&dispositivo.id)).await {
        Ok(()) => Ok(salida(json!({ "puesto": elegido.nombre(), "en": dispositivo.nombre }))),
        Err(FallaSpotify::SinDispositivo) => Ok(ofrecer_abrir(elegido)),
        Err(f) => Err(f.explicar()),
    }
}

fn ofrecer_abrir(elegido: Reproducible) -> Salida {
    let pregunta = format!("No hay ningún Spotify abierto. ¿Lo abro y pongo {}?", elegido.nombre());
    Salida {
        para_modelo: json!({
            "esperando_confirmacion": pregunta,
            "nota": "No hay ningún Spotify abierto. El usuario tiene un botón para abrirlo: preguntale en pocas palabras."
        })
        .to_string(),
        pendiente: Some(AccionPendiente::AbrirSpotify { reproducir: Some(Box::new(elegido)), pregunta }),
        ..Default::default()
    }
}

/// Confirmado: abre Spotify, espera a que aparezca y pone la música.
pub async fn abrir_y_poner(spotify: &Spotify, compu: &Compu, reproducir: Option<&Reproducible>) -> String {
    if let Err(motivo) = compu.manos().abrir(OsStr::new("spotify:"), None) {
        return format!("No pude abrir Spotify: {motivo}");
    }
    let Some(que) = reproducir else { return "Listo, abrí Spotify.".into() };
    for intento in 0..ESPERA_AL_ABRIR {
        if intento > 0 {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        let Ok(dispositivos) = spotify.api.dispositivos().await else { continue };
        if let Some(d) = musica::dispositivo_para(&dispositivos) {
            return match spotify.api.reproducir(Some(que), Some(&d.id)).await {
                Ok(()) => format!("Abrí Spotify y puse {}.", que.nombre()),
                Err(f) => format!("Abrí Spotify, pero no pude poner la música: {}", f.explicar()),
            };
        }
    }
    "Abrí Spotify, pero todavía no aparece. Pedímelo de nuevo en un ratito.".into()
}

async fn que_suena(spotify: &Spotify, compu: &Compu) -> Salida {
    if spotify.listo() {
        match spotify.api.sonando().await {
            Ok(Some(s)) => return salida(json!({ "sonando": musica::decir(&s) })),
            Ok(None) => {}
            Err(f) => crate::registro!("Spotify: {}", f.explicar()),
        }
    }
    // Sin Spotify (o sin nada en Spotify): lo que diga Windows.
    match compu.manos().que_suena() {
        Ok(Some(s)) => salida(json!({ "sonando": musica::decir(&s) })),
        Ok(None) => salida(json!({ "sonando": "No está sonando nada." })),
        Err(motivo) => salida(json!({ "error": format!("No sé qué suena: {motivo}") })),
    }
}

#[derive(Deserialize)]
struct ArgsControlar {
    accion: String,
}

/// Pausar, seguir y pasar: primero Spotify; si no se puede, las teclas.
async fn controlar(spotify: &Spotify, compu: &Compu, db: &Db, argumentos: &str, ahora: &Ahora) -> Salida {
    let por_teclas = || crate::compu::herramientas::ejecutar(compu, db, CONTROLAR, argumentos, ahora);
    let Ok(a) = leer::<ArgsControlar>(argumentos) else { return por_teclas().await };
    if !spotify.listo() {
        return por_teclas().await;
    }
    let resultado = match a.accion.as_str() {
        "pausar" => spotify.api.pausar().await,
        "seguir" => spotify.api.reproducir(None, None).await,
        "siguiente" => spotify.api.pasar(true).await,
        "anterior" => spotify.api.pasar(false).await,
        // El volumen y el silencio, siempre con las teclas.
        _ => return por_teclas().await,
    };
    match resultado {
        Ok(()) => salida(json!({ "hecho": a.accion, "en": "Spotify" })),
        Err(f) => {
            crate::registro!("Spotify: {} Uso las teclas de medios.", f.explicar());
            por_teclas().await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::musica::{Dispositivo, Playlist, Resultados, Sonando};
    use crate::spotify::Reproductor;
    use crate::spotify::api::SpotifyDePrueba;

    fn spotify(dispositivos: Vec<Dispositivo>, falla: Option<FallaSpotify>) -> Spotify {
        Spotify::nuevo(Reproductor::Prueba(SpotifyDePrueba {
            resultados: Resultados {
                playlists: vec![Playlist { nombre: "Lo-Fi Beats".into(), uri: "spotify:playlist:abc".into(), de: "Spotify".into() }],
                temas: vec![],
            },
            dispositivos: std::sync::Mutex::new(dispositivos),
            sonando: Some(Sonando { titulo: "Song 2".into(), artistas: vec!["Blur".into()], sonando: true, donde: Some("Spotify".into()) }),
            falla,
            ..Default::default()
        }))
    }

    fn pc() -> Dispositivo {
        Dispositivo { id: "pc1".into(), nombre: "AUGUSTO-PC".into(), activo: false, restringido: false, tipo: "Computer".into() }
    }

    fn pedidos(s: &Spotify) -> Vec<String> {
        match &s.api {
            Reproductor::Prueba(p) => p.pedidos.lock().unwrap().clone(),
            Reproductor::Real(_) => vec![],
        }
    }

    fn db() -> Db {
        Db::de_conexion(crate::db::en_memoria())
    }

    fn compu() -> (Compu, crate::compu::prueba::ManosDePrueba) {
        Compu::de_prueba(Vec::new(), std::env::temp_dir().join("nova-copias-de-prueba"))
    }

    fn ahora() -> Ahora {
        Ahora::fijo("2026-12-01")
    }

    #[tokio::test]
    async fn pone_la_playlist_en_la_compu() {
        let s = spotify(vec![pc()], None);
        let (c, _) = compu();
        let salida = ejecutar(&s, &c, &db(), PONER, r#"{"busqueda":"lofi para estudiar"}"#, &ahora()).await;
        assert!(salida.para_modelo.contains("Lo-Fi Beats"), "{}", salida.para_modelo);
        assert!(salida.pendiente.is_none(), "poner música no pide confirmación");
        assert_eq!(pedidos(&s), ["buscar lofi para estudiar", "dispositivos", "reproducir spotify:playlist:abc en pc1"]);
    }

    #[tokio::test]
    async fn sin_spotify_abierto_ofrece_abrirlo_y_despues_pone() {
        let s = spotify(vec![], None);
        let (c, manos) = compu();
        let salida = ejecutar(&s, &c, &db(), PONER, r#"{"busqueda":"lofi"}"#, &ahora()).await;
        let Some(AccionPendiente::AbrirSpotify { reproducir, pregunta }) = salida.pendiente else { panic!("debería ofrecer abrirlo") };
        assert_eq!(pregunta, "No hay ningún Spotify abierto. ¿Lo abro y pongo la playlist «Lo-Fi Beats»?");
        assert!(manos.0.lock().unwrap().is_empty(), "no abre nada sin el sí");
        // Con el sí: se abre y, cuando aparece, pone la música.
        if let Reproductor::Prueba(p) = &s.api {
            p.dispositivos.lock().unwrap().push(pc());
        }
        let dicho = abrir_y_poner(&s, &c, reproducir.as_deref()).await;
        assert_eq!(dicho, "Abrí Spotify y puse la playlist «Lo-Fi Beats».");
        assert_eq!(manos.0.lock().unwrap().as_slice(), ["abrir spotify:"]);
    }

    #[tokio::test]
    async fn pausar_va_por_spotify_y_si_falla_por_las_teclas() {
        let (c, manos) = compu();
        let s = spotify(vec![pc()], None);
        let salida = ejecutar(&s, &c, &db(), CONTROLAR, r#"{"accion":"pausar"}"#, &ahora()).await;
        assert!(salida.para_modelo.contains("Spotify"));
        assert_eq!(pedidos(&s), ["pausar"]);
        assert!(manos.0.lock().unwrap().is_empty());

        let s = spotify(vec![], Some(FallaSpotify::SinRed("sin red".into())));
        ejecutar(&s, &c, &db(), CONTROLAR, r#"{"accion":"siguiente"}"#, &ahora()).await;
        assert_eq!(manos.0.lock().unwrap().as_slice(), ["tecla Siguiente x1"]);

        // Sin conectar, directo a las teclas.
        let s = spotify(vec![], Some(FallaSpotify::SinConectar));
        ejecutar(&s, &c, &db(), CONTROLAR, r#"{"accion":"pausar"}"#, &ahora()).await;
        assert!(pedidos(&s).is_empty());
        assert_eq!(manos.0.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn que_suena_de_spotify_o_de_windows() {
        let (c, manos) = compu();
        let s = spotify(vec![], None);
        let salida = ejecutar(&s, &c, &db(), QUE_SUENA, "{}", &ahora()).await;
        assert!(salida.para_modelo.contains("Está sonando «Song 2» de Blur en Spotify."));
        // Sin Spotify: lo que dicen los controles de Windows.
        *manos.2.lock().unwrap() = Some(Sonando { titulo: "Lo-fi radio".into(), artistas: vec![], sonando: true, donde: Some("Chrome".into()) });
        let s = spotify(vec![], Some(FallaSpotify::SinConectar));
        let salida = ejecutar(&s, &c, &db(), QUE_SUENA, "{}", &ahora()).await;
        assert!(salida.para_modelo.contains("Está sonando «Lo-fi radio» en Chrome."), "{}", salida.para_modelo);
    }

    #[tokio::test]
    async fn respeta_el_interruptor_de_la_compu() {
        let base = db();
        let apagada = crate::compu::AjustesCompu { activa: false, ..Default::default() };
        preferencias::guardar(&base.conexion(), preferencias::COMPU, &apagada).unwrap();
        let s = spotify(vec![pc()], None);
        let (c, _) = compu();
        let salida = ejecutar(&s, &c, &base, PONER, r#"{"busqueda":"lofi"}"#, &ahora()).await;
        assert!(salida.para_modelo.contains("apagado"));
        assert!(pedidos(&s).is_empty());
    }
}
