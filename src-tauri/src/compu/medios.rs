//! "¿Qué suena?" desde los controles de medios de Windows (v0.8): lo mismo
//! que muestra Windows al subir el volumen (Spotify, Chrome, el reproductor…).
//! Sirve cuando Spotify no está conectado o la API falla.

use crate::dominio::musica::{Sonando, nombre_de_app};

/// `Ok(None)` si no hay nada reproduciéndose ni en pausa.
#[cfg(windows)]
pub fn que_suena() -> Result<Option<Sonando>, String> {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Sesiones,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Estado,
    };
    let error = |e: windows::core::Error| format!("Windows no me dijo qué suena: {}", e.message());
    // `RequestAsync` devuelve una operación de Windows; `get` espera el resultado.
    let sesiones = Sesiones::RequestAsync().and_then(|o| o.get()).map_err(error)?;
    // Sin ninguna sesión, Windows devuelve un error: no suena nada.
    let Ok(sesion) = sesiones.GetCurrentSession() else { return Ok(None) };
    let datos = sesion.TryGetMediaPropertiesAsync().and_then(|o| o.get()).map_err(error)?;
    let titulo = datos.Title().map(|t| t.to_string()).unwrap_or_default();
    if titulo.trim().is_empty() {
        return Ok(None);
    }
    let artista = datos.Artist().map(|a| a.to_string()).unwrap_or_default();
    let sonando = sesion.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).map(|e| e == Estado::Playing).unwrap_or(false);
    let donde = sesion.SourceAppUserModelId().ok().and_then(|id| nombre_de_app(&id.to_string()));
    Ok(Some(Sonando {
        titulo,
        artistas: if artista.trim().is_empty() { vec![] } else { vec![artista] },
        sonando,
        donde,
    }))
}

#[cfg(not(windows))]
pub fn que_suena() -> Result<Option<Sonando>, String> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    /// Lee lo que está sonando en esta compu (no toca nada):
    /// `cargo test lee_que_suena_en_windows -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn lee_que_suena_en_windows() {
        println!("{:?}", super::que_suena());
    }
}
