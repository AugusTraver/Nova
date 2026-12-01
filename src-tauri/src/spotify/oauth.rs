//! El permiso de Spotify (OAuth con PKCE, sin secreto): se abre el
//! navegador, aceptás y Spotify vuelve a `http://127.0.0.1:43821/callback`
//! (Spotify no acepta "localhost" ni un puerto al azar: hay que registrar
//! esta dirección exacta en el panel de desarrolladores).
//!
//! En el llavero: el ID del cliente (lo cargás en Ajustes) y el permiso de
//! largo plazo. El permiso corto (una hora) vive solo en memoria.

use std::net::TcpListener;

use serde::Deserialize;

use crate::error::{Error, Resultado};
use crate::google::oauth::{VueltaLocal, base64_url, desafio};

pub const CUENTA_CLIENTE_ID: &str = "spotify_cliente_id";
pub const CUENTA_PERMISO: &str = "spotify_permiso";

pub const PUERTO: u16 = 43821;
pub const REDIRECCION: &str = "http://127.0.0.1:43821/callback";
/// Ver qué suena y en qué dispositivo, y manejar la reproducción. Nada de
/// tus playlists ni de tu cuenta.
pub const ALCANCES: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing";

const URL_AUTORIZAR: &str = "https://accounts.spotify.com/authorize";
pub const URL_TOKEN: &str = "https://accounts.spotify.com/api/token";

pub const PERMISO_VENCIDO: &str = "Spotify ya no acepta el permiso de Nova: volvé a conectarlo en Ajustes > Conexiones.";

pub fn direccion_autorizar(cliente_id: &str, desafio: &str, estado: &str) -> String {
    let consulta = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", cliente_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", REDIRECCION)
        .append_pair("scope", ALCANCES)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", desafio)
        .append_pair("state", estado)
        .finish();
    format!("{URL_AUTORIZAR}?{consulta}")
}

fn al_azar(bytes: usize) -> Resultado<String> {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).map_err(|e| Error::Sistema(format!("No pude generar números al azar: {e}")))?;
    Ok(base64_url(&buffer))
}

/// Un intento de conectar: el puerto abierto y los secretos de PKCE.
pub struct Intento {
    escucha: TcpListener,
    pub direccion: String,
    pub verificador: String,
    estado: String,
}

impl Intento {
    pub fn nuevo(cliente_id: &str) -> Resultado<Intento> {
        let escucha = TcpListener::bind(("127.0.0.1", PUERTO)).map_err(|e| {
            Error::Sistema(format!("No pude abrir el puerto {PUERTO} para la vuelta de Spotify (¿lo usa otro programa?): {e}"))
        })?;
        let verificador = al_azar(64)?;
        let estado = al_azar(24)?;
        let direccion = direccion_autorizar(cliente_id, &desafio(&verificador), &estado);
        Ok(Intento { escucha, direccion, verificador, estado })
    }

    /// Espera la vuelta (bloquea: va con `spawn_blocking`).
    pub fn esperar_codigo(&self, cancelado: &dyn Fn() -> bool) -> Resultado<String> {
        let vuelta = VueltaLocal { servicio: "Spotify", camino: "/callback", que_puede: "tu Spotify" };
        vuelta.esperar(&self.escucha, &self.estado, cancelado)
    }
}

#[derive(Debug, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub expires_in: u64,
    /// Spotify a veces manda uno nuevo al renovar: hay que guardarlo.
    #[serde(default)]
    pub refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct ErrorToken {
    error: String,
}

pub async fn pedir_token(http: &reqwest::Client, pares: &[(&str, &str)]) -> Resultado<Tokens> {
    // El serializador se termina antes del `await`: no se puede pasar
    // entre hilos y el pedido sí.
    let cuerpo = {
        let mut s = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in pares {
            s.append_pair(k, v);
        }
        s.finish()
    };
    let respuesta = http
        .post(URL_TOKEN)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(cuerpo)
        .send()
        .await
        .map_err(|e| Error::Sistema(format!("No pude hablar con Spotify: {e}")))?;
    let estado = respuesta.status();
    let texto = respuesta.text().await.map_err(|e| Error::Sistema(e.to_string()))?;
    if estado.is_success() {
        return serde_json::from_str(&texto).map_err(|e| Error::Sistema(format!("Spotify contestó algo raro: {e}")));
    }
    let error = serde_json::from_str::<ErrorToken>(&texto).map(|e| e.error).unwrap_or_default();
    Err(match error.as_str() {
        "invalid_grant" => Error::Validacion(PERMISO_VENCIDO.into()),
        "invalid_client" => Error::Validacion("Spotify no reconoce el ID del cliente. Revisalo en Ajustes.".into()),
        _ => Error::Sistema(format!("Spotify no dio el permiso ({estado}): {error}")),
    })
}

pub async fn cambiar_codigo(http: &reqwest::Client, cliente_id: &str, codigo: &str, verificador: &str) -> Resultado<Tokens> {
    pedir_token(
        http,
        &[
            ("grant_type", "authorization_code"),
            ("code", codigo),
            ("redirect_uri", REDIRECCION),
            ("client_id", cliente_id),
            ("code_verifier", verificador),
        ],
    )
    .await
}

pub async fn renovar(http: &reqwest::Client, cliente_id: &str, permiso: &str) -> Resultado<Tokens> {
    pedir_token(http, &[("grant_type", "refresh_token"), ("refresh_token", permiso), ("client_id", cliente_id)]).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arma_la_direccion_sin_secreto() {
        let d = direccion_autorizar("0123456789abcdef0123456789abcdef", "desafio", "estado");
        assert!(d.starts_with("https://accounts.spotify.com/authorize?client_id=0123456789abcdef0123456789abcdef&"));
        assert!(d.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A43821%2Fcallback"));
        assert!(d.contains("scope=user-read-playback-state+user-modify-playback-state+user-read-currently-playing"));
        assert!(d.contains("code_challenge_method=S256&code_challenge=desafio"));
        assert!(!d.contains("secret"));
    }
}
