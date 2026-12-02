//! Mediciones de rendimiento (v0.9). Solo con la variable `NOVA_MEDIR=1`:
//! sin ella no se mide nada ni se escribe nada.
//!
//! - **Apertura:** desde que Rust muestra el panel (el atajo, "Oye Nova" o la
//!   bandeja) hasta que el frontend pinta el primer cuadro.
//! - **Cuadros por segundo:** el frontend los cuenta durante la animación de
//!   entrada y con la esfera en reposo, y manda el resumen.
//! - **Tarea de fondo:** cuánto tarda cada vuelta.
//!
//! Todo va al registro (`registro::ARCHIVO`), con "Medición:" adelante.

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static APERTURA: Mutex<Option<Instant>> = Mutex::new(None);

pub fn activa() -> bool {
    static ACTIVA: OnceLock<bool> = OnceLock::new();
    *ACTIVA.get_or_init(|| std::env::var("NOVA_MEDIR").is_ok_and(|v| v == "1"))
}

/// Rust está por mostrar el panel.
pub fn marcar_apertura() {
    if activa() {
        *APERTURA.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }
}

pub fn anotar(texto: &str) {
    if activa() {
        crate::registro!("Medición: {texto}");
    }
}

#[tauri::command]
pub fn medicion_activa() -> bool {
    activa()
}

/// El frontend pintó el primer cuadro con el panel a la vista.
#[tauri::command]
pub fn medicion_pintado() {
    if let Some(desde) = APERTURA.lock().unwrap_or_else(|e| e.into_inner()).take() {
        anotar(&format!("apertura del panel {} ms (hasta el primer cuadro)", desde.elapsed().as_millis()));
    }
}

/// Un resumen que arma el frontend (cuadros por segundo). Se corta largo.
#[tauri::command]
pub fn medicion_anotar(texto: String) {
    anotar(&texto.chars().take(200).collect::<String>());
}
