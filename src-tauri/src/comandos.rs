//! Comandos IPC (§9.4, ficha 003) y estado compartido del cascarón.
//! El cascarón es la única fuente de verdad: el frontend manda intención y pinta lo que vuelve.

use crate::config::{Almacen, Config, Instancia};
use crate::instancias::{self, MonitorInfo};
use crate::runtime::{self, DatosRuntime, RuntimeArchivo};
use crate::ventana::{self, Mascara};
use packs_core::{Catalogo, PackCatalogo, PackDescartado, PackValido};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, State};

/// Filas que espera el panel global: `{ config, packs_validos, packs_descartados, avisos }`.
#[derive(Debug, Clone, Serialize)]
pub struct EstadoDto {
    pub config: Config,
    pub packs_validos: Vec<PackValido>,
    pub packs_descartados: Vec<PackDescartado>,
    pub avisos: Vec<String>,
}

/// Respuesta de `set_tamano_cm`: cm aplicado y proporción calculada (§9.4).
#[derive(Debug, Clone, Serialize)]
pub struct TamanoDto {
    pub tamano_cm: f64,
    pub proporcion_alto: f64,
}

/// Dónde quedó el panel respecto del dibujo: `lado` = "derecha"|"izquierda", `vertical` = "abajo"|"arriba".
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PanelUbicacion {
    pub lado: String,
    pub vertical: String,
}

impl Default for PanelUbicacion {
    fn default() -> Self {
        PanelUbicacion { lado: "derecha".to_string(), vertical: "abajo".to_string() }
    }
}

/// Respuesta de `abrir_panel`/`cerrar_panel`: rect del dibujo vigente y ubicación del panel.
#[derive(Debug, Clone, Serialize)]
pub struct PanelDto {
    pub ancho: u32,
    pub alto: u32,
    pub abierto: bool,
    pub lado: String,
    pub vertical: String,
}

pub struct EstadoApp {
    pub almacen: Almacen,
    pub catalogo: Catalogo,
    pub avisos: Mutex<Vec<String>>,
    pub mascaras: Mutex<HashMap<String, Arc<Mascara>>>,
    paneles: Mutex<HashSet<String>>,
    /// Lado/vertical del panel abierto por instancia (los usa el hit-test y el cierre).
    ubicaciones: Mutex<HashMap<String, PanelUbicacion>>,
    /// Alto real del panel medido por el frontend (px), para dimensionar la ventana sin scroll.
    altos_panel: Mutex<HashMap<String, u32>>,
    /// Ancho real del panel medido por el frontend (px).
    anchos_panel: Mutex<HashMap<String, u32>>,
    /// Offset cursor–ventana de cada mascota mientras se arrastra: el cascarón mueve la ventana.
    arrastres: Mutex<HashMap<String, (f64, f64)>>,
    saliendo: Mutex<bool>,
}

impl EstadoApp {
    pub fn nuevo(almacen: Almacen, catalogo: Catalogo, avisos: Vec<String>) -> Self {
        EstadoApp {
            almacen,
            catalogo,
            avisos: Mutex::new(avisos),
            mascaras: Mutex::new(ventana::mapa_vacio()),
            paneles: Mutex::new(HashSet::new()),
            ubicaciones: Mutex::new(HashMap::new()),
            altos_panel: Mutex::new(HashMap::new()),
            anchos_panel: Mutex::new(HashMap::new()),
            arrastres: Mutex::new(HashMap::new()),
            saliendo: Mutex::new(false),
        }
    }

    pub fn iniciar_arrastre_de(&self, id: &str, ox: f64, oy: f64) {
        if let Ok(mut a) = self.arrastres.lock() {
            a.insert(id.to_string(), (ox, oy));
        }
    }

    pub fn terminar_arrastre(&self, id: &str) {
        if let Ok(mut a) = self.arrastres.lock() {
            a.remove(id);
        }
    }

    pub fn offset_arrastre(&self, id: &str) -> Option<(f64, f64)> {
        self.arrastres.lock().ok().and_then(|a| a.get(id).copied())
    }

    pub fn panel_abierto(&self, id: &str) -> bool {
        self.paneles.lock().map(|p| p.contains(id)).unwrap_or(false)
    }

    pub fn marcar_panel(&self, id: &str, abierto: bool) {
        if let Ok(mut p) = self.paneles.lock() {
            if abierto {
                p.insert(id.to_string());
            } else {
                p.remove(id);
            }
        }
        if !abierto {
            if let Ok(mut u) = self.ubicaciones.lock() {
                u.remove(id);
            }
            if let Ok(mut a) = self.altos_panel.lock() {
                a.remove(id);
            }
            if let Ok(mut a) = self.anchos_panel.lock() {
                a.remove(id);
            }
        }
    }

    pub fn ubicacion_panel(&self, id: &str) -> Option<PanelUbicacion> {
        self.ubicaciones.lock().ok().and_then(|u| u.get(id).cloned())
    }

    pub fn marcar_ubicacion_panel(&self, id: &str, ubicacion: PanelUbicacion) {
        if let Ok(mut u) = self.ubicaciones.lock() {
            u.insert(id.to_string(), ubicacion);
        }
    }

    pub fn alto_panel(&self, id: &str) -> Option<u32> {
        self.altos_panel.lock().ok().and_then(|a| a.get(id).copied())
    }

    pub fn marcar_alto_panel(&self, id: &str, alto: u32) {
        if let Ok(mut a) = self.altos_panel.lock() {
            a.insert(id.to_string(), alto);
        }
    }

    pub fn ancho_panel(&self, id: &str) -> Option<u32> {
        self.anchos_panel.lock().ok().and_then(|a| a.get(id).copied())
    }

    pub fn marcar_ancho_panel(&self, id: &str, ancho: u32) {
        if let Ok(mut a) = self.anchos_panel.lock() {
            a.insert(id.to_string(), ancho);
        }
    }

    pub fn marcar_salida(&self) {
        if let Ok(mut s) = self.saliendo.lock() {
            *s = true;
        }
    }

    pub fn saliendo(&self) -> bool {
        self.saliendo.lock().map(|s| *s).unwrap_or(false)
    }

    pub fn pack(&self, id: &str) -> Option<PackValido> {
        self.catalogo.validos.iter().find(|p| p.id == id).cloned()
    }

    fn ids_validos(&self) -> Vec<String> {
        self.catalogo.validos.iter().map(|p| p.id.clone()).collect()
    }

    /// Anota un aviso para el panel global sin duplicarlo.
    pub fn avisar(&self, mensaje: String) {
        if let Ok(mut a) = self.avisos.lock() {
            if !a.contains(&mensaje) {
                a.push(mensaje);
            }
        }
    }

    /// Publica la instantánea de diagnóstico (eventos, respiración, panel, bandeja) en runtime.json.
    pub fn publicar_runtime(&self, app: &AppHandle, datos: Option<(&str, DatosRuntime)>) {
        let Some(ruta) = runtime::ruta_runtime() else { return };
        let mut archivo = std::fs::read_to_string(&ruta)
            .ok()
            .and_then(|t| serde_json::from_str::<RuntimeArchivo>(&t).ok())
            .unwrap_or_default();
        if let Some((id, d)) = datos {
            // Solo instancias vivas: una quitada en vuelo no se resucita en la instantánea (CA-002-11).
            if self.almacen.config().instancias.iter().any(|i| i.id == id) {
                archivo.instancias.insert(id.to_string(), runtime::desde_datos(&d));
            }
        }
        if let Some(b) = app.try_state::<crate::bandeja::EstadoBandeja>() {
            if let Ok(bandeja) = b.runtime.lock() {
                archivo.bandeja = bandeja.clone();
            }
        }
        let _ = runtime::escribir(&ruta, &archivo);
    }

    /// Guarda y, si falla la escritura, avisa una vez por sesión (§8.1).
    pub fn guardar(&self) {
        if let Err(e) = self.almacen.marcar() {
            if !self.almacen.escritura_fallo_avisado() {
                self.avisar(format!("no se pudo guardar config.json: {e}; la sesión sigue en memoria"));
            }
        }
    }

    fn guardar_ya(&self) {
        if let Err(e) = self.almacen.vaciar() {
            if !self.almacen.escritura_fallo_avisado() {
                self.avisar(format!("no se pudo guardar config.json: {e}; la sesión sigue en memoria"));
            }
        }
    }

    fn monitores(&self, app: &AppHandle) -> Vec<MonitorInfo> {
        ventana::monitores_de(app)
    }

    /// Aplica la instancia a su ventana: geometría, z-order y máscara.
    fn aplicar(&self, app: &AppHandle, inst: &Instancia) {
        if let Some(pack) = self.pack(&inst.personaje) {
            ventana::aplicar_instancia(app, inst, &pack);
        }
    }
}

/// Rutas de packs en orden de prioridad: fábrica (junto al .exe) y usuario (`%APPDATA%`).
pub fn rutas_de_packs(app: &AppHandle) -> (Option<PathBuf>, Option<PathBuf>) {
    crate::packs::rutas(app)
}

// ---------- Lectura ----------

#[tauri::command]
pub fn get_estado(state: State<'_, EstadoApp>) -> EstadoDto {
    EstadoDto {
        config: state.almacen.config(),
        packs_validos: state.catalogo.validos.clone(),
        packs_descartados: state.catalogo.descartados.clone(),
        avisos: state.avisos.lock().map(|a| a.clone()).unwrap_or_default(),
    }
}

#[tauri::command]
pub fn listar_packs(state: State<'_, EstadoApp>) -> Vec<PackCatalogo> {
    state
        .catalogo
        .validos
        .iter()
        .map(|p| PackCatalogo {
            id: p.id.clone(),
            nombre: p.nombre.clone(),
            miniatura: p.miniatura.clone(),
            ruta: p.ruta.to_string_lossy().to_string(),
            origen: p.origen.clone(),
        })
        .collect()
}

// ---------- Alta y baja ----------

/// Alta compartida entre el IPC `crear_instancia` y la bandeja («Añadir mascota»).
pub fn alta_desde_bandeja(app: &AppHandle, state: &EstadoApp, personaje: &str) -> Result<Instancia, String> {
    crear(app, state, personaje)
}

fn crear(app: &AppHandle, state: &EstadoApp, personaje: &str) -> Result<Instancia, String> {
    let pack = state.pack(personaje).ok_or_else(|| format!("pack inválido o inexistente: {personaje}"))?;
    let monitores = state.monitores(&app);
    let alto_util = instancias::alto_util_de("", &monitores);
    let (ancho_dibujo, alto_dibujo) = ventana::rect_para(&crate::config_validacion::instancia_por_defecto(0, 0, "", alto_util), &pack, alto_util);
    let inst = state.almacen.modificar(|cfg| instancias::alta(cfg, personaje, &monitores, ancho_dibujo as i32, alto_dibujo as i32))?;
    ventana::crear_ventana(app, &inst, &pack).map_err(|e| format!("no se pudo crear la ventana: {e}"))?;
    state.guardar_ya();
    crate::bandeja::refrescar(app, state.almacen.config().instancias.len());
    Ok(inst)
}

#[tauri::command]
pub fn crear_instancia(app: AppHandle, state: State<'_, EstadoApp>, personaje: String) -> Result<Instancia, String> {
    crear(&app, &state, &personaje)
}

#[tauri::command]
pub fn quitar_instancia(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<Config, String> {
    state.almacen.modificar(|cfg| instancias::baja(cfg, &id))?;
    state.marcar_panel(&id, false);
    if let Ok(mut m) = state.mascaras.lock() {
        m.remove(&id);
    }
    if let Some(ventana) = app.get_webview_window(&ventana::etiqueta_ventana(&id)) {
        let _ = ventana.destroy();
    }
    if let Some(win_panel) = app.get_webview_window(&ventana::etiqueta_panel(&id)) {
        let _ = win_panel.destroy();
    }
    state.guardar_ya();
    state.publicar_runtime(&app, None);
    if let Some(ruta) = runtime::ruta_runtime() {
        if let Ok(t) = std::fs::read_to_string(&ruta) {
            if let Ok(mut archivo) = serde_json::from_str::<RuntimeArchivo>(&t) {
                archivo.instancias.remove(&id);
                let _ = runtime::escribir(&ruta, &archivo);
            }
        }
    }
    crate::bandeja::refrescar(&app, state.almacen.config().instancias.len());
    // Si era la última, la app sigue viva con la bandeja (D26).
    Ok(state.almacen.config())
}

// ---------- Ajustes por instancia ----------

#[tauri::command]
pub fn set_nombre(app: AppHandle, state: State<'_, EstadoApp>, id: String, nombre: Option<String>) -> Result<Instancia, String> {
    let inst = state.almacen.modificar(|cfg| instancias::set_nombre(cfg, &id, nombre))?;
    state.aplicar(&app, &inst);
    state.guardar();
    Ok(inst)
}

#[tauri::command]
pub fn set_personaje(app: AppHandle, state: State<'_, EstadoApp>, id: String, personaje: String) -> Result<Instancia, String> {
    let validos = state.ids_validos();
    let inst = state.almacen.modificar(|cfg| instancias::set_personaje(cfg, &id, &personaje, &validos))?;
    state.aplicar(&app, &inst);
    state.guardar_ya();
    Ok(inst)
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_tamano_cm(app: AppHandle, state: State<'_, EstadoApp>, id: String, tamano_cm: f64) -> Result<TamanoDto, String> {
    let monitores = state.monitores(&app);
    let alto_util = state
        .almacen
        .config()
        .instancias
        .iter()
        .find(|i| i.id == id)
        .map(|i| instancias::alto_util_de(&i.monitor, &monitores))
        .ok_or_else(|| "instancia inexistente".to_string())?;
    let inst = state.almacen.modificar(|cfg| instancias::set_tamano_cm(cfg, &id, tamano_cm, alto_util))?;
    state.aplicar(&app, &inst);
    state.guardar();
    Ok(TamanoDto { tamano_cm: inst.tamano_cm, proporcion_alto: inst.proporcion_alto })
}

#[tauri::command]
pub fn set_ritmo(app: AppHandle, state: State<'_, EstadoApp>, id: String, ritmo: String) -> Result<Instancia, String> {
    let inst = state.almacen.modificar(|cfg| instancias::set_ritmo(cfg, &id, &ritmo))?;
    state.guardar();
    Ok(inst)
}

#[tauri::command]
pub fn set_opacidad(app: AppHandle, state: State<'_, EstadoApp>, id: String, opacidad: f64) -> Result<Instancia, String> {
    let inst = state.almacen.modificar(|cfg| instancias::set_opacidad(cfg, &id, opacidad))?;
    state.guardar();
    Ok(inst)
}

#[tauri::command]
pub fn set_siempre_encima(app: AppHandle, state: State<'_, EstadoApp>, id: String, encima: bool) -> Result<Instancia, String> {
    let inst = state.almacen.modificar(|cfg| instancias::set_siempre_encima(cfg, &id, encima))?;
    state.aplicar(&app, &inst);
    state.guardar();
    Ok(inst)
}

#[tauri::command]
pub fn set_posicion(app: AppHandle, state: State<'_, EstadoApp>, id: String, x: i32, y: i32, monitor: String) -> Result<Instancia, String> {
    let monitores = state.monitores(&app);
    let inst = state.almacen.modificar(|cfg| instancias::set_posicion(cfg, &id, x, y, &monitor, &monitores))?;
    state.aplicar(&app, &inst);
    state.guardar_ya();
    Ok(inst)
}

// ---------- Panel, hit-test y z-order ----------

/// Reenvío de la consola de la Web al archivo de log (`main.ts` habla `[ui]`).
#[tauri::command]
pub fn log_ui(nivel: String, mensaje: String) {
    let msg = mensaje.replace('\n', " ");
    match nivel.as_str() {
        "error" => log::error!("[ui] {msg}"),
        "warn" => log::warn!("[ui] {msg}"),
        "debug" => log::debug!("[ui] {msg}"),
        _ => log::info!("[ui] {msg}"),
    }
}

// `async` porque crear una WebviewWindow dentro de un comando síncrono deadlockea en Windows
// (doc de Tauri: «use async commands and separate threads when creating windows»).
#[tauri::command]
pub async fn abrir_panel(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<PanelDto, String> {
    log::info!("[panel] abrir_panel id={id} entra");
    let m = match ventana::decidir_ubicacion_panel(&app, &id) {
        Some(m) => m,
        None => {
            log::error!("[panel] abrir_panel id={id} fallo: instancia inexistente");
            return Err("instancia inexistente".to_string());
        }
    };
    if ventana::crear_o_mostrar_panel(&app, &id).is_none() {
        log::error!("[panel] abrir_panel id={id} fallo: no se pudo crear la ventana del panel");
        state.marcar_panel(&id, false);
        return Err("no se pudo crear la ventana del panel".to_string());
    }
    log::info!(
        "[panel] abrir_panel id={id} sale ancho={} alto={} lado={} vertical={}",
        m.ancho, m.alto, m.ubicacion.lado, m.ubicacion.vertical
    );
    Ok(PanelDto { ancho: m.ancho, alto: m.alto, abierto: true, lado: m.ubicacion.lado, vertical: m.ubicacion.vertical })
}

#[tauri::command]
pub fn cerrar_panel(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<PanelDto, String> {
    log::info!("[panel] cerrar_panel id={id} entra");
    let m = match ventana::cerrar_para_panel(&app, &id) {
        Some(m) => m,
        None => {
            log::error!("[panel] cerrar_panel id={id} fallo: instancia inexistente");
            return Err("instancia inexistente".to_string());
        }
    };
    log::info!("[panel] cerrar_panel id={id} sale");
    Ok(PanelDto { ancho: m.ancho, alto: m.alto, abierto: false, lado: m.ubicacion.lado, vertical: m.ubicacion.vertical })
}

/// Alterna el panel en su propia ventana: cierra si está abierto, abre si no.
#[tauri::command]
pub async fn alternar_panel(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<PanelDto, String> {
    log::info!("[panel] alternar_panel id={id} entra abierto={}", state.panel_abierto(&id));
    if state.panel_abierto(&id) {
        let m = match ventana::cerrar_para_panel(&app, &id) {
            Some(m) => m,
            None => {
                log::error!("[panel] alternar_panel id={id} fallo: instancia inexistente");
                return Err("instancia inexistente".to_string());
            }
        };
        log::info!("[panel] alternar_panel id={id} sale cerrado");
        Ok(PanelDto { ancho: m.ancho, alto: m.alto, abierto: false, lado: m.ubicacion.lado, vertical: m.ubicacion.vertical })
    } else {
        let m = match ventana::decidir_ubicacion_panel(&app, &id) {
            Some(m) => m,
            None => {
                log::error!("[panel] alternar_panel id={id} fallo: instancia inexistente");
                return Err("instancia inexistente".to_string());
            }
        };
        if ventana::crear_o_mostrar_panel(&app, &id).is_none() {
            log::error!("[panel] alternar_panel id={id} fallo: no se pudo crear la ventana del panel");
            state.marcar_panel(&id, false);
            return Err("no se pudo crear la ventana del panel".to_string());
        }
        log::info!(
            "[panel] alternar_panel id={id} sale abierto ancho={} alto={} lado={} vertical={}",
            m.ancho, m.alto, m.ubicacion.lado, m.ubicacion.vertical
        );
        Ok(PanelDto { ancho: m.ancho, alto: m.alto, abierto: true, lado: m.ubicacion.lado, vertical: m.ubicacion.vertical })
    }
}

/// El frontend mide el panel visible y pide el ancho y alto reales de su ventana (sin scroll, sin recortes).
#[tauri::command]
pub fn ajustar_panel_alto(app: AppHandle, state: State<'_, EstadoApp>, id: String, ancho: u32, alto: u32) -> Result<PanelDto, String> {
    log::info!("[panel] ajustar_panel_alto id={id} entra ancho={ancho} alto={alto}");
    if ancho == 0 || alto == 0 {
        log::info!("[panel] ajustar_panel_alto id={id} sale medida cero");
        return Ok(PanelDto { ancho: 0, alto: 0, abierto: false, lado: String::new(), vertical: String::new() });
    }
    let m = match ventana::ajustar_alto_panel(&app, &id, ancho, alto) {
        Some(m) => m,
        None => {
            log::error!("[panel] ajustar_panel_alto id={id} fallo: instancia inexistente o panel cerrado");
            return Err("instancia inexistente".to_string());
        }
    };
    log::info!("[panel] ajustar_panel_alto id={id} sale");
    Ok(PanelDto { ancho: m.ancho, alto: m.alto, abierto: true, lado: m.ubicacion.lado, vertical: m.ubicacion.vertical })
}

/// Respaldo del hit-test desde la página: `mousemove` informa el punto local.
#[tauri::command]
pub fn hit_test(app: AppHandle, state: State<'_, EstadoApp>, id: String, x: f64, y: f64) -> bool {
    ventana::aplicar_hit_test(&state, &app, &id, x, y)
}

/// Arrastre movido por el cascarón: guarda el offset cursor–ventana y la sube al frente (D32).
#[tauri::command]
pub fn iniciar_arrastre(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<(), String> {
    if let Some(ventana) = app.get_webview_window(&ventana::etiqueta_ventana(&id)) {
        if let (Ok(cursor), Ok(pos)) = (ventana.cursor_position(), ventana.outer_position()) {
            state.iniciar_arrastre_de(&id, cursor.x - pos.x as f64, cursor.y - pos.y as f64);
        }
    }
    ventana::traer_al_frente_ventana(&app, &id);
    Ok(())
}

#[tauri::command]
pub fn soltar_arrastre(state: State<'_, EstadoApp>, id: String) -> Result<(), String> {
    state.terminar_arrastre(&id);
    Ok(())
}

/// `set_arranque` (§9.4): aplica al SO (HKCU Run) y devuelve el estado REAL tras reconciliar.
#[tauri::command]
pub fn set_arranque(app: AppHandle, state: State<'_, EstadoApp>, activar: bool) -> Result<bool, String> {
    let real = match crate::arranque::aplicar(activar) {
        Ok(real) => real,
        Err(motivo) => {
            // Reconciliación: lo que diga el SO es lo que queda en config y en el interruptor.
            let real = crate::arranque::leer_so();
            state.almacen.modificar(|cfg| cfg.arranque_con_windows = real);
            let _ = state.almacen.vaciar();
            state.avisar(format!("arranque con Windows: {motivo}; el interruptor volvió a {real}"));
            crate::bandeja::refrescar(&app, state.almacen.config().instancias.len());
            return Err(motivo);
        }
    };
    state.almacen.modificar(|cfg| cfg.arranque_con_windows = real);
    let _ = state.almacen.vaciar();
    crate::bandeja::refrescar(&app, state.almacen.config().instancias.len());
    Ok(real)
}

/// Instantánea viva de una instancia (Web → cascarón) para `runtime.json` y `medir.ps1`.
/// El cascarón añade el rect real de la ventana y del dibujo: la Web no puede ver la geometría física.
#[tauri::command]
pub fn informar_runtime(app: AppHandle, state: State<'_, EstadoApp>, id: String, mut datos: DatosRuntime) {
    if let Some(rects) = ventana::rects_runtime(&app, &id) {
        datos.rect_ventana = Some(rects.0);
        datos.rect_dibujo = Some(rects.1);
    }
    state.publicar_runtime(&app, Some((&id, datos)));
}

// ---------- Salida ----------

#[tauri::command]
pub fn salir(app: AppHandle, state: State<'_, EstadoApp>) {
    state.marcar_salida();
    state.guardar_ya();
    ventana::cerrar_todas(&app);
}
