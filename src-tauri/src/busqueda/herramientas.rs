//! Las herramientas que salen a internet en el momento (v0.7.4).
//!
//! - `buscar_en_internet`: busca, se queda con pocos resultados recortados y
//!   se los pasa al modelo con el nombre de cada sitio. Si no hay nada
//!   confiable (o no hay internet, o se acabó el plan), deja preparado abrir
//!   la búsqueda en el navegador: lo confirma el usuario con un "sí", sin
//!   volver a llamar a la IA.
//! - `consultar_formacion`: con qué once salió Boca o la Selección, de ESPN.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::Red;
use super::tavily::{Pedido, SinBusqueda, con_mayuscula};
use crate::asistente::consultas;
use crate::asistente::herramientas::{AccionPendiente, Salida, funcion};
use crate::db::Db;
use crate::dominio::busqueda::{self, ResultadoWeb};
use crate::futbol::Formacion;
use crate::repos::Ahora;

pub const BUSCAR: &str = "buscar_en_internet";
pub const FORMACION: &str = "consultar_formacion";
/// Una consulta más larga que esto no es una búsqueda.
const LARGO_CONSULTA: usize = 200;

pub fn es_de_internet(nombre: &str) -> bool {
    nombre == BUSCAR || nombre == FORMACION
}

pub fn definiciones(nombres: &[&str]) -> Vec<Value> {
    let todas = [
        funcion(
            BUSCAR,
            "Busca en internet algo actual o que no sabés: resultados de otros equipos, horarios de un lugar, precios, \
             estrenos. No abre el navegador. No la uses para lo que ya está en tus datos.",
            json!({
                "consulta": { "type": "string", "description": "Lo que buscarías en Google, ej. 'horario Coto Cabildo'." },
                "actualidad": { "type": "boolean", "description": "true solo para resultados o noticias de estos días; no para horarios ni precios." },
                "profundo": { "type": "boolean", "description": "true solo si una búsqueda anterior no alcanzó." }
            }),
            &["consulta"],
        ),
        funcion(
            FORMACION,
            "Con qué once titulares salió Boca o la Selección en su último partido (o el que se está jugando).",
            json!({ "equipo": { "type": "string", "enum": ["boca", "seleccion"] } }),
            &[],
        ),
    ];
    todas.into_iter().filter(|d| d["function"]["name"].as_str().is_some_and(|n| nombres.contains(&n))).collect()
}

type Paso<T> = Result<T, String>;

fn leer<T: DeserializeOwned>(argumentos: &str) -> Paso<T> {
    let texto = if argumentos.trim().is_empty() { "{}" } else { argumentos };
    let mut valor: Value = serde_json::from_str(texto).map_err(|e| format!("Argumentos inválidos: {e}"))?;
    if let Some(campos) = valor.as_object_mut() {
        campos.retain(|_, v| !v.is_null());
    }
    serde_json::from_value(valor).map_err(|e| format!("Argumentos inválidos: {e}"))
}

/// Ejecuta una de estas herramientas. Nunca falla: los errores vuelven como
/// texto para el modelo. `puede_abrir`: si el acceso a la compu está
/// prendido (para ofrecer abrir la búsqueda en el navegador).
pub async fn ejecutar(red: &Red, db: &Db, nombre: &str, argumentos: &str, ahora: &Ahora, puede_abrir: bool) -> Salida {
    let resultado = match nombre {
        BUSCAR => match leer::<ArgsBuscar>(argumentos) {
            Ok(a) => buscar(red, a, puede_abrir).await,
            Err(e) => Err(e),
        },
        FORMACION => match leer::<ArgsFormacion>(argumentos) {
            Ok(a) => formacion(red, db, a, ahora).await,
            Err(e) => Err(e),
        },
        otro => Err(format!("No existe la herramienta «{otro}».")),
    };
    resultado.unwrap_or_else(|mensaje| Salida { para_modelo: json!({ "error": mensaje }).to_string(), ..Default::default() })
}

#[derive(Deserialize)]
struct ArgsBuscar {
    consulta: String,
    #[serde(default)]
    actualidad: bool,
    #[serde(default)]
    profundo: bool,
}

/// Una búsqueda y lo que queda de ella. Deja en la consola cuántos vinieron
/// y cuántos sirvieron, para entender por qué a veces no encuentra nada.
async fn intentar(red: &Red, pedido: &Pedido) -> Result<Vec<ResultadoWeb>, SinBusqueda> {
    let modo = if pedido.actualidad { "noticias" } else { "general" };
    let resultados = red.buscar(pedido).await?;
    let vinieron = resultados.len();
    let elegidos = busqueda::elegir(resultados, pedido.profundo);
    crate::registro!("Búsqueda ({modo}): «{}» → {vinieron} resultados, sirven {}.", pedido.consulta, elegidos.len());
    Ok(elegidos)
}

async fn buscar(red: &Red, a: ArgsBuscar, puede_abrir: bool) -> Paso<Salida> {
    let consulta = a.consulta.split_whitespace().collect::<Vec<_>>().join(" ");
    if consulta.is_empty() {
        return Err("Falta qué buscar.".into());
    }
    if consulta.chars().count() > LARGO_CONSULTA {
        return Err("La búsqueda es muy larga: usá solo las palabras clave.".into());
    }
    // Un horario o una dirección no es noticia, aunque el modelo pida
    // "actualidad": en modo noticias sale cualquier cosa.
    let actualidad = a.actualidad && !busqueda::es_dato_fijo(&consulta);
    let pedido = Pedido { consulta: consulta.clone(), actualidad, profundo: a.profundo };
    let mut elegidos = intentar(red, &pedido).await;
    // En modo noticias no salen horarios ni precios: si no quedó nada, se
    // prueba una vez en general (gasta 1 crédito más, solo en este caso).
    if actualidad && elegidos.as_ref().is_ok_and(Vec::is_empty) {
        let general = Pedido { actualidad: false, ..pedido };
        elegidos = intentar(red, &general).await;
    }
    match elegidos {
        Ok(elegidos) if !elegidos.is_empty() => {
            Ok(Salida { para_modelo: busqueda::para_el_modelo(&consulta, &elegidos).to_string(), ..Default::default() })
        }
        Ok(_) => Ok(sin_resultados(&consulta, "no encontré nada confiable", puede_abrir)),
        Err(motivo) => {
            if let SinBusqueda::SinInternet(detalle) = &motivo {
                crate::registro!("Búsqueda: {detalle}");
            }
            Ok(sin_resultados(&consulta, motivo.explicacion(), puede_abrir))
        }
    }
}

/// No hubo nada: se dice y, si se puede, se ofrece abrirlo en el navegador.
fn sin_resultados(consulta: &str, por_que: &str, puede_abrir: bool) -> Salida {
    if !puede_abrir {
        return Salida {
            para_modelo: json!({
                "sin_resultados": por_que,
                "nota": "Decile en pocas palabras que no lo encontraste y por qué. No inventes la respuesta.",
            })
            .to_string(),
            ..Default::default()
        };
    }
    // El motivo va en la pregunta: es lo que se ve (y se dice) mientras espera.
    let pregunta = format!("{} ¿Lo busco en el navegador?", con_mayuscula(por_que));
    Salida {
        para_modelo: json!({
            "sin_resultados": por_que,
            "esperando_confirmacion": pregunta,
            "nota": "Decí la pregunta de esperando_confirmacion, tal cual. No inventes la respuesta y no llames \
                     a buscar_en_google.",
        })
        .to_string(),
        pendiente: Some(AccionPendiente::AbrirBusqueda { consulta: consulta.to_string(), pregunta }),
        ..Default::default()
    }
}

#[derive(Deserialize)]
struct ArgsFormacion {
    equipo: Option<String>,
}

/// "Montero; Herrera, Di Lollo, Braida y Lozano; …": una línea por puesto,
/// del arquero a los delanteros (se lee bien en voz alta).
fn titulares(f: &Formacion) -> String {
    let linea = |nombres: &Vec<String>| match nombres.as_slice() {
        [] => String::new(),
        [uno] => uno.clone(),
        [resto @ .., ultimo] => format!("{} y {ultimo}", resto.join(", ")),
    };
    f.lineas.iter().map(linea).collect::<Vec<_>>().join("; ")
}

fn describir(f: &Formacion) -> Value {
    let mut v = json!({ "equipo": f.equipo, "titulares": titulares(f) });
    if let Some(esquema) = &f.esquema {
        v["esquema"] = json!(esquema);
    }
    v
}

async fn formacion(red: &Red, db: &Db, a: ArgsFormacion, ahora: &Ahora) -> Paso<Salida> {
    // La base se suelta antes de salir a internet.
    let partido = {
        let conexion = db.conexion();
        consultas::partido_de_la_formacion(&conexion, a.equipo.as_deref(), ahora)?
    };
    let espn = red.espn().ok_or("No pude preparar la conexión con ESPN.")?;
    let formaciones = espn.formaciones(&partido.partido_id).await.map_err(|e| e.to_string())?;
    let Some(propia) = formaciones.iter().find(|f| f.equipo_id == partido.equipo_id) else {
        return Err(format!("ESPN todavía no publicó la formación ({}).", partido.descripcion));
    };
    let mut v = json!({ "partido": partido.descripcion, "formacion": describir(propia) });
    if let Some(rival) = formaciones.iter().find(|f| f.equipo_id != partido.equipo_id) {
        v["rival"] = describir(rival);
    }
    Ok(Salida { para_modelo: v.to_string(), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repos::Ahora;

    fn resultado(direccion: &str, fragmento: &str) -> ResultadoWeb {
        ResultadoWeb {
            titulo: "River le ganó a Racing".into(),
            direccion: direccion.into(),
            fragmento: fragmento.into(),
            puntaje: Some(0.9),
            fecha: None,
        }
    }

    async fn correr(red: &Red, argumentos: Value, puede_abrir: bool) -> (Value, Salida) {
        let db = Db::de_conexion(crate::db::en_memoria());
        let s = ejecutar(red, &db, BUSCAR, &argumentos.to_string(), &Ahora::del_sistema(), puede_abrir).await;
        (serde_json::from_str(&s.para_modelo).unwrap(), s)
    }

    #[tokio::test]
    async fn busca_y_dice_de_donde_lo_saco() {
        let red = Red::de_prueba(Ok(vec![
            resultado("https://www.ole.com.ar/river/nota", "River le ganó 2 a 1 a Racing en el Monumental, con goles de Colidio."),
            resultado("https://www.tycsports.com/river", "Con goles de Colidio y Borja, River venció a Racing por 2 a 1."),
        ]));
        let (v, s) = correr(&red, json!({ "consulta": "  quién ganó River  ", "actualidad": true }), true).await;
        assert_eq!(v["resultados_de_internet"][0]["sitio"], "Olé");
        assert_eq!(v["resultados_de_internet"][1]["sitio"], "TyC Sports");
        assert!(s.pendiente.is_none());
        let pedidos = red.pedidos();
        assert_eq!(pedidos[0].consulta, "quién ganó River");
        assert!(pedidos[0].actualidad && !pedidos[0].profundo);
    }

    #[tokio::test]
    async fn sin_nada_confiable_ofrece_abrir_el_navegador() {
        let red = Red::de_prueba(Ok(vec![resultado("https://x.com/a", "poco")]));
        let (v, s) = correr(&red, json!({ "consulta": "quién ganó Racing", "actualidad": true }), true).await;
        // Primero en noticias y, como no salió nada, una vez en general.
        assert_eq!(red.pedidos().iter().map(|p| p.actualidad).collect::<Vec<_>>(), [true, false]);
        assert_eq!(v["sin_resultados"], "no encontré nada confiable");
        let Some(AccionPendiente::AbrirBusqueda { consulta, pregunta }) = s.pendiente else { panic!("{v}") };
        assert_eq!(consulta, "quién ganó Racing");
        assert_eq!(pregunta, "No encontré nada confiable. ¿Lo busco en el navegador?");
    }

    #[tokio::test]
    async fn un_horario_va_en_general_aunque_pida_actualidad() {
        let red = Red::de_prueba(Ok(vec![resultado("https://www.tiendeo.com.ar/coto", "Lunes a sábado de 8 a 21.")]));
        let (v, _) = correr(&red, json!({ "consulta": "horario Coto Cabildo", "actualidad": true }), true).await;
        assert_eq!(red.pedidos().iter().map(|p| p.actualidad).collect::<Vec<_>>(), [false]);
        assert_eq!(v["resultados_de_internet"][0]["sitio"], "Tiendeo");
    }

    #[tokio::test]
    async fn sin_cupo_o_sin_internet_lo_explica() {
        let red = Red::de_prueba(Err(SinBusqueda::SinCupo));
        let (v, _) = correr(&red, json!({ "consulta": "dólar blue" }), true).await;
        assert_eq!(v["sin_resultados"], "se acabaron las búsquedas gratis del mes");
        // Con la compu apagada no se ofrece abrir nada.
        let red = Red::de_prueba(Err(SinBusqueda::SinInternet("timeout".into())));
        let (v, s) = correr(&red, json!({ "consulta": "dólar blue" }), false).await;
        assert_eq!(v["sin_resultados"], "no pude conectarme al buscador");
        assert!(s.pendiente.is_none());
    }

    #[tokio::test]
    async fn rechaza_consultas_vacias_o_enormes() {
        let red = Red::de_prueba(Ok(vec![]));
        let (v, _) = correr(&red, json!({ "consulta": "   " }), true).await;
        assert!(v["error"].is_string());
        let (v, _) = correr(&red, json!({ "consulta": "a".repeat(300) }), true).await;
        assert!(v["error"].is_string());
        assert!(red.pedidos().is_empty(), "no gastó búsquedas");
    }

    #[test]
    fn dice_los_titulares_por_linea() {
        let f = Formacion {
            equipo_id: "5".into(),
            equipo: "Boca Juniors".into(),
            esquema: Some("4-3-3".into()),
            lineas: vec![
                vec!["Montero".into()],
                vec!["Herrera".into(), "Di Lollo".into(), "Braida".into(), "Lozano".into()],
                vec!["Paredes".into(), "Delgado".into()],
            ],
        };
        assert_eq!(titulares(&f), "Montero; Herrera, Di Lollo, Braida y Lozano; Paredes y Delgado");
        assert_eq!(describir(&f)["esquema"], "4-3-3");
    }

    #[test]
    fn las_definiciones_son_cortas() {
        let d = definiciones(&[BUSCAR, FORMACION]);
        assert_eq!(d.len(), 2);
        assert_eq!(definiciones(&[BUSCAR]).len(), 1);
        // Van en cada vuelta: unos 150 tokens la de buscar.
        let largo = serde_json::to_string(&definiciones(&[BUSCAR])).unwrap().len();
        assert!(largo < 800, "{largo}");
    }

    /// Lo mismo que hace Nova, con Tavily de verdad: noticias y, si no
    /// queda nada, general. Gasta 1 o 2 créditos. Con `NOVA_BUSQUEDA`.
    #[tokio::test]
    #[ignore]
    async fn busca_como_nova() {
        let consulta = std::env::var("NOVA_BUSQUEDA").unwrap_or_else(|_| "horario apertura Coto Cabildo".into());
        let (v, _) = correr(&Red::real(), json!({ "consulta": consulta, "actualidad": true }), true).await;
        println!("{v}");
        assert!(v["resultados_de_internet"].is_array());
    }
}
