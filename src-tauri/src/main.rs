#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arranque;
mod bandeja;
mod comandos;
mod config;
mod config_validacion;
mod instancias;
mod packs;
mod runtime;
mod ventana;

use comandos::EstadoApp;
use config::Almacen;
use tauri::Manager;

/// Arranque (§10.3, ficha 003): descubrir packs → cargar config → reconciliar huérfanas →
/// crear ventanas → bandeja; instancia única sin robar el foco (RF-033).
fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout))
                .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                    file_name: Some("CompanionPets".into()),
                }))
                .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Webview))
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            ventana::traer_al_frente(app);
        }))
        .setup(|app| {
            let handle = app.handle().clone();
            // 1. Packs: fábrica y usuario; el usuario gana por id y un pack roto no impide arrancar.
            let catalogo = packs::descubrir(&handle);
            let ids_validos: Vec<String> = catalogo.validos.iter().map(|p| p.id.clone()).collect();

            // 2. Config: respaldo si corrupto, migración, validación §8.1.
            let ruta = config::ruta_config();
            let (mut cfg, mut avisos) = match &ruta {
                Some(p) => config::cargar(p, &ids_validos),
                None => (config::Config::default(), vec![]),
            };
            for a in &catalogo.avisos {
                avisos.push(a.mensaje.clone());
            }
            // 2b. Arranque con Windows: el SO manda; config se reconcilia al arrancar (RF-028).
            cfg.arranque_con_windows = arranque::leer_so();
            // 3. Reconciliación: filas sin pack → huérfanas; huérfanas cuyo pack volvió → instancias.
            instancias::reconciliar_huerfanas(&mut cfg, &ids_validos, &mut avisos);
            // Config nuevo (sin archivo) → una instancia del pack de fábrica centrada.
            if !ruta.as_ref().map(|p| p.exists()).unwrap_or(false) && cfg.instancias.is_empty() {
                let monitores = ventana::monitores_de(&handle);
                let primario = monitores.first().cloned();
                let centro = primario
                    .as_ref()
                    .map(|m| instancias::centro_para(m, 160, 378))
                    .unwrap_or((540, 640));
                let nombre_monitor = primario.map(|m| m.nombre).unwrap_or_default();
                let alto_util = ventana::alto_util_de(&handle, &nombre_monitor);
                cfg.instancias.push(config_validacion::instancia_por_defecto(
                    centro.0, centro.1, &nombre_monitor, alto_util,
                ));
            }

            // 4. Ventanas: una por instancia con pack válido; si falla una, las demás siguen.
            for inst in &cfg.instancias {
                if let Some(pack) = catalogo.validos.iter().find(|p| p.id == inst.personaje) {
                    if ventana::crear_ventana(&handle, inst, pack).is_err() {
                        avisos.push(format!("no se pudo crear la ventana de la instancia {}", inst.id));
                    }
                }
            }

            let almacen = Almacen::nuevo(cfg, ruta);
            app.manage(EstadoApp::nuevo(almacen, catalogo, avisos));

            // Si la config se escribió migrada o con la primera instancia, persiste ya.
            if let Some(estado) = handle.try_state::<EstadoApp>() {
                let _ = estado.almacen.marcar();
            }
            ventana::iniciar_sonda_hit_test(&handle);
            bandeja::instalar(&handle)?;

            // La ventana `principal` de tauri.conf.json es un cascarón de arranque: nunca se muestra.
            if let Some(principal) = app.get_webview_window("principal") {
                let _ = principal.hide();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::get_estado,
            comandos::listar_packs,
            comandos::crear_instancia,
            comandos::quitar_instancia,
            comandos::set_nombre,
            comandos::set_personaje,
            comandos::set_tamano_cm,
            comandos::set_ritmo,
            comandos::set_opacidad,
            comandos::set_siempre_encima,
            comandos::set_posicion,
            comandos::set_arranque,
            comandos::informar_runtime,
            comandos::abrir_panel,
            comandos::cerrar_panel,
            comandos::ajustar_panel_alto,
            comandos::alternar_panel,
            comandos::log_ui,
            comandos::hit_test,
            comandos::iniciar_arrastre,
            comandos::soltar_arrastre,
            comandos::salir
        ])
        .on_window_event(|window, event| {
            // La app vive en la bandeja: cerrar una ventana no termina el proceso.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "principal" {
                    api.prevent_close();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar CompanionPets");
}
