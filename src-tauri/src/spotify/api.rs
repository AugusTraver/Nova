//! La Web API de Spotify (la del reproductor y la búsqueda). Manejar la
//! reproducción pide Premium.
//!
//! `ApiSpotify` es un trait para que los tests usen un Spotify de mentira.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::oauth;
use crate::dominio::musica::{Dispositivo, Playlist, Reproducible, Resultados, Sonando, Tema};
use crate::error::Error;
use crate::llavero;

const BASE: &str = "https://api.spotify.com/v1";

#[derive(Debug, Clone, PartialEq)]
pub enum FallaSpotify {
    SinConectar,
    /// No hay ningún Spotify abierto (ni en la compu ni en el celular).
    SinDispositivo,
    SinPremium,
    /// El permiso ya no sirve.
    Permiso(String),
    SinRed(String),
    Otra(String),
}

impl FallaSpotify {
    pub fn explicar(&self) -> String {
        match self {
            FallaSpotify::SinConectar => "Spotify no está conectado: conectalo en Ajustes > Conexiones.".into(),
            FallaSpotify::SinDispositivo => "No hay ningún Spotify abierto.".into(),
            FallaSpotify::SinPremium => "Spotify pide Premium para manejar la música desde Nova.".into(),
            FallaSpotify::Permiso(m) | FallaSpotify::Otra(m) => m.clone(),
            FallaSpotify::SinRed(_) => "No pude hablar con Spotify (¿sin internet?).".into(),
        }
    }
}

pub trait ApiSpotify {
    async fn sonando(&self) -> Result<Option<Sonando>, FallaSpotify>;
    async fn dispositivos(&self) -> Result<Vec<Dispositivo>, FallaSpotify>;
    async fn buscar(&self, consulta: &str) -> Result<Resultados, FallaSpotify>;
    /// `None` = seguir con lo que estaba.
    async fn reproducir(&self, que: Option<&Reproducible>, dispositivo: Option<&str>) -> Result<(), FallaSpotify>;
    async fn pausar(&self) -> Result<(), FallaSpotify>;
    /// `true` = siguiente; `false` = anterior.
    async fn pasar(&self, adelante: bool) -> Result<(), FallaSpotify>;
}

pub struct ClienteSpotify {
    http: reqwest::Client,
    acceso: Mutex<Option<(String, Instant)>>,
}

impl ClienteSpotify {
    pub fn nuevo() -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .connect_timeout(Duration::from_secs(8))
            .user_agent("Nova/0.8 (app de escritorio personal)")
            .build()
            .map_err(|e| Error::Sistema(format!("No pude preparar la conexión: {e}")))?;
        Ok(ClienteSpotify { http, acceso: Mutex::new(None) })
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    pub fn recordar_acceso(&self, token: String, dura_segundos: u64) {
        let vence = Instant::now() + Duration::from_secs(dura_segundos.saturating_sub(60));
        *self.acceso.lock().unwrap_or_else(|e| e.into_inner()) = Some((token, vence));
    }

    pub fn olvidar_acceso(&self) {
        *self.acceso.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    async fn acceso(&self) -> Result<String, FallaSpotify> {
        if let Some((token, vence)) = self.acceso.lock().unwrap_or_else(|e| e.into_inner()).clone()
            && Instant::now() < vence
        {
            return Ok(token);
        }
        let leer = |cuenta| llavero::leer(cuenta).map_err(|e| FallaSpotify::Otra(e.to_string()));
        let cliente = leer(oauth::CUENTA_CLIENTE_ID)?.ok_or(FallaSpotify::SinConectar)?;
        let permiso = leer(oauth::CUENTA_PERMISO)?.ok_or(FallaSpotify::SinConectar)?;
        let tokens = oauth::renovar(&self.http, &cliente, &permiso).await.map_err(|e| match e {
            Error::Validacion(m) => FallaSpotify::Permiso(m),
            otro => FallaSpotify::SinRed(otro.to_string()),
        })?;
        if let Some(nuevo) = tokens.refresh_token.as_deref().filter(|n| *n != permiso)
            && let Err(e) = llavero::guardar(oauth::CUENTA_PERMISO, nuevo)
        {
            crate::registro!("Spotify: no pude guardar el permiso nuevo: {e}");
        }
        self.recordar_acceso(tokens.access_token.clone(), tokens.expires_in.max(120));
        Ok(tokens.access_token)
    }

    /// Un pedido con el permiso. `None` si Spotify no devuelve nada (204).
    async fn pedir(&self, metodo: Method, camino: &str, consulta: &[(&str, &str)], cuerpo: Option<&Value>) -> Result<Option<Value>, FallaSpotify> {
        let mut url = url::Url::parse(&format!("{BASE}{camino}")).map_err(|e| FallaSpotify::Otra(e.to_string()))?;
        if !consulta.is_empty() {
            url.query_pairs_mut().extend_pairs(consulta);
        }
        for intento in 0..2 {
            let token = self.acceso().await?;
            let mut pedido = self.http.request(metodo.clone(), url.clone()).bearer_auth(&token);
            pedido = match cuerpo {
                Some(c) => pedido.json(c),
                // Spotify pide el largo aunque no haya cuerpo (PUT y POST).
                None => pedido.header("Content-Length", "0"),
            };
            let respuesta = pedido.send().await.map_err(|e| FallaSpotify::SinRed(format!("No pude hablar con Spotify: {e}")))?;
            let estado = respuesta.status();
            if estado == StatusCode::UNAUTHORIZED && intento == 0 {
                self.olvidar_acceso();
                continue;
            }
            let texto = respuesta.text().await.map_err(|e| FallaSpotify::SinRed(e.to_string()))?;
            return match estado {
                s if s.is_success() => {
                    if texto.trim().is_empty() {
                        Ok(None)
                    } else {
                        serde_json::from_str(&texto).map(Some).map_err(|e| FallaSpotify::Otra(format!("Spotify contestó algo raro: {e}")))
                    }
                }
                _ if texto.contains("NO_ACTIVE_DEVICE") => Err(FallaSpotify::SinDispositivo),
                _ if texto.contains("PREMIUM_REQUIRED") => Err(FallaSpotify::SinPremium),
                StatusCode::NOT_FOUND => Err(FallaSpotify::SinDispositivo),
                StatusCode::UNAUTHORIZED => Err(FallaSpotify::Permiso(oauth::PERMISO_VENCIDO.into())),
                StatusCode::TOO_MANY_REQUESTS => Err(FallaSpotify::SinRed("Spotify pidió esperar un rato.".into())),
                s if s.is_server_error() => Err(FallaSpotify::SinRed(format!("Spotify no anda ({s})."))),
                s => Err(FallaSpotify::Otra(format!("Spotify contestó {s}: {}", texto.chars().take(200).collect::<String>()))),
            };
        }
        Err(FallaSpotify::Permiso(oauth::PERMISO_VENCIDO.into()))
    }
}

fn artistas(v: &Value) -> Vec<String> {
    v["artists"].as_array().into_iter().flatten().filter_map(|a| a["name"].as_str().map(String::from)).collect()
}

/// `GET /me/player` a `Sonando`. Los podcasts traen el programa en vez de artistas.
pub fn leer_sonando(v: &Value) -> Option<Sonando> {
    let item = &v["item"];
    let titulo = item["name"].as_str()?.to_string();
    let mut artistas = artistas(item);
    if artistas.is_empty()
        && let Some(programa) = item["show"]["name"].as_str()
    {
        artistas.push(programa.into());
    }
    Some(Sonando { titulo, artistas, sonando: v["is_playing"].as_bool().unwrap_or(false), donde: Some("Spotify".into()) })
}

pub fn leer_dispositivos(v: &Value) -> Vec<Dispositivo> {
    v["devices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            Some(Dispositivo {
                id: d["id"].as_str()?.to_string(),
                nombre: d["name"].as_str().unwrap_or_default().to_string(),
                activo: d["is_active"].as_bool().unwrap_or(false),
                restringido: d["is_restricted"].as_bool().unwrap_or(false),
                tipo: d["type"].as_str().unwrap_or_default().to_string(),
            })
        })
        .collect()
}

/// La búsqueda. Spotify a veces manda `null` en lugar de una playlist borrada.
pub fn leer_resultados(v: &Value) -> Resultados {
    let playlists = v["playlists"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            Some(Playlist {
                nombre: p["name"].as_str()?.to_string(),
                uri: p["uri"].as_str()?.to_string(),
                de: p["owner"]["display_name"].as_str().or(p["owner"]["id"].as_str()).unwrap_or_default().to_string(),
            })
        })
        .collect();
    let temas = v["tracks"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| Some(Tema { nombre: t["name"].as_str()?.to_string(), uri: t["uri"].as_str()?.to_string(), artistas: artistas(t) }))
        .collect();
    Resultados { playlists, temas }
}

/// Solo URIs de Spotify (las arma Spotify, pero igual se mira).
fn uri_valida(uri: &str) -> bool {
    let partes: Vec<&str> = uri.split(':').collect();
    partes.len() == 3 && partes[0] == "spotify" && ["track", "playlist", "album"].contains(&partes[1]) && partes[2].chars().all(|c| c.is_ascii_alphanumeric())
}

impl ApiSpotify for ClienteSpotify {
    async fn sonando(&self) -> Result<Option<Sonando>, FallaSpotify> {
        Ok(self.pedir(Method::GET, "/me/player", &[], None).await?.as_ref().and_then(leer_sonando))
    }

    async fn dispositivos(&self) -> Result<Vec<Dispositivo>, FallaSpotify> {
        Ok(self.pedir(Method::GET, "/me/player/devices", &[], None).await?.as_ref().map(leer_dispositivos).unwrap_or_default())
    }

    async fn buscar(&self, consulta: &str) -> Result<Resultados, FallaSpotify> {
        let consulta: String = consulta.chars().take(100).collect();
        let v = self.pedir(Method::GET, "/search", &[("q", &consulta), ("type", "playlist,track"), ("limit", "5")], None).await?;
        Ok(v.as_ref().map(leer_resultados).unwrap_or_default())
    }

    async fn reproducir(&self, que: Option<&Reproducible>, dispositivo: Option<&str>) -> Result<(), FallaSpotify> {
        let cuerpo = match que {
            Some(Reproducible::Playlist(p)) if uri_valida(&p.uri) => Some(json!({ "context_uri": p.uri })),
            Some(Reproducible::Tema(t)) if uri_valida(&t.uri) => Some(json!({ "uris": [t.uri] })),
            Some(_) => return Err(FallaSpotify::Otra("Spotify mandó algo que no puedo poner.".into())),
            None => None,
        };
        let consulta: Vec<(&str, &str)> = dispositivo.map(|d| vec![("device_id", d)]).unwrap_or_default();
        self.pedir(Method::PUT, "/me/player/play", &consulta, cuerpo.as_ref()).await.map(|_| ())
    }

    async fn pausar(&self) -> Result<(), FallaSpotify> {
        self.pedir(Method::PUT, "/me/player/pause", &[], None).await.map(|_| ())
    }

    async fn pasar(&self, adelante: bool) -> Result<(), FallaSpotify> {
        let camino = if adelante { "/me/player/next" } else { "/me/player/previous" };
        self.pedir(Method::POST, camino, &[], None).await.map(|_| ())
    }
}

/// Un Spotify de mentira: anota lo que le piden.
#[cfg(test)]
#[derive(Default)]
pub struct SpotifyDePrueba {
    pub resultados: Resultados,
    pub dispositivos: Mutex<Vec<Dispositivo>>,
    pub sonando: Option<Sonando>,
    pub falla: Option<FallaSpotify>,
    pub pedidos: Mutex<Vec<String>>,
}

#[cfg(test)]
impl SpotifyDePrueba {
    fn anotar(&self, pedido: String) -> Result<(), FallaSpotify> {
        self.pedidos.lock().unwrap().push(pedido);
        self.falla.clone().map_or(Ok(()), Err)
    }
}

#[cfg(test)]
impl ApiSpotify for SpotifyDePrueba {
    async fn sonando(&self) -> Result<Option<Sonando>, FallaSpotify> {
        self.anotar("sonando".into())?;
        Ok(self.sonando.clone())
    }

    async fn dispositivos(&self) -> Result<Vec<Dispositivo>, FallaSpotify> {
        self.anotar("dispositivos".into())?;
        Ok(self.dispositivos.lock().unwrap().clone())
    }

    async fn buscar(&self, consulta: &str) -> Result<Resultados, FallaSpotify> {
        self.anotar(format!("buscar {consulta}"))?;
        Ok(self.resultados.clone())
    }

    async fn reproducir(&self, que: Option<&Reproducible>, dispositivo: Option<&str>) -> Result<(), FallaSpotify> {
        let que = match que {
            Some(Reproducible::Playlist(p)) => p.uri.clone(),
            Some(Reproducible::Tema(t)) => t.uri.clone(),
            None => "seguir".into(),
        };
        self.anotar(format!("reproducir {que} en {}", dispositivo.unwrap_or("-")))
    }

    async fn pausar(&self) -> Result<(), FallaSpotify> {
        self.anotar("pausar".into())
    }

    async fn pasar(&self, adelante: bool) -> Result<(), FallaSpotify> {
        self.anotar(if adelante { "siguiente".into() } else { "anterior".into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_lo_que_devuelve_spotify() {
        let v = json!({ "is_playing": true, "item": { "name": "Song 2", "artists": [{ "name": "Blur" }] } });
        assert_eq!(leer_sonando(&v).unwrap().titulo, "Song 2");
        let podcast = json!({ "is_playing": false, "item": { "name": "Ep. 4", "show": { "name": "Un podcast" } } });
        assert_eq!(leer_sonando(&podcast).unwrap().artistas, ["Un podcast"]);
        assert_eq!(leer_sonando(&json!({})), None);

        let v = json!({ "playlists": { "items": [null, { "name": "Lo-Fi", "uri": "spotify:playlist:abc", "owner": { "display_name": "Spotify" } }] },
                        "tracks": { "items": [{ "name": "Song 2", "uri": "spotify:track:xyz", "artists": [{ "name": "Blur" }] }] } });
        let r = leer_resultados(&v);
        assert_eq!(r.playlists.len(), 1);
        assert_eq!(r.playlists[0].de, "Spotify");
        assert_eq!(r.temas[0].artistas, ["Blur"]);

        let v = json!({ "devices": [{ "id": "d1", "name": "PC", "is_active": false, "is_restricted": false, "type": "Computer" }, { "name": "sin id" }] });
        assert_eq!(leer_dispositivos(&v).len(), 1);
    }

    #[test]
    fn solo_uris_de_spotify() {
        assert!(uri_valida("spotify:playlist:37i9dQZF1DX8NTLI2TtZa6"));
        assert!(!uri_valida("https://evil.com"));
        assert!(!uri_valida("spotify:user:abc"));
        assert!(!uri_valida("spotify:track:../x"));
    }

    /// Con tu cuenta (Spotify conectado desde Ajustes): solo lee qué suena y
    /// tus dispositivos. `cargo test lee_mi_spotify -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore]
    async fn lee_mi_spotify() {
        let api = ClienteSpotify::nuevo().unwrap();
        println!("Sonando: {:?}", api.sonando().await);
        println!("Dispositivos: {:?}", api.dispositivos().await);
    }
}
