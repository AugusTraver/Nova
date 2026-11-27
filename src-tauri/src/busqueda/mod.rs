//! Lo que Nova busca al momento en internet (v0.7.4, SPEC 5.11).
//!
//! - `dominio::busqueda`: lo puro (qué resultados quedan, el nombre del sitio,
//!   el recorte para no gastar tokens).
//! - `tavily`: la API de búsqueda.
//! - `herramientas`: lo que ve el modelo (`buscar_en_internet` y
//!   `consultar_formacion`, que le pide a ESPN con qué once salió Boca).
//!
//! A diferencia de las consultas de v0.4, estas no leen la caché: salen a
//! internet en el momento, porque se piden pocas veces y la respuesta cambia.

pub mod herramientas;
pub mod tavily;

use crate::dominio::busqueda::ResultadoWeb;
use crate::futbol::espn::ClienteEspn;
use tavily::{Pedido, SinBusqueda};

/// De dónde salen los resultados. En los tests, unos escritos de antemano.
enum Fuente {
    Tavily { leer_key: fn() -> Option<String> },
    #[cfg(test)]
    Prueba { resultado: Result<Vec<ResultadoWeb>, SinBusqueda>, pedidos: std::sync::Mutex<Vec<Pedido>> },
}

/// El estado de la búsqueda dentro del asistente.
pub struct Red {
    fuente: Fuente,
    /// Para las formaciones. `None` si no se pudo preparar (o en los tests).
    espn: Option<ClienteEspn>,
}

impl Red {
    pub fn real() -> Self {
        Red {
            fuente: Fuente::Tavily { leer_key: || crate::llavero::leer(tavily::CUENTA_LLAVERO).ok().flatten() },
            espn: ClienteEspn::nuevo().ok(),
        }
    }

    pub async fn buscar(&self, pedido: &Pedido) -> Result<Vec<ResultadoWeb>, SinBusqueda> {
        match &self.fuente {
            Fuente::Tavily { leer_key } => tavily::buscar(pedido, leer_key().as_deref()).await,
            #[cfg(test)]
            Fuente::Prueba { resultado, pedidos } => {
                pedidos.lock().unwrap().push(pedido.clone());
                resultado.clone()
            }
        }
    }

    pub fn espn(&self) -> Option<&ClienteEspn> {
        self.espn.as_ref()
    }
}

#[cfg(test)]
impl Red {
    /// Un buscador que siempre contesta `resultado` y anota lo que le piden.
    pub fn de_prueba(resultado: Result<Vec<ResultadoWeb>, SinBusqueda>) -> Self {
        Red { fuente: Fuente::Prueba { resultado, pedidos: Default::default() }, espn: None }
    }

    pub fn pedidos(&self) -> Vec<Pedido> {
        match &self.fuente {
            Fuente::Prueba { pedidos, .. } => pedidos.lock().unwrap().clone(),
            Fuente::Tavily { .. } => vec![],
        }
    }
}
