//! Validación pura del config (§8.1, ficha 003): rangos, defaults, ids, huérfanas y cm ↔ proporción.
//! Entra JSON, sale `Config` + avisos; sin disco y sin Tauri (testeable en cualquier nodo).

use crate::config::{Config, Instancia, ALTO_UTIL_REF, MAX_INSTANCIAS, PACK_FABRICA, SCHEMA_VERSION};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// Px visibles = proporcion_alto × alto_util; cm = px × 2.54 / 96 (§8.4).
pub fn proporcion_desde_cm(cm: f64, alto_util: u32) -> f64 {
    let px = cm * 96.0 / 2.54;
    (px / alto_util.max(1) as f64).clamp(0.05, 0.95)
}

pub fn recortar_cm(cm: f64) -> f64 {
    cm.round().clamp(5.0, 20.0)
}

pub fn recortar_opacidad(v: f64) -> f64 {
    let pasos = (v / 0.05).round() * 0.05;
    (pasos.clamp(0.3, 1.0) * 100.0).round() / 100.0
}

/// Instancia del pack de fábrica a 10 cm / proporción 0,35 (§8.4), en el centro indicado.
pub fn instancia_por_defecto(centro_x: i32, centro_y: i32, monitor: &str, alto_util: u32) -> Instancia {
    Instancia {
        id: uuid::Uuid::new_v4().to_string(),
        nombre: None,
        personaje: PACK_FABRICA.into(),
        x: centro_x,
        y: centro_y,
        monitor: monitor.to_string(),
        tamano_cm: 10.0,
        proporcion_alto: proporcion_desde_cm(10.0, alto_util),
        ritmo: "normal".into(),
        opacidad: 1.0,
        siempre_encima: true,
        desconocidos: Value::Object(Map::new()),
    }
}

/// Valida una fila según §8.1. Devuelve la instancia recortada y anota avisos.
fn validar_fila(v: &Value, ids: &mut BTreeSet<String>, avisos: &mut Vec<String>) -> Instancia {
    if !v.is_object() {
        avisos.push("una instancia no es un objeto; se completó con valores por defecto".into());
        let mut inst = Instancia::desde_json(&Value::Null, String::new());
        inst.id = uuid::Uuid::new_v4().to_string();
        return inst;
    }
    let id_crudo = v.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let id = if id_crudo.is_empty() || !ids.insert(id_crudo.clone()) {
        if !id_crudo.is_empty() {
            avisos.push(format!("id duplicado ({id_crudo}); se generó uno nuevo"));
        }
        new_id(ids)
    } else {
        id_crudo
    };
    let mut inst = Instancia::desde_json(v, id);

    // nombre: ≤ 40 caracteres; vacío → null
    inst.nombre = v
        .get("nombre")
        .and_then(Value::as_str)
        .map(|s| s.trim().chars().take(40).collect::<String>())
        .filter(|s| !s.is_empty());

    // tamaños: cm entero 5–20; proporción 0.05–0.95 (fuera → recalculada desde cm)
    let cm = v.get("tamano_cm").and_then(Value::as_f64).unwrap_or(10.0);
    inst.tamano_cm = recortar_cm(cm);
    let prop = v.get("proporcion_alto").and_then(Value::as_f64).unwrap_or(-1.0);
    inst.proporcion_alto = if (0.05..=0.95).contains(&prop) {
        prop
    } else {
        proporcion_desde_cm(inst.tamano_cm, ALTO_UTIL_REF)
    };

    // ritmo conocido o normal
    let ritmo = v.get("ritmo").and_then(Value::as_str).unwrap_or("normal");
    inst.ritmo = match ritmo {
        "lento" | "normal" | "rapido" => ritmo.to_string(),
        otro => {
            if !otro.is_empty() {
                avisos.push(format!("ritmo desconocido ({otro}); se usa normal"));
            }
            "normal".into()
        }
    };

    let op = v.get("opacidad").and_then(Value::as_f64).unwrap_or(1.0);
    inst.opacidad = recortar_opacidad(op);

    // siempre_encima booleano o true
    inst.siempre_encima = v.get("siempre_encima").and_then(Value::as_bool).unwrap_or(true);

    inst.x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
    inst.y = v.get("y").and_then(Value::as_i64).unwrap_or(0) as i32;
    inst.monitor = v.get("monitor").and_then(Value::as_str).unwrap_or("").to_string();
    inst
}

fn new_id(ids: &mut BTreeSet<String>) -> String {
    let nuevo = uuid::Uuid::new_v4().to_string();
    ids.insert(nuevo.clone());
    nuevo
}

fn pack_conocido(personaje: &str, packs: &[String]) -> bool {
    packs.iter().any(|p| p == personaje)
}

/// Valida el JSON completo contra §8.1. `packs_validos` son los `id` de pack disponibles hoy.
pub fn validar_config(v: &Value, packs_validos: &[String]) -> (Config, Vec<String>) {
    let mut avisos: Vec<String> = Vec::new();
    let obj = match v.as_object() {
        Some(o) => o,
        None => {
            avisos.push("el config no es un objeto; se usan los valores por defecto".into());
            return (Config::default(), avisos);
        }
    };

    // schema_version: mayor → defaults en memoria, sin sobrescribir el archivo
    let version = obj.get("schema_version").and_then(Value::as_i64).unwrap_or(0);
    if version > SCHEMA_VERSION as i64 {
        avisos.push(format!(
            "config con schema_version {version} más nueva que la app; se usa en memoria sin sobrescribir"
        ));
        let mut cfg = Config::default();
        cfg.no_sobrescribir = true;
        return (cfg, avisos);
    }

    let mut cfg = Config::default();
    cfg.arranque_con_windows = obj.get("arranque_con_windows").and_then(Value::as_bool).unwrap_or(false);
    let mut desconocidos = Map::new();
    for (k, val) in obj {
        if !["schema_version", "arranque_con_windows", "instancias", "instancias_huerfanas"].contains(&k.as_str()) {
            desconocidos.insert(k.clone(), val.clone());
        }
    }
    cfg.desconocidos = Value::Object(desconocidos);

    let mut ids = BTreeSet::new();
    match obj.get("instancias").and_then(Value::as_array) {
        Some(arr) => {
            if arr.len() > MAX_INSTANCIAS {
                avisos.push(format!(
                    "más de {MAX_INSTANCIAS} instancias ({}): se recortaron las sobrantes al final",
                    arr.len()
                ));
            }
            for fila in arr.iter().take(MAX_INSTANCIAS) {
                let inst = validar_fila(fila, &mut ids, &mut avisos);
                if pack_conocido(&inst.personaje, packs_validos) {
                    cfg.instancias.push(inst);
                } else {
                    avisos.push(format!(
                        "instancia {} con personaje {} inexistente: se conserva en huérfanas",
                        inst.id, inst.personaje
                    ));
                    cfg.instancias_huerfanas.push(inst);
                }
            }
        }
        None => {
            // Migración: config sin `instancias` → una instancia del pack de fábrica centrada.
            if obj.contains_key("instancias") {
                avisos.push("instancias no es una lista; se usa el defecto".into());
            }
            cfg.instancias.push(instancia_por_defecto(960 / 2 - 130, 540, "", ALTO_UTIL_REF));
        }
    }

    // Huérfanas: las que tienen pack disponible regresan a instancias hasta el techo de 10.
    if let Some(arr) = obj.get("instancias_huerfanas").and_then(Value::as_array) {
        for fila in arr {
            let inst = validar_fila(fila, &mut ids, &mut avisos);
            if cfg.instancias.len() < MAX_INSTANCIAS && pack_conocido(&inst.personaje, packs_validos) {
                cfg.instancias.push(inst);
            } else {
                cfg.instancias_huerfanas.push(inst);
            }
        }
    }
    (cfg, avisos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn packs() -> Vec<String> {
        vec!["bugs-bunny".into(), "shrek-donkey".into()]
    }

    #[test]
    fn campos_desconocidos_raiz_e_instancia() {
        let v = json!({
            "schema_version": 1,
            "arranque_con_windows": false,
            "campo_futuro": 7,
            "instancias": [{
                "id": "a", "personaje": "bugs-bunny", "x": 1, "y": 2, "monitor": "",
                "tamano_cm": 10, "proporcion_alto": 0.35, "ritmo": "normal", "opacidad": 1.0,
                "siempre_encima": true, "campo_futuro": "x"
            }],
            "instancias_huerfanas": []
        });
        let (cfg, _) = validar_config(&v, &packs());
        let salida = serde_json::to_value(&cfg).unwrap();
        assert_eq!(salida["campo_futuro"], 7);
        assert_eq!(salida["instancias"][0]["campo_futuro"], "x");
    }

    #[test]
    fn recorta_rangos_y_defaults() {
        let v = json!({
            "schema_version": 1, "arranque_con_windows": "sí",
            "instancias": [
                { "id": "", "nombre": "  ", "personaje": "bugs-bunny", "x": 0, "y": 0, "monitor": "",
                  "tamano_cm": 99, "proporcion_alto": 0.99, "ritmo": "veloz", "opacidad": 0.1, "siempre_encima": "no" },
                { "id": "dup", "personaje": "bugs-bunny", "tamano_cm": 2, "opacidad": 1.5 },
                { "id": "dup", "personaje": "bugs-bunny", "tamano_cm": 10 }
            ], "instancias_huerfanas": []
        });
        let (cfg, avisos) = validar_config(&v, &packs());
        assert!(!cfg.arranque_con_windows);
        let a = &cfg.instancias[0];
        assert_eq!(a.tamano_cm, 20.0);
        assert!(a.proporcion_alto >= 0.05 && a.proporcion_alto <= 0.95);
        assert_eq!(a.ritmo, "normal");
        assert_eq!(a.opacidad, 0.3);
        assert!(a.siempre_encima);
        assert!(a.nombre.is_none());
        assert_eq!(cfg.instancias[1].tamano_cm, 5.0);
        assert_eq!(cfg.instancias[1].opacidad, 1.0);
        assert_ne!(cfg.instancias[1].id, cfg.instancias[2].id);
        assert!(avisos.iter().any(|s| s.contains("duplicado")));
    }

    #[test]
    fn huerfana_por_pack_inexistente_y_regreso() {
        let v = json!({
            "schema_version": 1, "instancias": [
                { "id": "h", "personaje": "fantasma", "x": 10, "y": 20, "monitor": "DISPLAY2" }
            ], "instancias_huerfanas": [
                { "id": "v", "personaje": "shrek-donkey", "x": 30, "y": 40, "monitor": "DISPLAY1" }
            ]
        });
        let (cfg, _) = validar_config(&v, &packs());
        assert_eq!(cfg.instancias_huerfanas.len(), 1);
        assert_eq!(cfg.instancias_huerfanas[0].personaje, "fantasma");
        assert_eq!(cfg.instancias_huerfanas[0].monitor, "DISPLAY2");
        assert_eq!(cfg.instancias.len(), 1);
        assert_eq!(cfg.instancias[0].id, "v");
    }

    #[test]
    fn mas_de_diez_se_recorta() {
        let filas: Vec<Value> = (0..12)
            .map(|i| json!({ "id": format!("i{i}"), "personaje": "bugs-bunny" }))
            .collect();
        let v = json!({ "schema_version": 1, "instancias": filas, "instancias_huerfanas": [] });
        let (cfg, avisos) = validar_config(&v, &packs());
        assert_eq!(cfg.instancias.len(), 10);
        assert!(avisos.iter().any(|s| s.contains("recortaron")));
    }

    #[test]
    fn conversion_10cm_en_1080_da_035() {
        let p = proporcion_desde_cm(10.0, 1080);
        assert!((p - 0.35).abs() < 0.001, "proporción {p}");
        assert!((p * 1080.0 - 378.0).abs() < 0.5);
    }
}
