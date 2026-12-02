//! Exportar y cargar todos tus datos (v0.9). El formato y el cifrado están en
//! `dominio/respaldo.rs`; acá va lo que toca el sistema: la base, el llavero
//! y los archivos.
//!
//! - **Exportar:** una copia prolija de la base (`VACUUM INTO`, que no frena a
//!   Nova), las keys del llavero y todo cifrado con tu contraseña.
//! - **Cargar:** descifra, revisa que la base sirva y la copia ENCIMA de la que
//!   está en uso (la API de copia de SQLite, con el candado tomado: nadie la
//!   usa mientras tanto). Después la pone al día (migraciones) y reemplaza las
//!   keys. Al terminar, Nova se reinicia (lo pide la interfaz) para que nada
//!   quede con lo de antes en memoria (el permiso de Google, por ejemplo).

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;

use crate::db::{self, Db};
use crate::dominio::respaldo::{self, Cabecera, Contenido, LARGO_NONCE, LARGO_SAL};
use crate::error::{Error, Resultado};
use crate::llavero;

/// Un respaldo más grande que esto no es de Nova (la base pesa pocos MB).
const TOPE: u64 = 512 * 1024 * 1024;

fn sistema(e: impl std::fmt::Display) -> Error {
    Error::Sistema(e.to_string())
}

/// Un archivo temporal propio (en la carpeta temporal de Windows).
fn temporal(nombre: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nova-{nombre}-{}.db", std::process::id()))
}

/// La base entera, como bytes. `VACUUM INTO` arma una copia compacta y
/// coherente aunque Nova esté escribiendo (con WAL, sin cortar nada).
fn copiar_base(conexion: &Connection) -> Resultado<Vec<u8>> {
    let ruta = temporal("respaldo");
    let _ = std::fs::remove_file(&ruta);
    conexion.execute("VACUUM INTO ?1", [ruta.to_string_lossy()])?;
    let bytes = std::fs::read(&ruta).map_err(sistema);
    let _ = std::fs::remove_file(&ruta);
    bytes
}

pub fn exportar(db: &Db, ruta: &Path, contrasena: &str, version_app: &str) -> Resultado<()> {
    respaldo::validar_contrasena(contrasena).map_err(Error::Validacion)?;
    if !ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("nova")) {
        return Err(Error::Validacion("El respaldo tiene que terminar en .nova.".into()));
    }
    let (base, version_base) = {
        let conexion = db.conexion();
        let version: i64 = conexion.pragma_query_value(None, "user_version", |f| f.get(0))?;
        (copiar_base(&conexion)?, version)
    };
    let contenido = Contenido {
        cabecera: Cabecera {
            creado_en: chrono::Local::now().to_rfc3339(),
            version_app: version_app.into(),
            version_base,
            llavero: llavero::todas()?,
        },
        base,
    };
    let mut sal = [0u8; LARGO_SAL];
    let mut nonce = [0u8; LARGO_NONCE];
    getrandom::fill(&mut sal).and_then(|()| getrandom::fill(&mut nonce)).map_err(sistema)?;
    let bloque = respaldo::empaquetar(&contenido).map_err(Error::Sistema)?;
    let archivo = respaldo::cifrar(&bloque, contrasena, sal, nonce).map_err(Error::Validacion)?;

    // A un temporal al lado y después se renombra: si algo falla a la
    // mitad, no queda un respaldo cortado con el nombre bueno.
    let parcial = ruta.with_extension("nova.parcial");
    std::fs::write(&parcial, archivo).map_err(|e| Error::Sistema(format!("No pude guardar el respaldo: {e}")))?;
    std::fs::rename(&parcial, ruta).map_err(|e| Error::Sistema(format!("No pude guardar el respaldo: {e}")))?;
    crate::registro!("Exporté tus datos a un respaldo ({} keys).", contenido.cabecera.llavero.len());
    Ok(())
}

/// Lo que se cargó, para decirlo en Ajustes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenCarga {
    pub creado_en: String,
    pub eventos: i64,
    pub responsabilidades: i64,
    pub keys: usize,
}

/// Lee y descifra el archivo y revisa que la base sirva. No toca nada.
fn leer(ruta: &Path, contrasena: &str) -> Resultado<Contenido> {
    let tam = std::fs::metadata(ruta).map_err(|_| Error::Validacion("No encuentro ese archivo.".into()))?.len();
    if tam > TOPE {
        return Err(Error::Validacion("Ese archivo no es un respaldo de Nova.".into()));
    }
    let archivo = std::fs::read(ruta).map_err(sistema)?;
    let bloque = respaldo::descifrar(&archivo, contrasena).map_err(Error::Validacion)?;
    respaldo::desempaquetar(&bloque).map_err(Error::Validacion)
}

pub fn cargar(db: &Db, ruta: &Path, contrasena: &str) -> Resultado<ResumenCarga> {
    let contenido = leer(ruta, contrasena)?;

    // La base del respaldo, a un temporal para revisarla antes de usarla.
    let ruta_base = temporal("cargar");
    std::fs::write(&ruta_base, &contenido.base).map_err(sistema)?;
    let resultado = (|| {
        let origen = Connection::open(&ruta_base)?;
        let bien: String = origen.query_row("PRAGMA quick_check", [], |f| f.get(0))?;
        if bien != "ok" {
            return Err(Error::Validacion("La base del respaldo está dañada.".into()));
        }
        if db::mas_nueva(&origen)?.is_some() {
            return Err(Error::Validacion("Ese respaldo es de una Nova más nueva: actualizá esta primero.".into()));
        }

        // Desde acá se reemplaza: la base en uso queda igual a la del respaldo.
        let mut destino = db.conexion();
        rusqlite::backup::Backup::new(&origen, &mut destino)?.run_to_completion(256, std::time::Duration::ZERO, None)?;
        db::migrar(&mut destino)?;
        let contar = |tabla: &str| destino.query_row(&format!("SELECT count(*) FROM {tabla}"), [], |f| f.get::<_, i64>(0));
        Ok((contar("eventos")?, contar("responsabilidades")?))
    })();
    let _ = std::fs::remove_file(&ruta_base);
    let (eventos, responsabilidades) = resultado?;

    // Las keys: se borran las de esta Nova y quedan las del respaldo.
    llavero::borrar_todo();
    for (cuenta, valor) in &contenido.cabecera.llavero {
        llavero::guardar(cuenta, valor)?;
    }
    crate::registro!("Cargué un respaldo del {} ({} keys).", contenido.cabecera.creado_en, contenido.cabecera.llavero.len());
    Ok(ResumenCarga { creado_en: contenido.cabecera.creado_en, eventos, responsabilidades, keys: contenido.cabecera.llavero.len() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exporta una base con datos (sin tocar el llavero) y la carga encima de
    /// otra: queda igual a la primera.
    #[test]
    fn la_base_va_y_vuelve() {
        let origen = db::en_memoria();
        origen
            .execute_batch(
                "INSERT INTO eventos (titulo, tipo, inicio, creado_en, actualizado_en)
                   VALUES ('Parcial de Análisis', 'examen', '2026-12-10T09:00:00-03:00', '2026-11-01T10:00:00-03:00', '2026-11-01T10:00:00-03:00');",
            )
            .unwrap();
        let contenido = Contenido {
            cabecera: Cabecera {
                creado_en: "2026-12-02T10:00:00-03:00".into(),
                version_app: "0.9.0".into(),
                version_base: 7,
                llavero: Default::default(),
            },
            base: copiar_base(&origen).unwrap(),
        };
        let archivo = respaldo::cifrar(&respaldo::empaquetar(&contenido).unwrap(), "contraseña de prueba", [3; LARGO_SAL], [4; LARGO_NONCE]).unwrap();
        let ruta = std::env::temp_dir().join(format!("nova-test-{}.nova", std::process::id()));
        std::fs::write(&ruta, archivo).unwrap();

        // Leer con otra contraseña no toca nada.
        assert!(leer(&ruta, "otra contraseña mala").is_err());

        let leido = leer(&ruta, "contraseña de prueba").unwrap();
        let ruta_base = temporal("test-cargar");
        std::fs::write(&ruta_base, &leido.base).unwrap();
        let base = Connection::open(&ruta_base).unwrap();
        let destino = Db::de_conexion(db::en_memoria());
        {
            let mut d = destino.conexion();
            rusqlite::backup::Backup::new(&base, &mut d).unwrap().run_to_completion(256, std::time::Duration::ZERO, None).unwrap();
        }
        let titulo: String = destino.conexion().query_row("SELECT titulo FROM eventos", [], |f| f.get(0)).unwrap();
        assert_eq!(titulo, "Parcial de Análisis");
        drop(base);
        let _ = std::fs::remove_file(&ruta_base);
        let _ = std::fs::remove_file(&ruta);
    }
}
