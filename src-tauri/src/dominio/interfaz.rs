//! Cómo se ve el panel (v0.9.1, Ajustes > Interfaz): el estilo elegido y
//! cada pieza (fondo, centro, orden de los widgets, letra, color...). Los
//! estilos predefinidos viven en la interfaz (src/lib/interfaz.ts); acá solo
//! se valida y se guarda lo elegido.
//!
//! Cada enum se guarda como texto en camelCase ("esferaRio"): `serde` rechaza
//! cualquier valor que no esté en la lista.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Fondo {
    #[default]
    Vidrio,
    Cielo,
    Negro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Centro {
    #[default]
    EsferaRio,
    EsferaLuz,
    Nada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Orden {
    #[default]
    Nova,
    Esquinas,
    Orbita,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Widgets {
    #[default]
    Sueltos,
    Tarjetas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Letra {
    #[default]
    Geist,
    Fraunces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Acento {
    #[default]
    Azul,
    Violeta,
    Verde,
    Naranja,
    Oro,
}

/// Cuándo se pone azul y oro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ModoBoca {
    /// Los días que juega.
    #[default]
    Auto,
    Siempre,
    Nunca,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Interfaz {
    /// El estilo de base ("esferaRio", "atmosfera"...) o "personalizado".
    pub estilo: String,
    pub fondo: Fondo,
    pub centro: Centro,
    pub orden: Orden,
    pub widgets: Widgets,
    pub letra: Letra,
    pub acento: Acento,
    pub boca: ModoBoca,
    pub fotos_boca: bool,
    pub isla: bool,
    pub rio: bool,
    /// La animación del centro (apagada queda quieta).
    pub movimiento: bool,
}

impl Default for Interfaz {
    fn default() -> Self {
        Self {
            estilo: "esferaRio".into(),
            fondo: Fondo::default(),
            centro: Centro::default(),
            orden: Orden::default(),
            widgets: Widgets::default(),
            letra: Letra::default(),
            acento: Acento::default(),
            boca: ModoBoca::default(),
            fotos_boca: true,
            isla: true,
            rio: true,
            movimiento: true,
        }
    }
}

/// Lo que no cubren los tipos: el nombre del estilo.
pub fn validar(interfaz: Interfaz) -> Result<Interfaz, String> {
    let nombre_valido = !interfaz.estilo.is_empty()
        && interfaz.estilo.len() <= 40
        && interfaz.estilo.chars().all(|c| c.is_ascii_alphanumeric());
    if !nombre_valido {
        return Err("Ese estilo no existe.".into());
    }
    Ok(interfaz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_lo_guardado_y_completa_lo_que_falta() {
        let leida: Interfaz = serde_json::from_str(r#"{"estilo":"atmosfera","fondo":"cielo","centro":"esferaLuz"}"#).unwrap();
        assert_eq!(leida.fondo, Fondo::Cielo);
        assert_eq!(leida.centro, Centro::EsferaLuz);
        assert!(leida.isla && leida.rio);
        assert_eq!(leida.boca, ModoBoca::Auto);
    }

    #[test]
    fn rechaza_valores_que_no_existen() {
        assert!(serde_json::from_str::<Interfaz>(r#"{"fondo":"rosa"}"#).is_err());
        assert!(validar(Interfaz { estilo: "<script>".into(), ..Interfaz::default() }).is_err());
        assert!(validar(Interfaz::default()).is_ok());
    }

    #[test]
    fn se_guarda_en_camel_case() {
        let texto = serde_json::to_string(&Interfaz::default()).unwrap();
        assert!(texto.contains(r#""centro":"esferaRio""#) && texto.contains(r#""fotosBoca":true"#));
    }
}
