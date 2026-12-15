//! Ventana de cada instancia (ficha 001, §9.1). Lote 1: crear, rect por tamaño y always-on-top.
//! Hit-test alfa, arrastre y panel crecido llegan en los lotes 2–3.

use crate::config::Instancia;
use packs_core::Manifest;
use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// 70 % del alto útil como tope de tamaño (Q-09).
const TOPE_ALTO: f64 = 0.70;

/// Rect en píxeles físicos: alto = proporcion_alto × alto útil (tope 70 %),
/// ancho = alto × (base / alto del manifest).
pub fn rect_para(inst: &Instancia, pack: &Manifest, alto_util_px: u32) -> (u32, u32) {
    let util = alto_util_px as f64;
    let alto = (inst.proporcion_alto * util).min(TOPE_ALTO * util).max(1.0);
    let ratio = pack.tamano_nativo_px.base as f64 / pack.tamano_nativo_px.alto.max(1) as f64;
    let ancho = (alto * ratio).max(1.0);
    (ancho.round() as u32, alto.round() as u32)
}

/// Alto útil (work area) del monitor donde vive la instancia; si no se encuentra, el primario.
pub fn alto_util_de(app: &tauri::AppHandle, monitor_id: &str) -> u32 {
    let monitores = app.available_monitors().unwrap_or_default();
    let elegido = monitores
        .iter()
        .find(|m| m.name().map(|n| n == monitor_id).unwrap_or(false))
        .or_else(|| app.primary_monitor().ok().flatten().as_ref())
        .or_else(|| monitores.first());
    match elegido {
        Some(m) => m.work_area().size.height,
        None => 1080,
    }
}

pub fn etiqueta_ventana(id: &str) -> String {
    format!("mascota-{id}")
}

/// Crea la ventana de la instancia: transparente, sin decoración ni sombra, encima y fuera de la barra.
pub fn crear_ventana(
    app: &tauri::AppHandle,
    inst: &Instancia,
    pack: &Manifest,
) -> tauri::Result<WebviewWindow> {
    let alto_util = alto_util_de(app, &inst.monitor);
    let (ancho, alto) = rect_para(inst, pack, alto_util);
    let etiqueta = etiqueta_ventana(&inst.id);
    let ventana = WebviewWindowBuilder::new(app, &etiqueta, WebviewUrl::App("index.html".into()))
        .title(format!("CompanionPets · {}", inst.id))
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(inst.siempre_encima)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .build()?;
    let _ = ventana.set_size(PhysicalSize::new(ancho, alto));
    let _ = ventana.set_position(PhysicalPosition::new(inst.x, inst.y));
    let _ = ventana.show();
    Ok(ventana)
}

/// Aplica el rect vigente (tras cambiar `tamano_cm` o al abrir/cerrar el panel en lote 2).
pub fn aplicar_rect(
    app: &tauri::AppHandle,
    ventana: &WebviewWindow,
    inst: &Instancia,
    pack: &Manifest,
) {
    let alto_util = alto_util_de(app, &inst.monitor);
    let (ancho, alto) = rect_para(inst, pack, alto_util);
    let _ = ventana.set_size(PhysicalSize::new(ancho, alto));
    let _ = ventana.set_position(PhysicalPosition::new(inst.x, inst.y));
}

pub fn set_always_on_top(ventana: &WebviewWindow, encima: bool) {
    let _ = ventana.set_always_on_top(encima);
}

/// Cierra todas las ventanas `mascota-*` y termina el proceso (RF-032).
pub fn cerrar_todas(app: &tauri::AppHandle) {
    for (etiqueta, ventana) in app.webview_windows() {
        if etiqueta.starts_with("mascota-") {
            let _ = ventana.close();
        }
    }
    app.exit(0);
}

/// Trae al frente las ventanas de instancia (segundo lanzamiento, instancia única).
pub fn traer_al_frente(app: &tauri::AppHandle) {
    for (etiqueta, ventana) in app.webview_windows() {
        if etiqueta.starts_with("mascota-") {
            let _ = ventana.unminimize();
            let _ = ventana.show();
        }
    }
}
