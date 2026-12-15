//! Validación pura del `manifest.json` de un pack (ficha 005).
//! Lote 1: estructura `Manifest`/`Accion` + `validar_minimo` (PK-02, PK-04, PK-05, PK-08, PK-09).
//! El lote 2 completa `validar_manifest(json, dir)` con PK-01…PK-10 (sprites en disco, rutas, etc.).

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TamanoNativo {
    pub alto: u32,
    pub base: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pivote {
    pub x: f64,
    pub y: f64,
}

impl Default for Pivote {
    fn default() -> Self {
        Pivote { x: 0.5, y: 1.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Accion {
    pub id: String,
    #[serde(rename = "tipo", skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    pub es_base: bool,
    pub sprite: String,
    pub frames: u32,
    pub duracion_frame_ms: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cada_min_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cada_max_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub veces: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Respiracion {
    pub activa: bool,
    pub amplitud_px: f64,
    pub periodo_s: f64,
}

impl Default for Respiracion {
    fn default() -> Self {
        Respiracion { activa: true, amplitud_px: 2.0, periodo_s: 4.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Personalidad {
    pub pose_base: String,
    #[serde(default)]
    pub respiracion: Respiracion,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Manifest {
    pub format_version: u32,
    pub id: String,
    pub nombre: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descripcion: Option<String>,
    pub tamano_nativo_px: TamanoNativo,
    #[serde(default)]
    pub pivote: Pivote,
    pub acciones: Vec<Accion>,
    pub personalidad: Personalidad,
}

/// Claves que el motor nunca ejecuta ni admite: si aparecen, el pack se descarta (PK-04, RF-004).
const CLAVES_PROHIBIDAS: [&str; 5] = ["script", "exec", "command", "bat", "ps1"];

fn contiene_clave_prohibida(v: &Value) -> bool {
    match v {
        Value::Object(map) => map.iter().any(|(k, val)| {
            CLAVES_PROHIBIDAS.contains(&k.as_str()) || contiene_clave_prohibida(val)
        }),
        Value::Array(items) => items.iter().any(contiene_clave_prohibida),
        Value::String(s) => {
            // Ruta absoluta de Windows (`C:\...` o `\\server\...`) o POSIX (`/...`)
            let b = s.trim();
            (b.len() >= 3 && b.as_bytes()[1] == b':' && (b.as_bytes()[2] == b'\\' || b.as_bytes()[2] == b'/'))
                || b.starts_with("\\\\")
                || b.starts_with('/')
        }
        _ => false,
    }
}

fn id_valido(id: &str) -> bool {
    let b = id.as_bytes();
    // ^[a-z0-9][a-z0-9-]{1,40}$ → 2 a 41 caracteres
    (2..=41).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Validación mínima del manifest (código `PK-xx`, motivo en español).
/// Es la puerta que usan los lotes 1–2; en lote 2 se amplía con la comprobación de sprites en disco.
pub fn validar_minimo(json: &Value) -> Result<Manifest, (String, String)> {
    if !json.is_object() {
        return Err(("PK-04".into(), "el manifest no es un objeto JSON".into()));
    }
    if contiene_clave_prohibida(json) {
        return Err((
            "PK-04".into(),
            "el manifest contiene claves de ejecución o rutas absolutas".into(),
        ));
    }

    // PK-02 / PK-03: format_version
    let version = match json.get("format_version") {
        None | Some(Value::Null) => {
            return Err(("PK-02".into(), "falta format_version".into()));
        }
        Some(v) => v.as_u64().ok_or_else(|| {
            ("PK-02".into(), "format_version no es un entero".to_string())
        })?,
    };
    if version > FORMAT_VERSION as u64 {
        return Err((
            "PK-03".into(),
            "hecho para una versión más nueva de la app".into(),
        ));
    }

    // PK-05: campos obligatorios
    let id = match json.get("id").and_then(Value::as_str) {
        Some(s) if id_valido(s) => s.to_string(),
        _ => return Err(("PK-05".into(), "id ausente o con formato inválido".into())),
    };
    let nombre = match json.get("nombre").and_then(Value::as_str) {
        Some(s) if !s.trim().is_empty() && s.chars().count() <= 40 => s.to_string(),
        _ => return Err(("PK-05".into(), "falta nombre (1–40 caracteres)".into())),
    };

    let tamano = json.get("tamano_nativo_px").and_then(Value::as_object);
    let (alto, base) = match tamano {
        Some(t) => {
            let alto = t.get("alto").and_then(Value::as_u64).unwrap_or(0);
            let base = t.get("base").and_then(Value::as_u64).unwrap_or(0);
            if alto == 0 || base == 0 {
                return Err((
                    "PK-05".into(),
                    "tamano_nativo_px.alto y .base deben ser enteros > 0".into(),
                ));
            }
            (alto, base)
        }
        None => {
            return Err((
                "PK-05".into(),
                "falta tamano_nativo_px {alto, base}".into(),
            ));
        }
    };

    let pivote = match json.get("pivote").and_then(Value::as_object) {
        Some(p) => Pivote {
            x: p.get("x").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 1.0),
            y: p.get("y").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0),
        },
        None => Pivote::default(),
    };

    // acciones: 1–20, exactamente una base
    let acciones_json = match json.get("acciones").and_then(Value::as_array) {
        Some(a) if !a.is_empty() && a.len() <= 20 => a,
        _ => {
            return Err((
                "PK-05".into(),
                "falta acciones (1–20 entradas)".into(),
            ));
        }
    };

    let mut acciones: Vec<Accion> = Vec::with_capacity(acciones_json.len());
    let mut ids = std::collections::BTreeSet::new();
    for a in acciones_json {
        let id_acc = match a.get("id").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return Err(("PK-05".into(), "acción sin id".into())),
        };
        if !ids.insert(id_acc.clone()) {
            return Err(("PK-05".into(), format!("acción id repetido: {id_acc}")));
        }
        let sprite = match a.get("sprite").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return Err(("PK-05".into(), format!("acción {id_acc} sin sprite"))),
        };
        let es_base = a.get("es_base").and_then(Value::as_bool).unwrap_or(false);
        let frames = a.get("frames").and_then(Value::as_u64).unwrap_or(0);
        let dur = a.get("duracion_frame_ms").and_then(Value::as_u64);
        if frames == 0 {
            return Err((
                "PK-08".into(),
                format!("la acción {id_acc} no tiene frames válidos"),
            ));
        }
        let duracion_frame_ms = match dur {
            Some(d) if d > 0 || frames == 1 => d as u32,
            _ => {
                return Err((
                    "PK-08".into(),
                    format!("la acción {id_acc} necesita duracion_frame_ms > 0 con varios frames"),
                ));
            }
        };
        let cada_min_s = a.get("cada_min_s").and_then(Value::as_f64);
        let cada_max_s = a.get("cada_max_s").and_then(Value::as_f64);
        if let (Some(min), Some(max)) = (cada_min_s, cada_max_s) {
            if max < min {
                return Err((
                    "PK-09".into(),
                    format!("la acción {id_acc} tiene cada_max_s < cada_min_s"),
                ));
            }
        }
        let veces = match a.get("veces").and_then(Value::as_u64) {
            Some(v) if v >= 1 => Some(v as u32),
            _ => None,
        };
        acciones.push(Accion {
            id: id_acc,
            tipo: a.get("tipo").and_then(Value::as_str).map(str::to_string),
            es_base,
            sprite,
            frames: frames as u32,
            duracion_frame_ms,
            cada_min_s,
            cada_max_s,
            veces,
        });
    }

    let bases = acciones.iter().filter(|a| a.es_base).count();
    if bases > 1 {
        return Err((
            "PK-09".into(),
            "más de una acción marcada es_base: true".into(),
        ));
    }
    if bases == 0 {
        // Se toma la primera como base y se avisa (PK-09): el pack sigue.
        acciones[0].es_base = true;
    }

    // personalidad
    let pers = json.get("personalidad").and_then(Value::as_object);
    let pose_base = match pers.and_then(|p| p.get("pose_base")).and_then(Value::as_str) {
        Some(s) if acciones.iter().any(|a| a.id == s) => s.to_string(),
        _ => {
            let base_id = acciones.iter().find(|a| a.es_base).map(|a| a.id.clone()).unwrap_or_default();
            base_id
        }
    };
    let respiracion = pers
        .and_then(|p| p.get("respiracion"))
        .and_then(Value::as_object)
        .map(|r| Respiracion {
            activa: r.get("activa").and_then(Value::as_bool).unwrap_or(true),
            amplitud_px: r.get("amplitud_px").and_then(Value::as_f64).unwrap_or(2.0).clamp(0.0, 4.0),
            periodo_s: r.get("periodo_s").and_then(Value::as_f64).unwrap_or(4.0).clamp(2.0, 10.0),
        })
        .unwrap_or_default();

    Ok(Manifest {
        format_version: version as u32,
        id,
        nombre,
        autor: json.get("autor").and_then(Value::as_str).map(str::to_string),
        descripcion: json.get("descripcion").and_then(Value::as_str).map(str::to_string),
        tamano_nativo_px: TamanoNativo { alto: alto as u32, base: base as u32 },
        pivote,
        acciones,
        personalidad: Personalidad { pose_base, respiracion },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bugs() -> Value {
        json!({
            "format_version": 1,
            "id": "bugs-bunny",
            "nombre": "Bugs Bunny",
            "tamano_nativo_px": { "alto": 480, "base": 260 },
            "pivote": { "x": 0.5, "y": 1.0 },
            "acciones": [
                { "id": "base", "tipo": "loop", "es_base": true, "sprite": "sprites/base.png", "frames": 1, "duracion_frame_ms": 0 },
                { "id": "parpadeo", "tipo": "puntual", "es_base": false, "sprite": "sprites/parpadeo.png", "frames": 2, "duracion_frame_ms": 120, "cada_min_s": 3, "cada_max_s": 7, "veces": 1 }
            ],
            "personalidad": { "pose_base": "base", "respiracion": { "activa": true, "amplitud_px": 2, "periodo_s": 4 } }
        })
    }

    #[test]
    fn ok_pack_minimo() {
        let m = validar_minimo(&bugs()).expect("manifest válido");
        assert_eq!(m.id, "bugs-bunny");
        assert_eq!(m.tamano_nativo_px, TamanoNativo { alto: 480, base: 260 });
        assert_eq!(m.acciones.len(), 2);
        assert_eq!(m.personalidad.pose_base, "base");
    }

    #[test]
    fn pk02_sin_format_version() {
        let mut v = bugs();
        v.as_object_mut().unwrap().remove("format_version");
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-02");
    }

    #[test]
    fn pk03_version_futura() {
        let mut v = bugs();
        v["format_version"] = json!(2);
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-03");
    }

    #[test]
    fn pk04_claves_de_ejecucion() {
        let mut v = bugs();
        v["script"] = json!("malo.bat");
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-04");
    }

    #[test]
    fn pk04_ruta_absoluta_en_sprite() {
        let mut v = bugs();
        v["acciones"][0]["sprite"] = json!("C:\\Windows\\evil.png");
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-04");
    }

    #[test]
    fn pk05_id_invalido() {
        let mut v = bugs();
        v["id"] = json!("Bugs Bunny");
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-05");
    }

    #[test]
    fn pk05_sin_tamano() {
        let mut v = bugs();
        v.as_object_mut().unwrap().remove("tamano_nativo_px");
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-05");
    }

    #[test]
    fn pk08_frames_cero() {
        let mut v = bugs();
        v["acciones"][0]["frames"] = json!(0);
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-08");
    }

    #[test]
    fn pk08_duracion_cero_con_varios_frames() {
        let mut v = bugs();
        v["acciones"][1]["duracion_frame_ms"] = json!(0);
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-08");
    }

    #[test]
    fn pk09_dos_bases() {
        let mut v = bugs();
        v["acciones"][1]["es_base"] = json!(true);
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-09");
    }

    #[test]
    fn pk09_rangos_invertidos() {
        let mut v = bugs();
        v["acciones"][1]["cada_min_s"] = json!(10);
        v["acciones"][1]["cada_max_s"] = json!(5);
        assert_eq!(validar_minimo(&v).unwrap_err().0, "PK-09");
    }

    #[test]
    fn sin_base_toma_la_primera() {
        let mut v = bugs();
        v["acciones"][0]["es_base"] = json!(false);
        let m = validar_minimo(&v).expect("pack con base inferida");
        assert!(m.acciones[0].es_base);
    }
}
