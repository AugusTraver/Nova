//! Música (v0.8, SPEC 5.14): lo puro. Qué poner de lo que encontró Spotify,
//! en qué dispositivo y cómo se dice qué está sonando.

use serde::{Deserialize, Serialize};

/// Lo que está sonando (de Spotify o de los controles de medios de Windows).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sonando {
    pub titulo: String,
    pub artistas: Vec<String>,
    /// `false` si está en pausa.
    pub sonando: bool,
    /// "Spotify", "Chrome"… si se sabe.
    pub donde: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dispositivo {
    pub id: String,
    pub nombre: String,
    pub activo: bool,
    /// Spotify no deja controlarlo desde la API.
    pub restringido: bool,
    /// "Computer", "Smartphone", "Speaker"…
    pub tipo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Playlist {
    pub nombre: String,
    pub uri: String,
    pub de: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tema {
    pub nombre: String,
    pub uri: String,
    pub artistas: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resultados {
    pub playlists: Vec<Playlist>,
    pub temas: Vec<Tema>,
}

/// Lo que se pone: una playlist entera o un tema.
#[derive(Debug, Clone, PartialEq)]
pub enum Reproducible {
    Playlist(Playlist),
    Tema(Tema),
}

impl Reproducible {
    pub fn nombre(&self) -> String {
        match self {
            Reproducible::Playlist(p) => format!("la playlist «{}»", p.nombre),
            Reproducible::Tema(t) => format!("«{}» de {}", t.nombre, lista(&t.artistas)),
        }
    }
}

fn lista(cosas: &[String]) -> String {
    match cosas {
        [] => "alguien".into(),
        [una] => una.clone(),
        [primeras @ .., ultima] => format!("{} y {ultima}", primeras.join(", ")),
    }
}

/// "Algo para estudiar" es una playlist; "poné Bohemian Rhapsody", un tema.
pub fn elegir(r: &Resultados, prefiere_tema: bool) -> Option<Reproducible> {
    let tema = r.temas.first().cloned().map(Reproducible::Tema);
    // Entre las playlists, primero las de Spotify (suelen ser las buenas).
    let playlist = r
        .playlists
        .iter()
        .find(|p| p.de.eq_ignore_ascii_case("spotify"))
        .or_else(|| r.playlists.first())
        .cloned()
        .map(Reproducible::Playlist);
    if prefiere_tema { tema.or(playlist) } else { playlist.or(tema) }
}

/// Dónde poner música: el que ya está activo; si no, una compu; si no,
/// cualquiera que se deje controlar.
pub fn dispositivo_para(dispositivos: &[Dispositivo]) -> Option<&Dispositivo> {
    let libres = || dispositivos.iter().filter(|d| !d.restringido);
    libres()
        .find(|d| d.activo)
        .or_else(|| libres().find(|d| d.tipo.eq_ignore_ascii_case("computer")))
        .or_else(|| libres().next())
}

/// "Está sonando «Song 2» de Blur en Spotify."
pub fn decir(s: &Sonando) -> String {
    let donde = s.donde.as_ref().map(|d| format!(" en {d}")).unwrap_or_default();
    let que = if s.artistas.is_empty() { format!("«{}»", s.titulo) } else { format!("«{}» de {}", s.titulo, lista(&s.artistas)) };
    if s.sonando { format!("Está sonando {que}{donde}.") } else { format!("Está en pausa {que}{donde}.") }
}

/// El ID del cliente de Spotify: 32 letras y números (hexadecimal).
pub fn validar_cliente_id(id: &str) -> Result<(), String> {
    if id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err("Ese ID no parece de Spotify: son 32 letras y números (en el panel de desarrolladores, «Client ID»).".into())
    }
}

/// De qué programa viene lo que suena en Windows ("Spotify.exe" → "Spotify").
pub fn nombre_de_app(id: &str) -> Option<String> {
    let id = id.trim();
    if id.is_empty() {
        return None;
    }
    let base = id.rsplit(['\\', '!']).next().unwrap_or(id);
    let base = base.strip_suffix(".exe").or_else(|| base.strip_suffix(".EXE")).unwrap_or(base);
    let conocido = match base.to_lowercase().as_str() {
        "spotify" | "spotifyab.spotifymusic_zpdnekdrzrea0" => "Spotify",
        "chrome" => "Chrome",
        "msedge" => "Edge",
        "firefox" | "308046b0af4a39cb" => "Firefox",
        _ => "",
    };
    if !conocido.is_empty() {
        return Some(conocido.into());
    }
    let mut letras = base.chars();
    letras.next().map(|p| p.to_uppercase().chain(letras).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resultados() -> Resultados {
        Resultados {
            playlists: vec![
                Playlist { nombre: "lofi para estudiar".into(), uri: "spotify:playlist:a".into(), de: "Juan".into() },
                Playlist { nombre: "Lo-Fi Beats".into(), uri: "spotify:playlist:b".into(), de: "Spotify".into() },
            ],
            temas: vec![Tema { nombre: "Song 2".into(), uri: "spotify:track:c".into(), artistas: vec!["Blur".into()] }],
        }
    }

    #[test]
    fn elige_la_playlist_de_spotify_o_el_tema() {
        let r = resultados();
        assert_eq!(elegir(&r, false).unwrap().nombre(), "la playlist «Lo-Fi Beats»");
        assert_eq!(elegir(&r, true).unwrap().nombre(), "«Song 2» de Blur");
        let solo_temas = Resultados { playlists: vec![], ..r };
        assert!(matches!(elegir(&solo_temas, false), Some(Reproducible::Tema(_))));
        assert_eq!(elegir(&Resultados::default(), false), None);
    }

    #[test]
    fn elige_el_dispositivo() {
        let d = |id: &str, activo: bool, restringido: bool, tipo: &str| Dispositivo {
            id: id.into(),
            nombre: id.into(),
            activo,
            restringido,
            tipo: tipo.into(),
        };
        assert_eq!(dispositivo_para(&[d("cel", false, false, "Smartphone"), d("pc", false, false, "Computer")]).unwrap().id, "pc");
        assert_eq!(dispositivo_para(&[d("pc", false, false, "Computer"), d("parlante", true, false, "Speaker")]).unwrap().id, "parlante");
        assert_eq!(dispositivo_para(&[d("tele", true, true, "TV")]), None);
        assert_eq!(dispositivo_para(&[]), None);
    }

    #[test]
    fn dice_que_suena() {
        let s = Sonando { titulo: "Song 2".into(), artistas: vec!["Blur".into()], sonando: true, donde: Some("Spotify".into()) };
        assert_eq!(decir(&s), "Está sonando «Song 2» de Blur en Spotify.");
        let s = Sonando { sonando: false, donde: None, artistas: vec![], ..s };
        assert_eq!(decir(&s), "Está en pausa «Song 2».");
    }

    #[test]
    fn valida_el_id_del_cliente() {
        assert!(validar_cliente_id("0123456789abcdef0123456789ABCDEF").is_ok());
        assert!(validar_cliente_id("no-es-un-id").is_err());
    }

    #[test]
    fn nombra_la_app() {
        assert_eq!(nombre_de_app("Spotify.exe").as_deref(), Some("Spotify"));
        assert_eq!(nombre_de_app("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify").as_deref(), Some("Spotify"));
        assert_eq!(nombre_de_app("chrome").as_deref(), Some("Chrome"));
        assert_eq!(nombre_de_app("vlc.exe").as_deref(), Some("Vlc"));
        assert_eq!(nombre_de_app(""), None);
    }
}
