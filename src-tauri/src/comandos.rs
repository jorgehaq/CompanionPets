//! Comandos IPC (§9.4, ficha 003) y estado compartido del cascarón.
//! El cascarón es la única fuente de verdad: el frontend manda intención y pinta lo que vuelve.

use crate::config::{Almacen, Config, Instancia};
use crate::instancias::{self, MonitorInfo};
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
    pub avisos: Mutex<Vec<String>>,
}

/// Respuesta de `set_tamano_cm`: cm aplicado y proporción calculada (§9.4).
#[derive(Debug, Clone, Serialize)]
pub struct TamanoDto {
    pub tamano_cm: f64,
    pub proporcion_alto: f64,
}

/// Respuesta de `abrir_panel`/`cerrar_panel`: rect del dibujo vigente.
#[derive(Debug, Clone, Serialize)]
pub struct PanelDto {
    pub ancho: u32,
    pub alto: u32,
    pub abierto: bool,
}

pub struct EstadoApp {
    pub almacen: Almacen,
    pub catalogo: Catalogo,
    pub avisos: Mutex<Vec<String>>,
    pub mascaras: Mutex<HashMap<String, Arc<Mascara>>>,
    paneles: Mutex<HashSet<String>>,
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
            saliendo: Mutex::new(false),
        }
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

    /// Guarda y, si falla la escritura, avisa una vez por sesión (§8.1).
    fn guardar(&self) {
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
    let fabrica = app.path().resource_dir().ok().map(|d| d.join("packs")).filter(|d| d.is_dir());
    let usuario = dirs::data_dir().map(|d| d.join("CompanionPets").join("packs")).filter(|d| d.is_dir());
    (fabrica, usuario)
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
    let monitores = state.monitores(app);
    let alto_util = instancias::alto_util_de("", &monitores);
    let (ancho_dibujo, alto_dibujo) = ventana::rect_para(&crate::config_validacion::instancia_por_defecto(0, 0, "", alto_util), &pack, alto_util);
    let inst = state.almacen.modificar(|cfg| instancias::alta(cfg, personaje, &monitores, ancho_dibujo as i32, alto_dibujo as i32))?;
    ventana::crear_ventana(app, &inst, &pack).map_err(|e| format!("no se pudo crear la ventana: {e}"))?;
    state.guardar_ya();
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
    state.guardar_ya();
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

#[tauri::command]
pub fn set_tamano_cm(app: AppHandle, state: State<'_, EstadoApp>, id: String, tamano_cm: f64) -> Result<TamanoDto, String> {
    let monitores = state.monitores(app);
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

#[tauri::command]
pub fn abrir_panel(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<PanelDto, String> {
    let (ancho, alto) = ventana::redimensionar_para_panel(&app, &id, true).ok_or_else(|| "instancia inexistente".to_string())?;
    Ok(PanelDto { ancho, alto, abierto: true })
}

#[tauri::command]
pub fn cerrar_panel(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<PanelDto, String> {
    let (ancho, alto) = ventana::redimensionar_para_panel(&app, &id, false).ok_or_else(|| "instancia inexistente".to_string())?;
    Ok(PanelDto { ancho, alto, abierto: false })
}

/// Respaldo del hit-test desde la página: `mousemove` informa el punto local.
#[tauri::command]
pub fn hit_test(app: AppHandle, state: State<'_, EstadoApp>, id: String, x: f64, y: f64) -> bool {
    ventana::aplicar_hit_test(&state, &app, &id, x, y)
}

/// Arrastre nativo: trae la ventana al frente de las demás mascotas sin persistir orden (D32).
#[tauri::command]
pub fn iniciar_arrastre(app: AppHandle, id: String) -> Result<(), String> {
    ventana::traer_al_frente_ventana(&app, &id);
    Ok(())
}

// ---------- Salida ----------

#[tauri::command]
pub fn salir(app: AppHandle, state: State<'_, EstadoApp>) {
    state.marcar_salida();
    state.guardar_ya();
    ventana::cerrar_todas(&app);
}
