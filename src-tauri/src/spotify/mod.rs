//! Spotify (v0.8, SPEC 5.14): poner música, pasar de tema, pausar y saber
//! qué suena, con tu cuenta Premium.
//!
//! - `oauth`: el permiso (PKCE, sin secreto, vuelta a 127.0.0.1:43821).
//! - `api`: la Web API detrás de `ApiSpotify` (con uno de mentira en los tests).
//! - `herramientas`: lo que ve el modelo. Si Spotify falla o no está
//!   conectado, pausar, pasar y "¿qué suena?" van por los controles de
//!   medios de Windows.
//!
//! Lo puro (qué poner, en qué dispositivo, cómo se dice) está en
//! `dominio::musica`.

pub mod api;
pub mod herramientas;
pub mod oauth;

use std::sync::atomic::{AtomicBool, Ordering};

use api::{ApiSpotify, FallaSpotify};
use crate::dominio::musica::{Dispositivo, Reproducible, Resultados, Sonando};
use crate::llavero;

/// La API que usa Nova: la de verdad o una de mentira.
pub enum Reproductor {
    Real(api::ClienteSpotify),
    #[cfg(test)]
    Prueba(api::SpotifyDePrueba),
}

impl ApiSpotify for Reproductor {
    async fn sonando(&self) -> Result<Option<Sonando>, FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.sonando().await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.sonando().await,
        }
    }

    async fn dispositivos(&self) -> Result<Vec<Dispositivo>, FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.dispositivos().await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.dispositivos().await,
        }
    }

    async fn buscar(&self, consulta: &str) -> Result<Resultados, FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.buscar(consulta).await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.buscar(consulta).await,
        }
    }

    async fn reproducir(&self, que: Option<&Reproducible>, dispositivo: Option<&str>) -> Result<(), FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.reproducir(que, dispositivo).await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.reproducir(que, dispositivo).await,
        }
    }

    async fn pausar(&self) -> Result<(), FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.pausar().await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.pausar().await,
        }
    }

    async fn pasar(&self, adelante: bool) -> Result<(), FallaSpotify> {
        match self {
            Reproductor::Real(c) => c.pasar(adelante).await,
            #[cfg(test)]
            Reproductor::Prueba(c) => c.pasar(adelante).await,
        }
    }
}

/// Lo que Tauri guarda de Spotify (dentro del asistente).
pub struct Spotify {
    pub api: Reproductor,
    conectando: AtomicBool,
    cancelar: AtomicBool,
}

impl Spotify {
    pub fn nuevo(api: Reproductor) -> Self {
        Spotify { api, conectando: AtomicBool::new(false), cancelar: AtomicBool::new(false) }
    }

    /// ¿Hay un permiso guardado?
    pub fn listo(&self) -> bool {
        match &self.api {
            Reproductor::Real(_) => conectado(),
            #[cfg(test)]
            Reproductor::Prueba(p) => p.falla != Some(FallaSpotify::SinConectar),
        }
    }

    pub fn cliente(&self) -> Option<&api::ClienteSpotify> {
        match &self.api {
            Reproductor::Real(c) => Some(c),
            #[cfg(test)]
            Reproductor::Prueba(_) => None,
        }
    }

    /// Marca que empezó una conexión. `false` si ya había una.
    pub fn empezar_conexion(&self) -> bool {
        self.cancelar.store(false, Ordering::SeqCst);
        !self.conectando.swap(true, Ordering::SeqCst)
    }

    pub fn terminar_conexion(&self) {
        self.conectando.store(false, Ordering::SeqCst);
    }

    pub fn conectando(&self) -> bool {
        self.conectando.load(Ordering::SeqCst)
    }

    pub fn cancelar_conexion(&self) {
        self.cancelar.store(true, Ordering::SeqCst);
    }

    pub fn cancelado(&self) -> bool {
        self.cancelar.load(Ordering::SeqCst)
    }
}

pub fn conectado() -> bool {
    llavero::leer(oauth::CUENTA_PERMISO).ok().flatten().is_some() && llavero::leer(oauth::CUENTA_CLIENTE_ID).ok().flatten().is_some()
}
