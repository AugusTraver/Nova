//! Qué herramientas se le mandan al modelo en cada pedido.
//!
//! Las definiciones de las 14 herramientas pesan unos 800 tokens y se mandan
//! en cada vuelta. El plan gratis de Groq cuenta tokens por minuto, así que
//! se mandan solo las del tema del pedido ("¿cuándo juega Boca?" no necesita
//! las de la agenda). Es por palabras clave: si no se reconoce el tema, van
//! todas las de siempre (mejor gastar de más que dejar al modelo sin poder
//! hacer algo), pero nunca las de la compu: esas solo van si se pidieron.
//!
//! Desde v0.7.1 hay palabras **débiles**: "martes", "cambiá", "borrá" o "hoy"
//! suman la agenda solo si el pedido no es de la compu. Así "en notas.txt
//! cambiá martes por jueves" no manda también las herramientas de la agenda.
//!
//! Desde v0.7.4, el tema Internet suma `buscar_en_internet` cuando el pedido
//! es de algo actual que Nova no tiene ("fijate quién ganó River", "¿a qué
//! hora abre…?") y el tema Formación, `consultar_formacion` ("¿con qué 11
//! formó Boca?"). "Buscá" solo abre el navegador si no es una búsqueda en
//! internet ("buscame en Google…" sí, "buscame en internet…" no).
//!
//! Desde v0.8, el tema Mail suma las herramientas de Gmail ("¿me llegó algo
//! de la facu?", "contestale al profe que…"). Como las de la compu, nunca
//! van cuando no se reconoce el tema, y con un pedido de mails las palabras
//! débiles de otros temas ("hoy", "facu") no suman nada.

use std::path::Path;

use crate::busqueda::herramientas::{BUSCAR, FORMACION};
use crate::compu::herramientas::{ABRIR, ARCHIVOS, SISTEMA};
use crate::spotify::herramientas::MUSICA;
use crate::google::mails::TODAS as GMAIL;
use crate::dominio::compu::se_puede_abrir_con_programa;
use crate::dominio::lenguaje::normalizar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tema {
    Agenda,
    Responsabilidades,
    Materias,
    Futbol,
    Noticias,
    Resumen,
    /// v0.7.1: abrir páginas, búsquedas, videos y programas.
    Compu,
    Archivos,
    Musica,
    /// v0.7.1: "avisame en 10 minutos que…".
    Temporizador,
    /// v0.7.4: buscar en internet lo que Nova no tiene.
    Internet,
    /// v0.7.4: con qué once salió Boca o la Selección.
    Formacion,
    /// v0.8: buscar y leer mails, y dejar borradores.
    Mail,
    /// v0.8: cómo anda la compu y cerrar programas.
    Rendimiento,
}

impl Tema {
    /// Los temas de siempre: son los que van cuando no se reconoce el tema
    /// (`definiciones_de(None)`); acá solo lo usan los tests.
    #[cfg(test)]
    const DE_SIEMPRE: [Tema; 6] =
        [Tema::Agenda, Tema::Responsabilidades, Tema::Materias, Tema::Futbol, Tema::Noticias, Tema::Resumen];
    const TODOS: [Tema; 14] = [
        Tema::Agenda,
        Tema::Responsabilidades,
        Tema::Materias,
        Tema::Futbol,
        Tema::Noticias,
        Tema::Resumen,
        Tema::Compu,
        Tema::Archivos,
        Tema::Musica,
        Tema::Temporizador,
        Tema::Internet,
        Tema::Formacion,
        Tema::Mail,
        Tema::Rendimiento,
    ];

    fn es_de_la_compu(self) -> bool {
        matches!(self, Tema::Compu | Tema::Archivos | Tema::Musica | Tema::Rendimiento)
    }

    fn herramientas(self) -> &'static [&'static str] {
        match self {
            Tema::Agenda => &["crear_evento", "editar_evento", "borrar_evento", "listar_eventos"],
            Tema::Responsabilidades => &["crear_responsabilidad", "completar_responsabilidad", "listar_responsabilidades"],
            Tema::Materias => &["crear_materia", "listar_materias"],
            Tema::Futbol => &["consultar_partidos", "consultar_tabla", "consultar_jugador"],
            Tema::Noticias => &["consultar_noticias"],
            Tema::Resumen => &["resumen_del_dia"],
            Tema::Compu => &ABRIR,
            Tema::Archivos => &ARCHIVOS,
            Tema::Musica => &MUSICA,
            Tema::Temporizador => &["poner_temporizador"],
            Tema::Internet => &[BUSCAR],
            Tema::Formacion => &[FORMACION],
            Tema::Mail => &GMAIL,
            Tema::Rendimiento => &SISTEMA,
        }
    }

    /// Palabras (sin tildes) que lo delatan. Con `*` al final, cualquier
    /// palabra que empiece así ("agend*" = agenda, agendame, agendá…). Con un
    /// espacio, una frase.
    fn palabras(self) -> &'static [&'static str] {
        match self {
            Tema::Agenda => &[
                "agend*", "evento*", "parcial*", "examen*", "final*", "clase*", "entrega*", "turno*", "reunion*",
                "cumple*", "cita*", "dentista", "medico*", "calendario", "de la tarde", "de la manana", "de la noche",
            ],
            Tema::Responsabilidades => {
                &["record*", "acorda*", "tarea*", "pendiente*", "responsabilidad*", "vence*", "vencid*"]
            }
            Tema::Materias => &["materia*", "cursada*", "cuatri*"],
            Tema::Futbol => &[
                "boca", "seleccion", "partido*", "jueg*", "jug*", "gan*", "perdi*", "empat*", "gol*", "tabla",
                "torneo", "posicion*", "futbol", "messi", "scaloni", "resultado*", "fecha",
            ],
            Tema::Noticias => &["noticia*", "titular*", "diario*", "que paso", "novedad*", "pasando"],
            Tema::Resumen => &["que tengo", "mi dia", "resumen*", "resumi*", "como viene"],
            Tema::Compu => &[
                // "abr*" agarraría "abril".
                "abri", "abrime", "abrir", "abrilo", "abrila", "abre", "abrimelo", "poneme", "pone", "pon", "reproduc*", "google*", "youtube", "video*", "pagina*",
                // "buscá" y "web" van aparte (ver `temas`): pueden ser una
                // búsqueda en internet.
                "sitio*", "navegador", "pestana*", "programa*", "app", "aplicacion*", "link", "www", "http*",
                "spotify", "chrome", "calculadora", "vscode", "visual", "code",
            ],
            Tema::Archivos => &[
                "archivo*", "carpeta*", "documento*", "descargas", "escritorio", "deshac*", "deshace", "txt",
            ],
            Tema::Musica => &[
                "pausa*", "musica", "tema", "cancion*", "volumen", "silenci*", "mute", "play", "despausa*",
                // v0.8: Spotify.
                "playlist*", "sonando", "suena", "escuchar", "para estudiar", "para concentrarme", "lofi", "lo fi",
            ],
            Tema::Temporizador => &["avisame", "avisar*", "temporizador*", "timer", "alarma*", "minuto*", "despertame"],
            Tema::Internet => &[
                "fijate", "fijarte", "fijame", "averigua*", "googlea*", "internet", "investiga*", "en la web",
                "a que hora abre", "a que hora cierra", "a que hora abren", "a que hora cierran", "horario*",
                "cuando sale", "cuando salen", "cuando estrena*", "cuando se estrena", "cuando vuelve", "estreno*",
                "temporada*", "cuanto sale", "cuanto cuesta", "cuanto esta", "cuanto vale", "precio*", "dolar",
                "cotiza*", "quien es", "quien fue", "quien gano", "como salio", "como salieron", "como quedo",
                "como termino", "que se sabe",
                // Equipos que Nova no sigue: los suyos salen de ESPN.
                "river", "racing", "independiente", "san lorenzo", "estudiantes", "velez", "huracan", "talleres",
                "belgrano", "rosario central", "newells", "lanus", "banfield", "argentinos juniors", "gimnasia",
                "tigre", "platense", "instituto", "godoy cruz", "defensa y justicia", "barcelona", "real madrid",
                "manchester", "liverpool", "chelsea", "arsenal", "juventus", "milan", "psg", "bayern", "flamengo",
                "palmeiras", "penarol", "brasil", "uruguay",
            ],
            Tema::Formacion => &[
                "formo", "formaron", "formacion*", "alineacion*", "alineo", "alinearon", "esquema", "suplente*",
            ],
            Tema::Mail => &[
                "mail", "mails", "email*", "e mail", "correo*", "gmail", "inbox", "bandeja de entrada", "borrador*",
                "me llego", "me llegaron", "llego algo", "llegaron mails", "me escribio", "me escribieron",
                "me contesto", "me respondio", "contestale", "contestales", "respondele", "respondeles", "escribile",
            ],
            Tema::Rendimiento => &[
                "lenta", "lento", "lentisima", "trabada", "trabado", "colgada", "colgado", "tildada", "tildado",
                "consum*", "frena*", "ram", "cpu", "procesador", "memoria", "disco", "espacio", "bateria", "rendimiento",
                "cerra", "cerrame", "cerrar", "cerralo", "cerrala", "matalo", "matala",
            ],
        }
    }

    /// Las que suman el tema solo si el pedido no es de la compu.
    fn palabras_debiles(self) -> &'static [&'static str] {
        match self {
            Tema::Agenda => &[
                "cancel*", "borr*", "elimin*", "mov*", "cambi*", "pasa*", "corre*", "a las", "lunes", "martes",
                "miercoles", "jueves", "viernes", "sabado*", "domingo*", "manana", "pasado", "semana*", "hoy",
                "hora*", "dia", "dias", "fecha*",
            ],
            Tema::Responsabilidades => &[
                "anot*", "hice", "hiciste", "termin*", "hecha*", "hecho", "complet*", "compr*", "pag*", "estudi*",
                "tengo que", "hacer",
            ],
            Tema::Resumen => &["hoy"],
            // "La página de la facultad" no es de materias.
            Tema::Materias => &["facu*"],
            Tema::Musica => &["siguiente", "anterior", "subi*", "baja*"],
            _ => &[],
        }
    }

    fn coincide(claves: &[&str], palabras: &[String], frase: &str) -> bool {
        claves.iter().any(|clave| {
            if clave.contains(' ') {
                frase.contains(clave)
            } else if let Some(prefijo) = clave.strip_suffix('*') {
                palabras.iter().any(|p| p.starts_with(prefijo))
            } else {
                palabras.iter().any(|p| p == clave)
            }
        })
    }
}

/// Las palabras del texto, sin tildes ni signos.
fn palabras(texto: &str) -> Vec<String> {
    normalizar(texto).split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(String::from).collect()
}

/// ¿Nombra un archivo con extensión ("notas.txt", "tp.docx")?
fn menciona_archivo(texto: &str) -> bool {
    texto.split_whitespace().any(|t| {
        let t = t.trim_matches(|c: char| !c.is_alphanumeric());
        t.contains('.') && !t.starts_with("www.") && se_puede_abrir_con_programa(Path::new(t))
    })
}

fn temas(texto: &str) -> Vec<Tema> {
    let palabras = palabras(texto);
    let frase = format!(" {} ", palabras.join(" "));
    let fuertes: Vec<Tema> = Tema::TODOS
        .into_iter()
        .filter(|t| Tema::coincide(t.palabras(), &palabras, &frase) || (*t == Tema::Archivos && menciona_archivo(texto)))
        .collect();
    let mut fuertes = fuertes;
    // "Buscá…": abre el navegador (v0.7.1), salvo que sea una búsqueda en
    // internet, que Nova lee y contesta (v0.7.4).
    let pide_buscar = palabras.iter().any(|p| p.starts_with("busca")) || frase.contains(" web ");
    if pide_buscar && !fuertes.contains(&Tema::Internet) && !fuertes.contains(&Tema::Compu) {
        fuertes.push(Tema::Compu);
    }
    // "¿A qué hora abre el Coto?" no es "abrí": no se abre nada.
    if frase.contains(" hora abre ") || frase.contains(" hora abren ") {
        fuertes.retain(|t| *t != Tema::Compu);
    }
    // "¿Con qué 11 salió Boca?", "los titulares de Boca": con fútbol, es la
    // formación y no los titulares de las noticias.
    if fuertes.contains(&Tema::Futbol) && Tema::coincide(&["once", "11", "titular*"], &palabras, &frase) {
        fuertes.push(Tema::Formacion);
        if !Tema::coincide(&["noticia*", "diario*"], &palabras, &frase) {
            fuertes.retain(|t| *t != Tema::Noticias);
        }
    }
    let de_la_compu = fuertes.iter().any(|t| t.es_de_la_compu());
    let debiles = Tema::TODOS.into_iter().filter(|t| Tema::coincide(t.palabras_debiles(), &palabras, &frase));
    // Una débil de la compu ("subí", "siguiente") solo cuenta si ya hay otra
    // de la compu; una débil de los otros temas, solo si no la hay.
    let mut debiles: Vec<Tema> = debiles.filter(|t| t.es_de_la_compu() == de_la_compu).collect();
    // "Poné algo para estudiar" es música, no un video (salvo que lo diga).
    let de_video = Tema::coincide(&["video*", "youtube", "pagina*", "programa*", "app", "google*", "abri", "abrime", "abrir"], &palabras, &frase);
    if fuertes.contains(&Tema::Musica) && !de_video {
        fuertes.retain(|t| *t != Tema::Compu);
    }
    // "Cerrá Chrome" no es abrir Chrome: sin "abrí" no van las de abrir.
    let abre = Tema::coincide(&["abri", "abrime", "abrir", "abre", "pone", "poneme", "pon", "reproduc*", "busca*"], &palabras, &frase);
    if fuertes.contains(&Tema::Rendimiento) && !abre {
        fuertes.retain(|t| *t != Tema::Compu);
    }
    // "¿Me llegó algo de la facu hoy?" no es de materias ni de la agenda.
    if fuertes.contains(&Tema::Mail) {
        debiles.clear();
    }
    Tema::TODOS.into_iter().filter(|t| fuertes.contains(t) || debiles.contains(t)).collect()
}

/// ¿Es solo un saludo o un "gracias"? Ahí no hace falta ninguna herramienta.
fn es_charla(texto: &str) -> bool {
    const CHARLA: [&str; 16] = [
        "hola", "buenas", "buen", "buenos", "dia", "tardes", "noches", "gracias", "chau", "como", "andas", "estas",
        "va", "todo", "bien", "nova",
    ];
    let palabras = palabras(texto);
    !palabras.is_empty() && palabras.iter().all(|p| CHARLA.contains(&p.as_str()) || p.starts_with("jaj"))
}

/// Las herramientas para este pedido. `anterior` es el mensaje anterior del
/// usuario, si es de esta charla: un mensaje sin tema propio ("sí, el de
/// Física", "dale") sigue el tema de antes. `None` = todas las de siempre
/// (sin las de la compu).
pub fn para_el_pedido(texto: &str, anterior: Option<&str>) -> Option<Vec<&'static str>> {
    if es_charla(texto) {
        return Some(vec![]);
    }
    let mut elegidos = temas(texto);
    if elegidos.is_empty() {
        elegidos = anterior.map(temas).unwrap_or_default();
    }
    if elegidos.is_empty() {
        return None;
    }
    // Las responsabilidades automáticas salen de la agenda: si se habla de una
    // se puede necesitar la otra ("borrá el parcial y lo de estudiar").
    if elegidos.contains(&Tema::Agenda) && !elegidos.contains(&Tema::Responsabilidades) {
        elegidos.push(Tema::Responsabilidades);
    }
    let mut nombres: Vec<&'static str> = Vec::new();
    for tema in Tema::TODOS.into_iter().filter(|t| elegidos.contains(t)) {
        for nombre in tema.herramientas() {
            // `abrir_archivo` está en dos temas: va una vez.
            if !nombres.contains(nombre) {
                nombres.push(nombre);
            }
        }
    }
    Some(nombres)
}

/// Las de siempre, para cuando no se reconoce el tema (ver `definiciones_de`).
#[cfg(test)]
fn de_siempre() -> Vec<&'static str> {
    Tema::DE_SIEMPRE.into_iter().flat_map(|t| t.herramientas().iter().copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elegidas(texto: &str) -> Vec<&'static str> {
        para_el_pedido(texto, None).expect("debería reconocer el tema")
    }

    #[test]
    fn un_saludo_no_lleva_herramientas() {
        assert_eq!(para_el_pedido("Hola, ¿cómo andás?", None), Some(vec![]));
        assert_eq!(para_el_pedido("gracias nova jajaja", None), Some(vec![]));
        assert_eq!(para_el_pedido("buen día", Some("tengo parcial el jueves")), Some(vec![]));
    }

    #[test]
    fn futbol_solo_lleva_lo_de_futbol() {
        assert_eq!(elegidas("¿Cuándo juega Boca?"), ["consultar_partidos", "consultar_tabla", "consultar_jugador"]);
        assert!(elegidas("¿cómo le fue a Messi?").contains(&"consultar_jugador"));
    }

    #[test]
    fn la_agenda_trae_tambien_las_responsabilidades() {
        let h = elegidas("tengo parcial de Análisis el jueves a las 9");
        assert!(h.contains(&"crear_evento") && h.contains(&"crear_responsabilidad"));
        assert!(!h.contains(&"consultar_partidos") && !h.contains(&"consultar_noticias"));
        assert!(!h.iter().any(|n| crate::compu::herramientas::es_de_la_compu(n)));
    }

    #[test]
    fn reconoce_cada_tema() {
        assert!(elegidas("recordame comprar el regalo de Juan").contains(&"crear_responsabilidad"));
        assert!(elegidas("ya hice lo de la luz").contains(&"completar_responsabilidad"));
        assert!(elegidas("agregá la materia Física").contains(&"crear_materia"));
        assert_eq!(elegidas("¿qué noticias hay?"), ["consultar_noticias"]);
        assert!(elegidas("¿qué tengo mañana?").contains(&"resumen_del_dia"));
        assert!(elegidas("borrá lo del dentista").contains(&"borrar_evento"));
        assert!(elegidas("pasalo a las 10 de la tarde").contains(&"editar_evento"));
        assert!(elegidas("movelo al viernes").contains(&"editar_evento"));
        assert!(elegidas("¿qué tengo hoy?").contains(&"resumen_del_dia"));
    }

    #[test]
    fn una_respuesta_corta_sigue_el_tema_de_antes() {
        let h = para_el_pedido("sí, el de Física", Some("tengo parcial el jueves")).unwrap();
        assert!(h.contains(&"crear_evento"));
        let h = para_el_pedido("dale", Some("¿cuándo juega Boca?")).unwrap();
        assert_eq!(h, ["consultar_partidos", "consultar_tabla", "consultar_jugador"]);
        // Si el mensaje nuevo tiene su tema, no arrastra el de antes.
        let h = para_el_pedido("¿cuándo juega Boca?", Some("¿qué tengo mañana?")).unwrap();
        assert_eq!(h, ["consultar_partidos", "consultar_tabla", "consultar_jugador"]);
        let h = para_el_pedido("el primero", Some("abrí Visual Studio")).unwrap();
        assert!(h.contains(&"abrir_programa"));
    }

    #[test]
    fn si_no_reconoce_el_tema_van_todas_las_de_siempre() {
        assert_eq!(para_el_pedido("ponele color rojo", None), None);
        assert_eq!(para_el_pedido("sí", None), None);
        assert!(!de_siempre().iter().any(|n| crate::compu::herramientas::es_de_la_compu(n)));
    }

    // ---------- v0.7.1 ----------

    fn sin_agenda(h: &[&str]) -> bool {
        !h.contains(&"crear_evento") && !h.contains(&"crear_responsabilidad") && !h.contains(&"resumen_del_dia")
    }

    #[test]
    fn los_pedidos_de_la_compu_llevan_solo_lo_de_la_compu() {
        let h = elegidas("Oye Nova, poneme el primer video que sale cuando buscás Riquelme");
        assert!(h.contains(&"poner_video") && sin_agenda(&h), "{h:?}");
        let h = elegidas("Buscame en Google recetas de pizza");
        assert_eq!(h, ABRIR);
        let h = elegidas("Abrí Visual Studio Code");
        assert_eq!(h, ABRIR);
        let h = elegidas("abrime un video de lo-fi");
        assert!(h.contains(&"poner_video"));
        let h = elegidas("abrí la página de la facultad");
        assert_eq!(h, ABRIR);
        assert!(!elegidas("el 3 de abril tengo parcial").contains(&"abrir_pagina"));
        assert!(elegidas("tengo que entregar el tp de la facu").contains(&"crear_materia"));
    }

    #[test]
    fn un_cambio_de_archivo_no_trae_la_agenda() {
        let h = elegidas("En notas.txt cambiá martes por jueves");
        assert!(h.contains(&"cambiar_archivo") && sin_agenda(&h), "{h:?}");
        let h = elegidas("¿qué dice el archivo notas.txt?");
        assert!(h.contains(&"leer_archivo") && sin_agenda(&h));
        let h = elegidas("abrí la carpeta de descargas");
        assert!(h.contains(&"abrir_archivo") && sin_agenda(&h));
        assert_eq!(h.iter().filter(|n| **n == "abrir_archivo").count(), 1);
        let h = elegidas("deshacé eso");
        assert!(h.contains(&"deshacer_cambio"));
        let h = elegidas("creá un archivo compras con leche y huevos");
        assert!(h.contains(&"crear_archivo") && sin_agenda(&h), "{h:?}");
        let h = elegidas("borrá tp-viejo.docx");
        assert!(h.contains(&"borrar_archivo") && !h.contains(&"borrar_evento"), "{h:?}");
    }

    #[test]
    fn un_temporizador() {
        let h = elegidas("avisame en 10 minutos que saque la ropa");
        assert!(h.contains(&"poner_temporizador"), "{h:?}");
        assert!(!h.iter().any(|n| crate::compu::herramientas::es_de_la_compu(n)));
        assert!(elegidas("poneme una alarma a las 7").contains(&"poner_temporizador"));
    }

    #[test]
    fn la_musica_lleva_una_sola_herramienta() {
        assert_eq!(elegidas("pausá la música"), MUSICA);
        assert_eq!(elegidas("subí el volumen"), MUSICA);
        assert_eq!(elegidas("pasá al siguiente tema"), MUSICA);
        // "Siguiente" o "subí" solos no son música.
        assert!(!elegidas("la semana siguiente tengo parcial").contains(&"controlar_musica"));
    }

    // ---------- v0.7.4 ----------

    fn busca(h: &[&str]) -> bool {
        h.contains(&BUSCAR)
    }

    #[test]
    fn lo_actual_que_no_tiene_lo_busca_en_internet() {
        for pedido in [
            "Buscame en internet cuándo sale la nueva temporada de The Bear",
            "fijate quién ganó anoche River",
            "¿A qué hora abre el Coto de Cabildo?",
            "averiguá cuánto está el dólar blue",
            "¿cuándo se estrena la película de Mario?",
            "¿Cómo salió Racing?",
        ] {
            let h = elegidas(pedido);
            assert!(busca(&h), "{pedido}: {h:?}");
            assert!(!h.iter().any(|n| crate::compu::herramientas::es_de_la_compu(n)), "{pedido}: no abre el navegador");
        }
        // River: también lo de fútbol (por si es un partido contra Boca).
        assert!(elegidas("¿cuándo juega River?").contains(&"consultar_partidos"));
    }

    #[test]
    fn buscar_en_google_sigue_abriendo_el_navegador() {
        assert_eq!(elegidas("Buscame en Google recetas de pizza"), ABRIR);
        assert_eq!(elegidas("buscame recetas de pizza"), ABRIR);
        assert!(!busca(&elegidas("poneme un video de Riquelme")));
    }

    #[test]
    fn lo_que_ya_tiene_no_lo_busca() {
        assert!(!busca(&elegidas("¿cuándo juega Boca?")));
        assert!(!busca(&elegidas("¿qué tengo mañana?")));
        assert!(!busca(&elegidas("¿qué noticias hay?")));
        assert!(!busca(&elegidas("recordame comprar leche")));
        assert_eq!(para_el_pedido("hola Nova", None), Some(vec![]));
    }

    // ---------- v0.8 ----------

    #[test]
    fn la_musica_va_por_spotify() {
        for pedido in ["Poné algo para estudiar", "¿qué está sonando?", "pasá de tema", "pausá", "poneme una playlist de rock"] {
            let h = elegidas(pedido);
            assert_eq!(h, MUSICA, "{pedido}");
        }
        // Un video sigue siendo un video.
        assert!(elegidas("poneme un video de Riquelme").contains(&"poner_video"));
    }

    #[test]
    fn la_compu_lenta_y_cerrar_programas() {
        assert_eq!(elegidas("¿Por qué está lenta la compu?"), SISTEMA);
        assert_eq!(elegidas("cerrá Chrome"), SISTEMA);
        assert_eq!(elegidas("cerrá el que más consume"), SISTEMA);
        assert_eq!(elegidas("¿cuánto espacio me queda en el disco?"), SISTEMA);
        assert_eq!(elegidas("¿cuánta batería tengo?"), SISTEMA);
        // Abrir Chrome sigue siendo abrir.
        assert_eq!(elegidas("abrí Chrome"), ABRIR);
    }

    #[test]
    fn los_mails_llevan_solo_lo_de_gmail() {
        for pedido in [
            "¿Me llegó algo de la facu?",
            "¿qué mails importantes tengo?",
            "fijate si me escribió el profe de Análisis hoy",
            "revisá el correo",
            "contestale al profe que voy el jueves",
            "¿tengo algo nuevo en Gmail?",
        ] {
            let h = elegidas(pedido);
            assert!(h.contains(&"buscar_mails"), "{pedido}: {h:?}");
            assert!(!h.contains(&"crear_materia") && !h.contains(&"crear_evento"), "{pedido}: {h:?}");
        }
        // Sin tema reconocido no van las de Gmail.
        assert_eq!(para_el_pedido("ponele color rojo", None), None);
        assert!(!elegidas("¿qué tengo mañana?").contains(&"buscar_mails"));
        // "Dale" después de un mail sigue con Gmail (para el borrador).
        assert!(para_el_pedido("dale, decile que sí", Some("¿qué me escribió Juan por mail?")).unwrap().contains(&"crear_borrador"));
    }

    #[test]
    fn la_formacion_de_boca_sale_de_espn() {
        for pedido in [
            "¿Con qué 11 titular formó Boca ayer?",
            "¿cuál fue la formación de Boca?",
            "decime los titulares de Boca del último partido",
            "¿con qué once salió la Selección?",
        ] {
            let h = elegidas(pedido);
            assert!(h.contains(&FORMACION), "{pedido}: {h:?}");
            assert!(!h.contains(&"consultar_noticias"), "{pedido}: no son los titulares del diario");
            assert!(!busca(&h), "{pedido}: no hace falta buscar");
        }
        // Los titulares del diario siguen siendo noticias.
        assert_eq!(elegidas("leeme los titulares"), ["consultar_noticias"]);
        // "A las 11" no es una formación.
        assert!(!elegidas("tengo clase a las 11").contains(&FORMACION));
    }
}
