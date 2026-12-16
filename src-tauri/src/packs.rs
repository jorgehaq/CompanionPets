//! Descubrimiento de packs (ficha 005, §10.3): fábrica junto al `.exe` y usuario en `%APPDATA%`.
//! La validación pura vive en `packs-core`; aquí solo se resuelven las dos rutas y se delega.

use packs_core::Catalogo;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Rutas de packs en orden de prioridad: fábrica (junto al `.exe`) y usuario (`%APPDATA%`).
pub fn rutas(app: &AppHandle) -> (Option<PathBuf>, Option<PathBuf>) {
    let fabrica = app.path().resource_dir().ok().map(|d| d.join("packs")).filter(|d| d.is_dir());
    let usuario = dirs::data_dir().map(|d| d.join("CompanionPets").join("packs")).filter(|d| d.is_dir());
    (fabrica, usuario)
}

/// Escanea las dos rutas con prioridad de usuario por `id`; un pack roto no impide seguir.
pub fn descubrir(app: &AppHandle) -> Catalogo {
    let (fabrica, usuario) = rutas(app);
    packs_core::descubrir(fabrica.as_deref(), usuario.as_deref())
}
