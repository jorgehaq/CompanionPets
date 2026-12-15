#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod comandos;
mod config;
mod ventana;

use comandos::EstadoApp;
use config::Almacen;
use tauri::Manager;

fn preparar_config(ruta: Option<std::path::PathBuf>) -> config::Config {
    let mut cfg = match &ruta {
        Some(p) => config::cargar(p),
        None => config::Config::default(),
    };
    // Si no existe (o no trae instancias) se arranca con una del pack de fábrica (§8.1).
    if cfg.instancias.is_empty() && cfg.instancias_huerfanas.is_empty() {
        cfg.instancias.push(config::instancia_por_defecto(540, 700));
    }
    cfg
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            ventana::traer_al_frente(app);
        }))
        .setup(|app| {
            let ruta = config::ruta_config();
            let cfg = preparar_config(ruta.clone());
            let almacen = Almacen::nuevo(cfg.clone(), ruta);
            let (packs_validos, packs_descartados, avisos) =
                comandos::descubrir_packs(&comandos::rutas_de_packs(app.handle()));
            app.manage(EstadoApp::nuevo(almacen, packs_validos.clone(), packs_descartados, avisos));

            // Una ventana por instancia (D19); si el pack no está, no se crea (RF-001).
            for inst in &cfg.instancias {
                if let Some(pack) = packs_validos.iter().find(|p| p.id == inst.personaje) {
                    let _ = ventana::crear_ventana(app.handle(), inst, pack);
                }
            }

            bandeja::instalar(app.handle())?;

            // La ventana `principal` de tauri.conf.json es un cascarón de arranque: nunca se muestra.
            if let Some(principal) = app.get_webview_window("principal") {
                let _ = principal.hide();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::get_estado,
            comandos::salir
        ])
        .on_window_event(|window, event| {
            // La app vive en la bandeja: cerrar una ventana no termina el proceso (lote 3).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "principal" {
                    api.prevent_close();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar CompanionPets");
}
