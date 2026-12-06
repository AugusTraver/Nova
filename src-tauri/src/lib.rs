//! Punto de entrada de la app. `main.rs` solo llama a `run()`.

// Va primero: define el macro `registro!` que usan los demás.
#[macro_use]
mod registro;
mod arranque;
mod asistente;
mod atajos;
mod bandeja;
mod busqueda;
mod clima;
mod comandos;
mod compu;
mod db;
mod dominio;
mod error;
mod fondo;
mod futbol;
mod google;
mod llavero;
mod medicion;
mod notificaciones;
mod noticias;
mod repos;
mod respaldo;
mod spotify;
mod ventana;
mod voz;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::asistente::ciclo::Asistente;
use crate::db::Db;
use crate::repos::{Ahora, automaticas, preferencias};

/// Lo llama `main.rs` con `--borrar-llavero` (desde el desinstalador).
pub fn borrar_llavero() {
    llavero::borrar_todo();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Tiene que ir primero (v0.9): si ya hay una Nova abierta, esta se
        // cierra enseguida y la otra muestra el panel.
        .plugin(tauri_plugin_single_instance::init(|app, _argumentos, _carpeta| {
            registro!("Ya había una Nova abierta: muestro el panel.");
            ventana::mostrar(app);
        }))
        .plugin(tauri_plugin_opener::init())
        // Elegir carpetas permitidas en Ajustes (v0.7.1).
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            ventana::ocultar_panel,
            comandos::listar_materias,
            comandos::crear_materia,
            comandos::editar_materia,
            comandos::borrar_materia,
            comandos::listar_ocurrencias,
            comandos::crear_evento,
            comandos::editar_evento,
            comandos::borrar_evento,
            comandos::saltear_fecha,
            comandos::listar_responsabilidades,
            comandos::crear_responsabilidad,
            comandos::editar_responsabilidad,
            comandos::marcar_responsabilidad,
            comandos::borrar_responsabilidad,
            comandos::sincronizar_automaticas,
            comandos::obtener_ajustes,
            comandos::guardar_ajustes,
            comandos::enviar_mensaje,
            comandos::confirmar_accion,
            comandos::borrar_historial,
            comandos::obtener_ajustes_ia,
            comandos::guardar_ajustes_ia,
            comandos::guardar_api_key,
            comandos::probar_conexion,
            comandos::obtener_ajustes_compu,
            comandos::guardar_ajustes_compu,
            comandos::guardar_key_youtube,
            comandos::obtener_busqueda,
            comandos::guardar_key_busqueda,
            comandos::probar_busqueda,
            comandos::obtener_disposicion,
            comandos::obtener_google,
            comandos::guardar_cliente_google,
            comandos::conectar_google,
            comandos::cancelar_conexion_google,
            comandos::desconectar_google,
            comandos::sincronizar_google,
            comandos::guardar_disposicion,
            comandos::obtener_futbol,
            comandos::buscar_jugadores,
            comandos::obtener_jugadores,
            comandos::guardar_jugadores,
            comandos::refrescar_externos,
            comandos::obtener_noticias,
            comandos::obtener_ajustes_noticias,
            comandos::guardar_ajustes_noticias,
            comandos::abrir_enlace,
            comandos::obtener_clima,
            comandos::obtener_ajustes_clima,
            comandos::guardar_ajustes_clima,
            comandos::listar_microfonos,
            comandos::obtener_avisos,
            comandos::guardar_avisos,
            comandos::probar_aviso,
            comandos::obtener_perfil,
            comandos::guardar_perfil,
            comandos::buscar_ciudades,
            comandos::estado_voz,
            comandos::guardar_ajustes_voz,
            comandos::guardar_key_voz,
            comandos::probar_voz,
            comandos::voces_elevenlabs,
            comandos::bajar_modelos_voz,
            comandos::activar_voz,
            comandos::desactivar_voz,
            comandos::pausar_escucha,
            comandos::reanudar_escucha,
            comandos::pausa_por_ajustes,
            comandos::obtener_spotify,
            comandos::estado_isla,
            comandos::fotos_boca,
            comandos::obtener_interfaz,
            comandos::guardar_interfaz,
            comandos::guardar_cliente_spotify,
            comandos::conectar_spotify,
            comandos::cancelar_conexion_spotify,
            comandos::desconectar_spotify,
            comandos::obtener_ajustes_gmail,
            comandos::guardar_ajustes_gmail,
            comandos::esperar_respuesta,
            comandos::hablar,
            comandos::callar,
            comandos::obtener_app,
            comandos::guardar_arranque,
            comandos::abrir_carpeta_app,
            comandos::exportar_datos,
            comandos::cargar_datos,
            comandos::reiniciar_nova,
            medicion::medicion_activa,
            medicion::medicion_pintado,
            medicion::medicion_anotar,
        ])
        .setup(|app| {
            // Lo primero: el registro de errores (la versión instalada no
            // tiene consola), así queda anotado cualquier problema al arrancar.
            registro::iniciar(&app.path().app_local_data_dir()?.join("registro"));
            let con_windows = std::env::args().any(|a| a == arranque::ARGUMENTO);
            registro!("Arranca Nova {}{}", app.package_info().version, if con_windows { " (con Windows)" } else { "" });

            // La base va en la carpeta de datos de la app
            // (%APPDATA%\com.augustraver.nova\), nunca dentro del repo.
            let carpeta = app.path().app_data_dir()?;
            std::fs::create_dir_all(&carpeta)?;
            let db = Db::abrir(&carpeta.join("nova.db"))?;
            // v0.9: una base migrada por una Nova más nueva (la de desarrollo).
            let base_mas_nueva = db::mas_nueva(&db.conexion()).ok().flatten();
            if let Some(version) = base_mas_nueva {
                registro!("La base está en la versión {version}: es de una Nova más nueva que esta.");
            }

            let atajo = {
                let mut conexion = db.conexion();
                // Al arrancar: los cumpleaños que ya pasaron saltan al año siguiente.
                if let Err(e) = automaticas::sincronizar_todo(&mut conexion, &Ahora::del_sistema()) {
                    crate::registro!("No se pudieron sincronizar las automáticas: {e}");
                }
                // v0.9: la primera vez instalada se anota para arrancar con Windows.
                arranque::al_arrancar(&conexion);
                preferencias::atajo(&conexion).unwrap_or_else(|_| preferencias::ATAJO_POR_DEFECTO.into())
            }; // acá se suelta el candado de la conexión
            app.manage(db);
            // Las copias para deshacer cambios de archivos, en la carpeta local
            // de la app (nunca en el repo ni junto a tus archivos).
            let copias = app.path().app_local_data_dir()?.join("deshacer");
            // Google Calendar (v0.7.2): el cliente de la API y el permiso corto.
            // Gmail (v0.8) usa la misma sesión.
            let google = google::Google::nuevo()?;
            let correo = google::gmail::Correo::Real(google::gmail::ClienteGmail::nuevo(google.api.sesion()));
            app.manage(google);
            let spotify = spotify::Spotify::nuevo(spotify::Reproductor::Real(spotify::api::ClienteSpotify::nuevo()?));
            app.manage(Asistente::new(compu::Compu::real(copias), busqueda::Red::real(), correo, spotify));
            app.manage(fondo::Fondo::default());
            fondo::arrancar(app.handle());
            // Los programas y modelos de voz van en la carpeta local (no la
            // que se sincroniza): son 1,4 GB.
            let voz = voz::modelos::Rutas::new(app.path().app_local_data_dir()?.join("voz"));
            // v0.9: "Oye Nova" llega con el instalador. En desarrollo no está
            // ese archivo y no pasa nada.
            if let Ok(del_instalador) = app.path().resolve("recursos/oye_nova.onnx", tauri::path::BaseDirectory::Resource) {
                match voz::modelos::copiar_palabra_si_falta(&voz, &del_instalador) {
                    Ok(true) => registro!("Copié el modelo de «Oye Nova» del instalador."),
                    Ok(false) => {}
                    Err(e) => registro!("{e}"),
                }
            }
            app.manage(voz::Voz::new(voz));
            if let Some(panel) = app.get_webview_window(ventana::VENTANA_PANEL) {
                ventana::aplicar_vidrio(&panel);
            }
            bandeja::crear(app)?;
            // Con "Oye Nova" activado, el motor arranca ya (con el panel
            // cerrado) para esperar la palabra.
            {
                let (ajustes, avisos) = {
                    let db = app.state::<Db>();
                    let conexion = db.conexion();
                    (preferencias::voz(&conexion).unwrap_or_default(), preferencias::avisos(&conexion).unwrap_or_default())
                };
                if ajustes.activada && ajustes.palabra_clave {
                    let voz = app.state::<voz::Voz>();
                    // Primero "no molestar", así no abre el micrófono si toca pausa.
                    voz.mandar(app.handle(), &ajustes, voz::motor::Orden::ConfigurarAvisos(avisos));
                    voz.mandar(app.handle(), &ajustes, voz::motor::Orden::Configurar(ajustes.clone()));
                }
            }

            atajos::registrar(app, &atajo)?;
            if base_mas_nueva.is_some() {
                notificaciones::mostrar(
                    app.handle(),
                    &dominio::avisos::Aviso {
                        clave: "base-mas-nueva".into(),
                        titulo: "Tu base es de una Nova más nueva".into(),
                        cuerpo: "Actualizá la app instalada (armá el instalador de nuevo). Mientras tanto, algo puede fallar.".into(),
                    },
                );
            }
            Ok(())
        })
        .on_window_event(|ventana_evento, evento| {
            // Alt+F4 o similar: no cerrar la app, solo ocultar el panel.
            // Nova sigue viva en la bandeja (para notificaciones y el atajo).
            if let WindowEvent::CloseRequested { api, .. } = evento {
                api.prevent_close();
                ventana::pedir_cierre(ventana_evento.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .expect("error al iniciar Nova")
        .run(|app, evento| {
            // Al salir (desde la bandeja): cerrar Whisper y Piper, que son
            // procesos aparte y Windows no los cierra solo.
            if let RunEvent::Exit = evento {
                app.state::<voz::Voz>().apagar();
            }
        });
}
