//! Instantánea de diagnóstico en `%APPDATA%\CompanionPets\runtime.json`: estado vivo que
//! `tools\medir.ps1` necesita leer (eventos de animación, respiración, panel y bandeja).
//! No es fuente de verdad: la verdad sigue siendo `config.json`; esto se reescribe al vuelo.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ControlRuntime {
    pub id: String,
    pub etiqueta: String,
    pub tipo: String,
    pub valor: String,
    pub texto: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PanelRuntime {
    pub abierto: bool,
    pub controles: Vec<ControlRuntime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InstanciaRuntime {
    pub accion_actual: String,
    pub eventos: BTreeMap<String, u32>,
    pub respiracion: bool,
    pub panel: Option<PanelRuntime>,
    /// Rect válido de la ventana de la instancia (panel abierto o no) y de su dibujo, en píxeles.
    #[serde(default)]
    pub rect_ventana: Option<RectRuntime>,
    #[serde(default)]
    pub rect_dibujo: Option<RectRuntime>,
    /// `getComputedStyle` de la capa del sprite y del panel: opacidad aplicada (RF-021).
    #[serde(default)]
    pub opacidad_sprite: f64,
    #[serde(default)]
    pub opacidad_panel: f64,
}

/// Rectángulo en píxeles de pantalla (x, y, ancho, alto).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RectRuntime {
    pub x: i32,
    pub y: i32,
    pub ancho: u32,
    pub alto: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EntradaBandeja {
    pub texto: String,
    pub tipo: String,
    pub habilitada: bool,
    pub marcada: bool,
    pub motivo: String,
    /// Submenú: nombres de los packs válidos que se ofrecen.
    pub hijos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BandejaRuntime {
    pub entradas: Vec<EntradaBandeja>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RuntimeArchivo {
    pub instancias: BTreeMap<String, InstanciaRuntime>,
    pub bandeja: BandejaRuntime,
}

/// Lo que manda el frontend en `informar_runtime`: su estado vivo de una instancia.
/// `tipo` es palabra reservada en Rust: en el JSON viaja como `tipo` con `#[serde(rename)]`.
#[derive(Debug, Clone, Deserialize)]
pub struct ControlEntrada {
    pub id: String,
    pub etiqueta: String,
    #[serde(rename = "tipo")]
    pub tipo_: String,
    pub valor: String,
    pub texto: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PanelEntrada {
    pub abierto: bool,
    pub controles: Vec<ControlEntrada>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatosRuntime {
    pub accion_actual: String,
    pub eventos: BTreeMap<String, u32>,
    pub respiracion: bool,
    pub panel: Option<PanelEntrada>,
    /// Rect real de la ventana y del dibujo (los rellena el cascarón, no el frontend).
    #[serde(default)]
    pub rect_ventana: Option<RectRuntime>,
    #[serde(default)]
    pub rect_dibujo: Option<RectRuntime>,
    #[serde(default)]
    pub opacidad_sprite: f64,
    #[serde(default)]
    pub opacidad_panel: f64,
}

/// Normaliza lo que mandó el frontend a la forma guardada (evita dos structs gemelos).
pub fn desde_datos(datos: &DatosRuntime) -> InstanciaRuntime {
    InstanciaRuntime {
        accion_actual: datos.accion_actual.clone(),
        eventos: datos.eventos.clone(),
        respiracion: datos.respiracion,
        rect_ventana: datos.rect_ventana.clone(),
        rect_dibujo: datos.rect_dibujo.clone(),
        opacidad_sprite: datos.opacidad_sprite,
        opacidad_panel: datos.opacidad_panel,
        panel: datos.panel.as_ref().map(|p| PanelRuntime {
            abierto: p.abierto,
            controles: p
                .controles
                .iter()
                .map(|c| ControlRuntime {
                    id: c.id.clone(),
                    etiqueta: c.etiqueta.clone(),
                    tipo: c.tipo_.clone(),
                    valor: c.valor.clone(),
                    texto: c.texto.clone(),
                })
                .collect(),
        }),
    }
}

pub fn ruta_runtime() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("CompanionPets").join("runtime.json"))
}

/// Escritura atómica: `.tmp` + rename, sin dejar JSON a medias.
pub fn escribir(ruta: &Path, datos: &RuntimeArchivo) -> Result<(), String> {
    if let Some(dir) = ruta.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = ruta.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(datos).map_err(|e| e.to_string())?;
    fs::write(&tmp, texto).map_err(|e| format!("no se pudo escribir {}: {e}", tmp.display()))?;
    fs::rename(&tmp, ruta).map_err(|e| format!("no se pudo renombrar {}: {e}", tmp.display()))
}
