//! Lo que se le pregunta a Windows sobre la compu (v0.8): procesos, memoria
//! y disco con `sysinfo`, la batería con `GetSystemPowerStatus` (`sysinfo`
//! no la trae) y cerrar un programa como si tocaras la X de sus ventanas.

use std::sync::Mutex;
use std::time::Duration;

use sysinfo::{CpuRefreshKind, Disks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::dominio::estado_compu::{Bateria, Disco, Medicion, ProcesoCrudo, ResumenCompu};

/// Cuánto se espera entre las dos lecturas: el uso del procesador sale de
/// cuánto avanzó cada proceso en ese rato.
const ENTRE_LECTURAS: Duration = Duration::from_millis(500);

fn que_leer() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet)
}

fn sistema() -> Result<System, String> {
    System::new().map_err(|e| format!("Windows no me dejó mirar los programas: {e}"))
}

/// Una foto de la compu. Tarda unos 0,7 segundos (ver `ENTRE_LECTURAS`).
pub fn medir() -> Result<Medicion, String> {
    let mut sistema = sistema()?;
    // Sin la lista de procesadores, `sysinfo` calcula el uso de cada proceso
    // como 0 (lo multiplica por cuántos núcleos conoce).
    sistema.refresh_cpu_list(CpuRefreshKind::nothing());
    // Tres lecturas: la primera de cada proceso no guarda nada (sysinfo
    // espera un mínimo entre cálculos), la segunda deja la base y la tercera
    // mide de verdad lo que pasó en `ENTRE_LECTURAS`.
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, que_leer());
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, que_leer());
    std::thread::sleep(ENTRE_LECTURAS.max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL));
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, que_leer());
    sistema.refresh_memory();
    // `sysinfo` da el uso de cada proceso sobre un núcleo: se pasa al total.
    let nucleos = sistema.cpus().len().max(1) as f32;
    let procesos = sistema
        .processes()
        .values()
        .map(|p| ProcesoCrudo {
            pid: p.pid().as_u32(),
            padre: p.parent().map(|x| x.as_u32()),
            nombre: p.name().to_string_lossy().into_owned(),
            ruta: p.exe().map(|r| r.display().to_string()),
            cpu: p.cpu_usage() / nucleos,
            memoria: p.memory(),
        })
        .collect();
    // Sin el disco igual sirve el resto.
    let disco = Disks::new_with_refreshed_list().ok().and_then(|discos| {
        discos
            .iter()
            .find(|d| d.mount_point().to_string_lossy().to_uppercase().starts_with("C:"))
            .map(|d| Disco { libre: d.available_space(), total: d.total_space() })
    });
    Ok(Medicion { procesos, memoria_total: sistema.total_memory(), memoria_usada: sistema.used_memory(), disco, bateria: bateria() })
}

/// El `System` de la isla queda guardado entre vueltas: así el uso del
/// procesador sale de lo que pasó desde la vuelta anterior, sin esperar.
/// (`static` + `Mutex`: una sola variable para toda la app, y el candado
/// evita que dos llamadas la toquen a la vez.)
static SISTEMA_ISLA: Mutex<Option<System>> = Mutex::new(None);

/// Lo liviano para la isla del panel (v0.9.1): procesador, memoria y
/// batería. No recorre los procesos, así que es instantáneo. La primera
/// vuelta da el procesador en 0 (todavía no hay con qué comparar).
pub fn resumen() -> Result<ResumenCompu, String> {
    // Si otro hilo se rompió con el candado tomado, se sigue igual (`into_inner`).
    let mut guardado = SISTEMA_ISLA.lock().unwrap_or_else(|e| e.into_inner());
    let s = match guardado.take() {
        Some(s) => s,
        None => sistema()?,
    };
    // `insert` lo vuelve a guardar y devuelve una referencia para usarlo.
    let s = guardado.insert(s);
    s.refresh_cpu_usage();
    s.refresh_memory();
    let total = s.total_memory();
    let memoria = if total == 0 { 0.0 } else { s.used_memory() as f32 * 100.0 / total as f32 };
    Ok(ResumenCompu { cpu: s.global_cpu_usage().clamp(0.0, 100.0), memoria, bateria: bateria() })
}

/// `None` si no tiene batería (una de escritorio).
#[cfg(windows)]
fn bateria() -> Option<Bateria> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    // SAFETY: Windows llena la estructura que le pasamos.
    let estado = unsafe {
        let mut estado: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut estado) == 0 {
            return None;
        }
        estado
    };
    // 128 = "no hay batería"; 255 en el porcentaje = "no se sabe".
    if estado.BatteryFlag & 128 != 0 || estado.BatteryLifePercent > 100 {
        return None;
    }
    Some(Bateria { porcentaje: estado.BatteryLifePercent, enchufada: estado.ACLineStatus == 1 })
}

#[cfg(not(windows))]
fn bateria() -> Option<Bateria> {
    None
}

/// Le pide a cada ventana de esos procesos que se cierre (`WM_CLOSE`, lo
/// mismo que la X): si hay algo sin guardar, el programa pregunta. No mata
/// nada a la fuerza. Devuelve si se cerró en unos segundos.
#[cfg(windows)]
pub fn cerrar(pids: &[u32]) -> Result<bool, String> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };

    struct Busqueda<'a> {
        pids: &'a [u32],
        ventanas: Vec<(HWND, u32)>,
    }

    // Windows llama a esta función por cada ventana de primer nivel.
    // `extern "system"` es la forma de llamar que usa Windows.
    unsafe extern "system" fn una(ventana: HWND, datos: LPARAM) -> i32 {
        // SAFETY: `datos` es el puntero a `Busqueda` que pasamos abajo y vive
        // mientras dura `EnumWindows`.
        let busqueda = unsafe { &mut *(datos as *mut Busqueda) };
        let mut pid = 0u32;
        // SAFETY: llamadas simples sobre una ventana que nos dio Windows.
        unsafe {
            GetWindowThreadProcessId(ventana, &mut pid);
            // Solo las visibles y sin dueño (no los cuadros de diálogo).
            if busqueda.pids.contains(&pid) && IsWindowVisible(ventana) != 0 && GetWindow(ventana, GW_OWNER).is_null() {
                busqueda.ventanas.push((ventana, pid));
            }
        }
        1 // seguir con la próxima
    }

    let mut busqueda = Busqueda { pids, ventanas: Vec::new() };
    // SAFETY: el puntero a `busqueda` vale durante toda la llamada.
    unsafe { EnumWindows(Some(una), &mut busqueda as *mut Busqueda as LPARAM) };
    if busqueda.ventanas.is_empty() {
        return Err("Ese programa no tiene una ventana que pueda cerrar.".into());
    }
    for (ventana, _) in &busqueda.ventanas {
        // SAFETY: mandar un mensaje a una ventana no toca nuestra memoria.
        unsafe { PostMessageW(*ventana, WM_CLOSE, 0, 0) };
    }
    // Espera hasta 4 segundos a que se cierren los que tenían ventana.
    let con_ventana: Vec<sysinfo::Pid> = busqueda.ventanas.iter().map(|(_, pid)| sysinfo::Pid::from_u32(*pid)).collect();
    let mut sistema = sistema()?;
    for _ in 0..8 {
        std::thread::sleep(Duration::from_millis(500));
        sistema.refresh_processes_specifics(ProcessesToUpdate::Some(&con_ventana), true, ProcessRefreshKind::nothing());
        if con_ventana.iter().all(|pid| sistema.process(*pid).is_none()) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(not(windows))]
pub fn cerrar(_pids: &[u32]) -> Result<bool, String> {
    Err("Solo en Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mira la compu de verdad (no cierra nada):
    /// `cargo test mide_esta_compu -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn mide_esta_compu() {
        let m = medir().unwrap();
        let programas = crate::dominio::estado_compu::agrupar(&m.procesos, std::process::id());
        println!("{}", crate::dominio::estado_compu::para_el_modelo(&m, &programas));
        assert!(m.memoria_total > 0 && !m.procesos.is_empty());
    }

    /// Lo de la isla: rápido y siempre entre 0 y 100 (solo lee la compu).
    #[test]
    fn resumen_liviano_da_porcentajes() {
        let inicio = std::time::Instant::now();
        let primero = resumen().unwrap();
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        let segundo = resumen().unwrap();
        for r in [primero, segundo] {
            assert!((0.0..=100.0).contains(&r.cpu) && r.memoria > 0.0 && r.memoria <= 100.0);
        }
        // La primera vez Windows tarda un poco en armar el sistema.
        assert!(inicio.elapsed() < std::time::Duration::from_secs(5));
    }
}
