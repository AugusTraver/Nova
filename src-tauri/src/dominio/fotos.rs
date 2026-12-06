//! Las fotos del día de Boca (v0.9.1): qué archivos de la carpeta cuentan.

/// Solo imágenes que el panel sabe mostrar (por la extensión, sin importar mayúsculas).
pub fn es_foto(nombre: &str) -> bool {
    let Some((_, extension)) = nombre.rsplit_once('.') else { return false };
    matches!(extension.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp" | "avif")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_las_imagenes() {
        assert!(es_foto("01.jpg"));
        assert!(es_foto("Bombonera.JPEG"));
        assert!(es_foto("riquelme.webp"));
        assert!(!es_foto("desktop.ini"));
        assert!(!es_foto("sin_extension"));
        assert!(!es_foto("video.mp4"));
    }
}
