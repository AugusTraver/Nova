//! El estado de la compu (v0.8, SPEC 5.13): lo puro. Agrupar los procesos
//! por programa, qué no se puede cerrar nunca, qué se le pasa al modelo y a
//! qué programa se refiere "cerrá Chrome" o "cerrá el que más consume".

use std::collections::HashSet;

use serde_json::{Value, json};

use super::lenguaje::normalizar;

/// Un proceso como lo da Windows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProcesoCrudo {
    pub pid: u32,
    pub padre: Option<u32>,
    /// El nombre del ejecutable ("chrome.exe").
    pub nombre: String,
    pub ruta: Option<String>,
    /// Porcentaje del procesador entero (no de un núcleo).
    pub cpu: f32,
    /// Bytes de memoria.
    pub memoria: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disco {
    pub libre: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Bateria {
    pub porcentaje: u8,
    pub enchufada: bool,
}

/// Lo poco que muestra la isla del panel (v0.9.1): sin la lista de procesos.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct ResumenCompu {
    /// Uso del procesador entero, de 0 a 100.
    pub cpu: f32,
    /// Memoria usada, de 0 a 100.
    pub memoria: f32,
    pub bateria: Option<Bateria>,
}

/// Una foto de la compu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Medicion {
    pub procesos: Vec<ProcesoCrudo>,
    pub memoria_total: u64,
    pub memoria_usada: u64,
    /// El disco de Windows (C:).
    pub disco: Option<Disco>,
    /// `None` en una de escritorio.
    pub bateria: Option<Bateria>,
}

/// Todos los procesos de un mismo programa juntos (Chrome abre veinte).
#[derive(Debug, Clone, PartialEq)]
pub struct ProgramaEnUso {
    /// Cómo se dice ("Chrome", "Visual Studio Code").
    pub nombre: String,
    /// El ejecutable, en minúsculas ("chrome.exe").
    pub exe: String,
    pub pids: Vec<u32>,
    pub cpu: f32,
    pub memoria: u64,
    /// De Windows, del sistema o de Nova: no se ofrece cerrarlo.
    pub protegido: bool,
}

/// Procesos de Windows que nunca se cierran (aunque consuman).
const DE_WINDOWS: [&str; 40] = [
    "system", "system idle process", "registry", "memory compression", "secure system", "smss.exe", "csrss.exe",
    "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "lsaiso.exe", "svchost.exe", "dwm.exe", "explorer.exe",
    "fontdrvhost.exe", "sihost.exe", "ctfmon.exe", "taskhostw.exe", "runtimebroker.exe", "searchhost.exe",
    "searchindexer.exe", "searchui.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "textinputhost.exe",
    "audiodg.exe", "conhost.exe", "spoolsv.exe", "msmpeng.exe", "nissrv.exe", "securityhealthservice.exe",
    "securityhealthsystray.exe", "wudfhost.exe", "dllhost.exe", "wmiprvse.exe", "taskmgr.exe", "lockapp.exe",
    "applicationframehost.exe", "systemsettings.exe",
];

/// Los de Nova (y los que usa para la voz y la ventana).
const DE_NOVA: [&str; 4] = ["nova.exe", "msedgewebview2.exe", "whisper-server.exe", "piper.exe"];

/// Nova, sus hijos (Whisper, Piper, la ventana) y quienes la abrieron
/// (en desarrollo, la terminal y `cargo`): cerrar cualquiera la tira.
pub fn familia_de(propio: u32, procesos: &[ProcesoCrudo]) -> HashSet<u32> {
    let mut familia: HashSet<u32> = HashSet::from([propio]);
    // Los de arriba.
    let mut actual = propio;
    for _ in 0..16 {
        match procesos.iter().find(|p| p.pid == actual).and_then(|p| p.padre) {
            Some(padre) if padre != 0 && familia.insert(padre) => actual = padre,
            _ => break,
        }
    }
    // Los de abajo (hijos de hijos también). Solo desde Nova, no desde la
    // terminal: si no, los hermanos de Nova quedarían protegidos.
    let mut abajo: HashSet<u32> = HashSet::from([propio]);
    loop {
        let nuevos: Vec<u32> = procesos
            .iter()
            .filter(|p| p.padre.is_some_and(|padre| abajo.contains(&padre)) && !abajo.contains(&p.pid))
            .map(|p| p.pid)
            .collect();
        if nuevos.is_empty() {
            break;
        }
        abajo.extend(nuevos);
    }
    familia.extend(abajo);
    familia
}

pub fn es_de_windows(p: &ProcesoCrudo) -> bool {
    let nombre = p.nombre.to_lowercase();
    let en_windows = p.ruta.as_deref().is_some_and(|r| {
        let r = r.to_lowercase().replace('/', "\\");
        r.starts_with("c:\\windows\\") || r.contains("\\windows\\system32\\")
    });
    p.pid <= 4 || DE_WINDOWS.contains(&nombre.as_str()) || en_windows
}

/// Cómo se nombra un programa en voz alta.
pub fn nombre_lindo(exe: &str) -> String {
    let base = exe.to_lowercase();
    let base = base.strip_suffix(".exe").unwrap_or(&base);
    let conocido = match base {
        "chrome" => "Chrome",
        "msedge" => "Edge",
        "firefox" => "Firefox",
        "opera" | "opera_gx" => "Opera",
        "brave" => "Brave",
        "code" => "Visual Studio Code",
        "devenv" => "Visual Studio",
        "idea64" => "IntelliJ",
        "spotify" => "Spotify",
        "discord" => "Discord",
        "steam" | "steamwebhelper" => "Steam",
        "ms-teams" | "teams" => "Teams",
        "whatsapp" => "WhatsApp",
        "winword" => "Word",
        "excel" => "Excel",
        "powerpnt" => "PowerPoint",
        "obs64" => "OBS",
        "explorer" => "el Explorador",
        "msedgewebview2" => "WebView2",
        "javaw" | "java" => "Java",
        "node" => "Node",
        _ => "",
    };
    if !conocido.is_empty() {
        return conocido.into();
    }
    let mut letras = base.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => exe.into(),
    }
}

/// Junta los procesos por ejecutable. Los de Windows y los de Nova quedan
/// marcados como protegidos.
pub fn agrupar(procesos: &[ProcesoCrudo], propio: u32) -> Vec<ProgramaEnUso> {
    let familia = familia_de(propio, procesos);
    let mut programas: Vec<ProgramaEnUso> = Vec::new();
    for p in procesos {
        let exe = p.nombre.to_lowercase();
        if exe.is_empty() {
            continue;
        }
        let protegido = es_de_windows(p) || familia.contains(&p.pid) || DE_NOVA.contains(&exe.as_str());
        match programas.iter_mut().find(|g| g.exe == exe) {
            Some(g) => {
                g.pids.push(p.pid);
                g.cpu += p.cpu;
                g.memoria += p.memoria;
                g.protegido |= protegido;
            }
            None => programas.push(ProgramaEnUso {
                nombre: nombre_lindo(&exe),
                exe,
                pids: vec![p.pid],
                cpu: p.cpu,
                memoria: p.memoria,
                protegido,
            }),
        }
    }
    programas
}

fn por_cpu(programas: &[ProgramaEnUso]) -> Vec<&ProgramaEnUso> {
    let mut v: Vec<&ProgramaEnUso> = programas.iter().filter(|p| p.exe != "system idle process").collect();
    v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memoria.cmp(&a.memoria)));
    v
}

fn por_memoria(programas: &[ProgramaEnUso]) -> Vec<&ProgramaEnUso> {
    let mut v: Vec<&ProgramaEnUso> = programas.iter().collect();
    v.sort_by(|a, b| b.memoria.cmp(&a.memoria));
    v
}

/// "2,1 GB" o "350 MB".
pub fn tamano(bytes: u64) -> String {
    let gb = bytes as f64 / 1_073_741_824.0;
    if gb >= 1.0 {
        format!("{gb:.1} GB").replace('.', ",")
    } else {
        format!("{} MB", (bytes as f64 / 1_048_576.0).round() as u64)
    }
}

fn porcentaje(parte: u64, total: u64) -> u64 {
    if total == 0 { 0 } else { (parte as f64 * 100.0 / total as f64).round() as u64 }
}

/// Lo que ve el modelo: los que más usan, la memoria, el disco y la batería.
/// Los protegidos van marcados ("de Windows"), así no ofrece cerrarlos.
pub fn para_el_modelo(m: &Medicion, programas: &[ProgramaEnUso]) -> Value {
    let fila = |p: &ProgramaEnUso| {
        let mut v = json!({
            "programa": p.nombre,
            "cpu": format!("{}%", p.cpu.round() as i64),
            "memoria": tamano(p.memoria),
        });
        if p.protegido {
            v["no_se_cierra"] = json!(true);
        }
        v
    };
    let cpu_total: f32 = programas.iter().filter(|p| p.exe != "system idle process").map(|p| p.cpu).sum::<f32>().min(100.0);
    let mut v = json!({
        "procesador_en_uso": format!("{}%", cpu_total.round() as i64),
        "mas_procesador": por_cpu(programas).into_iter().filter(|p| p.cpu >= 1.0).take(3).map(fila).collect::<Vec<_>>(),
        "mas_memoria": por_memoria(programas).into_iter().take(3).map(fila).collect::<Vec<_>>(),
        "memoria": format!(
            "usás {} de {} ({}%)",
            tamano(m.memoria_usada),
            tamano(m.memoria_total),
            porcentaje(m.memoria_usada, m.memoria_total)
        ),
    });
    if let Some(d) = m.disco {
        v["disco"] = json!(format!("quedan {} libres de {} ({}%)", tamano(d.libre), tamano(d.total), porcentaje(d.libre, d.total)));
        if porcentaje(d.libre, d.total) < 10 || d.libre < 10 * 1_073_741_824 {
            v["poco_espacio"] = json!(true);
        }
    }
    v["bateria"] = match m.bateria {
        Some(b) => json!(format!("{}%{}", b.porcentaje, if b.enchufada { ", enchufada" } else { ", sin enchufar" })),
        None => json!("no tiene (es de escritorio)"),
    };
    v
}

/// "Cerrá Chrome" (por nombre) o "cerrá el que más consume".
#[derive(Debug, Clone, PartialEq)]
pub enum CualCerrar {
    Nombre(String),
    ElQueMasConsume,
}

/// El programa a cerrar, o por qué no.
pub fn elegir<'a>(programas: &'a [ProgramaEnUso], cual: &CualCerrar) -> Result<&'a ProgramaEnUso, String> {
    match cual {
        CualCerrar::ElQueMasConsume => {
            // El que más procesador usa; si nadie usa casi nada, el de más memoria.
            let candidatos: Vec<&ProgramaEnUso> = por_cpu(programas).into_iter().filter(|p| !p.protegido).collect();
            let elegido = match candidatos.first() {
                Some(p) if p.cpu >= 5.0 => Some(*p),
                _ => por_memoria(programas).into_iter().find(|p| !p.protegido),
            };
            elegido.ok_or_else(|| "No hay ningún programa tuyo para cerrar.".into())
        }
        CualCerrar::Nombre(pedido) => {
            let pedido = normalizar(pedido.trim().trim_end_matches(".exe"));
            if pedido.is_empty() {
                return Err("¿Cuál programa?".into());
            }
            let coincide = |p: &ProgramaEnUso| {
                let nombre = normalizar(&p.nombre);
                let exe = normalizar(p.exe.trim_end_matches(".exe"));
                exe == pedido || nombre == pedido || nombre.split_whitespace().any(|w| w == pedido) || pedido.split_whitespace().any(|w| w == exe)
            };
            let encontrados: Vec<&ProgramaEnUso> = programas.iter().filter(|p| coincide(p)).collect();
            match encontrados.as_slice() {
                [] => Err(format!("No veo «{}» abierto.", pedido)),
                [uno] if uno.protegido => Err(format!("{} es de Windows o de Nova: no lo cierro.", uno.nombre)),
                [uno] => Ok(uno),
                varios => {
                    let libres: Vec<&&ProgramaEnUso> = varios.iter().filter(|p| !p.protegido).collect();
                    match libres.as_slice() {
                        [uno] => Ok(uno),
                        [] => Err("Eso es de Windows o de Nova: no lo cierro.".into()),
                        _ => Err(format!(
                            "Hay varios: {}. ¿Cuál?",
                            libres.iter().map(|p| p.nombre.as_str()).collect::<Vec<_>>().join(", ")
                        )),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1_073_741_824;

    fn p(pid: u32, padre: u32, nombre: &str, cpu: f32, memoria_mb: u64) -> ProcesoCrudo {
        ProcesoCrudo {
            pid,
            padre: Some(padre),
            nombre: nombre.into(),
            ruta: Some(format!("C:\\Program Files\\{nombre}")),
            cpu,
            memoria: memoria_mb * 1_048_576,
        }
    }

    fn procesos() -> Vec<ProcesoCrudo> {
        vec![
            ProcesoCrudo { pid: 4, nombre: "System".into(), cpu: 2.0, memoria: 10, ..Default::default() },
            ProcesoCrudo { pid: 700, padre: Some(600), nombre: "svchost.exe".into(), ruta: Some("C:\\Windows\\System32\\svchost.exe".into()), cpu: 9.0, memoria: 300 * 1_048_576 },
            p(900, 1, "explorer.exe", 1.0, 150),
            // La terminal abrió cargo, que abrió Nova; Nova abrió Whisper y su ventana.
            p(1000, 900, "WindowsTerminal.exe", 0.5, 120),
            p(1100, 1000, "cargo.exe", 0.0, 50),
            p(1200, 1100, "nova.exe", 3.0, 400),
            p(1300, 1200, "whisper-server.exe", 0.0, 900),
            p(1400, 1200, "msedgewebview2.exe", 4.0, 300),
            // Un hermano de Nova (otra pestaña de la terminal): no es de Nova.
            p(1500, 1000, "python.exe", 1.0, 80),
            p(2000, 900, "chrome.exe", 20.0, 900),
            p(2001, 2000, "chrome.exe", 15.0, 1200),
            p(3000, 900, "Code.exe", 6.0, 700),
            p(4000, 900, "Spotify.exe", 1.0, 250),
        ]
    }

    #[test]
    fn la_familia_de_nova_queda_protegida() {
        let familia = familia_de(1200, &procesos());
        for pid in [1200, 1300, 1400, 1100, 1000, 900] {
            assert!(familia.contains(&pid), "{pid}");
        }
        assert!(!familia.contains(&1500) && !familia.contains(&2000));
    }

    #[test]
    fn agrupa_por_programa() {
        let programas = agrupar(&procesos(), 1200);
        let chrome = programas.iter().find(|g| g.exe == "chrome.exe").unwrap();
        assert_eq!(chrome.pids, [2000, 2001]);
        assert_eq!(chrome.cpu, 35.0);
        assert_eq!(chrome.nombre, "Chrome");
        assert!(!chrome.protegido);
        for exe in ["svchost.exe", "system", "nova.exe", "whisper-server.exe", "explorer.exe", "cargo.exe"] {
            assert!(programas.iter().find(|g| g.exe == exe).unwrap().protegido, "{exe}");
        }
        assert!(!programas.iter().find(|g| g.exe == "python.exe").unwrap().protegido);
        assert_eq!(programas.iter().find(|g| g.exe == "code.exe").unwrap().nombre, "Visual Studio Code");
    }

    #[test]
    fn elige_que_cerrar() {
        let programas = agrupar(&procesos(), 1200);
        assert_eq!(elegir(&programas, &CualCerrar::Nombre("Chrome".into())).unwrap().exe, "chrome.exe");
        assert_eq!(elegir(&programas, &CualCerrar::Nombre("google chrome".into())).unwrap().exe, "chrome.exe");
        assert_eq!(elegir(&programas, &CualCerrar::Nombre("visual studio code".into())).unwrap().exe, "code.exe");
        assert_eq!(elegir(&programas, &CualCerrar::Nombre("spotify".into())).unwrap().exe, "spotify.exe");
        assert_eq!(elegir(&programas, &CualCerrar::ElQueMasConsume).unwrap().exe, "chrome.exe");
        // Nunca Windows ni Nova.
        assert!(elegir(&programas, &CualCerrar::Nombre("svchost".into())).unwrap_err().contains("no lo cierro"));
        assert!(elegir(&programas, &CualCerrar::Nombre("nova".into())).unwrap_err().contains("no lo cierro"));
        assert!(elegir(&programas, &CualCerrar::Nombre("explorer".into())).is_err());
        assert!(elegir(&programas, &CualCerrar::Nombre("word".into())).unwrap_err().starts_with("No veo"));
        // Con todo quieto, el que más memoria usa (que no sea protegido).
        let quietos: Vec<ProcesoCrudo> = procesos().into_iter().map(|p| ProcesoCrudo { cpu: 0.0, ..p }).collect();
        let programas = agrupar(&quietos, 1200);
        assert_eq!(elegir(&programas, &CualCerrar::ElQueMasConsume).unwrap().exe, "chrome.exe");
    }

    #[test]
    fn lo_que_ve_el_modelo() {
        let m = Medicion {
            procesos: procesos(),
            memoria_total: 16 * GB,
            memoria_usada: 12 * GB,
            disco: Some(Disco { libre: 8 * GB, total: 476 * GB }),
            bateria: Some(Bateria { porcentaje: 54, enchufada: false }),
        };
        let programas = agrupar(&m.procesos, 1200);
        let v = para_el_modelo(&m, &programas);
        assert_eq!(v["mas_procesador"][0]["programa"], "Chrome");
        assert_eq!(v["mas_procesador"][0]["cpu"], "35%");
        assert_eq!(v["mas_procesador"][1]["programa"], "Svchost");
        assert_eq!(v["mas_procesador"][1]["no_se_cierra"], true);
        assert_eq!(v["mas_memoria"][0]["memoria"], "2,1 GB");
        assert_eq!(v["memoria"], "usás 12,0 GB de 16,0 GB (75%)");
        assert_eq!(v["disco"], "quedan 8,0 GB libres de 476,0 GB (2%)");
        assert_eq!(v["poco_espacio"], true);
        assert_eq!(v["bateria"], "54%, sin enchufar");
        assert!(v.to_string().len() < 900, "corto: {}", v.to_string().len());
    }

    #[test]
    fn tamanos() {
        assert_eq!(tamano(350 * 1_048_576), "350 MB");
        assert_eq!(tamano(GB + GB / 10), "1,1 GB");
    }
}
