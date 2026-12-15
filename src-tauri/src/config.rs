//! `config.json` de `%APPDATA%\CompanionPets\` (§8.1).
//! Lote 1: modelo, defaults, lectura tolerante y escritura atómica agrupada ≈300 ms.
//! La validación fila a fila (rangos, huérfanas, migración, respaldo) se completa en el lote 2.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_INSTANCIAS: usize = 10;
const AGRUPAR: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Instancia {
    pub id: String,
    pub nombre: Option<String>,
    pub personaje: String,
    pub x: i32,
    pub y: i32,
    pub monitor: String,
    pub tamano_cm: f64,
    pub proporcion_alto: f64,
    pub ritmo: String,
    pub opacidad: f64,
    pub siempre_encima: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub schema_version: u32,
    pub arranque_con_windows: bool,
    pub instancias: Vec<Instancia>,
    pub instancias_huerfanas: Vec<Instancia>,
    /// Campos que la versión actual no conoce: se conservan al reescribir (Q-05, PT-29).
    #[serde(skip)]
    pub desconocidos: Value,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            schema_version: SCHEMA_VERSION,
            arranque_con_windows: false,
            instancias: vec![],
            instancias_huerfanas: vec![],
            desconocidos: Value::Object(Default::default()),
        }
    }
}

/// Una instancia del pack de fábrica a 10 cm / proporción 0,35 (§8.4), centrada abajo.
pub fn instancia_por_defecto(centro_x: i32, y: i32) -> Instancia {
    Instancia {
        id: uuid::Uuid::new_v4().to_string(),
        nombre: None,
        personaje: "bugs-bunny".into(),
        x: centro_x,
        y,
        monitor: String::new(),
        tamano_cm: 10.0,
        proporcion_alto: 0.35,
        ritmo: "normal".into(),
        opacidad: 1.0,
        siempre_encima: true,
    }
}

/// Ruta del `config.json`: `%APPDATA%\CompanionPets\config.json` en Windows.
pub fn ruta_config() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("CompanionPets").join("config.json"))
}

fn leer_json(ruta: &Path) -> Result<Value, String> {
    let texto = fs::read_to_string(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    serde_json::from_str::<Value>(&texto).map_err(|e| format!("JSON inválido en {}: {e}", ruta.display()))
}

/// Lee el estado vigente. Si no hay archivo (o está corrupto) devuelve defaults sin escribir disco.
pub fn cargar(ruta: &Path) -> Config {
    match leer_json(ruta).and_then(|v| parsear(&v)) {
        Ok(c) => c,
        Err(_) => Config::default(),
    }
}

/// Convierte un JSON leído a `Config`, conservando los campos desconocidos (Q-05).
pub fn parsear(v: &Value) -> Result<Config, String> {
    let obj = v.as_object().ok_or_else(|| "el config no es un objeto".to_string())?;
    let mut cfg: Config = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    cfg.instancias.truncate(MAX_INSTANCIAS);
    let mut desconocidos = serde_json::Map::new();
    for (k, val) in obj {
        if !["schema_version", "arranque_con_windows", "instancias", "instancias_huerfanas"].contains(&k.as_str()) {
            desconocidos.insert(k.clone(), val.clone());
        }
    }
    cfg.desconocidos = Value::Object(desconocidos);
    Ok(cfg)
}

/// Serializa conservando los campos desconocidos y el orden de las claves conocidas.
pub fn serializar(cfg: &Config) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("schema_version".into(), Value::from(cfg.schema_version));
    obj.insert("arranque_con_windows".into(), Value::from(cfg.arranque_con_windows));
    obj.insert("instancias".into(), serde_json::to_value(&cfg.instancias).unwrap_or(Value::Array(vec![])));
    obj.insert("instancias_huerfanas".into(), serde_json::to_value(&cfg.instancias_huerfanas).unwrap_or(Value::Array(vec![])));
    if let Value::Object(extra) = &cfg.desconocidos {
        for (k, v) in extra {
            obj.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    Value::Object(obj)
}

/// Escritura atómica: `config.json.tmp` + `fs::rename` sobre el definitivo (§8.1).
pub fn escribir(ruta: &Path, cfg: &Config) -> Result<(), String> {
    if let Some(dir) = ruta.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = ruta.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(&serializar(cfg)).map_err(|e| e.to_string())?;
    fs::write(&tmp, texto).map_err(|e| format!("no se pudo escribir {}: {e}", tmp.display()))?;
    fs::rename(&tmp, ruta).map_err(|e| format!("no se pudo renombrar {}: {e}", tmp.display()))
}

/// Guarda el estado en memoria y agrupa las escrituras a disco (~300 ms) para sliders y arrastres.
pub struct Almacen {
    cfg: Mutex<Config>,
    ruta: Option<PathBuf>,
    ultima: Mutex<Option<Instant>>,
}

impl Almacen {
    pub fn nuevo(cfg: Config, ruta: Option<PathBuf>) -> Self {
        Almacen { cfg: Mutex::new(cfg), ruta, ultima: Mutex::new(None) }
    }

    pub fn ruta(&self) -> Option<&PathBuf> {
        self.ruta.as_ref()
    }

    pub fn config(&self) -> Config {
        self.cfg.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn reemplazar(&self, cfg: Config) {
        if let Ok(mut c) = self.cfg.lock() {
            *c = cfg;
        }
    }

    /// Marca un cambio. Escribe ya si la última escritura tiene más de 300 ms; si no, lo deja
    /// pendiente y `vaciar()` escribe al soltar el control o al salir.
    pub fn marcar(&self) -> Result<(), String> {
        let ahora = Instant::now();
        let mut ultima = self.ultima.lock().map_err(|e| e.to_string())?;
        let toca = match *ultima {
            None => true,
            Some(t) => ahora.duration_since(t) >= AGRUPAR,
        };
        if toca {
            *ultima = Some(ahora);
            drop(ultima);
            self.vaciar()
        } else {
            Ok(())
        }
    }

    /// Fuerza la escritura del estado vigente (al soltar, al cambiar un valor o al salir).
    pub fn vaciar(&self) -> Result<(), String> {
        let Some(ruta) = &self.ruta else { return Ok(()) };
        let cfg = self.config();
        escribir(ruta, &cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_sin_archivo() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", uuid::Uuid::new_v4()));
        let c = cargar(&dir.join("config.json"));
        assert_eq!(c.schema_version, 1);
        assert!(c.instancias.is_empty());
    }

    #[test]
    fn conserva_campos_desconocidos() {
        let v = serde_json::json!({
            "schema_version": 1,
            "arranque_con_windows": false,
            "campo_futuro": 7,
            "instancias": [],
            "instancias_huerfanas": []
        });
        let cfg = parsear(&v).unwrap();
        let salida = serializar(&cfg);
        assert_eq!(salida["campo_futuro"], 7);
    }

    #[test]
    fn escritura_atomica_y_lectura() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", uuid::Uuid::new_v4()));
        let ruta = dir.join("config.json");
        let mut cfg = Config::default();
        cfg.instancias.push(instancia_por_defecto(540, 700));
        escribir(&ruta, &cfg).unwrap();
        let leido = cargar(&ruta);
        assert_eq!(leido.instancias.len(), 1);
        assert_eq!(leido.instancias[0].personaje, "bugs-bunny");
        assert_eq!(leido.instancias[0].tamano_cm, 10.0);
        assert_eq!(leido.instancias[0].proporcion_alto, 0.35);
        assert!(!dir.join("config.json.tmp").exists());
    }
}
