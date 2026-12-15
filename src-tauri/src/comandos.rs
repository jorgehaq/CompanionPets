//! Comandos IPC (§9.4). Lote 1: `get_estado` y `salir` con las firmas definitivas.
//! El resto (`listar_packs`, `crear_instancia`, `set_*`, `abrir_panel/cerrar_panel`…) llega en los lotes 2–3.

use crate::config::{Almacen, Config};
use crate::ventana;
use packs_core::{validar_minimo, Manifest};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, State};

/// Estado que espera la página (§9.4): `{ config, packs_validos, packs_descartados, avisos }`.
#[derive(Debug, Clone, Serialize)]
pub struct EstadoDto {
    pub config: Config,
    pub packs_validos: Vec<Manifest>,
    pub packs_descartados: Vec<PackDescartado>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackDescartado {
    pub carpeta: String,
    pub codigo: String,
    pub motivo: String,
}

pub struct EstadoApp {
    pub almacen: Almacen,
    pub packs_validos: Vec<Manifest>,
    pub packs_descartados: Vec<PackDescartado>,
    pub avisos: Vec<String>,
}

impl EstadoApp {
    pub fn nuevo(almacen: Almacen, packs_validos: Vec<Manifest>, packs_descartados: Vec<PackDescartado>, avisos: Vec<String>) -> Self {
        EstadoApp { almacen, packs_validos, packs_descartados, avisos }
    }
}

/// Descubrimiento mínimo de packs (lote 1): dos rutas, gana usuario por `id`; un pack roto no tumba nada.
/// El lote 2 completa los códigos PK-01…PK-10 con los sprites en disco.
pub fn descubrir_packs(carpetas: &[PathBuf]) -> (Vec<Manifest>, Vec<PackDescartado>, Vec<String>) {
    let mut validos: Vec<Manifest> = Vec::new();
    let mut descartados: Vec<PackDescartado> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();

    for raiz in carpetas {
        let Ok(entradas) = fs::read_dir(raiz) else { continue };
        for entrada in entradas.flatten() {
            let dir = entrada.path();
            if !dir.is_dir() {
                continue;
            }
            let carpeta = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let manifest = dir.join("manifest.json");
            let texto = match fs::read_to_string(&manifest) {
                Ok(t) => t,
                Err(_) => {
                    descartados.push(PackDescartado {
                        carpeta: carpeta.clone(),
                        codigo: "PK-01".into(),
                        motivo: "no tiene manifest.json".into(),
                    });
                    continue;
                }
            };
            let json: Value = match serde_json::from_str(&texto) {
                Ok(v) => v,
                Err(_) => {
                    descartados.push(PackDescartado {
                        carpeta: carpeta.clone(),
                        codigo: "PK-04".into(),
                        motivo: "manifest ilegible o no permitido".into(),
                    });
                    continue;
                }
            };
            match validar_minimo(&json) {
                Ok(m) => {
                    // La ruta de usuario se escanea después y gana si repite id (RF-001).
                    if let Some(pos) = validos.iter().position(|x| x.id == m.id) {
                        validos[pos] = m;
                    } else {
                        validos.push(m);
                    }
                }
                Err((codigo, motivo)) => descartados.push(PackDescartado { carpeta, codigo, motivo }),
            }
        }
    }
    avisos.extend(descartados.iter().map(|d| format!("pack descartado: {} — {}", d.carpeta, d.motivo)));
    (validos, descartados, avisos)
}

/// Rutas de packs en orden de prioridad: fábrica (junto al .exe) y usuario (`%APPDATA%`).
pub fn rutas_de_packs(app: &AppHandle) -> Vec<PathBuf> {
    let mut rutas = Vec::new();
    if let Ok(resource_dir) = app.path().resource_dir() {
        let fabrica = resource_dir.join("packs");
        if fabrica.is_dir() {
            rutas.push(fabrica);
        }
    }
    if let Some(datos) = dirs::data_dir() {
        let usuario = datos.join("CompanionPets").join("packs");
        if usuario.is_dir() {
            rutas.push(usuario);
        }
    }
    rutas
}

#[tauri::command]
pub fn get_estado(state: State<'_, EstadoApp>) -> EstadoDto {
    EstadoDto {
        config: state.almacen.config(),
        packs_validos: state.packs_validos.clone(),
        packs_descartados: state.packs_descartados.clone(),
        avisos: state.avisos.clone(),
    }
}

#[tauri::command]
pub fn salir(app: AppHandle) {
    // Escritura final antes de salir: lo que quedó agrupado no se pierde (§8.1).
    if let Some(estado) = app.try_state::<EstadoApp>() {
        let _ = estado.almacen.vaciar();
    }
    ventana::cerrar_todas(&app);
}
