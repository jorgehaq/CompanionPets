//! Bandeja del sistema con las 3 entradas exactas (§9.3, CA-003-9): «Añadir mascota» (submenú con
//! los packs válidos), «Arrancar con Windows» (check) y «Salir». Los avisos van fuera del menú
//! contado: tooltip + `runtime.json`, para no romper el «exactamente tres».

use crate::runtime::{BandejaRuntime, EntradaBandeja};
use crate::ventana;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

pub const ETIQUETA_ANADIR: &str = "Añadir mascota";
pub const ETIQUETA_ARRANQUE: &str = "Arrancar con Windows";
pub const ETIQUETA_SALIR: &str = "Salir";
pub const ID_BANDEJA: &str = "bandeja-companionpets";
pub const TEXTO_TECHO: &str = "Añadir mascota (techo de 10 alcanzado)";

/// Referencias vivas del menú para refrescar texto/estado sin reconstruirlo.
pub struct MenuBandeja {
    pub anadir: Submenu<Wry>,
    pub arranque: CheckMenuItem<Wry>,
}

/// Estado de la bandeja que se publica en `runtime.json` (lo lee `-Que bandeja`).
pub struct EstadoBandeja {
    pub runtime: std::sync::Mutex<BandejaRuntime>,
}

fn texto_anadir(lleno: bool, instancias: usize) -> String {
    if lleno {
        format!("{TEXTO_TECHO} ({instancias}/10)")
    } else {
        ETIQUETA_ANADIR.to_string()
    }
}

/// Motivo escrito cuando se alcanza el techo (se enseña en el texto y en avisos).
pub fn motivo_techo(instancias: usize) -> String {
    format!("{TEXTO_TECHO}: {instancias}/{} mascotas; quita una antes de añadir otra", crate::config::MAX_INSTANCIAS)
}

/// Recalcula el estado de la bandeja (techo, check de arranque y avisos) y lo publica.
pub fn refrescar(app: &AppHandle, instancias: usize) {
    let lleno = instancias >= crate::config::MAX_INSTANCIAS;
    let texto = texto_anadir(lleno, instancias);
    let arranque_so = crate::arranque::leer_so();
    if let Some(menu) = app.try_state::<MenuRuntime>() {
        let _ = menu.0.anadir.set_text(&texto);
        let _ = menu.0.anadir.set_enabled(!lleno);
        let _ = menu.0.arranque.set_checked(arranque_so);
    }

    let packs: Vec<String> = app
        .try_state::<crate::comandos::EstadoApp>()
        .map(|e| e.catalogo.validos.iter().map(|p| p.nombre.clone()).collect())
        .unwrap_or_default();
    let avisos = app
        .try_state::<crate::comandos::EstadoApp>()
        .and_then(|e| e.avisos.lock().ok().map(|a| a.clone()))
        .unwrap_or_default();

    let Some(estado_bandeja) = app.try_state::<EstadoBandeja>() else { return };
    let mut bandeja = estado_bandeja.runtime.lock().unwrap_or_else(|e| e.into_inner());
    bandeja.entradas = vec![
        EntradaBandeja {
            texto: texto_anadir(lleno, instancias),
            tipo: "submenu".into(),
            habilitada: !lleno,
            marcada: false,
            motivo: if lleno { motivo_techo(instancias) } else { String::new() },
            hijos: packs.iter().map(|p| p.clone()).collect(),
        },
        EntradaBandeja {
            texto: ETIQUETA_ARRANQUE.into(),
            tipo: "check".into(),
            habilitada: true,
            marcada: arranque_so,
            motivo: String::new(),
            hijos: vec![],
        },
        EntradaBandeja {
            texto: ETIQUETA_SALIR.into(),
            tipo: "item".into(),
            habilitada: true,
            marcada: false,
            motivo: String::new(),
            hijos: vec![],
        },
    ];
    bandeja.avisos = avisos.clone();
    let tooltip = if avisos.is_empty() {
        "CompanionPets".to_string()
    } else {
        // Avisos fuera del menú contado: el tooltip es el panel global mínimo (RF-027).
        format!("CompanionPets — {} aviso(s): {}", avisos.len(), avisos.join(" · "))
    };
    drop(bandeja);
    if let Some(icono) = app.tray_by_id(ID_BANDEJA) {
        let _ = icono.set_tooltip(Some(tooltip));
    }
}

/// Guarda las referencias del menú en el estado de la app.
pub struct MenuRuntime(pub MenuBandeja);

pub fn instalar(app: &AppHandle) -> tauri::Result<()> {
    let packs: Vec<(String, String)> = app
        .try_state::<crate::comandos::EstadoApp>()
        .map(|e| e.catalogo.validos.iter().map(|p| (p.id.clone(), p.nombre.clone())).collect())
        .unwrap_or_default();
    let instancias = app
        .try_state::<crate::comandos::EstadoApp>()
        .map(|e| e.almacen.config().instancias.len())
        .unwrap_or(0);
    let lleno = instancias >= crate::config::MAX_INSTANCIAS;
    let texto = texto_anadir(lleno, instancias);

    let mut items_pack: Vec<MenuItem<Wry>> = Vec::new();
    for (id, nombre) in &packs {
        items_pack.push(MenuItem::with_id(app, format!("pack:{id}"), nombre, !lleno, None::<&str>)?);
    }
    let refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = items_pack
        .iter()
        .map(|i| i as &dyn tauri::menu::IsMenuItem<Wry>)
        .collect();
    let anadir = Submenu::with_id_and_items(app, "anadir-mascota-sub", &texto, !lleno, &refs)?;

    let arranque = CheckMenuItem::with_id(
        app,
        "arrancar-con-windows",
        ETIQUETA_ARRANQUE,
        true,
        crate::arranque::leer_so(),
        None::<&str>,
    )?;
    let salir = MenuItem::with_id(app, "salir", ETIQUETA_SALIR, true, None::<&str>)?;
    // Solo tres entradas: sin separador, para que el menú contado tenga exactamente tres ítems.
    let menu = Menu::with_items(app, &[&anadir, &arranque, &salir])?;

    let icono = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("icono de bandeja".into()))?;

    app.manage(EstadoBandeja { runtime: std::sync::Mutex::new(BandejaRuntime::default()) });
    app.manage(MenuRuntime(MenuBandeja { anadir, arranque }));

    TrayIconBuilder::with_id(ID_BANDEJA)
        .icon(icono)
        .tooltip("CompanionPets")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, evento| {
            let id = evento.id().as_ref();
            if id == "salir" {
                if let Some(estado) = app.try_state::<crate::comandos::EstadoApp>() {
                    estado.marcar_salida();
                    let _ = estado.almacen.vaciar();
                }
                ventana::cerrar_todas(app);
            } else if id == "arrancar-con-windows" {
                alternar_arranque(app);
            } else if let Some(personaje) = id.strip_prefix("pack:") {
                // «Añadir mascota» ▸ pack elegido: crea una instancia por el mismo camino que el IPC.
                if let Some(estado) = app.try_state::<crate::comandos::EstadoApp>() {
                    match crate::comandos::alta_desde_bandeja(app, &estado, personaje) {
                        Ok(_) => refrescar(app, estado.almacen.config().instancias.len()),
                        Err(motivo) => {
                            estado.avisar(motivo);
                            refrescar(app, estado.almacen.config().instancias.len());
                        }
                    }
                }
            }
        })
        .build(app)?;

    refrescar(app, instancias);
    Ok(())
}

/// Interruptor «Arrancar con Windows»: aplica al SO y reconcilia config + menú con el estado real.
fn alternar_arranque(app: &AppHandle) {
    let querido = !crate::arranque::leer_so();
    let Some(estado) = app.try_state::<crate::comandos::EstadoApp>() else { return };
    match crate::arranque::aplicar(querido) {
        Ok(real) => {
            estado.almacen.modificar(|cfg| cfg.arranque_con_windows = real);
            let _ = estado.almacen.vaciar();
        }
        Err(motivo) => {
            // Fallo visible: se revierte el interruptor y se avisa; nunca queda a medias (RF-028).
            let real = crate::arranque::leer_so();
            estado.almacen.modificar(|cfg| cfg.arranque_con_windows = real);
            estado.avisar(format!("arranque con Windows: {motivo}; el interruptor volvió a {real}"));
        }
    }
    refrescar(app, estado.almacen.config().instancias.len());
}
