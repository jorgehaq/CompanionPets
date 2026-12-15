//! Validación pura del `manifest.json` (ficha 005, §11.2 y §11.3).
//! Entra JSON + carpeta del pack, sale veredicto con motivo. No abre ventanas ni escribe nada.

use crate::{AccionValida, Aviso, PackDescartado, PackValido, Personalidad, Respiracion, ResultadoPack, FORMAT_VERSION};
use serde_json::Value;
use std::path::Path;

/// Claves que el motor nunca ejecuta ni admite: si aparecen, el pack se descarta (PK-04, RF-004).
const CLAVES_PROHIBIDAS: [&str; 5] = ["script", "exec", "command", "bat", "ps1"];

fn descartar(carpeta: &str, codigo: &str, motivo: impl Into<String>) -> ResultadoPack {
    ResultadoPack::Descartado(PackDescartado {
        carpeta: carpeta.to_string(),
        codigo: codigo.to_string(),
        motivo: motivo.into(),
    })
}

fn aviso(codigo: &str, mensaje: impl Into<String>) -> Aviso {
    Aviso { codigo: codigo.to_string(), mensaje: mensaje.into() }
}

/// Busca claves prohibidas en cualquier nivel y rutas absolutas en cualquier cadena.
/// Devuelve el hallazgo (para el motivo de PK-04) o `None`.
fn hallazgo_prohibido(v: &Value) -> Option<String> {
    match v {
        Value::Object(map) => {
            for (k, val) in map {
                if CLAVES_PROHIBIDAS.contains(&k.to_ascii_lowercase().as_str()) {
                    return Some(format!("clave {k}"));
                }
                if let Some(h) = hallazgo_prohibido(val) {
                    return Some(h);
                }
            }
            None
        }
        Value::Array(items) => items.iter().find_map(hallazgo_prohibido),
        Value::String(s) => {
            if es_ruta_absoluta(s) {
                Some(format!("ruta absoluta {s}"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn es_ruta_absoluta(s: &str) -> bool {
    let b = s.trim();
    (b.len() >= 3 && b.as_bytes()[1] == b':' && (b.as_bytes()[2] == b'\\' || b.as_bytes()[2] == b'/'))
        || b.starts_with("\\\\")
        || b.starts_with('/')
        || b.starts_with("file:")
}

fn id_valido(id: &str) -> bool {
    let b = id.as_bytes();
    // ^[a-z0-9][a-z0-9-]{1,40}$ → 2 a 41 caracteres
    (2..=41).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

fn dentro_de_carpeta(raiz: &Path, relativa: &Path) -> bool {
    let normal = relativa.components().all(|c| {
        !matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
    });
    if !normal {
        return false;
    }
    raiz.join(relativa).is_file()
}

/// Valida el manifest (JSON ya parseado) contra la carpeta del pack.
/// `carpeta` es el nombre visible en los motivos; `dir` la ruta real para comprobar sprites.
pub fn validar_manifest(json: &Value, dir: &Path, carpeta: &str, origen: &str) -> ResultadoPack {
    if !json.is_object() {
        return descartar(carpeta, "PK-04", "manifest ilegible o no permitido");
    }
    if let Some(clave) = hallazgo_prohibido(json) {
        // El motivo visible es el genérico de §11.3; el detalle va en un aviso para diagnóstico.
        // En el JSON de `PackDescartado` solo cabe el texto de Jorge, así que se conserva el genérico.
        let _ = clave;
        return descartar(carpeta, "PK-04", "manifest ilegible o no permitido");
    }

    // PK-02 / PK-03: format_version
    let version = match json.get("format_version") {
        None | Some(Value::Null) => {
            return descartar(carpeta, "PK-02", "manifest sin format_version");
        }
        Some(v) => match v.as_u64() {
            Some(n) => n,
            None => {
                // Entero negativo también cae aquí.
                return descartar(carpeta, "PK-02", "manifest sin format_version");
            }
        },
    };
    if version > FORMAT_VERSION as u64 {
        return descartar(carpeta, "PK-03", "hecho para una versión más nueva de la app");
    }

    // PK-05: id, nombre, tamano_nativo_px, acciones obligatorias
    let id = match json.get("id").and_then(Value::as_str) {
        Some(s) if id_valido(s) => s.to_string(),
        Some(_) => return descartar(carpeta, "PK-05", "le falta un id válido"),
        None => return descartar(carpeta, "PK-05", "le falta id"),
    };
    let nombre = match json.get("nombre").and_then(Value::as_str) {
        Some(s) if !s.trim().is_empty() && s.chars().count() <= 40 => s.trim().to_string(),
        Some(_) => return descartar(carpeta, "PK-05", "le falta nombre (1–40 caracteres)"),
        None => return descartar(carpeta, "PK-05", "le falta nombre"),
    };
    let autor = json
        .get("autor")
        .and_then(Value::as_str)
        .map(|s| s.chars().take(60).collect::<String>())
        .unwrap_or_default();

    let (alto, base) = match json.get("tamano_nativo_px").and_then(Value::as_object) {
        Some(t) => {
            let alto = t.get("alto").and_then(Value::as_u64).unwrap_or(0);
            let base = t.get("base").and_then(Value::as_u64).unwrap_or(0);
            if alto == 0 || base == 0 {
                return descartar(carpeta, "PK-05", "le falta tamano_nativo_px {alto, base}");
            }
            (alto as u32, base as u32)
        }
        None => return descartar(carpeta, "PK-05", "le falta tamano_nativo_px"),
    };

    let mut avisos: Vec<Aviso> = Vec::new();

    // pivote: ausente → {0.5, 1.0}; fuera de rango → recortar y avisar
    let (px, py) = match json.get("pivote").and_then(Value::as_object) {
        Some(p) => {
            let xr = p.get("x").and_then(Value::as_f64);
            let yr = p.get("y").and_then(Value::as_f64);
            let x = xr.unwrap_or(0.5);
            let y = yr.unwrap_or(1.0);
            if xr.is_some_and(|v| !(0.0..=1.0).contains(&v)) || yr.is_some_and(|v| !(0.0..=1.0).contains(&v)) {
                avisos.push(aviso("PK-09", format!("{nombre}: pivote fuera de 0–1, recortado")));
            }
            (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
        }
        None => (0.5, 1.0),
    };

    // acciones: 1–20 entradas
    let acciones_json = match json.get("acciones").and_then(Value::as_array) {
        Some(a) if !a.is_empty() && a.len() <= 20 => a,
        Some(a) if a.is_empty() => return descartar(carpeta, "PK-05", "le falta acciones (1–20 entradas)"),
        Some(_) => return descartar(carpeta, "PK-05", "le sobran acciones (máximo 20)"),
        None => return descartar(carpeta, "PK-05", "le falta acciones"),
    };

    // Primera pasada: id, campos obligatorios, frames/duración y sprites (PK-07/PK-08/PK-05,
    // y PK-10 para tipo desconocido), antes de comprobar la base (PK-09).
    struct Preliminar {
        id: String,
        tipo: String,
        es_base: bool,
        sprite: String,
        frames: u32,
        duracion_frame_ms: u32,
        cada_min_s: Option<f64>,
        cada_max_s: Option<f64>,
        veces: u32,
    }
    let mut pre: Vec<Preliminar> = Vec::with_capacity(acciones_json.len());
    let mut ids = std::collections::BTreeSet::new();
    for a in acciones_json {
        let id_acc = match a.get("id").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return descartar(carpeta, "PK-05", "le falta el id de una acción"),
        };
        if !ids.insert(id_acc.clone()) {
            return descartar(carpeta, "PK-05", format!("le falta un id de acción único ({id_acc} repetido)"));
        }
        let sprite = match a.get("sprite").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return descartar(carpeta, "PK-05", format!("le falta sprite a la acción {id_acc}")),
        };
        let sprite_ok = sprite.to_ascii_lowercase().ends_with(".png")
            && dentro_de_carpeta(dir, Path::new(&sprite.replace('\\', "/")));
        if !sprite_ok {
            return descartar(carpeta, "PK-07", format!("falta el sprite {sprite}"));
        }
        let es_base = a.get("es_base").and_then(Value::as_bool).unwrap_or(false);
        let frames = a.get("frames").and_then(Value::as_u64).unwrap_or(0);
        if frames == 0 || frames > u32::MAX as u64 {
            return descartar(carpeta, "PK-08", format!("la acción {id_acc} no tiene frames válidos"));
        }
        let dur = a.get("duracion_frame_ms");
        let duracion_frame_ms = match dur {
            Some(v) if v.as_u64().is_some_and(|d| d > 0 || frames == 1) => v.as_u64().unwrap_or(0) as u32,
            Some(v) if v.is_null() && frames == 1 => 0,
            _ => {
                if frames > 1 {
                    return descartar(
                        carpeta,
                        "PK-08",
                        format!("la acción {id_acc} no tiene frames válidos (duracion_frame_ms)"),
                    );
                }
                0
            }
        };
        let tipo = a.get("tipo").and_then(Value::as_str).unwrap_or("loop").to_string();
        let mut cada_min_s = a.get("cada_min_s").and_then(Value::as_f64);
        let mut cada_max_s = a.get("cada_max_s").and_then(Value::as_f64);
        let veces_crudo = a.get("veces").and_then(Value::as_i64);
        let mut veces = match veces_crudo {
            Some(v) if v >= 1 => v as u32,
            Some(_) => {
                avisos.push(aviso("PK-09", format!("{nombre}: acción {id_acc} veces ≤ 0 → se usa 1")));
                1
            }
            None => 1,
        };
        if let (Some(min), Some(max)) = (cada_min_s, cada_max_s) {
            if max < min {
                return descartar(carpeta, "PK-09", format!("la acción {id_acc} tiene cada_max_s < cada_min_s"));
            }
        }
        if tipo == "puntual" {
            match (cada_min_s, cada_max_s) {
                (Some(_), Some(_)) => {}
                _ => {
                    // Ausentes en una puntual → se trata como loop y se avisa (§11.2).
                    avisos.push(aviso(
                        "PK-09",
                        format!("{nombre}: acción {id_acc} puntual sin rango, se trata como loop"),
                    ));
                    cada_min_s = None;
                    cada_max_s = None;
                    veces = 1;
                }
            }
        }
        pre.push(Preliminar {
            id: id_acc,
            tipo,
            es_base,
            sprite,
            frames: frames as u32,
            duracion_frame_ms,
            cada_min_s,
            cada_max_s,
            veces,
        });
    }

    // Tipos conocidos: loop, puntual. Desconocido → PK-10, solo esa acción se ignora.
    let mut acciones: Vec<AccionValida> = Vec::with_capacity(pre.len());
    for p in pre {
        if p.tipo != "loop" && p.tipo != "puntual" {
            avisos.push(aviso(
                "PK-10",
                format!("personaje {nombre}: acción {} ignorada (tipo {} desconocido)", p.id, p.tipo),
            ));
            continue;
        }
        let es_puntual = p.tipo == "puntual" && p.cada_min_s.is_some() && p.cada_max_s.is_some();
        acciones.push(AccionValida {
            id: p.id,
            tipo: p.tipo,
            es_base: p.es_base,
            sprite: p.sprite,
            frames: p.frames,
            duracion_frame_ms: p.duracion_frame_ms,
            cada_min_s: p.cada_min_s,
            cada_max_s: p.cada_max_s,
            veces: p.veces,
            es_puntual,
        });
    }
    if acciones.is_empty() {
        return descartar(carpeta, "PK-09", "ninguna acción aprovechable (todas de tipo desconocido)");
    }

    let bases = acciones.iter().filter(|a| a.es_base).count();
    if bases > 1 {
        return descartar(carpeta, "PK-09", "más de una acción marcada es_base: true");
    }
    if bases == 0 {
        // Se toma la primera como base y se avisa (PK-09): el pack sigue.
        acciones[0].es_base = true;
        avisos.push(aviso("PK-09", format!("{nombre}: ninguna acción es_base, se usa la primera")));
    }
    let accion_base = acciones.iter().find(|a| a.es_base).map(|a| a.id.clone()).unwrap_or_default();
    let miniatura = acciones.iter().find(|a| a.id == accion_base).map(|a| a.sprite.clone()).unwrap_or_default();

    // personalidad
    let pers = json.get("personalidad").and_then(Value::as_object);
    let pose = pers.and_then(|p| p.get("pose_base")).and_then(Value::as_str);
    let pose_base = match pose {
        Some(s) if acciones.iter().any(|a| a.id == s) => s.to_string(),
        Some(s) => {
            avisos.push(aviso(
                "PK-09",
                format!("{nombre}: pose_base {s} no existe, se usa la acción base"),
            ));
            accion_base.clone()
        }
        None => accion_base.clone(),
    };
    let (respiracion, pozo_resp) = match pers.and_then(|p| p.get("respiracion")).and_then(Value::as_object) {
        Some(r) => {
            let activa = r.get("activa").and_then(Value::as_bool).unwrap_or(true);
            let amp_cruda = r.get("amplitud_px").and_then(Value::as_f64);
            let per_cruda = r.get("periodo_s").and_then(Value::as_f64);
            let amp = amp_cruda.unwrap_or(2.0);
            let per = per_cruda.unwrap_or(4.0);
            let fuera = amp_cruda.is_some_and(|v| !(0.0..=4.0).contains(&v))
                || per_cruda.is_some_and(|v| !(2.0..=10.0).contains(&v));
            (Respiracion { activa, amplitud_px: amp.clamp(0.0, 4.0), periodo_s: per.clamp(2.0, 10.0) }, fuera)
        }
        None => (Respiracion::default(), false),
    };
    if pozo_resp {
        avisos.push(aviso("PK-09", format!("{nombre}: respiracion fuera de rango, recortada")));
    }

    ResultadoPack::Valido(PackValido {
        id,
        nombre,
        autor,
        tamano_nativo_px: (alto, base),
        pivote: (px, py),
        acciones,
        accion_base,
        personalidad: Personalidad { pose_base, respiracion },
        ruta: dir.to_path_buf(),
        miniatura,
        avisos,
        origen: origen.to_string(),
    })
}

/// Comprueba un manifest ya leído como texto (JSON inválido → PK-04).
pub fn validar_texto(texto: &str, dir: &Path, carpeta: &str, origen: &str) -> ResultadoPack {
    let json: Value = match serde_json::from_str(texto) {
        Ok(v) => v,
        Err(_) => return descartar(carpeta, "PK-04", "manifest ilegible o no permitido"),
    };
    validar_manifest(&json, dir, carpeta, origen)
}
