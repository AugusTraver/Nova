//! Registro de errores (v0.9).
//!
//! La versión instalada no tiene consola (`windows_subsystem = "windows"` en
//! `main.rs`): todo lo que se escribía con `eprintln!` se perdía. Ahora se usa
//! `registro!(...)`, que escribe en la consola (si la hay) y en
//! `%LOCALAPPDATA%\com.augustraver.nova\registro\nova.log`.
//!
//! - El archivo rota al pasar 1 MB: el viejo queda como `nova.anterior.log`.
//! - Los pánicos (un hilo que se rompe) también quedan anotados, con el hilo,
//!   el mensaje y el archivo y la línea donde pasó.
//! - En los tests no se llama a `iniciar`, así que solo se escribe en la consola.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Tamaño a partir del cual el archivo se rota.
const TOPE: u64 = 1024 * 1024;
pub const ARCHIVO: &str = "nova.log";
const ANTERIOR: &str = "nova.anterior.log";

struct Archivo {
    carpeta: PathBuf,
    archivo: Option<File>,
    escrito: u64,
}

/// `OnceLock`: se llena una sola vez (al arrancar) y después solo se lee.
static DESTINO: OnceLock<Mutex<Archivo>> = OnceLock::new();

/// Escribe en la consola y en el archivo. Se usa como `eprintln!`.
#[macro_export]
macro_rules! registro {
    ($($arg:tt)*) => {
        $crate::registro::escribir(&format!($($arg)*))
    };
}

/// Abre el archivo y engancha los pánicos. Se llama una vez, en el `setup`.
pub fn iniciar(carpeta: &Path) {
    let _ = std::fs::create_dir_all(carpeta);
    let mut destino = Archivo { carpeta: carpeta.to_path_buf(), archivo: None, escrito: 0 };
    destino.abrir();
    let _ = DESTINO.set(Mutex::new(destino));

    // El gancho de pánico corre en el hilo que se rompió, antes de que se
    // desarme. Después se llama al de siempre (que lo escribe en la consola).
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let hilo = std::thread::current();
        let nombre = hilo.name().unwrap_or("sin nombre");
        let donde = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        escribir_solo_archivo(&format!("PÁNICO en el hilo «{nombre}»: {}{donde}", mensaje_del_panico(info)));
        anterior(info);
    }));
}

/// La carpeta del registro (para "Ver registro de errores" en Ajustes).
pub fn carpeta() -> Option<PathBuf> {
    DESTINO.get().map(|d| d.lock().unwrap_or_else(|e| e.into_inner()).carpeta.clone())
}

pub fn escribir(texto: &str) {
    eprintln!("{texto}");
    escribir_solo_archivo(texto);
}

fn escribir_solo_archivo(texto: &str) {
    let Some(destino) = DESTINO.get() else { return };
    // Si otro hilo entró en pánico con el candado tomado, se sigue igual.
    let mut destino = destino.lock().unwrap_or_else(|e| e.into_inner());
    let linea = format!("{} {texto}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    if destino.escrito + linea.len() as u64 > TOPE {
        destino.rotar();
    }
    if let Some(archivo) = destino.archivo.as_mut()
        && archivo.write_all(linea.as_bytes()).is_ok()
    {
        destino.escrito += linea.len() as u64;
    }
}

impl Archivo {
    fn abrir(&mut self) {
        let ruta = self.carpeta.join(ARCHIVO);
        self.escrito = std::fs::metadata(&ruta).map(|m| m.len()).unwrap_or(0);
        if self.escrito > TOPE {
            self.rotar();
            return;
        }
        self.archivo = OpenOptions::new().create(true).append(true).open(ruta).ok();
    }

    fn rotar(&mut self) {
        self.archivo = None; // se cierra antes de renombrarlo (Windows no deja renombrar uno abierto)
        let _ = std::fs::rename(self.carpeta.join(ARCHIVO), self.carpeta.join(ANTERIOR));
        self.archivo = File::create(self.carpeta.join(ARCHIVO)).ok();
        self.escrito = 0;
    }
}

/// El mensaje de un pánico viene como `&str` o como `String` según cómo se
/// armó (`panic!("fijo")` o `panic!("con {}", algo)`).
fn mensaje_del_panico(info: &std::panic::PanicHookInfo<'_>) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "sin mensaje".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rota_al_pasar_el_tope() {
        let carpeta = std::env::temp_dir().join(format!("nova-registro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&carpeta);
        std::fs::create_dir_all(&carpeta).unwrap();
        std::fs::write(carpeta.join(ARCHIVO), vec![b'x'; TOPE as usize + 10]).unwrap();

        let mut a = Archivo { carpeta: carpeta.clone(), archivo: None, escrito: 0 };
        a.abrir();
        assert_eq!(a.escrito, 0);
        assert!(carpeta.join(ANTERIOR).exists());
        a.archivo.as_mut().unwrap().write_all(b"hola\n").unwrap();
        drop(a);
        assert_eq!(std::fs::read_to_string(carpeta.join(ARCHIVO)).unwrap(), "hola\n");
        let _ = std::fs::remove_dir_all(&carpeta);
    }
}
