//! El archivo de respaldo (v0.9): todos tus datos y tus keys en un solo
//! archivo `.nova`, cifrado con una contraseña que elegís al exportar.
//!
//! Cómo está armado el archivo:
//!
//! ```text
//! NOVARESP | formato (1 byte) | sal (16) | nonce (12) | datos cifrados
//! ```
//!
//! - **La clave** sale de la contraseña con Argon2id y la sal (al azar en cada
//!   respaldo). Argon2 es lento a propósito: probar millones de contraseñas
//!   cuesta muchísimo.
//! - **El cifrado** es ChaCha20-Poly1305: además de esconder los datos, detecta
//!   si alguien cambió un solo byte (o si la contraseña está mal) y no deja
//!   leer nada.
//! - **Adentro**, ya descifrado: el largo de la cabecera (4 bytes), la cabecera
//!   en JSON (versión, fecha, keys del llavero) y la base SQLite tal cual.
//!
//! Sin la contraseña no hay forma de abrirlo. Si se olvida, no se recupera.

use std::collections::BTreeMap;

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use serde::{Deserialize, Serialize};

const MAGIA: &[u8; 8] = b"NOVARESP";
pub const FORMATO: u8 = 1;
pub const LARGO_SAL: usize = 16;
pub const LARGO_NONCE: usize = 12;
const LARGO_ENCABEZADO: usize = MAGIA.len() + 1 + LARGO_SAL + LARGO_NONCE;
pub const CONTRASENA_MINIMA: usize = 8;

/// Lo que va adelante de la base, en JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cabecera {
    /// Cuándo se exportó (ISO 8601).
    pub creado_en: String,
    /// Qué Nova lo exportó ("0.9.0").
    pub version_app: String,
    /// La versión del esquema de la base (`PRAGMA user_version`).
    pub version_base: i64,
    /// Las keys y permisos del llavero: cuenta → valor.
    pub llavero: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Contenido {
    pub cabecera: Cabecera,
    /// El archivo de la base SQLite, entero.
    pub base: Vec<u8>,
}

pub fn validar_contrasena(contrasena: &str) -> Result<(), String> {
    if contrasena.chars().count() < CONTRASENA_MINIMA {
        return Err(format!("La contraseña tiene que tener al menos {CONTRASENA_MINIMA} letras."));
    }
    Ok(())
}

/// Cabecera y base en un solo bloque (todavía sin cifrar).
pub fn empaquetar(contenido: &Contenido) -> Result<Vec<u8>, String> {
    let cabecera = serde_json::to_vec(&contenido.cabecera).map_err(|e| e.to_string())?;
    let largo = u32::try_from(cabecera.len()).map_err(|_| "La cabecera es demasiado grande.".to_string())?;
    let mut salida = Vec::with_capacity(4 + cabecera.len() + contenido.base.len());
    salida.extend_from_slice(&largo.to_le_bytes());
    salida.extend_from_slice(&cabecera);
    salida.extend_from_slice(&contenido.base);
    Ok(salida)
}

pub fn desempaquetar(bloque: &[u8]) -> Result<Contenido, String> {
    let danado = || "El respaldo está dañado.".to_string();
    let (largo, resto) = bloque.split_first_chunk::<4>().ok_or_else(danado)?;
    let largo = u32::from_le_bytes(*largo) as usize;
    if resto.len() < largo {
        return Err(danado());
    }
    let (cabecera, base) = resto.split_at(largo);
    let cabecera: Cabecera = serde_json::from_slice(cabecera).map_err(|_| danado())?;
    Ok(Contenido { cabecera, base: base.to_vec() })
}

fn clave(contrasena: &str, sal: &[u8]) -> Result<Key, String> {
    let mut clave = [0u8; 32];
    Argon2::default().hash_password_into(contrasena.as_bytes(), sal, &mut clave).map_err(|e| format!("No pude preparar la clave: {e}"))?;
    Ok(Key::from(clave))
}

/// Cifra el bloque. La sal y el nonce van al azar (los pone quien llama, así
/// esto se puede testear).
pub fn cifrar(bloque: &[u8], contrasena: &str, sal: [u8; LARGO_SAL], nonce: [u8; LARGO_NONCE]) -> Result<Vec<u8>, String> {
    validar_contrasena(contrasena)?;
    let mut archivo = Vec::with_capacity(LARGO_ENCABEZADO + bloque.len() + 16);
    archivo.extend_from_slice(MAGIA);
    archivo.push(FORMATO);
    archivo.extend_from_slice(&sal);
    archivo.extend_from_slice(&nonce);
    // El encabezado va como "datos asociados": no se cifra, pero si alguien lo
    // cambia, descifrar falla.
    let cifrado = ChaCha20Poly1305::new(&clave(contrasena, &sal)?)
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: bloque, aad: &archivo })
        .map_err(|_| "No pude cifrar el respaldo.".to_string())?;
    archivo.extend_from_slice(&cifrado);
    Ok(archivo)
}

pub fn descifrar(archivo: &[u8], contrasena: &str) -> Result<Vec<u8>, String> {
    if archivo.len() < LARGO_ENCABEZADO || &archivo[..MAGIA.len()] != MAGIA {
        return Err("Ese archivo no es un respaldo de Nova.".into());
    }
    if archivo[MAGIA.len()] != FORMATO {
        return Err("Ese respaldo es de una Nova más nueva: actualizá esta primero.".into());
    }
    let (encabezado, cifrado) = archivo.split_at(LARGO_ENCABEZADO);
    let sal = &encabezado[MAGIA.len() + 1..MAGIA.len() + 1 + LARGO_SAL];
    let nonce = &encabezado[MAGIA.len() + 1 + LARGO_SAL..];
    ChaCha20Poly1305::new(&clave(contrasena, sal)?)
        .decrypt(Nonce::from_slice(nonce), Payload { msg: cifrado, aad: encabezado })
        .map_err(|_| "La contraseña no es la correcta (o el archivo está dañado).".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contenido() -> Contenido {
        Contenido {
            cabecera: Cabecera {
                creado_en: "2026-12-02T10:00:00-03:00".into(),
                version_app: "0.9.0".into(),
                version_base: 7,
                llavero: BTreeMap::from([("groq-api-key".into(), "gsk_prueba".into()), ("tavily".into(), "tvly-prueba".into())]),
            },
            base: b"SQLite format 3\0...".to_vec(),
        }
    }

    #[test]
    fn ida_y_vuelta_con_la_contrasena_correcta() {
        let bloque = empaquetar(&contenido()).unwrap();
        let archivo = cifrar(&bloque, "una contraseña larga", [1; LARGO_SAL], [2; LARGO_NONCE]).unwrap();
        // Lo de adentro no se ve en el archivo.
        assert!(!archivo.windows(10).any(|w| w == b"gsk_prueba"));
        assert!(!archivo.windows(6).any(|w| w == b"SQLite"));
        let vuelta = desempaquetar(&descifrar(&archivo, "una contraseña larga").unwrap()).unwrap();
        assert_eq!(vuelta, contenido());
    }

    #[test]
    fn otra_contrasena_o_un_byte_cambiado_no_abren() {
        let archivo = cifrar(&empaquetar(&contenido()).unwrap(), "una contraseña larga", [1; LARGO_SAL], [2; LARGO_NONCE]).unwrap();
        assert!(descifrar(&archivo, "otra contraseña larga").unwrap_err().contains("contraseña"));

        let mut tocado = archivo.clone();
        *tocado.last_mut().unwrap() ^= 1;
        assert!(descifrar(&tocado, "una contraseña larga").is_err());

        // Cambiar la sal del encabezado también rompe todo.
        let mut otra_sal = archivo.clone();
        otra_sal[MAGIA.len() + 1] ^= 1;
        assert!(descifrar(&otra_sal, "una contraseña larga").is_err());
    }

    #[test]
    fn reconoce_lo_que_no_es_un_respaldo() {
        assert!(descifrar(b"hola", "una contraseña larga").unwrap_err().contains("no es un respaldo"));
        let mut futuro = cifrar(b"x", "una contraseña larga", [0; LARGO_SAL], [0; LARGO_NONCE]).unwrap();
        futuro[MAGIA.len()] = FORMATO + 1;
        assert!(descifrar(&futuro, "una contraseña larga").unwrap_err().contains("más nueva"));
        assert!(desempaquetar(&[9, 0, 0, 0, b'{']).is_err());
    }

    #[test]
    fn pide_una_contrasena_de_8_letras() {
        assert!(validar_contrasena("corta").is_err());
        assert!(validar_contrasena("ñandúñandú").is_ok());
        assert!(cifrar(b"x", "corta", [0; LARGO_SAL], [0; LARGO_NONCE]).is_err());
    }
}
