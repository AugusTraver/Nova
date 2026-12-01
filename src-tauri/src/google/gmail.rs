//! La API de Gmail (v1), con el mismo permiso que Calendar. Solo tres cosas:
//! buscar mails, leer uno y crear un borrador. Nova nunca manda nada: no hay
//! ninguna función que llame a `messages.send` ni a `drafts.send`.
//!
//! `ApiGmail` es un trait para que los tests usen un Gmail de mentira.

use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::calendario::Falla;
use super::sesion::Sesion;
use crate::dominio::gmail::{self, MailCrudo};

const BASE: &str = "https://gmail.googleapis.com/gmail/v1/users/me";

pub const SIN_PERMISO: &str = "Falta el permiso de Gmail: reconectá Google en Ajustes > Conexiones y aceptá leer los mails y crear borradores.";

pub trait ApiGmail {
    /// Los mails de una consulta de Gmail (`q`), los más nuevos primero,
    /// con encabezados y fragmento (sin el texto entero).
    async fn buscar(&self, consulta: &str, maximo: u32) -> Result<Vec<MailCrudo>, Falla>;
    /// Un mail con su texto.
    async fn leer(&self, id: &str) -> Result<MailCrudo, Falla>;
    /// Deja un borrador (MIME ya armado). Devuelve su id.
    async fn crear_borrador(&self, mime: &str, hilo: Option<&str>) -> Result<String, Falla>;
}

/// ¿Puede ser un id de Gmail? (Lo manda el modelo: que no meta otra cosa en la dirección.)
pub fn es_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_alphanumeric())
}

pub struct ClienteGmail {
    sesion: Arc<Sesion>,
}

impl ClienteGmail {
    pub fn nuevo(sesion: Arc<Sesion>) -> Self {
        ClienteGmail { sesion }
    }

    fn direccion(segmentos: &[&str]) -> Result<url::Url, Falla> {
        let mut url = url::Url::parse(BASE).map_err(|e| Falla::Otra(e.to_string()))?;
        if let Ok(mut s) = url.path_segments_mut() {
            s.extend(segmentos);
        }
        Ok(url)
    }

    async fn pedir(&self, metodo: Method, url: url::Url, cuerpo: Option<&Value>) -> Result<Value, Falla> {
        for intento in 0..2 {
            let token = self.sesion.acceso().await?;
            let mut pedido = self.sesion.http().request(metodo.clone(), url.clone()).bearer_auth(&token);
            if let Some(c) = cuerpo {
                pedido = pedido.json(c);
            }
            let respuesta = pedido.send().await.map_err(|e| Falla::SinRed(format!("No pude hablar con Gmail: {e}")))?;
            let estado = respuesta.status();
            if estado == StatusCode::UNAUTHORIZED && intento == 0 {
                self.sesion.olvidar_acceso();
                continue;
            }
            let texto = respuesta.text().await.map_err(|e| Falla::SinRed(e.to_string()))?;
            return match estado {
                s if s.is_success() => {
                    serde_json::from_str(if texto.trim().is_empty() { "{}" } else { &texto }).map_err(|e| Falla::Otra(format!("Gmail contestó algo raro: {e}")))
                }
                StatusCode::NOT_FOUND => Err(Falla::NoExiste),
                StatusCode::UNAUTHORIZED => Err(Falla::Permiso(super::oauth::PERMISO_VENCIDO.into())),
                StatusCode::FORBIDDEN if texto.contains("insufficient") || texto.contains("SCOPE") || texto.contains("has not been used") || texto.contains("disabled") => {
                    // Sin el permiso o sin la API de Gmail habilitada en el proyecto.
                    Err(Falla::Permiso(SIN_PERMISO.into()))
                }
                StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => Err(Falla::SinRed("Gmail pidió esperar un rato.".into())),
                s if s.is_server_error() => Err(Falla::SinRed(format!("Gmail no anda ({s})."))),
                s => Err(Falla::Otra(format!("Gmail contestó {s}: {}", texto.chars().take(200).collect::<String>()))),
            };
        }
        Err(Falla::Permiso(super::oauth::PERMISO_VENCIDO.into()))
    }
}

/// Los encabezados que se piden y se leen.
const ENCABEZADOS: [&str; 5] = ["From", "Subject", "Message-ID", "Reply-To", "Date"];

fn encabezado(payload: &Value, nombre: &str) -> Option<String> {
    payload["headers"]
        .as_array()?
        .iter()
        .find(|h| h["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(nombre)))
        .and_then(|h| h["value"].as_str())
        .map(String::from)
}

/// El texto de un mail: la parte `text/plain` o, si no hay, la `text/html`
/// pasada a texto. Busca adentro de las partes (`multipart/alternative`…).
pub fn extraer_cuerpo(payload: &Value) -> Option<String> {
    fn buscar(parte: &Value, tipo: &str) -> Option<String> {
        if parte["mimeType"].as_str() == Some(tipo)
            && let Some(datos) = parte["body"]["data"].as_str()
        {
            let bytes = gmail::decodificar_base64(datos)?;
            return Some(String::from_utf8_lossy(&bytes).into_owned());
        }
        parte["parts"].as_array()?.iter().find_map(|p| buscar(p, tipo))
    }
    buscar(payload, "text/plain").or_else(|| buscar(payload, "text/html").map(|h| gmail::html_a_texto(&h)))
}

/// Un mensaje de la API (`format=metadata` o `full`) a `MailCrudo`.
pub fn leer_mensaje(v: &Value) -> MailCrudo {
    let payload = &v["payload"];
    MailCrudo {
        id: v["id"].as_str().unwrap_or_default().into(),
        hilo: v["threadId"].as_str().unwrap_or_default().into(),
        de: encabezado(payload, "From").unwrap_or_default(),
        asunto: encabezado(payload, "Subject").unwrap_or_default(),
        fecha_ms: v["internalDate"].as_str().and_then(|s| s.parse().ok()).unwrap_or_default(),
        fragmento: v["snippet"].as_str().unwrap_or_default().into(),
        etiquetas: v["labelIds"].as_array().into_iter().flatten().filter_map(|e| e.as_str().map(String::from)).collect(),
        cuerpo: extraer_cuerpo(payload),
        id_mensaje: encabezado(payload, "Message-ID"),
        responder_a: encabezado(payload, "Reply-To"),
    }
}

impl ApiGmail for ClienteGmail {
    async fn buscar(&self, consulta: &str, maximo: u32) -> Result<Vec<MailCrudo>, Falla> {
        let mut url = Self::direccion(&["messages"])?;
        url.query_pairs_mut().append_pair("q", consulta).append_pair("maxResults", &maximo.clamp(1, 20).to_string());
        let lista = self.pedir(Method::GET, url, None).await?;
        let ids: Vec<&str> = lista["messages"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str()).collect();
        let mut mails = Vec::with_capacity(ids.len());
        // Uno por uno: son pocos (como mucho 20) y así no hace falta otra librería.
        for id in ids {
            let mut url = Self::direccion(&["messages", id])?;
            {
                let mut q = url.query_pairs_mut();
                q.append_pair("format", "metadata");
                for e in ENCABEZADOS {
                    q.append_pair("metadataHeaders", e);
                }
            }
            match self.pedir(Method::GET, url, None).await {
                Ok(v) => mails.push(leer_mensaje(&v)),
                // Se borró entre la lista y el pedido: se saltea.
                Err(Falla::NoExiste) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(mails)
    }

    async fn leer(&self, id: &str) -> Result<MailCrudo, Falla> {
        if !es_id(id) {
            return Err(Falla::NoExiste);
        }
        let mut url = Self::direccion(&["messages", id])?;
        url.query_pairs_mut().append_pair("format", "full");
        Ok(leer_mensaje(&self.pedir(Method::GET, url, None).await?))
    }

    async fn crear_borrador(&self, mime: &str, hilo: Option<&str>) -> Result<String, Falla> {
        let url = Self::direccion(&["drafts"])?;
        let mut mensaje = json!({ "raw": gmail::base64(mime.as_bytes(), true) });
        if let Some(h) = hilo.filter(|h| es_id(h)) {
            mensaje["threadId"] = json!(h);
        }
        let v = self.pedir(Method::POST, url, Some(&json!({ "message": mensaje }))).await?;
        Ok(v["id"].as_str().unwrap_or_default().into())
    }
}

/// Un Gmail de mentira: contesta con los mails que le dan y anota lo que le
/// piden (las consultas y los borradores).
#[cfg(test)]
#[derive(Default)]
pub struct GmailDePrueba {
    pub mails: Vec<MailCrudo>,
    pub falla: Option<Falla>,
    pub consultas: Mutex<Vec<String>>,
    pub borradores: Mutex<Vec<(String, Option<String>)>>,
}

#[cfg(test)]
impl ApiGmail for GmailDePrueba {
    async fn buscar(&self, consulta: &str, maximo: u32) -> Result<Vec<MailCrudo>, Falla> {
        self.consultas.lock().unwrap_or_else(|e| e.into_inner()).push(consulta.to_string());
        if let Some(f) = &self.falla {
            return Err(f.clone());
        }
        Ok(self.mails.iter().take(maximo as usize).map(|m| MailCrudo { cuerpo: None, ..m.clone() }).collect())
    }

    async fn leer(&self, id: &str) -> Result<MailCrudo, Falla> {
        if let Some(f) = &self.falla {
            return Err(f.clone());
        }
        self.mails.iter().find(|m| m.id == id).cloned().ok_or(Falla::NoExiste)
    }

    async fn crear_borrador(&self, mime: &str, hilo: Option<&str>) -> Result<String, Falla> {
        if let Some(f) = &self.falla {
            return Err(f.clone());
        }
        let mut b = self.borradores.lock().unwrap_or_else(|e| e.into_inner());
        b.push((mime.to_string(), hilo.map(String::from)));
        Ok(format!("borrador{}", b.len()))
    }
}

/// El Gmail que usa el asistente: el de verdad o uno de mentira.
pub enum Correo {
    Real(ClienteGmail),
    #[cfg(test)]
    Prueba(GmailDePrueba),
}

impl ApiGmail for Correo {
    async fn buscar(&self, consulta: &str, maximo: u32) -> Result<Vec<MailCrudo>, Falla> {
        match self {
            Correo::Real(c) => c.buscar(consulta, maximo).await,
            #[cfg(test)]
            Correo::Prueba(c) => c.buscar(consulta, maximo).await,
        }
    }

    async fn leer(&self, id: &str) -> Result<MailCrudo, Falla> {
        match self {
            Correo::Real(c) => c.leer(id).await,
            #[cfg(test)]
            Correo::Prueba(c) => c.leer(id).await,
        }
    }

    async fn crear_borrador(&self, mime: &str, hilo: Option<&str>) -> Result<String, Falla> {
        match self {
            Correo::Real(c) => c.crear_borrador(mime, hilo).await,
            #[cfg(test)]
            Correo::Prueba(c) => c.crear_borrador(mime, hilo).await,
        }
    }
}

impl Correo {
    /// ¿Se puede usar? El de verdad, si Google está conectado con Gmail.
    pub fn listo(&self, conexion: &rusqlite::Connection) -> bool {
        match self {
            Correo::Real(_) => super::mails::conectado(conexion),
            #[cfg(test)]
            Correo::Prueba(_) => true,
        }
    }

    #[cfg(test)]
    pub fn prueba(&self) -> &GmailDePrueba {
        match self {
            Correo::Prueba(p) => p,
            Correo::Real(_) => panic!("no es el Gmail de prueba"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_un_mensaje_de_la_api() {
        let texto = gmail::base64("Hola Augusto,\r\nEl parcial pasa al jueves.".as_bytes(), true);
        let html = gmail::base64(b"<p>Hola <b>HTML</b></p>", true);
        let v = json!({
            "id": "18c1a", "threadId": "18c19", "internalDate": "1796137200000",
            "snippet": "Hola Augusto, el parcial", "labelIds": ["INBOX", "UNREAD", "IMPORTANT"],
            "payload": {
                "mimeType": "multipart/alternative",
                "headers": [
                    { "name": "From", "value": "Prof. Pérez <perez@fi.uba.ar>" },
                    { "name": "Subject", "value": "Parcial" },
                    { "name": "Message-Id", "value": "<abc@mail.fi.uba.ar>" }
                ],
                "parts": [
                    { "mimeType": "text/html", "body": { "data": html } },
                    { "mimeType": "text/plain", "body": { "data": texto } }
                ]
            }
        });
        let m = leer_mensaje(&v);
        assert_eq!(m.id, "18c1a");
        assert_eq!(m.hilo, "18c19");
        assert_eq!(m.asunto, "Parcial");
        assert_eq!(m.fecha_ms, 1_796_137_200_000);
        assert!(m.sin_leer());
        assert_eq!(m.id_mensaje.as_deref(), Some("<abc@mail.fi.uba.ar>"));
        // Prefiere el texto plano.
        assert_eq!(m.cuerpo.as_deref(), Some("Hola Augusto,\r\nEl parcial pasa al jueves."));
        // Solo HTML: pasado a texto.
        let solo_html = json!({ "payload": { "mimeType": "text/html", "body": { "data": html } } });
        assert_eq!(leer_mensaje(&solo_html).cuerpo.as_deref().map(str::trim), Some("Hola HTML"));
    }

    #[test]
    fn solo_acepta_ids_de_gmail() {
        assert!(es_id("18c1a2b3c4d5e6f7"));
        assert!(!es_id("../drafts/send"));
        assert!(!es_id(""));
    }

    /// Con tu cuenta de verdad (Google conectado con Gmail desde Ajustes):
    /// `cargo test lee_mis_mails -- --ignored --nocapture`. Solo lee: busca
    /// los mails sin leer de los últimos 3 días y lee el primero.
    #[tokio::test]
    #[ignore]
    async fn lee_mis_mails() {
        let google = super::super::calendario::ClienteCalendar::nuevo().unwrap();
        let api = ClienteGmail::nuevo(google.sesion());
        let mails = api.buscar("in:inbox newer_than:3d", 5).await.unwrap();
        for m in &mails {
            println!("- {} · {} · {:?}", m.remitente().para_decir(), m.asunto, m.etiquetas);
        }
        if let Some(m) = mails.first() {
            let completo = api.leer(&m.id).await.unwrap();
            println!("\n{}", gmail::cuerpo_para_el_modelo(completo.cuerpo.as_deref().unwrap_or_default()));
        }
    }
}
