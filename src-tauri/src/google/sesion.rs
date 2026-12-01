//! El permiso corto de Google (dura una hora), compartido por Calendar y
//! Gmail (v0.8): los dos usan la misma conexión y el mismo permiso.
//!
//! Va en un `Arc` (un puntero compartido que cuenta cuántos lo usan): así
//! el cliente de Calendar y el de Gmail tienen la misma sesión sin copiarla.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::calendario::Falla;
use super::oauth::{self, Cliente};
use crate::error::Error;
use crate::llavero;

pub struct Sesion {
    http: reqwest::Client,
    acceso: Mutex<Option<(String, Instant)>>,
}

impl Sesion {
    pub fn nueva() -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("Nova/0.8 (app de escritorio personal)")
            .build()
            .map_err(|e| Error::Sistema(format!("No pude preparar la conexión: {e}")))?;
        Ok(Sesion { http, acceso: Mutex::new(None) })
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// Guarda un permiso corto recién conseguido (al conectar).
    pub fn recordar_acceso(&self, token: String, dura_segundos: u64) {
        let vence = Instant::now() + Duration::from_secs(dura_segundos.saturating_sub(60));
        *self.acceso.lock().unwrap_or_else(|e| e.into_inner()) = Some((token, vence));
    }

    pub fn olvidar_acceso(&self) {
        *self.acceso.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// El permiso corto: el que está en memoria o uno nuevo.
    pub async fn acceso(&self) -> Result<String, Falla> {
        if let Some((token, vence)) = self.acceso.lock().unwrap_or_else(|e| e.into_inner()).clone()
            && Instant::now() < vence
        {
            return Ok(token);
        }
        let sin_conectar = || Falla::Permiso("Google no está conectado: conectalo en Ajustes > Conexiones.".into());
        let cliente = Cliente::del_llavero().map_err(|e| Falla::Otra(e.to_string()))?.ok_or_else(sin_conectar)?;
        let permiso = llavero::leer(oauth::CUENTA_PERMISO).map_err(|e| Falla::Otra(e.to_string()))?.ok_or_else(sin_conectar)?;
        let tokens = oauth::renovar(&self.http, &cliente, &permiso).await.map_err(|e| match e {
            Error::Validacion(m) => Falla::Permiso(m),
            // Sin internet no se puede renovar: se reintenta más tarde.
            otro => Falla::SinRed(otro.to_string()),
        })?;
        self.recordar_acceso(tokens.access_token.clone(), tokens.expires_in.max(120));
        Ok(tokens.access_token)
    }
}
