//! Migraciones versionadas.
//!
//! SQLite guarda un número entero libre en el archivo (`PRAGMA user_version`).
//! Lo usamos como "versión del esquema": si vale 0, falta aplicar todo; si vale
//! 1, ya se aplicó la primera, etc. Para cambiar el esquema se AGREGA un
//! archivo nuevo a la lista; nunca se edita uno que ya corrió.

use rusqlite::Connection;

use crate::error::Error;

/// `include_str!` copia el contenido del .sql adentro del ejecutable al
/// compilar, así no hay que distribuir los archivos aparte.
const MIGRACIONES: &[&str] = &[
    include_str!("../../migraciones/001_inicial.sql"),
    include_str!("../../migraciones/002_mensajes_datos.sql"),
    include_str!("../../migraciones/003_cache_externa.sql"),
    include_str!("../../migraciones/004_avisos.sql"),
    include_str!("../../migraciones/005_cambios_archivos.sql"),
    include_str!("../../migraciones/006_temporizadores.sql"),
    include_str!("../../migraciones/007_google_calendar.sql"),
];

/// Si la base es de una Nova más nueva que esta (v0.9): pasa cuando se
/// desarrolla con `tauri dev` (que migra la base) y después se abre la
/// versión instalada, que es más vieja. Devuelve la versión de la base.
/// No se toca nada: esta Nova sigue con lo que conoce y avisa.
pub fn mas_nueva(conexion: &Connection) -> Result<Option<i64>, Error> {
    let actual: i64 = conexion.pragma_query_value(None, "user_version", |fila| fila.get(0))?;
    Ok((actual > MIGRACIONES.len() as i64).then_some(actual))
}

pub fn migrar(conexion: &mut Connection) -> Result<(), Error> {
    // SQLite guarda enteros con signo (i64); lo pasamos a usize para indexar.
    let actual: i64 = conexion.pragma_query_value(None, "user_version", |fila| fila.get(0))?;
    let actual = usize::try_from(actual).unwrap_or(0);

    for (indice, sql) in MIGRACIONES.iter().enumerate().skip(actual) {
        // Cada migración en su transacción: si falla, no queda a medias.
        let tx = conexion.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (indice + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplica_todo_y_es_idempotente() {
        let mut conexion = Connection::open_in_memory().unwrap();
        migrar(&mut conexion).unwrap();
        migrar(&mut conexion).unwrap(); // la segunda vez no hace nada

        let version: i64 = conexion
            .pragma_query_value(None, "user_version", |f| f.get(0))
            .unwrap();
        assert_eq!(version as usize, MIGRACIONES.len());

        let tablas: i64 = conexion
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN
                 ('materias','eventos','eventos_excepciones','responsabilidades','mensajes','preferencias',
                  'cache_externa','pedidos_por_dia')",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(tablas, 8);
    }

    /// Aplica solo las primeras `n` migraciones: una base de una versión vieja.
    fn base_en_version(n: usize) -> Connection {
        let conexion = Connection::open_in_memory().unwrap();
        conexion.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        for sql in &MIGRACIONES[..n] {
            conexion.execute_batch(sql).unwrap();
        }
        conexion.pragma_update(None, "user_version", n as i64).unwrap();
        conexion
    }

    /// v0.9: una base de cualquier versión vieja (v0.2 en adelante) se pone al
    /// día al abrirla con la Nova instalada, sin perder lo que tenía.
    #[test]
    fn una_base_vieja_se_migra_sin_perder_datos() {
        for n in 1..MIGRACIONES.len() {
            let mut c = base_en_version(n);
            c.execute_batch(
                "INSERT INTO materias (id, nombre, color, creado_en) VALUES (1, 'Análisis', 'celeste', '2026-03-01T10:00:00-03:00');
                 INSERT INTO eventos (id, titulo, tipo, inicio, materia_id, creado_en, actualizado_en)
                   VALUES (1, 'Parcial', 'examen', '2026-12-10T09:00:00-03:00', 1, '2026-11-01T10:00:00-03:00', '2026-11-01T10:00:00-03:00');
                 INSERT INTO responsabilidades (id, titulo, evento_id, creado_en, actualizado_en)
                   VALUES (1, 'Estudiar', 1, '2026-11-01T10:00:00-03:00', '2026-11-01T10:00:00-03:00');
                 INSERT INTO mensajes (rol, contenido, creado_en) VALUES ('usuario', 'hola', '2026-11-01T10:00:00-03:00');
                 INSERT INTO preferencias (clave, valor_json) VALUES ('atajo', '\"Ctrl+Shift+Space\"');",
            )
            .unwrap_or_else(|e| panic!("datos en la versión {n}: {e}"));

            migrar(&mut c).unwrap_or_else(|e| panic!("migrar desde la versión {n}: {e}"));

            let version: i64 = c.pragma_query_value(None, "user_version", |f| f.get(0)).unwrap();
            assert_eq!(version as usize, MIGRACIONES.len(), "desde la versión {n}");
            let (titulo, materia): (String, i64) =
                c.query_row("SELECT titulo, materia_id FROM eventos WHERE id = 1", [], |f| Ok((f.get(0)?, f.get(1)?))).unwrap();
            assert_eq!((titulo.as_str(), materia), ("Parcial", 1));
            let vinculada: i64 = c.query_row("SELECT evento_id FROM responsabilidades WHERE id = 1", [], |f| f.get(0)).unwrap();
            assert_eq!(vinculada, 1);
            let atajo: String = c.query_row("SELECT valor_json FROM preferencias WHERE clave = 'atajo'", [], |f| f.get(0)).unwrap();
            assert_eq!(atajo, "\"Ctrl+Shift+Space\"");
            assert!(mas_nueva(&c).unwrap().is_none());
        }
    }

    #[test]
    fn reconoce_una_base_mas_nueva() {
        let mut c = Connection::open_in_memory().unwrap();
        migrar(&mut c).unwrap();
        assert_eq!(mas_nueva(&c).unwrap(), None);
        let futura = MIGRACIONES.len() as i64 + 1;
        c.pragma_update(None, "user_version", futura).unwrap();
        assert_eq!(mas_nueva(&c).unwrap(), Some(futura));
        // Migrar no hace nada ni falla: sigue con lo que conoce.
        migrar(&mut c).unwrap();
        assert_eq!(mas_nueva(&c).unwrap(), Some(futura));
    }
}
