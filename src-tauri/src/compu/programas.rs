//! Los programas instalados (v0.7.1): los accesos directos del menú Inicio
//! más unos pocos de Windows que no tienen (la calculadora, el bloc de
//! notas…). Nova solo abre programas de esta lista: el modelo dice un nombre,
//! nunca una ruta.

use std::path::{Path, PathBuf};

use crate::dominio::lenguaje::normalizar;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programa {
    pub nombre: String,
    /// El acceso directo (`.lnk`) o, para los de Windows, el nombre fijo.
    pub destino: PathBuf,
}

/// Los de Windows que no tienen acceso directo en el menú Inicio. El
/// destino es fijo (no viene del modelo).
const DE_WINDOWS: &[(&str, &str)] = &[
    ("Calculadora", "calc.exe"),
    ("Bloc de notas", "notepad.exe"),
    ("Explorador de archivos", "explorer.exe"),
    ("Paint", "mspaint.exe"),
    ("Recortes", "SnippingTool.exe"),
    ("Configuración", "ms-settings:"),
];

/// Otras formas de llamarlos: (cómo lo dicen, cómo se llama).
const APODOS: &[(&str, &str)] = &[
    ("vs code", "visual studio code"),
    ("vscode", "visual studio code"),
    ("code", "visual studio code"),
    ("visual code", "visual studio code"),
    ("calcu", "calculadora"),
    ("calculator", "calculadora"),
    ("notepad", "bloc de notas"),
    ("explorador", "explorador de archivos"),
    ("explorer", "explorador de archivos"),
    ("ajustes", "configuracion"),
    ("chrome", "google chrome"),
    ("edge", "microsoft edge"),
    ("word", "word"),
];

/// Las carpetas del menú Inicio: la tuya y la de todos los usuarios.
pub fn carpetas_del_menu_inicio() -> Vec<PathBuf> {
    ["APPDATA", "PROGRAMDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|base| PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs"))
        .collect()
}

/// ¿Es un acceso directo que no es un programa ("Desinstalar X", la ayuda)?
fn es_de_relleno(nombre: &str) -> bool {
    let n = normalizar(nombre);
    ["desinstal", "uninstall", "readme", "leame", "release notes", "notas de la version", "website", "sitio web", "help", "ayuda de"]
        .iter()
        .any(|r| n.contains(r))
}

fn recorrer(carpeta: &Path, profundidad: u8, salida: &mut Vec<Programa>) {
    let Ok(entradas) = std::fs::read_dir(carpeta) else { return };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let Ok(tipo) = entrada.file_type() else { continue };
        if tipo.is_dir() {
            if profundidad < 4 {
                recorrer(&ruta, profundidad + 1, salida);
            }
        } else if ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            let nombre = ruta.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if !nombre.is_empty() && !es_de_relleno(&nombre) {
                salida.push(Programa { nombre, destino: ruta });
            }
        }
    }
}

/// Arma la lista recorriendo las carpetas, más los de Windows y las apps de
/// la tienda. Si un programa aparece dos veces (en tu menú y en el de todos, o
/// con acceso directo y en la tienda), queda el primero.
pub fn indexar(carpetas: &[PathBuf], tienda: Vec<Programa>) -> Vec<Programa> {
    let mut lista = Vec::new();
    for c in carpetas {
        recorrer(c, 0, &mut lista);
    }
    lista.extend(DE_WINDOWS.iter().map(|(n, d)| Programa { nombre: (*n).into(), destino: PathBuf::from(d) }));
    lista.extend(tienda);
    let mut vistos = std::collections::HashSet::new();
    lista.retain(|p| vistos.insert(normalizar(&p.nombre)));
    lista
}

/// Las apps de la Microsoft Store (v0.9): WhatsApp, Netflix, la Calculadora
/// nueva… no tienen acceso directo en el menú Inicio, así que antes Nova no las
/// encontraba. Están en la carpeta virtual "Aplicaciones" de Windows
/// (`shell:AppsFolder`), cada una con su identificador ("AppUserModelID",
/// `Familia_hash!App`). Se abren con `shell:AppsFolder\<identificador>`, igual
/// que al tocarlas en el menú Inicio.
///
/// Solo se toman las que tienen `!` en el identificador (las de la tienda):
/// los programas comunes ya vienen por su acceso directo.
pub fn apps_de_la_tienda() -> Vec<Programa> {
    let mut lista: Vec<Programa> = tienda::listar()
        .into_iter()
        .filter(|(nombre, id)| es_de_la_tienda(id) && !nombre.trim().is_empty() && !es_de_relleno(nombre))
        .map(|(nombre, id)| Programa { nombre, destino: PathBuf::from(format!(r"shell:AppsFolder\{id}")) })
        .collect();
    lista.sort_by(|a, b| a.nombre.cmp(&b.nombre));
    lista
}

/// `Familia_hash!App`: sin espacios, sin barras y con un solo `!` en el medio.
fn es_de_la_tienda(id: &str) -> bool {
    let mut partes = id.split('!');
    let (Some(familia), Some(app), None) = (partes.next(), partes.next(), partes.next()) else { return false };
    !familia.is_empty() && !app.is_empty() && familia.contains('_') && !id.contains([' ', '\\', '/', ':', '"'])
}

/// ¿Es una app de la tienda? (no acepta abrirla "con" un archivo).
pub fn es_app_de_la_tienda(programa: &Programa) -> bool {
    programa.destino.to_string_lossy().starts_with("shell:AppsFolder\\")
}

#[cfg(windows)]
mod tienda {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN,
        SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    };

    /// (nombre, identificador) de cada entrada de la carpeta "Aplicaciones".
    /// Corre en un hilo propio para inicializar COM (lo que usa el Explorador
    /// para hablar con sus carpetas) sin chocar con el hilo que llama.
    pub fn listar() -> Vec<(String, String)> {
        std::thread::spawn(|| {
            // SAFETY: COM se inicializa y se libera en este mismo hilo.
            let iniciado = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            let lista = recorrer().unwrap_or_else(|e| {
                crate::registro!("No pude leer las apps de la tienda: {e}");
                Vec::new()
            });
            if iniciado {
                // SAFETY: se libera lo que se inicializó arriba.
                unsafe { CoUninitialize() };
            }
            lista
        })
        .join()
        .unwrap_or_default()
    }

    fn recorrer() -> windows::core::Result<Vec<(String, String)>> {
        // SAFETY: llamadas COM con objetos que maneja la librería `windows`
        // (se liberan solos al salir de alcance).
        unsafe {
            let carpeta: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
            let items: IEnumShellItems = carpeta.BindToHandler(None, &BHID_EnumItems)?;
            let mut lista = Vec::new();
            loop {
                let mut uno = [None];
                let mut traidos = 0;
                if items.Next(&mut uno, Some(&mut traidos)).is_err() || traidos == 0 {
                    break;
                }
                let Some(item) = uno[0].take() else { break };
                if let (Some(nombre), Some(id)) = (texto(&item, SIGDN_NORMALDISPLAY), texto(&item, SIGDN_PARENTRELATIVEPARSING)) {
                    lista.push((nombre, id));
                }
            }
            Ok(lista)
        }
    }

    /// Un nombre del item. Windows lo devuelve en memoria que hay que liberar.
    unsafe fn texto(item: &IShellItem, tipo: SIGDN) -> Option<String> {
        // SAFETY: el puntero lo da Windows y se libera con CoTaskMemFree.
        unsafe {
            let puntero = item.GetDisplayName(tipo).ok()?;
            let texto = puntero.to_string().ok();
            CoTaskMemFree(Some(puntero.0 as *const _));
            texto
        }
    }
}

#[cfg(not(windows))]
mod tienda {
    pub fn listar() -> Vec<(String, String)> {
        Vec::new()
    }
}

/// Qué tan bien coincide lo pedido con un nombre (0 = nada).
fn puntaje(pedido: &str, nombre: &str) -> u8 {
    if pedido == nombre {
        return 100;
    }
    let palabras: Vec<&str> = nombre.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
    if nombre.starts_with(pedido) && nombre[pedido.len()..].starts_with(|c: char| !c.is_alphanumeric()) {
        return 80;
    }
    if nombre.starts_with(pedido) {
        return 70;
    }
    let buscadas: Vec<&str> = pedido.split(' ').collect();
    if buscadas.iter().all(|b| palabras.iter().any(|p| p.starts_with(b))) {
        return 60;
    }
    // Whisper a veces escribe "spotifai" o "bisual studio": parecido alcanza
    // si es largo y le erra por poco.
    if pedido.chars().count() >= 5 && distancia(pedido, nombre) <= 2 {
        return 40;
    }
    0
}

/// Cuántas letras hay que cambiar, agregar o sacar para pasar de una
/// palabra a la otra (distancia de Levenshtein).
fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut anterior = fila[0];
        fila[0] = i + 1;
        for j in 0..b.len() {
            let arriba = fila[j + 1];
            fila[j + 1] = (anterior + usize::from(ca != b[j])).min(fila[j] + 1).min(arriba + 1);
            anterior = arriba;
        }
    }
    fila[b.len()]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Busqueda<'a> {
    Uno(&'a Programa),
    /// Hay varios igual de parecidos: hay que preguntar cuál.
    Varios(Vec<&'a Programa>),
    Ninguno,
}

pub fn buscar<'a>(lista: &'a [Programa], pedido: &str) -> Busqueda<'a> {
    let mut pedido = normalizar(pedido);
    for prefijo in ["el ", "la ", "programa ", "app ", "aplicacion "] {
        if let Some(resto) = pedido.strip_prefix(prefijo) {
            pedido = resto.to_string();
        }
    }
    if pedido.is_empty() {
        return Busqueda::Ninguno;
    }
    if let Some((_, nombre)) = APODOS.iter().find(|(apodo, _)| *apodo == pedido) {
        pedido = (*nombre).to_string();
    }
    let puntajes: Vec<(u8, &Programa)> =
        lista.iter().map(|p| (puntaje(&pedido, &normalizar(&p.nombre)), p)).filter(|(s, _)| *s > 0).collect();
    let Some(mejor) = puntajes.iter().map(|(s, _)| *s).max() else { return Busqueda::Ninguno };
    let mut empatados: Vec<&Programa> = puntajes.iter().filter(|(s, _)| *s == mejor).map(|(_, p)| *p).collect();
    if empatados.len() == 1 {
        return Busqueda::Uno(empatados[0]);
    }
    empatados.sort_by_key(|p| p.nombre.len());
    empatados.truncate(5);
    Busqueda::Varios(empatados)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lista(nombres: &[&str]) -> Vec<Programa> {
        nombres.iter().map(|n| Programa { nombre: (*n).into(), destino: PathBuf::from(format!("{n}.lnk")) }).collect()
    }

    fn uno(l: &[Programa], pedido: &str) -> String {
        match buscar(l, pedido) {
            Busqueda::Uno(p) => p.nombre.clone(),
            otra => panic!("«{pedido}» dio {otra:?}"),
        }
    }

    #[test]
    fn encuentra_por_nombre_apodo_o_parecido() {
        let l = lista(&["Visual Studio Code", "Spotify", "Google Chrome", "Calculadora", "Word", "Discord"]);
        assert_eq!(uno(&l, "Visual Studio Code"), "Visual Studio Code");
        assert_eq!(uno(&l, "vs code"), "Visual Studio Code");
        assert_eq!(uno(&l, "VSCode"), "Visual Studio Code");
        assert_eq!(uno(&l, "visual"), "Visual Studio Code");
        assert_eq!(uno(&l, "spotify"), "Spotify");
        assert_eq!(uno(&l, "Spotifai"), "Spotify");
        assert_eq!(uno(&l, "chrome"), "Google Chrome");
        assert_eq!(uno(&l, "la calculadora"), "Calculadora");
        assert_eq!(buscar(&l, "photoshop"), Busqueda::Ninguno);
        assert_eq!(buscar(&l, ""), Busqueda::Ninguno);
    }

    #[test]
    fn si_hay_dos_parecidos_pregunta() {
        let l = lista(&["Visual Studio Code", "Visual Studio Code - Insiders", "Visual Studio 2022"]);
        // El nombre exacto gana.
        assert_eq!(uno(&l, "visual studio code"), "Visual Studio Code");
        match buscar(&l, "visual studio") {
            Busqueda::Varios(v) => assert_eq!(v.len(), 3, "{v:?}"),
            otra => panic!("{otra:?}"),
        }
    }

    #[test]
    fn indexa_los_accesos_directos_y_saltea_los_de_relleno() {
        let raiz = std::env::temp_dir().join(format!("nova-programas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("Visual Studio Code")).unwrap();
        for f in ["Visual Studio Code/Visual Studio Code.lnk", "Spotify.lnk", "Desinstalar Spotify.lnk", "Ayuda.txt", "Spotify.url"] {
            std::fs::write(raiz.join(f), b"").unwrap();
        }
        let l = indexar(&[raiz.clone(), raiz.clone()], Vec::new());
        let nombres: Vec<&str> = l.iter().map(|p| p.nombre.as_str()).collect();
        assert!(nombres.contains(&"Visual Studio Code") && nombres.contains(&"Spotify"));
        assert!(!nombres.iter().any(|n| n.contains("Desinstalar") || n.contains("Ayuda")));
        assert_eq!(nombres.iter().filter(|n| **n == "Spotify").count(), 1);
        assert!(nombres.contains(&"Calculadora"));
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn reconoce_los_identificadores_de_la_tienda() {
        assert!(es_de_la_tienda("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"));
        assert!(es_de_la_tienda("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"));
        // Programas comunes que también aparecen en "Aplicaciones".
        assert!(!es_de_la_tienda("Chrome"));
        assert!(!es_de_la_tienda("Microsoft.Office.WINWORD.EXE.15"));
        assert!(!es_de_la_tienda(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Notepad++\notepad++.exe"));
        assert!(!es_de_la_tienda("a_b!c!d"));
        assert!(!es_de_la_tienda("!App"));
    }

    #[test]
    fn las_de_la_tienda_completan_sin_pisar_los_accesos_directos() {
        let tienda = vec![
            Programa { nombre: "WhatsApp".into(), destino: PathBuf::from(r"shell:AppsFolder\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App") },
            Programa { nombre: "Calculadora".into(), destino: PathBuf::from(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App") },
        ];
        let l = indexar(&[], tienda);
        assert_eq!(uno(&l, "whatsapp"), "WhatsApp");
        assert!(es_app_de_la_tienda(l.iter().find(|p| p.nombre == "WhatsApp").unwrap()));
        // La calculadora queda una sola: la fija de Windows.
        let calcus: Vec<&Programa> = l.iter().filter(|p| p.nombre == "Calculadora").collect();
        assert_eq!(calcus.len(), 1);
        assert_eq!(calcus[0].destino, PathBuf::from("calc.exe"));
    }

    /// En esta compu (solo lee): las apps de la tienda que encuentra.
    #[test]
    #[ignore]
    fn lista_las_apps_de_la_tienda() {
        let apps = apps_de_la_tienda();
        for app in &apps {
            println!("{} → {}", app.nombre, app.destino.display());
        }
        assert!(!apps.is_empty());
    }

    /// En esta compu: tienen que estar los programas del criterio de terminado.
    #[test]
    #[ignore]
    fn encuentra_los_de_esta_compu() {
        let l = indexar(&carpetas_del_menu_inicio(), apps_de_la_tienda());
        for pedido in ["Visual Studio Code", "Spotify", "calculadora"] {
            assert!(matches!(buscar(&l, pedido), Busqueda::Uno(_)), "{pedido}: {:?}", buscar(&l, pedido));
        }
    }
}
