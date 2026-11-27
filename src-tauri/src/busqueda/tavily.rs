//! Tavily (v0.7.4): una API de búsqueda pensada para mandarle los resultados
//! a una IA. Devuelve fragmentos limpios de las páginas, sin publicidad ni
//! menús. El plan gratis da 1.000 créditos por mes, sin tarjeta: una búsqueda
//! común gasta 1 y una profunda, 2. Cuando se acaban, corta (no cobra).
//!
//! Igual que `compu/youtube.rs`: armar el pedido y leer la respuesta son
//! funciones puras con tests; solo `buscar` y `uso` salen a internet.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::dominio::busqueda::ResultadoWeb;

/// La cuenta del llavero donde va la key.
pub const CUENTA_LLAVERO: &str = "tavily";
const SITIO: &str = "https://api.tavily.com";
/// Se piden unos cuantos más de los que se usan: `elegir` descarta los
/// flojos y los repetidos.
const PEDIDOS: u32 = 6;
/// Redes sociales: se descartan en el pedido (y otra vez en `elegir`).
pub const SIN_REDES: [&str; 8] =
    ["facebook.com", "instagram.com", "tiktok.com", "x.com", "twitter.com", "pinterest.com", "threads.net", "youtube.com"];

/// Por qué no hubo resultados. En todos los casos Nova lo dice y ofrece
/// abrir la búsqueda en el navegador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SinBusqueda {
    SinKey,
    /// Se terminaron los créditos del mes.
    SinCupo,
    KeyMala,
    /// Demasiados pedidos seguidos: se puede probar en un rato.
    MuyRapido,
    SinInternet(String),
}

impl SinBusqueda {
    pub fn explicacion(&self) -> &'static str {
        match self {
            SinBusqueda::SinKey => "me falta la key del buscador (va en Ajustes)",
            SinBusqueda::SinCupo => "se acabaron las búsquedas gratis del mes",
            SinBusqueda::KeyMala => "el buscador no aceptó la key",
            SinBusqueda::MuyRapido => "el buscador pidió que espere un poco",
            SinBusqueda::SinInternet(_) => "no pude conectarme al buscador",
        }
    }
}

/// Lo que se busca.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub consulta: String,
    /// Resultados, noticias, algo de estos días: solo lo de la última semana.
    pub actualidad: bool,
    /// Más texto de cada página (gasta 2 créditos en vez de 1).
    pub profundo: bool,
}

/// El cuerpo del pedido. Siempre en "general" con Argentina, así los
/// horarios, precios y resultados salen de sitios de acá.
fn cuerpo(pedido: &Pedido) -> Value {
    let mut cuerpo = json!({
        "query": pedido.consulta,
        "search_depth": if pedido.profundo { "advanced" } else { "basic" },
        "max_results": PEDIDOS,
        "include_answer": false,
        "include_raw_content": false,
        "include_images": false,
        // Las redes traen opiniones y chistes, no datos.
        "exclude_domains": SIN_REDES,
    });
    if pedido.actualidad {
        // Lo de estos días sale mejor de los diarios (con fecha). Tavily no
        // deja elegir el país en este modo: va en la consulta.
        cuerpo["topic"] = json!("news");
        cuerpo["time_range"] = json!("week");
    } else {
        cuerpo["topic"] = json!("general");
        cuerpo["country"] = json!("argentina");
    }
    cuerpo
}

#[derive(Deserialize)]
struct Respuesta {
    #[serde(default)]
    results: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    content: String,
    score: Option<f64>,
    published_date: Option<String>,
}

/// Los códigos de error de Tavily: 401 key mala, 429 demasiado rápido, 432 y
/// 433 se pasó del plan.
fn error_de(estado: u16) -> Option<SinBusqueda> {
    match estado {
        200 => None,
        401 | 403 => Some(SinBusqueda::KeyMala),
        429 => Some(SinBusqueda::MuyRapido),
        432 | 433 => Some(SinBusqueda::SinCupo),
        otro => Some(SinBusqueda::SinInternet(format!("Tavily contestó {otro}"))),
    }
}

/// Lee la respuesta de la búsqueda (separado para testearlo sin red).
fn leer(estado: u16, texto: &str) -> Result<Vec<ResultadoWeb>, SinBusqueda> {
    if let Some(error) = error_de(estado) {
        return Err(error);
    }
    let respuesta: Respuesta = serde_json::from_str(texto).map_err(|e| SinBusqueda::SinInternet(e.to_string()))?;
    Ok(respuesta
        .results
        .into_iter()
        .map(|i| ResultadoWeb {
            titulo: i.title,
            direccion: i.url,
            fragmento: i.content,
            puntaje: i.score,
            fecha: i.published_date,
        })
        .collect())
}

/// Cuánto se usó y cuánto queda en el mes (para "Probar conexión").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uso {
    pub usado: u64,
    pub limite: Option<u64>,
}

fn leer_uso(estado: u16, texto: &str) -> Result<Uso, SinBusqueda> {
    if let Some(error) = error_de(estado) {
        return Err(error);
    }
    let v: Value = serde_json::from_str(texto).map_err(|e| SinBusqueda::SinInternet(e.to_string()))?;
    let numero = |a: &str, b: &str| v.get(a).and_then(|x| x.get(b)).and_then(Value::as_u64);
    // El límite de la key, si tiene uno; si no, el del plan.
    let usado = numero("key", "usage").or_else(|| numero("account", "plan_usage")).unwrap_or(0);
    let limite = numero("key", "limit").or_else(|| numero("account", "plan_limit"));
    Ok(Uso { usado, limite })
}

/// "Anda. Este mes usaste 12 de 1.000 créditos (una búsqueda gasta 1)."
pub fn texto_del_uso(uso: &Uso) -> String {
    let miles = |n: u64| {
        let texto = n.to_string();
        let mut con_puntos = String::new();
        for (i, c) in texto.chars().enumerate() {
            if i > 0 && (texto.len() - i) % 3 == 0 {
                con_puntos.push('.');
            }
            con_puntos.push(c);
        }
        con_puntos
    };
    match uso.limite {
        Some(limite) if uso.usado >= limite => {
            format!("La key anda, pero ya usaste los {} créditos del mes.", miles(limite))
        }
        Some(limite) => format!(
            "Anda. Este mes usaste {} de {} créditos (una búsqueda gasta 1).",
            miles(uso.usado),
            miles(limite)
        ),
        None => format!("Anda. Este mes usaste {} créditos.", miles(uso.usado)),
    }
}

/// Para mostrar una explicación sola, como oración.
pub fn con_mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    match letras.next() {
        Some(primera) => format!("{}{}.", primera.to_uppercase(), letras.as_str()),
        None => String::new(),
    }
}

fn cliente() -> Result<reqwest::Client, SinBusqueda> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .connect_timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| SinBusqueda::SinInternet(e.to_string()))
}

fn sin_internet(e: reqwest::Error) -> SinBusqueda {
    SinBusqueda::SinInternet(e.without_url().to_string())
}

/// La key va en el encabezado, nunca en la dirección, así no termina en la
/// consola si algo falla.
pub async fn buscar(pedido: &Pedido, key: Option<&str>) -> Result<Vec<ResultadoWeb>, SinBusqueda> {
    let key = key.map(str::trim).filter(|k| !k.is_empty()).ok_or(SinBusqueda::SinKey)?;
    let mut c = cuerpo(pedido);
    let resultados = pedir(&c, key).await?;
    // Con el país y la lista de dominios juntos, Tavily a veces no trae nada
    // ("horario de apertura Coto Cabildo": 0; sin el país, 6). Se prueba una
    // vez sin el país (1 crédito más, solo en ese caso).
    if resultados.is_empty() && sin_pais(&mut c) {
        return pedir(&c, key).await;
    }
    Ok(resultados)
}

/// Le saca el país al pedido. `false` si no tenía (el modo noticias).
fn sin_pais(cuerpo: &mut Value) -> bool {
    cuerpo.as_object_mut().is_some_and(|c| c.remove("country").is_some())
}

async fn pedir(cuerpo: &Value, key: &str) -> Result<Vec<ResultadoWeb>, SinBusqueda> {
    let respuesta =
        cliente()?.post(format!("{SITIO}/search")).bearer_auth(key).json(cuerpo).send().await.map_err(sin_internet)?;
    let estado = respuesta.status().as_u16();
    let texto = respuesta.text().await.map_err(sin_internet)?;
    leer(estado, &texto)
}

/// "Probar conexión": pregunta cuánto se usó, que no gasta créditos.
pub async fn uso(key: Option<&str>) -> Result<Uso, SinBusqueda> {
    let key = key.map(str::trim).filter(|k| !k.is_empty()).ok_or(SinBusqueda::SinKey)?;
    let respuesta = cliente()?.get(format!("{SITIO}/usage")).bearer_auth(key).send().await.map_err(sin_internet)?;
    let estado = respuesta.status().as_u16();
    let texto = respuesta.text().await.map_err(sin_internet)?;
    leer_uso(estado, &texto)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arma_el_pedido() {
        let mut p = Pedido { consulta: "quién ganó River anoche".into(), actualidad: true, profundo: false };
        let c = cuerpo(&p);
        assert_eq!(c["search_depth"], "basic");
        assert_eq!(c["topic"], "news");
        assert!(c.get("country").is_none(), "Tavily no lo acepta con noticias");
        assert_eq!(c["time_range"], "week");
        assert!(c["exclude_domains"].as_array().unwrap().contains(&json!("facebook.com")));
        assert_eq!(c["include_raw_content"], false, "páginas enteras no");
        p.actualidad = false;
        p.profundo = true;
        let c = cuerpo(&p);
        assert_eq!(c["search_depth"], "advanced");
        assert_eq!((c["topic"].as_str(), c["country"].as_str()), (Some("general"), Some("argentina")));
        assert!(c.get("time_range").is_none());
    }

    #[test]
    fn el_reintento_saca_solo_el_pais() {
        let p = Pedido { consulta: "horario de apertura Coto Cabildo".into(), actualidad: false, profundo: false };
        let mut c = cuerpo(&p);
        assert!(sin_pais(&mut c));
        assert!(c.get("country").is_none());
        assert!(c["exclude_domains"].is_array());
        // En noticias no hay país: no se repite.
        assert!(!sin_pais(&mut cuerpo(&Pedido { actualidad: true, ..p })));
    }

    #[test]
    fn lee_los_resultados() {
        let texto = r#"{"query":"x","results":[
            {"title":"River le ganó a Racing","url":"https://www.ole.com.ar/river/nota","content":"River ganó 2 a 1.","score":0.91,"published_date":"Wed, 25 Nov 2026"},
            {"title":"Otra","url":"https://www.tycsports.com/x","content":"Algo"}
        ],"response_time":1.2}"#;
        let r = leer(200, texto).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].direccion, "https://www.ole.com.ar/river/nota");
        assert_eq!(r[0].puntaje, Some(0.91));
        assert_eq!(r[1].puntaje, None);
        assert_eq!(leer(200, r#"{"results":[]}"#), Ok(vec![]));
    }

    #[test]
    fn entiende_los_errores() {
        assert_eq!(leer(401, r#"{"detail":{"error":"Unauthorized"}}"#), Err(SinBusqueda::KeyMala));
        assert_eq!(leer(432, "{}"), Err(SinBusqueda::SinCupo));
        assert_eq!(leer(433, "{}"), Err(SinBusqueda::SinCupo));
        assert_eq!(leer(429, "{}"), Err(SinBusqueda::MuyRapido));
        assert!(matches!(leer(500, ""), Err(SinBusqueda::SinInternet(_))));
        assert!(matches!(leer(200, "no es json"), Err(SinBusqueda::SinInternet(_))));
    }

    #[test]
    fn lee_el_uso() {
        let texto = r#"{"key":{"usage":150,"limit":null},"account":{"current_plan":"Researcher","plan_usage":150,"plan_limit":1000}}"#;
        assert_eq!(leer_uso(200, texto), Ok(Uso { usado: 150, limite: Some(1000) }));
        assert_eq!(leer_uso(200, r#"{"key":{"usage":3,"limit":500}}"#), Ok(Uso { usado: 3, limite: Some(500) }));
    }

    #[test]
    fn dice_cuanto_queda() {
        assert_eq!(
            texto_del_uso(&Uso { usado: 12, limite: Some(1000) }),
            "Anda. Este mes usaste 12 de 1.000 créditos (una búsqueda gasta 1)."
        );
        assert_eq!(texto_del_uso(&Uso { usado: 1000, limite: Some(1000) }), "La key anda, pero ya usaste los 1.000 créditos del mes.");
        assert_eq!(texto_del_uso(&Uso { usado: 0, limite: None }), "Anda. Este mes usaste 0 créditos.");
        assert_eq!(con_mayuscula(SinBusqueda::KeyMala.explicacion()), "El buscador no aceptó la key.");
    }

    #[tokio::test]
    async fn sin_key_no_sale_a_internet() {
        let p = Pedido { consulta: "x".into(), actualidad: false, profundo: false };
        assert_eq!(buscar(&p, None).await, Err(SinBusqueda::SinKey));
        assert_eq!(buscar(&p, Some("  ")).await, Err(SinBusqueda::SinKey));
        assert_eq!(uso(None).await, Err(SinBusqueda::SinKey));
    }

    /// Con la key de verdad (gasta 1 de los 1.000 créditos del mes):
    /// `cargo test busca_en_tavily -- --ignored --nocapture`.
    /// Con `NOVA_BUSQUEDA=...` busca otra cosa.
    #[tokio::test]
    #[ignore]
    async fn busca_en_tavily() {
        let key = crate::llavero::leer(CUENTA_LLAVERO).unwrap();
        // Con `NOVA_BUSQUEDA="horario Coto Cabildo"` busca eso (sin actualidad).
        let p = match std::env::var("NOVA_BUSQUEDA") {
            Ok(consulta) => Pedido { consulta, actualidad: false, profundo: false },
            Err(_) => Pedido { consulta: "River resultado último partido".into(), actualidad: true, profundo: false },
        };
        let resultados = buscar(&p, key.as_deref()).await.unwrap();
        for r in &resultados {
            println!("{:?} {} {:?} «{}»", r.puntaje, r.direccion, r.fecha, r.fragmento.chars().take(120).collect::<String>());
        }
        let elegidos = crate::dominio::busqueda::elegir(resultados, false);
        println!("{}", crate::dominio::busqueda::para_el_modelo(&p.consulta, &elegidos));
        assert!(!elegidos.is_empty());
        println!("{:?}", uso(key.as_deref()).await);
    }
}
