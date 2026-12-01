//! Nova habla sola (v0.8, SPEC 5.15): de los avisos que salen como
//! notificación, cuáles además se dicen en voz alta y cuándo. Lógica pura.
//!
//! Se dice solo lo que importa (un mail importante, algo de la agenda que
//! está por empezar o la hora de salir, un gol), si estás en la compu (sin
//! la sesión bloqueada), fuera de "no molestar" y con el panel cerrado (con
//! el panel abierto estás hablando con Nova: no se la interrumpe). Como
//! mucho un aviso hablado cada `ESPERA_ENTRE_AVISOS`; el gol no espera.
//! Si no corresponde hablar, queda solo la notificación.

use chrono::{DateTime, Duration, FixedOffset};

use super::avisos::Aviso;

/// Entre un aviso hablado y el siguiente.
pub const ESPERA_ENTRE_AVISOS: i64 = 15;
/// Cuántos se dicen juntos como mucho; del resto se dice cuántos quedan.
const MAXIMO_JUNTOS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoAviso {
    Evento,
    Salir,
    Vencimientos,
    Partido,
    Mail,
    Gol,
    Temporizador,
    Otro,
}

/// El tipo sale de la clave ("mail:18c1", "evento:12:…").
pub fn tipo_de(aviso: &Aviso) -> TipoAviso {
    match aviso.clave.split(':').next().unwrap_or_default() {
        "evento" => TipoAviso::Evento,
        "salir" => TipoAviso::Salir,
        "vence" => TipoAviso::Vencimientos,
        "partido" => TipoAviso::Partido,
        "mail" => TipoAviso::Mail,
        "gol" => TipoAviso::Gol,
        "temporizador" => TipoAviso::Temporizador,
        _ => TipoAviso::Otro,
    }
}

/// ¿Este tipo se dice en voz alta? Lo demás queda en la notificación.
fn se_dice(tipo: TipoAviso) -> bool {
    matches!(tipo, TipoAviso::Evento | TipoAviso::Salir | TipoAviso::Mail | TipoAviso::Gol | TipoAviso::Temporizador)
}

/// Lo que no espera a que pasen los 15 minutos: el gol y lo que pediste vos.
fn no_espera(tipo: TipoAviso) -> bool {
    matches!(tipo, TipoAviso::Gol | TipoAviso::Temporizador)
}

/// Cómo está la compu ahora.
#[derive(Debug, Clone)]
pub struct Situacion {
    /// El interruptor de Ajustes > Avisos.
    pub hablar_sola: bool,
    pub sesion_bloqueada: bool,
    pub en_no_molestar: bool,
    pub panel_abierto: bool,
    /// La última vez que habló sola (en memoria).
    pub ultima_vez: Option<DateTime<FixedOffset>>,
    pub ahora: DateTime<FixedOffset>,
}

/// Cómo se dice un aviso (más corto que la notificación).
pub fn como_se_dice(aviso: &Aviso) -> String {
    let cuerpo = aviso.cuerpo.trim_end_matches('.');
    match tipo_de(aviso) {
        TipoAviso::Mail => format!("Te llegó un mail de {}: {}.", aviso.titulo.trim_start_matches("Mail de "), cuerpo),
        TipoAviso::Evento => format!("{}. {}.", aviso.titulo, cuerpo),
        TipoAviso::Gol => format!("{} {}.", aviso.titulo, cuerpo),
        _ => format!("{}. {}.", aviso.titulo.trim_end_matches('.'), cuerpo),
    }
}

/// Lo que Nova dice ahora, o `None` si se calla (queda la notificación).
pub fn que_decir(avisos: &[Aviso], s: &Situacion) -> Option<String> {
    // Un temporizador lo pediste vos: suena aunque sea "no molestar".
    let pedido_por_vos = |a: &&Aviso| tipo_de(a) == TipoAviso::Temporizador;
    if !s.hablar_sola || s.sesion_bloqueada {
        return None;
    }
    let reciente = s.ultima_vez.is_some_and(|u| s.ahora - u < Duration::minutes(ESPERA_ENTRE_AVISOS));
    let decibles: Vec<&Aviso> = avisos
        .iter()
        .filter(|a| se_dice(tipo_de(a)))
        .filter(|a| !s.en_no_molestar || pedido_por_vos(a))
        // Con el panel abierto solo lo que no espera (el gol se festeja igual).
        .filter(|a| !s.panel_abierto || no_espera(tipo_de(a)))
        .filter(|a| !reciente || no_espera(tipo_de(a)))
        .collect();
    if decibles.is_empty() {
        return None;
    }
    let mut frases: Vec<String> = decibles.iter().take(MAXIMO_JUNTOS).map(|a| como_se_dice(a)).collect();
    let quedan = decibles.len().saturating_sub(MAXIMO_JUNTOS);
    if quedan > 0 {
        frases.push(if quedan == 1 { "Y tenés un aviso más.".into() } else { format!("Y tenés {quedan} avisos más.") });
    }
    Some(frases.join(" "))
}

/// ¿Cuenta como "habló sola" para la espera de 15 minutos? Lo que pediste
/// vos (un temporizador) no la corre.
pub fn cuenta_para_la_espera(avisos: &[Aviso]) -> bool {
    avisos.iter().any(|a| se_dice(tipo_de(a)) && tipo_de(a) != TipoAviso::Temporizador)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(hora: &str) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(&format!("2026-12-01T{hora}:00-03:00")).unwrap()
    }

    fn aviso(clave: &str, titulo: &str, cuerpo: &str) -> Aviso {
        Aviso { clave: clave.into(), titulo: titulo.into(), cuerpo: cuerpo.into() }
    }

    fn mail() -> Aviso {
        aviso("mail:18c1", "Mail de Prof. Pérez", "Cambio de fecha del parcial")
    }

    fn situacion() -> Situacion {
        Situacion { hablar_sola: true, sesion_bloqueada: false, en_no_molestar: false, panel_abierto: false, ultima_vez: None, ahora: t("15:00") }
    }

    #[test]
    fn dice_el_mail_importante() {
        assert_eq!(que_decir(&[mail()], &situacion()).as_deref(), Some("Te llegó un mail de Prof. Pérez: Cambio de fecha del parcial."));
    }

    #[test]
    fn se_calla_si_no_estas_o_no_corresponde() {
        let a = [mail()];
        assert_eq!(que_decir(&a, &Situacion { hablar_sola: false, ..situacion() }), None);
        assert_eq!(que_decir(&a, &Situacion { sesion_bloqueada: true, ..situacion() }), None);
        assert_eq!(que_decir(&a, &Situacion { en_no_molestar: true, ..situacion() }), None);
        assert_eq!(que_decir(&a, &Situacion { panel_abierto: true, ..situacion() }), None);
        // Los vencimientos y el arranque del partido quedan en la notificación.
        let solo_notificacion = [aviso("vence:2026-12-01", "Hoy vence", "TP de Física."), aviso("partido:1", "Arranca Boca", "Contra Racing")];
        assert_eq!(que_decir(&solo_notificacion, &situacion()), None);
    }

    #[test]
    fn no_habla_seguido_salvo_el_gol() {
        let hace_un_rato = Situacion { ultima_vez: Some(t("14:50")), ..situacion() };
        assert_eq!(que_decir(&[mail()], &hace_un_rato), None);
        let gol = aviso("gol:401:2-1", "¡Gol de Boca!", "Va 2 a 1 contra Racing");
        assert_eq!(que_decir(&[gol.clone()], &hace_un_rato).as_deref(), Some("¡Gol de Boca! Va 2 a 1 contra Racing."));
        // El gol se dice aunque el panel esté abierto.
        assert!(que_decir(&[gol], &Situacion { panel_abierto: true, ..situacion() }).is_some());
        // Pasados los 15 minutos, sí.
        let hace_rato = Situacion { ultima_vez: Some(t("14:40")), ..situacion() };
        assert!(que_decir(&[mail()], &hace_rato).is_some());
    }

    #[test]
    fn junta_como_mucho_dos() {
        let evento = aviso("evento:3:2026-12-01T15:30:00-03:00", "Parcial de Análisis", "Empieza en 30 minutos, a las 15:30.");
        let otro = aviso("mail:2", "Mail de Mamá", "Domingo");
        let otro_mas = aviso("mail:3", "Mail de Juan", "Asado");
        let dicho = que_decir(&[evento, mail(), otro, otro_mas], &situacion()).unwrap();
        assert_eq!(
            dicho,
            "Parcial de Análisis. Empieza en 30 minutos, a las 15:30. Te llegó un mail de Prof. Pérez: Cambio de fecha del parcial. Y tenés 2 avisos más."
        );
    }

    #[test]
    fn el_temporizador_suena_aunque_sea_no_molestar() {
        let t = aviso("temporizador:4", "Nova te avisa", "Sacar la ropa");
        assert!(que_decir(&[t.clone()], &Situacion { en_no_molestar: true, ..situacion() }).is_some());
        assert!(!cuenta_para_la_espera(&[t]));
        assert!(cuenta_para_la_espera(&[mail()]));
    }
}
