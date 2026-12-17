//! Ventana de cada instancia (ficha 001, §9.1): rect, hit-test alfa +4 px, panel 280 px,
//! multi-monitor y z-order.
//!
//! Mecanismo del hit-test: ignorar el cursor es de ventana completa, así que se alterna
//! según la máscara alfa del PNG base. Hoy TODAS las llamadas quedan en `false` (ventana siempre
//! interactiva) mientras se arregla «el ratón no llega». El frontend avisa en `mousemove` del punto
//! local del cursor (`hit_test`), y la sonda de respaldo (hilo de ≈40 ms) repite la decisión con la
//! posición global del cursor por si el último `mousemove` se quedó en una zona ya ignorada. Fuera
//! de la silueta (tolerancia +4 px) la ventana ignoraba el cursor y el clic atravesaba; el cuerpo,
//! el ⋮ y el panel abierto (280 + 8 px a la derecha) quedan interactivos (RF-014).

use crate::comandos::{EstadoApp, PanelUbicacion};
use crate::config::Instancia;
use crate::instancias::{self, MonitorInfo};
use packs_core::PackValido;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// 70 % del alto útil como tope de tamaño (Q-09).
const TOPE_ALTO: f64 = 0.70;
/// Reserva del panel ⋮ (§9.2): 280 px de panel + 8 px de separación.
pub const PANEL_ANCHO: u32 = 280;
pub const PANEL_GAP: u32 = 8;
/// Alto de partida del panel ⋮ (incluye los 8 px de margen) hasta que el frontend mida el real.
pub const PANEL_ALTO: u32 = 522;
/// Margen arriba + abajo que la ventana reserva al panel.
pub const PANEL_MARGEN_ALTO: u32 = 16;
/// Tolerancia del hit-test alrededor de la silueta (Q-07).
const TOLERANCIA_PX: f64 = 4.0;
/// Alfa mínimo (0–255) para considerar un píxel «cuerpo».
const ALFA_MIN: u8 = 8;
const PERIODO_SONDA: Duration = Duration::from_millis(40);

/// Rectángulo visible del sprite tal cual está en pantalla.
pub fn rect_para(inst: &Instancia, pack: &PackValido, alto_util_px: u32) -> (u32, u32) {
    let util = alto_util_px as f64;
    let alto = (inst.proporcion_alto * util).min(TOPE_ALTO * util).max(1.0);
    let ratio = pack.tamano_nativo_px.1 as f64 / pack.tamano_nativo_px.0.max(1) as f64;
    let ancho = (alto * ratio).max(1.0);
    (ancho.round() as u32, alto.round() as u32)
}

/// Ancho total de la ventana: el dibujo más, si el panel está abierto, 280 + 8 px.
pub fn ancho_ventana(ancho_dibujo: u32, panel_abierto: bool) -> u32 {
    if panel_abierto {
        ancho_dibujo + PANEL_ANCHO + PANEL_GAP
    } else {
        ancho_dibujo
    }
}

/// Alto total de la ventana: con el panel abierto, el que necesita el panel real (sin scroll).
pub fn alto_ventana(alto_dibujo: u32, panel_abierto: bool, alto_panel: u32) -> u32 {
    if panel_abierto {
        alto_dibujo.max(alto_panel + PANEL_MARGEN_ALTO)
    } else {
        alto_dibujo
    }
}

/// Posición de la ventana al crecer hacia arriba: el dibujo queda donde estaba (esquina inferior).
fn y_ventana(pose_y: i32, alto_dibujo: u32, alto_total: u32) -> i32 {
    pose_y + alto_dibujo as i32 - alto_total as i32
}

/// Rect de ventana con el panel abierto según su lado/vertical: (ancho, alto, x, y).
fn ventana_con_panel(pose_x: i32, pose_y: i32, ancho_dibujo: u32, alto_dibujo: u32, u: &PanelUbicacion, alto_panel: u32) -> (u32, u32, i32, i32) {
    let ancho_total = ancho_ventana(ancho_dibujo, true);
    let alto_total = alto_ventana(alto_dibujo, true, alto_panel);
    let x = if u.lado == "izquierda" { pose_x - (PANEL_ANCHO + PANEL_GAP) as i32 } else { pose_x };
    let y = if u.vertical == "arriba" { y_ventana(pose_y, alto_dibujo, alto_total) } else { pose_y };
    (ancho_total, alto_total, x, y)
}

/// Dónde cae el dibujo dentro de la ventana con el panel abierto (píxeles locales).
fn desplazamiento_dibujo(alto_dibujo: u32, u: &PanelUbicacion, alto_panel: u32) -> (f64, f64) {
    let dx = if u.lado == "izquierda" { (PANEL_ANCHO + PANEL_GAP) as f64 } else { 0.0 };
    let dy = if u.vertical == "arriba" { (alto_ventana(alto_dibujo, true, alto_panel) - alto_dibujo) as f64 } else { 0.0 };
    (dx, dy)
}

/// Lado y vertical del panel según el espacio libre del monitor alrededor del dibujo: primero el que
/// cabe entero (288 px / alto del panel), si ninguno cabe el que más espacio tenga.
fn elegir_ubicacion_panel(monitor: Option<&MonitorInfo>, pose_x: i32, pose_y: i32, ancho_dibujo: u32, alto_dibujo: u32, alto_panel: u32) -> PanelUbicacion {
    let Some(m) = monitor else { return PanelUbicacion::default() };
    let derecha = m.x + m.ancho as i32 - (pose_x + ancho_dibujo as i32);
    let izquierda = pose_x - m.x;
    let lado = if derecha >= (PANEL_ANCHO + PANEL_GAP) as i32 {
        "derecha"
    } else if izquierda >= (PANEL_ANCHO + PANEL_GAP) as i32 {
        "izquierda"
    } else if derecha >= izquierda {
        "derecha"
    } else {
        "izquierda"
    };
    let abajo = m.y + m.alto as i32 - (pose_y + alto_dibujo as i32);
    let arriba = pose_y - m.y;
    let vertical = if abajo >= (alto_panel + PANEL_MARGEN_ALTO) as i32 {
        "abajo"
    } else if arriba >= (alto_panel + PANEL_MARGEN_ALTO) as i32 {
        "arriba"
    } else if abajo >= arriba {
        "abajo"
    } else {
        "arriba"
    };
    PanelUbicacion { lado: lado.to_string(), vertical: vertical.to_string() }
}

/// Máscara alfa del sprite base (sprite sheet: se usa solo la primera poses).
pub struct Mascara {
    pub ancho: u32,
    pub alto: u32,
    pub alfa: Vec<u8>,
}

impl Mascara {
    /// Carga la máscara de un PNG; si no se puede leer, máscara vacía (todo click-through).
    pub fn cargar(ruta: &Path) -> Mascara {
        match image::open(ruta) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                let alfa: Vec<u8> = rgba.pixels().map(|p| p.0[3]).collect();
                Mascara { ancho: w, alto: h, alfa }
            }
            Err(_) => Mascara { ancho: 0, alto: 0, alfa: vec![] },
        }
    }

    fn alfa_en(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.ancho || y as u32 >= self.alto {
            return false;
        }
        self.alfa[y as usize * self.ancho as usize + x as usize] >= ALFA_MIN
    }

    /// Punto interactivo dentro del dibujo escalado a `(ancho_dibujo, alto_dibujo)`, con
    /// tolerancia de `TOLERANCIA_PX` (4 px) alrededor de la silueta.
    pub fn es_cuerpo(&self, x: f64, y: f64, ancho_dibujo: u32, alto_dibujo: u32) -> bool {
        if self.ancho == 0 || self.alto == 0 {
            // Sin PNG no hay máscara: todo el dibujo responde para no dejar la mascota inalcanzable.
            return x >= 0.0 && y >= 0.0 && x <= ancho_dibujo as f64 && y <= alto_dibujo as f64;
        }
        if ancho_dibujo == 0 || alto_dibujo == 0 {
            return false;
        }
        // Coordenada en píxeles del sprite (frame 0): una fila de frames, solo se usa el primero.
        let sx = x * self.ancho as f64 / ancho_dibujo as f64;
        let sy = y * self.alto as f64 / alto_dibujo as f64;
        let rx = (TOLERANCIA_PX * self.ancho as f64 / ancho_dibujo as f64).ceil().max(1.0) as i32;
        let ry = (TOLERANCIA_PX * self.alto as f64 / alto_dibujo as f64).ceil().max(1.0) as i32;
        let cx = sx.round() as i32;
        let cy = sy.round() as i32;
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                if self.alfa_en(cx + dx, cy + dy) {
                    return true;
                }
            }
        }
        false
    }
}

/// Traduce los monitores de Tauri a la geometría lógica que usa `instancias`.
pub fn monitores_de(app: &AppHandle) -> Vec<MonitorInfo> {
    let mut lista: Vec<MonitorInfo> = Vec::new();
    if let Ok(monitores) = app.available_monitors() {
        for m in monitores {
            let wa = m.work_area();
            lista.push(MonitorInfo {
                nombre: m.name().map(|n| n.to_string()).unwrap_or_default(),
                x: wa.position.x,
                y: wa.position.y,
                ancho: wa.size.width,
                alto: wa.size.height,
            });
        }
    }
    // El primario va primero: `centro_para` y la recolocación usan `[0]`.
    if let Ok(Some(primario)) = app.primary_monitor() {
        if let Some(nombre) = primario.name() {
            if let Some(pos) = lista.iter().position(|m| &m.nombre == nombre) {
                let p = lista.remove(pos);
                lista.insert(0, p);
            }
        }
    }
    lista
}

pub fn alto_util_de(app: &AppHandle, monitor_id: &str) -> u32 {
    instancias::alto_util_de(monitor_id, &monitores_de(app))
}

pub fn etiqueta_ventana(id: &str) -> String {
    format!("mascota-{id}")
}

pub fn id_de_etiqueta(etiqueta: &str) -> Option<&str> {
    etiqueta.strip_prefix("mascota-")
}

fn registrar_mascara(app: &AppHandle, id: &str, pack: &PackValido) {
    if let Some(estado) = app.try_state::<EstadoApp>() {
        let ruta = pack.ruta.join(&pack.miniatura);
        let mascara = Arc::new(Mascara::cargar(&ruta));
        if let Ok(mut mapa) = estado.mascaras.lock() {
            mapa.insert(id.to_string(), mascara);
        }
    }
}

/// Mueve y redimensiona en una sola llamada: `set_size` + `set_position` de Tauri son dos
/// mensajes a Windows y el usuario ve la ventana brincar entre uno y otro.
#[cfg(windows)]
fn aplicar_rect(ventana: &WebviewWindow, x: i32, y: i32, ancho: u32, alto: u32) {
    if let Ok(h) = ventana.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};
        unsafe { let _ = SetWindowPos(h, None, x, y, ancho as i32, alto as i32, SWP_NOZORDER | SWP_NOACTIVATE); }
    }
}

#[cfg(not(windows))]
fn aplicar_rect(ventana: &WebviewWindow, x: i32, y: i32, ancho: u32, alto: u32) {
    let _ = ventana.set_size(PhysicalSize::new(ancho, alto));
    let _ = ventana.set_position(PhysicalPosition::new(x, y));
}

/// Fuera de Windows el error de lectura se tolera y se aplica igual; en Windows solo se
/// salta el redraw si la ventana ya está exactamente en ese rect (opacidad o nombre no brincan).
#[cfg(windows)]
fn rect_ya_aplicado(ventana: &WebviewWindow, x: i32, y: i32, ancho: u32, alto: u32) -> bool {
    let (Ok(pos), Ok(tam)) = (ventana.outer_position(), ventana.inner_size()) else { return false };
    pos.x == x && pos.y == y && tam.width == ancho && tam.height == alto
}

#[cfg(not(windows))]
fn rect_ya_aplicado(_ventana: &WebviewWindow, _x: i32, _y: i32, _ancho: u32, _alto: u32) -> bool {
    false
}

/// Crea la ventana de la instancia: transparente, sin decoración ni sombra, encima y fuera de la barra.
pub fn crear_ventana(app: &AppHandle, inst: &Instancia, pack: &PackValido) -> tauri::Result<WebviewWindow> {
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho, alto) = rect_para(inst, pack, alto_util);
    let pose = instancias::pose_efectiva(inst, &monitores, ancho as i32, alto as i32);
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
    aplicar_rect(&ventana, pose.x, pose.y, ancho, alto);
    // La opacidad va solo sobre la capa del sprite (`--opacidad-mascota`); el panel es opaco (RF-021).
    let _ = ventana.set_ignore_cursor_events(false);
    let _ = ventana.show();
    registrar_mascara(app, &inst.id, pack);
    Ok(ventana)
}

/// Aplica rect, posición efectiva, always-on-top y máscara tras un cambio de la instancia.
/// La posición del JSON no se toca: si su monitor no está, se pinta centrada en el primario (D30).
pub fn aplicar_instancia(app: &AppHandle, inst: &Instancia, pack: &PackValido) {
    let Some(ventana) = app.get_webview_window(&etiqueta_ventana(&inst.id)) else { return };
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho, alto) = rect_para(inst, pack, alto_util);
    let pose = instancias::pose_efectiva(inst, &monitores, ancho as i32, alto as i32);
    let estado = app.try_state::<EstadoApp>();
    let abierto = estado.as_ref().map(|e| e.panel_abierto(&inst.id)).unwrap_or(false);
    let ubic = estado.as_ref().and_then(|e| e.ubicacion_panel(&inst.id)).unwrap_or_default();
    let alto_panel = estado.as_ref().and_then(|e| e.alto_panel(&inst.id)).unwrap_or(PANEL_ALTO);
    let (ancho_v, alto_v, x_v, y_v) = if abierto {
        ventana_con_panel(pose.x, pose.y, ancho, alto, &ubic, alto_panel)
    } else {
        (ancho, alto, pose.x, pose.y)
    };
    if !rect_ya_aplicado(&ventana, x_v, y_v, ancho_v, alto_v) {
        aplicar_rect(&ventana, x_v, y_v, ancho_v, alto_v);
    }
    let _ = ventana.set_always_on_top(inst.siempre_encima);
    registrar_mascara(app, &inst.id, pack);
}

pub fn set_always_on_top(ventana: &WebviewWindow, encima: bool) {
    let _ = ventana.set_always_on_top(encima);
}

/// Medida del dibujo y ubicación del panel tras abrir o cerrar.
pub struct MedidaPanel {
    pub ancho: u32,
    pub alto: u32,
    pub ubicacion: PanelUbicacion,
}

/// Decide lado/vertical del panel y lo guarda, sin tocar el tamaño ni la posición de la ventana:
/// el resize lo hace `ajustar_alto_panel` cuando el frontend mide el panel real (un solo redraw).
pub fn decidir_ubicacion_panel(app: &AppHandle, id: &str) -> Option<MedidaPanel> {
    let estado = app.try_state::<EstadoApp>()?;
    let inst = estado.almacen.config().instancias.into_iter().find(|i| i.id == id)?;
    let pack = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje)?;
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho, alto) = rect_para(&inst, pack, alto_util);
    let pose = instancias::pose_efectiva(&inst, &monitores, ancho as i32, alto as i32);
    let monitor = monitores.iter().find(|m| m.nombre == pose.monitor).or_else(|| monitores.first());
    let alto_panel = estado.alto_panel(id).unwrap_or(PANEL_ALTO);
    let ubicacion = elegir_ubicacion_panel(monitor, pose.x, pose.y, ancho, alto, alto_panel);
    estado.marcar_panel(id, true);
    estado.marcar_ubicacion_panel(id, ubicacion.clone());
    Some(MedidaPanel { ancho, alto, ubicacion })
}

/// Cierra el panel: devuelve la ventana al rect del dibujo en su posición efectiva.
pub fn cerrar_para_panel(app: &AppHandle, id: &str) -> Option<MedidaPanel> {
    let estado = app.try_state::<EstadoApp>()?;
    let inst = estado.almacen.config().instancias.into_iter().find(|i| i.id == id)?;
    let pack = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje)?;
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho, alto) = rect_para(&inst, pack, alto_util);
    let pose = instancias::pose_efectiva(&inst, &monitores, ancho as i32, alto as i32);
    let ubicacion = estado.ubicacion_panel(id).unwrap_or_default();
    if let Some(ventana) = app.get_webview_window(&etiqueta_ventana(id)) {
        aplicar_rect(ventana, pose.x, pose.y, ancho, alto);
        let _ = ventana.set_ignore_cursor_events(false);
    }
    estado.marcar_panel(id, false);
    Some(MedidaPanel { ancho, alto, ubicacion })
}

/// Guarda el alto real del panel medido por el frontend y rehace la ventana con él.
pub fn ajustar_alto_panel(app: &AppHandle, id: &str, alto_panel: u32) -> Option<MedidaPanel> {
    let estado = app.try_state::<EstadoApp>()?;
    if !estado.panel_abierto(id) {
        return None;
    }
    let inst = estado.almacen.config().instancias.into_iter().find(|i| i.id == id)?;
    let pack = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje)?;
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho, alto) = rect_para(&inst, pack, alto_util);
    let pose = instancias::pose_efectiva(&inst, &monitores, ancho as i32, alto as i32);
    let alto_medido = alto_panel.max(1);
    let ubicacion = estado.ubicacion_panel(id).unwrap_or_default();
    // Mismo alto que el ya aplicado: no se redimensiona (evita el salto de la ventana).
    if estado.alto_panel(id) == Some(alto_medido) {
        return Some(MedidaPanel { ancho, alto, ubicacion });
    }
    estado.marcar_alto_panel(id, alto_medido);
    if let Some(ventana) = app.get_webview_window(&etiqueta_ventana(id)) {
        let (ancho_v, alto_v, x_v, y_v) = ventana_con_panel(pose.x, pose.y, ancho, alto, &ubicacion, alto_medido);
        aplicar_rect(ventana, x_v, y_v, ancho_v, alto_v);
    }
    Some(MedidaPanel { ancho, alto, ubicacion })
}

/// Decide si el punto local `(x, y)` de la ventana `id` es interactivo y aplica el estado.
pub fn aplicar_hit_test(estado: &EstadoApp, app: &AppHandle, id: &str, x: f64, y: f64) -> bool {
    let cfg = estado.almacen.config();
    let Some(inst) = cfg.instancias.iter().find(|i| i.id == id) else { return false };
    let Some(pack) = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje) else { return false };
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho_dibujo, alto_dibujo) = rect_para(inst, pack, alto_util);
    let interactivo = if estado.panel_abierto(id) {
        let u = estado.ubicacion_panel(id).unwrap_or_default();
        let alto_panel = estado.alto_panel(id).unwrap_or(PANEL_ALTO);
        let ancho_total = ancho_ventana(ancho_dibujo, true);
        let alto_total = alto_ventana(alto_dibujo, true, alto_panel);
        let (dx, dy) = desplazamiento_dibujo(alto_dibujo, &u, alto_panel);
        let en_x = if u.lado == "izquierda" {
            x >= 0.0 && x <= (PANEL_ANCHO + PANEL_GAP) as f64
        } else {
            x >= ancho_dibujo as f64 && x <= ancho_total as f64
        };
        let alto_real = alto_panel + PANEL_MARGEN_ALTO;
        let y0 = if u.vertical == "arriba" { alto_total.saturating_sub(alto_real) } else { 0 } as f64;
        let y1 = y0 + alto_real.min(alto_total) as f64;
        let en_panel = en_x && y >= y0 && y <= y1;
        let en_dibujo = match estado.mascaras.lock().ok().and_then(|m| m.get(id).cloned()) {
            Some(mascara) => mascara.es_cuerpo(x - dx, y - dy, ancho_dibujo, alto_dibujo),
            None => false,
        };
        en_panel || en_dibujo
    } else {
        match estado.mascaras.lock().ok().and_then(|m| m.get(id).cloned()) {
            Some(mascara) => mascara.es_cuerpo(x, y, ancho_dibujo, alto_dibujo),
            None => false,
        }
    };
    if let Some(ventana) = app.get_webview_window(&etiqueta_ventana(id)) {
        let _ = ventana.set_ignore_cursor_events(false);
    }
    interactivo
}

/// Consulta puntual del frontend en `mousemove`: `true` si el punto es interactivo.
pub fn consultar_hit_test(app: &AppHandle, id: &str, x: f64, y: f64) -> bool {
    match app.try_state::<EstadoApp>() {
        Some(estado) => aplicar_hit_test(&estado, app, id, x, y),
        None => false,
    }
}

/// Sonda de respaldo: cada 40 ms repite la decisión con la posición global del cursor.
pub fn iniciar_sonda_hit_test(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(PERIODO_SONDA);
        let Some(estado) = app.try_state::<EstadoApp>() else { continue };
        if estado.saliendo() {
            return;
        }
        let ventanas: Vec<(String, WebviewWindow)> = app
            .webview_windows()
            .into_iter()
            .filter(|(e, _)| e.starts_with("mascota-"))
            .collect();
        for (etiqueta, ventana) in ventanas {
            let Some(id) = id_de_etiqueta(&etiqueta).map(str::to_string) else { continue };
            if let Some((ox, oy)) = estado.offset_arrastre(&id) {
                if let Ok(cursor) = ventana.cursor_position() {
                    let _ = ventana.set_position(PhysicalPosition::new((cursor.x - ox).round() as i32, (cursor.y - oy).round() as i32));
                }
                let _ = ventana.set_ignore_cursor_events(false);
                continue;
            }
            let Ok(cursor) = ventana.cursor_position() else { continue };
            let Ok(pos) = ventana.outer_position() else { continue };
            let Ok(tam) = ventana.inner_size() else { continue };
            let x = cursor.x - pos.x as f64;
            let y = cursor.y - pos.y as f64;
            let dentro = x >= 0.0 && y >= 0.0 && x < tam.width as f64 && y < tam.height as f64;
            if !dentro {
                let _ = ventana.set_ignore_cursor_events(false);
                continue;
            }
            if estado.panel_abierto(&id) {
                aplicar_hit_test(&estado, &app, &id, x, y);
                continue;
            }
            let cfg = estado.almacen.config();
            let Some(inst) = cfg.instancias.iter().find(|i| i.id == id) else { continue };
            let Some(pack) = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje) else {
                continue;
            };
            let monitores = monitores_de(&app);
            let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
            let (ancho_dibujo, alto_dibujo) = rect_para(inst, pack, alto_util);
            let interactivo = match estado.mascaras.lock().ok().and_then(|m| m.get(&id).cloned()) {
                Some(mascara) => mascara.es_cuerpo(x, y, ancho_dibujo, alto_dibujo),
                None => false,
            };
            let _ = ventana.set_ignore_cursor_events(false);
        }
    });
}

/// Trae al frente una ventana de instancia sin robar el foco: alterna su always-on-top.
pub fn traer_al_frente_ventana(app: &AppHandle, id: &str) {
    let Some(ventana) = app.get_webview_window(&etiqueta_ventana(id)) else { return };
    let encima = app
        .try_state::<EstadoApp>()
        .and_then(|e| e.almacen.config().instancias.iter().find(|i| i.id == id).map(|i| i.siempre_encima))
        .unwrap_or(true);
    let _ = ventana.set_always_on_top(false);
    let _ = ventana.set_always_on_top(encima);
    let _ = ventana.show();
}

/// Cierra todas las ventanas y termina el proceso (RF-032).
pub fn cerrar_todas(app: &AppHandle) {
    for (etiqueta, ventana) in app.webview_windows() {
        if etiqueta.starts_with("mascota-") || etiqueta == "principal" {
            let _ = ventana.destroy();
        }
    }
    app.exit(0);
}

/// Trae al frente las ventanas de instancia (segundo lanzamiento, instancia única, sin foco).
pub fn traer_al_frente(app: &AppHandle) {
    for (etiqueta, ventana) in app.webview_windows() {
        if etiqueta.starts_with("mascota-") {
            let _ = ventana.unminimize();
            let _ = ventana.show();
            let _ = ventana.set_always_on_top(false);
            let _ = ventana.set_always_on_top(true);
        }
    }
}

/// `set_opacidad` NO toca la ventana: la opacidad vive en la capa del sprite (`--opacidad-mascota`)
/// para que el panel ⋮ conserve alfa 1,0 (RF-021). El frontend repinta el valor que devuelve IPC.

/// Rect real de la ventana de la instancia y rect del dibujo (píxeles físicos convertidos a
/// lógicos con la escala del SO): alimenta `runtime.json` para `-Que rect`, `-Que alto` y `-Que posiciones`.
pub fn rects_runtime(app: &AppHandle, id: &str) -> Option<(crate::runtime::RectRuntime, crate::runtime::RectRuntime)> {
    let estado = app.try_state::<EstadoApp>()?;
    let inst = estado.almacen.config().instancias.into_iter().find(|i| i.id == id)?;
    let pack = estado.catalogo.validos.iter().find(|p| p.id == inst.personaje)?;
    let ventana = app.get_webview_window(&etiqueta_ventana(id))?;
    let escala = ventana.scale_factor().unwrap_or(1.0);
    let pos = ventana.outer_position().ok()?;
    let tam = ventana.inner_size().ok()?;
    let monitores = monitores_de(app);
    let alto_util = instancias::alto_util_de(&inst.monitor, &monitores);
    let (ancho_dibujo, alto_dibujo) = rect_para(&inst, pack, alto_util);
    let logico = |v: i32| (v as f64 / escala).round() as i32;
    let ventana_rect = crate::runtime::RectRuntime {
        x: logico(pos.x),
        y: logico(pos.y),
        ancho: (tam.width as f64 / escala).round() as u32,
        alto: (tam.height as f64 / escala).round() as u32,
    };
    let (dx, dy) = if estado.panel_abierto(id) {
        desplazamiento_dibujo(
            alto_dibujo,
            &estado.ubicacion_panel(id).unwrap_or_default(),
            estado.alto_panel(id).unwrap_or(PANEL_ALTO),
        )
    } else {
        (0.0, 0.0)
    };
    let dibujo_rect = crate::runtime::RectRuntime {
        x: logico(pos.x) + dx.round() as i32,
        y: logico(pos.y) + dy.round() as i32,
        ancho: ancho_dibujo,
        alto: alto_dibujo,
    };
    Some((ventana_rect, dibujo_rect))
}

/// Mapa vacío de máscaras; existe para que `EstadoApp` lo cree sin depender de este módulo.
pub fn mapa_vacio() -> HashMap<String, Arc<Mascara>> {
    HashMap::new()
}
