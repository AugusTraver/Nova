//! Secretos (API keys) en el llavero del sistema. En Windows es el
//! Administrador de credenciales: la key queda cifrada con tu usuario de
//! Windows y nunca en un archivo de Nova ni en el repo.
//!
//! El frontend nunca recibe la key: solo sabe si hay una guardada.

use std::sync::Once;

use crate::error::{Error, Resultado};

const SERVICIO: &str = "com.nova.app";

/// Elige el almacén una sola vez (`Once` garantiza que no se repita aunque
/// lo llamen dos hilos a la vez).
fn preparar() {
    static INICIO: Once = Once::new();
    INICIO.call_once(|| {
        #[cfg(windows)]
        match windows_native_keyring_store::Store::new() {
            Ok(almacen) => keyring_core::set_default_store(almacen),
            Err(e) => crate::registro!("No se pudo abrir el llavero de Windows: {e}"),
        }
    });
}

fn entrada(cuenta: &str) -> Resultado<keyring_core::Entry> {
    preparar();
    keyring_core::Entry::new(SERVICIO, cuenta).map_err(error_llavero)
}

fn error_llavero(e: keyring_core::Error) -> Error {
    Error::Sistema(format!("No pude usar el llavero del sistema: {e}"))
}

pub fn leer(cuenta: &str) -> Resultado<Option<String>> {
    match entrada(cuenta)?.get_password() {
        Ok(valor) => Ok(Some(valor)),
        Err(keyring_core::Error::NoEntry) => Ok(None),
        Err(e) => Err(error_llavero(e)),
    }
}

pub fn guardar(cuenta: &str, valor: &str) -> Resultado<()> {
    entrada(cuenta)?.set_password(valor).map_err(error_llavero)
}

pub fn borrar(cuenta: &str) -> Resultado<()> {
    match entrada(cuenta)?.delete_credential() {
        Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
        Err(e) => Err(error_llavero(e)),
    }
}

/// v0.9: borra todas las keys de Nova (las que terminan en `.com.nova.app`).
/// Lo usa el desinstalador cuando tildás "borrar datos"
/// (`nova.exe --borrar-llavero`). Devuelve cuántas borró.
pub fn borrar_todo() -> usize {
    preparar();
    let patron = format!(r"\.{}$", SERVICIO.replace('.', r"\."));
    let busqueda = std::collections::HashMap::from([("pattern", patron.as_str())]);
    let Ok(entradas) = keyring_core::Entry::search(&busqueda) else { return 0 };
    entradas.iter().filter(|e| e.delete_credential().is_ok()).count()
}

/// v0.9 (respaldo): todas las keys de Nova, cuenta → valor.
pub fn todas() -> Resultado<std::collections::BTreeMap<String, String>> {
    preparar();
    let patron = format!(r"\.{}$", SERVICIO.replace('.', r"\."));
    let busqueda = std::collections::HashMap::from([("pattern", patron.as_str())]);
    let entradas = keyring_core::Entry::search(&busqueda).map_err(error_llavero)?;
    let mut todas = std::collections::BTreeMap::new();
    for entrada in entradas {
        let Some((servicio, usuario)) = entrada.get_specifiers() else { continue };
        let Some(cuenta) = cuenta_de_nova(&servicio, &usuario) else { continue };
        match entrada.get_password() {
            Ok(valor) => {
                todas.insert(cuenta, valor);
            }
            Err(e) => crate::registro!("No pude leer la key «{cuenta}» para el respaldo: {e}"),
        }
    }
    Ok(todas)
}

/// De lo que devuelve la búsqueda del llavero, la cuenta de Nova (o nada si
/// no es de Nova). Windows guarda cada key como `cuenta.com.nova.app`, y la
/// librería lo parte en el ÚLTIMO punto: para ella el "servicio" es `app` y
/// el "usuario", `groq-api-key.com.nova`. Por eso se vuelve a armar el nombre
/// entero y se le saca `.com.nova.app` del final. (v0.9: antes se comparaba el
/// servicio con `com.nova.app` y el respaldo salía sin keys.)
fn cuenta_de_nova(servicio: &str, usuario: &str) -> Option<String> {
    let nombre = format!("{usuario}.{servicio}");
    let cuenta = nombre.strip_suffix(&format!(".{SERVICIO}"))?;
    (!cuenta.is_empty()).then(|| cuenta.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saca_la_cuenta_aunque_la_libreria_parta_en_el_ultimo_punto() {
        // Así lo devuelve la búsqueda de verdad.
        assert_eq!(cuenta_de_nova("app", "groq-api-key.com.nova").as_deref(), Some("groq-api-key"));
        assert_eq!(cuenta_de_nova("app", "google_permiso.com.nova").as_deref(), Some("google_permiso"));
        // Y si algún día la parte bien, también.
        assert_eq!(cuenta_de_nova("com.nova.app", "tavily").as_deref(), Some("tavily"));
        // Lo que no es de Nova, no.
        assert_eq!(cuenta_de_nova("app", "algo.com.otra"), None);
        assert_eq!(cuenta_de_nova("app", "com.nova"), None);
    }

    /// En esta compu (solo lee): qué cuentas de Nova hay en el llavero. Muestra
    /// los nombres, nunca los valores.
    #[test]
    #[ignore]
    fn lista_las_cuentas_de_esta_compu() {
        let todas = todas().unwrap();
        println!("{} keys: {:?}", todas.len(), todas.keys().collect::<Vec<_>>());
        assert!(!todas.is_empty());
    }
}
