//! Arranque con Windows (v0.9).
//!
//! Windows abre al iniciar sesión todo lo que está anotado en
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (la parte del registro
//! de tu usuario: no pide permisos de administrador). Nova se anota ahí como
//! "Nova" con la ruta del .exe y `--inicio`. Arranca oculta, como siempre: la
//! ventana del panel nace invisible y queda en la bandeja.
//!
//! - **El registro es la verdad:** Ajustes lee y escribe directo ahí, así no
//!   hay dos lugares que se contradigan.
//! - **El Administrador de tareas** (pestaña Inicio) puede deshabilitarla sin
//!   borrar el valor: lo anota en `...\Explorer\StartupApproved\Run` con un
//!   primer byte impar. Eso se cuenta como apagado, y prenderla desde Ajustes
//!   borra esa marca.
//! - **Solo en la versión instalada.** En `tauri dev` no se toca nada.
//! - La primera vez que corre instalada, la prende (preferencia
//!   `arranque_decidido`, así si la apagás no vuelve a prenderse sola).
//! - El desinstalador borra los dos valores (`windows/hooks.nsh`).

use std::path::Path;

use rusqlite::Connection;

use crate::repos::preferencias;

pub const NOMBRE: &str = "Nova";
pub const ARGUMENTO: &str = "--inicio";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APROBADO: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const DECIDIDO: &str = "arranque_decidido";

/// ¿Es la versión instalada? (la de release; en `tauri dev` no).
pub const fn es_instalada() -> bool {
    !cfg!(debug_assertions)
}

/// Lo que se anota en el registro: la ruta entre comillas (puede tener
/// espacios) y el argumento.
pub fn comando(exe: &Path) -> String {
    format!("\"{}\" {ARGUMENTO}", exe.display())
}

/// La marca del Administrador de tareas: sin marca, habilitada; con marca, el
/// primer byte par es habilitada (02) e impar, deshabilitada (03).
pub fn aprobado(marca: Option<&[u8]>) -> bool {
    marca.and_then(|b| b.first()).is_none_or(|primero| primero % 2 == 0)
}

/// ¿Arranca con Windows?
pub fn activo() -> bool {
    win::leer_texto(RUN, NOMBRE).is_some() && aprobado(win::leer_binario(APROBADO, NOMBRE).as_deref())
}

pub fn cambiar(conexion: &Connection, activo: bool) -> Result<(), String> {
    if !es_instalada() {
        return Err("Solo se puede en la versión instalada.".into());
    }
    if activo {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        win::escribir_texto(RUN, NOMBRE, &comando(&exe))?;
        win::borrar(APROBADO, NOMBRE)?;
    } else {
        win::borrar(RUN, NOMBRE)?;
        win::borrar(APROBADO, NOMBRE)?;
    }
    let _ = preferencias::guardar(conexion, DECIDIDO, &true);
    Ok(())
}

/// Al arrancar Nova. La primera vez instalada, se anota para arrancar con
/// Windows. Si ya estaba anotada con otra ruta (se reinstaló en otro lado),
/// corrige la ruta.
pub fn al_arrancar(conexion: &Connection) {
    if !es_instalada() {
        return;
    }
    let decidido = preferencias::leer::<bool>(conexion, DECIDIDO).ok().flatten().unwrap_or(false);
    if !decidido {
        match cambiar(conexion, true) {
            Ok(()) => crate::registro!("Nova va a arrancar con Windows (se cambia en Ajustes > General)."),
            Err(e) => crate::registro!("No pude anotar a Nova para arrancar con Windows: {e}"),
        }
        return;
    }
    if let (Some(anotado), Ok(exe)) = (win::leer_texto(RUN, NOMBRE), std::env::current_exe())
        && anotado != comando(&exe)
        && let Err(e) = win::escribir_texto(RUN, NOMBRE, &comando(&exe))
    {
        crate::registro!("No pude corregir la ruta del arranque con Windows: {e}");
    }
}

/// El registro de Windows, con las funciones de bajo nivel (`windows-sys`).
/// Los textos van en UTF-16 terminados en cero, que es lo que pide Windows.
#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };

    fn ancho(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// Lee un valor: primero se pregunta el tamaño y después se lee.
    fn leer(clave: &str, valor: &str, tipo: u32) -> Option<Vec<u8>> {
        let (clave, valor) = (ancho(clave), ancho(valor));
        let mut tam: u32 = 0;
        // SAFETY: punteros a textos terminados en cero que viven durante la llamada.
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, clave.as_ptr(), valor.as_ptr(), tipo, null_mut(), null_mut(), &mut tam) };
        if r != ERROR_SUCCESS {
            return None;
        }
        let mut datos = vec![0u8; tam as usize];
        // SAFETY: `datos` tiene `tam` bytes, que es lo que Windows dijo que necesita.
        let r = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, clave.as_ptr(), valor.as_ptr(), tipo, null_mut(), datos.as_mut_ptr().cast::<c_void>(), &mut tam)
        };
        if r != ERROR_SUCCESS {
            return None;
        }
        datos.truncate(tam as usize);
        Some(datos)
    }

    pub fn leer_texto(clave: &str, valor: &str) -> Option<String> {
        let datos = leer(clave, valor, RRF_RT_REG_SZ)?;
        let unidades: Vec<u16> = datos.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).take_while(|&u| u != 0).collect();
        Some(String::from_utf16_lossy(&unidades))
    }

    pub fn leer_binario(clave: &str, valor: &str) -> Option<Vec<u8>> {
        leer(clave, valor, RRF_RT_REG_BINARY)
    }

    pub fn escribir_texto(clave: &str, valor: &str, texto: &str) -> Result<(), String> {
        let (c, v, datos) = (ancho(clave), ancho(valor), ancho(texto));
        // SAFETY: los tres textos viven durante la llamada; el tamaño va en bytes, con el cero final.
        let r = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), REG_SZ, datos.as_ptr().cast::<c_void>(), (datos.len() * 2) as u32)
        };
        if r == ERROR_SUCCESS { Ok(()) } else { Err(format!("el registro de Windows dijo {r}")) }
    }

    /// Borra un valor. Que no exista no es un error.
    pub fn borrar(clave: &str, valor: &str) -> Result<(), String> {
        let (c, v) = (ancho(clave), ancho(valor));
        // SAFETY: textos terminados en cero que viven durante la llamada.
        let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr()) };
        if r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND { Ok(()) } else { Err(format!("el registro de Windows dijo {r}")) }
    }

    /// Solo para el test: borra la clave de prueba entera.
    #[cfg(test)]
    pub fn borrar_clave(clave: &str) {
        let c = ancho(clave);
        // SAFETY: texto terminado en cero que vive durante la llamada.
        unsafe { windows_sys::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, c.as_ptr()) };
    }
}

#[cfg(not(windows))]
mod win {
    pub fn leer_texto(_: &str, _: &str) -> Option<String> {
        None
    }
    pub fn leer_binario(_: &str, _: &str) -> Option<Vec<u8>> {
        None
    }
    pub fn escribir_texto(_: &str, _: &str, _: &str) -> Result<(), String> {
        Err("solo en Windows".into())
    }
    pub fn borrar(_: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arma_el_comando_con_comillas() {
        let exe = Path::new(r"C:\Users\Augusto\AppData\Local\Nova\nova.exe");
        assert_eq!(comando(exe), r#""C:\Users\Augusto\AppData\Local\Nova\nova.exe" --inicio"#);
    }

    #[test]
    fn entiende_la_marca_del_administrador_de_tareas() {
        assert!(aprobado(None));
        assert!(aprobado(Some(&[])));
        assert!(aprobado(Some(&[2, 0, 0, 0])));
        assert!(!aprobado(Some(&[3, 0, 0, 0])));
    }

    /// En desarrollo no se toca el inicio de Windows.
    #[test]
    fn en_desarrollo_no_toca_nada() {
        assert!(!es_instalada());
        let c = crate::db::en_memoria();
        assert!(cambiar(&c, true).is_err());
        al_arrancar(&c);
        assert_eq!(preferencias::leer::<bool>(&c, DECIDIDO).unwrap(), None);
    }

    /// Escribe, lee y borra un valor de prueba en tu registro (no el de Nova).
    #[cfg(windows)]
    #[test]
    fn lee_y_escribe_el_registro() {
        let clave = r"Software\NovaPruebas";
        win::escribir_texto(clave, "valor", r#""C:\Program Files\x.exe" --inicio"#).unwrap();
        assert_eq!(win::leer_texto(clave, "valor").as_deref(), Some(r#""C:\Program Files\x.exe" --inicio"#));
        win::borrar(clave, "valor").unwrap();
        assert_eq!(win::leer_texto(clave, "valor"), None);
        win::borrar(clave, "valor").unwrap(); // borrar lo que no está no falla
        win::borrar_clave(clave);
    }
}
