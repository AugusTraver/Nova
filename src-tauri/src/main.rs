// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // v0.9: el desinstalador llama a `nova.exe --borrar-llavero` si tildaste
    // "borrar datos". Hace solo eso y sale, sin abrir Nova.
    if std::env::args().any(|a| a == "--borrar-llavero") {
        nova_lib::borrar_llavero();
        return;
    }
    nova_lib::run()
}
