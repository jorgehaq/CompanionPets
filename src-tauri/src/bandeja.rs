//! Bandeja del sistema con las 3 entradas exactas (§9.3, CA-003-9): «Añadir mascota»,
//! «Arrancar con Windows», «Salir». Lote 1: icono, menú y manejadores mínimos; la acción real
//! de cada entrada se completa en el lote 3.

use crate::ventana;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

pub const ETIQUETA_ANADIR: &str = "Añadir mascota";
pub const ETIQUETA_ARRANQUE: &str = "Arrancar con Windows";
pub const ETIQUETA_SALIR: &str = "Salir";

pub fn instalar(app: &AppHandle) -> tauri::Result<()> {
    let anadir = MenuItem::with_id(app, "anadir-mascota", ETIQUETA_ANADIR, true, None::<&str>)?;
    let arranque = MenuItem::with_id(app, "arrancar-con-windows", ETIQUETA_ARRANQUE, true, None::<&str>)?;
    let separador = PredefinedMenuItem::separator(app)?;
    let salir = MenuItem::with_id(app, "salir", ETIQUETA_SALIR, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&anadir, &arranque, &separador, &salir])?;

    let icono = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("icono de bandeja".into()))?;

    TrayIconBuilder::with_id("bandeja-companionpets")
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
            } else if let Some(personaje) = id.strip_prefix("pack:") {
                // «Añadir mascota» ▸ pack elegido: crea una instancia por el mismo camino que el IPC.
                if let Some(estado) = app.try_state::<crate::comandos::EstadoApp>() {
                    if let Err(motivo) = crate::comandos::alta_desde_bandeja(app, &estado, personaje) {
                        estado.avisar(motivo);
                    }
                }
            }
            // «Arrancar con Windows» y el submenú de packs se conectan en el lote 3.
        })
        .build(app)?;
    Ok(())
}
