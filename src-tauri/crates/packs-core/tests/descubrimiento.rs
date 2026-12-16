//! Descubrimiento de packs (ficha 005): PK-01, PK-04, prioridad de usuario (PK-06) y JSON extra.
//! No abre ventanas ni necesita Tauri; corre con `cargo test -p packs-core`.

use packs_core::descubrir;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static CONTADOR: AtomicU32 = AtomicU32::new(0);

fn temp_dir(nombre: &str) -> PathBuf {
    let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("packs-core-{}-{}-{}", std::process::id(), nombre, n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Crea un pack de prueba en `dir/carpeta` con sprites PNG vacíos (existen en disco, basta para validar).
fn pack_dir(raiz: &Path, carpeta: &str, con_sprites: &[&str]) -> PathBuf {
    let dir = raiz.join(carpeta);
    fs::create_dir_all(dir.join("sprites")).unwrap();
    for s in con_sprites {
        fs::write(dir.join(s), b"\x89PNG\r\n\x1a\n").unwrap();
    }
    dir
}

fn manifest_bugs() -> Value {
    json!({
        "format_version": 1,
        "id": "bugs-bunny",
        "nombre": "Bugs Bunny",
        "autor": "Jorge",
        "tamano_nativo_px": { "alto": 480, "base": 260 },
        "pivote": { "x": 0.5, "y": 1.0 },
        "acciones": [
            { "id": "base", "tipo": "loop", "es_base": true, "sprite": "sprites/base.png", "frames": 1, "duracion_frame_ms": 0 },
            { "id": "parpadeo", "tipo": "puntual", "es_base": false, "sprite": "sprites/parpadeo.png", "frames": 2, "duracion_frame_ms": 120, "cada_min_s": 3, "cada_max_s": 7, "veces": 1 }
        ],
        "personalidad": { "pose_base": "base", "respiracion": { "activa": true, "amplitud_px": 2, "periodo_s": 4 } }
    })
}

fn sprites_por_defecto() -> [&'static str; 2] {
    ["sprites/base.png", "sprites/parpadeo.png"]
}

#[test]
fn pk01_sin_manifest() {
    let raiz = temp_dir("pk01");
    let fabrica = pack_dir(&raiz, "pk-01-sin-manifest", &[]);
    fs::write(fabrica.join("nota.txt"), "solo txt").unwrap();
    let cat = descubrir(Some(&raiz), None);
    assert!(cat.validos.is_empty());
    let d = cat.descartados.iter().find(|d| d.carpeta == "pk-01-sin-manifest").expect("descartado");
    assert_eq!(d.codigo, "PK-01");
    assert_eq!(d.linea(), "pack descartado: pk-01-sin-manifest — no tiene manifest.json");
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk04_json_invalido() {
    let raiz = temp_dir("pk04c");
    let dir = pack_dir(&raiz, "pk-04-json", &[]);
    fs::write(dir.join("manifest.json"), "basura{").unwrap();
    let cat = descubrir(Some(&raiz), None);
    let d = cat.descartados.iter().find(|d| d.carpeta == "pk-04-json").unwrap();
    assert_eq!(d.codigo, "PK-04");
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk06_prioridad_usuario_y_duplicado() {
    let raiz = temp_dir("pk06");
    let fabrica = raiz.join("fabrica");
    let usuario = raiz.join("usuario");
    let dir_f = pack_dir(&fabrica, "bugs-bunny", &sprites_por_defecto());
    fs::write(dir_f.join("manifest.json"), serde_json::to_string(&manifest_bugs()).unwrap()).unwrap();
    let dir_u = pack_dir(&usuario, "bugs-usuario", &sprites_por_defecto());
    fs::write(dir_u.join("manifest.json"), serde_json::to_string(&manifest_bugs()).unwrap()).unwrap();

    let cat = descubrir(Some(&fabrica), Some(&usuario));
    let del_id: Vec<_> = cat.validos.iter().filter(|p| p.id == "bugs-bunny").collect();
    assert_eq!(del_id.len(), 1, "gana usuario: una sola entrada");
    assert_eq!(del_id[0].origen, "usuario");
    assert_eq!(del_id[0].ruta, dir_u);
    assert!(cat.avisos.iter().any(|a| a.codigo == "PK-06" && a.mensaje.contains("tapado")));

    // Dos carpetas de usuario con el mismo id → la segunda queda PK-06.
    let dir_u2 = pack_dir(&usuario, "bugs-dup", &sprites_por_defecto());
    fs::write(dir_u2.join("manifest.json"), serde_json::to_string(&manifest_bugs()).unwrap()).unwrap();
    let cat2 = descubrir(Some(&fabrica), Some(&usuario));
    let dups: Vec<_> = cat2.validos.iter().filter(|p| p.id == "bugs-bunny").collect();
    assert_eq!(dups.len(), 1);
    let d = cat2.descartados.iter().find(|d| d.codigo == "PK-06").expect("PK-06 por duplicado");
    assert!(d.carpeta == "bugs-dup" || d.carpeta == "bugs-usuario");
    assert!(d.motivo.contains("bugs-bunny"));
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn discovery_ignora_json_extra() {
    let raiz = temp_dir("extra");
    let dir = pack_dir(&raiz, "bugs", &sprites_por_defecto());
    fs::write(dir.join("manifest.json"), serde_json::to_string(&manifest_bugs()).unwrap()).unwrap();
    fs::write(dir.join("otros.json"), "{ no importa").unwrap();
    let cat = descubrir(Some(&raiz), None);
    assert_eq!(cat.validos.len(), 1);
    assert_eq!(cat.descartados.len(), 0);
    let _ = fs::remove_dir_all(&raiz);
}
