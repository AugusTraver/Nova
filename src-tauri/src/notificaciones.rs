//! Las notificaciones de Windows (v0.6). Tocar una abre el panel.
//!
//! Windows solo muestra avisos de programas que tienen un "AppUserModelID"
//! registrado. Desde v0.9 lo registra el instalador: el acceso directo del menú
//! Inicio lleva el identificador de la app (`com.augustraver.nova`), y así el
//! aviso dice "Nova" con su ícono.
//!
//! Sin instalar (`tauri dev`, o el .exe de release corrido a mano) no hay
//! acceso directo, así que se usa el de PowerShell: el aviso sale igual, pero
//! dice "Windows PowerShell" arriba.

use tauri::AppHandle;

use crate::dominio::avisos::Aviso;

/// ¿Con qué nombre sale el aviso? El de Nova solo si está instalada.
#[cfg(windows)]
fn identificador(app: &AppHandle) -> String {
    use tauri_winrt_notification::Toast;

    let instalada = !cfg!(debug_assertions)
        && std::env::var_os("APPDATA")
            .map(|d| std::path::Path::new(&d).join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{}.lnk", app.package_info().name)))
            .is_some_and(|acceso| acceso.exists());
    if instalada { app.config().identifier.clone() } else { Toast::POWERSHELL_APP_ID.to_string() }
}

#[cfg(windows)]
pub fn mostrar(app: &AppHandle, aviso: &Aviso) {
    use tauri_winrt_notification::{Sound, Toast};

    let abrir = app.clone();
    let resultado = Toast::new(&identificador(app))
        .title(&aviso.titulo)
        .text1(&aviso.cuerpo)
        .sound(Some(Sound::Default))
        .on_activated(move |_| {
            crate::ventana::mostrar(&abrir);
            Ok(())
        })
        .show();
    if let Err(e) = resultado {
        crate::registro!("No pude mostrar el aviso «{}»: {e}", aviso.titulo);
    }
}

#[cfg(not(windows))]
pub fn mostrar(_app: &AppHandle, aviso: &Aviso) {
    crate::registro!("Aviso: {} — {}", aviso.titulo, aviso.cuerpo);
}
