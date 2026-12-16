//! `config.json` de `%APPDATA%\CompanionPets\` (§8.1, ficha 003): modelo, disco y almacén.
//! La validación fila a fila y la conversión cm ↔ proporción viven en `config_validacion.rs`.

use serde::{Serialize, Serializer};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_INSTANCIAS: usize = 10;
const AGRUPAR: Duration = Duration::from_millis(300);
/// Alto útil de referencia cuando la validación no conoce monitores (1080 px, §8.4).
pub const ALTO_UTIL_REF: u32 = 1080;
pub const PACK_FABRICA: &str = "bugs-bunny";

#[derive(Debug, Clone, PartialEq)]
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
    /// Campos que esta versión no conoce: se conservan al reescribir (Q-05, PT-29).
    pub desconocidos: Value,
}

const CONOCIDAS_INSTANCIA: [&str; 11] = [
    "id", "nombre", "personaje", "x", "y", "monitor", "tamano_cm", "proporcion_alto", "ritmo", "opacidad",
    "siempre_encima",
];

impl Instancia {
    /// Lee una fila con los valores crudos; los recortes de rango los hace `config_validacion`.
    pub fn desde_json(v: &Value, id_nuevo: String) -> Instancia {
        let obj = v.as_object();
        let get = |k: &str| obj.and_then(|o| o.get(k));
        let mut desconocidos = Map::new();
        if let Some(o) = obj {
            for (k, val) in o {
                if !CONOCIDAS_INSTANCIA.contains(&k.as_str()) {
                    desconocidos.insert(k.clone(), val.clone());
                }
            }
        }
        Instancia {
            id: id_nuevo,
            nombre: None,
            personaje: get("personaje").and_then(Value::as_str).unwrap_or(PACK_FABRICA).to_string(),
            x: get("x").and_then(Value::as_i64).unwrap_or(0) as i32,
            y: get("y").and_then(Value::as_i64).unwrap_or(0) as i32,
            monitor: get("monitor").and_then(Value::as_str).unwrap_or("").to_string(),
            tamano_cm: 10.0,
            proporcion_alto: 0.35,
            ritmo: "normal".into(),
            opacidad: 1.0,
            siempre_encima: true,
            desconocidos: Value::Object(desconocidos),
        }
    }
}

impl Serialize for Instancia {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut obj = Map::new();
        obj.insert("id".into(), Value::from(self.id.clone()));
        obj.insert("nombre".into(), serde_json::to_value(&self.nombre).unwrap_or(Value::Null));
        obj.insert("personaje".into(), Value::from(self.personaje.clone()));
        obj.insert("x".into(), Value::from(self.x));
        obj.insert("y".into(), Value::from(self.y));
        obj.insert("monitor".into(), Value::from(self.monitor.clone()));
        obj.insert("tamano_cm".into(), Value::from(self.tamano_cm));
        obj.insert("proporcion_alto".into(), Value::from(self.proporcion_alto));
        obj.insert("ritmo".into(), Value::from(self.ritmo.clone()));
        obj.insert("opacidad".into(), Value::from(self.opacidad));
        obj.insert("siempre_encima".into(), Value::from(self.siempre_encima));
        if let Value::Object(extra) = &self.desconocidos {
            for (k, v) in extra {
                if !CONOCIDAS_INSTANCIA.contains(&k.as_str()) {
                    obj.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
        obj.serialize(serializer)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub schema_version: u32,
    pub arranque_con_windows: bool,
    pub instancias: Vec<Instancia>,
    pub instancias_huerfanas: Vec<Instancia>,
    /// Campos desconocidos en la raíz (Q-05).
    pub desconocidos: Value,
    /// `schema_version` mayor que el soportado: se usa en memoria sin sobrescribir el archivo.
    pub no_sobrescribir: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            schema_version: SCHEMA_VERSION,
            arranque_con_windows: false,
            instancias: vec![],
            instancias_huerfanas: vec![],
            desconocidos: Value::Object(Map::new()),
            no_sobrescribir: false,
        }
    }
}

const CONOCIDAS_RAIZ: [&str; 4] = ["schema_version", "arranque_con_windows", "instancias", "instancias_huerfanas"];

impl Serialize for Config {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut obj = Map::new();
        obj.insert("schema_version".into(), Value::from(self.schema_version));
        obj.insert("arranque_con_windows".into(), Value::from(self.arranque_con_windows));
        obj.insert("instancias".into(), serde_json::to_value(&self.instancias).unwrap_or(Value::Array(vec![])));
        obj.insert(
            "instancias_huerfanas".into(),
            serde_json::to_value(&self.instancias_huerfanas).unwrap_or(Value::Array(vec![])),
        );
        if let Value::Object(extra) = &self.desconocidos {
            for (k, v) in extra {
                if !CONOCIDAS_RAIZ.contains(&k.as_str()) {
                    obj.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
        obj.serialize(serializer)
    }
}

pub fn ruta_config() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("CompanionPets").join("config.json"))
}

fn marca_tiempo() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("{secs}")
}

/// Renombra el archivo a `config.json.bak-<timestamp>` sin perderlo (R-13, RF-031).
pub fn respaldar(ruta: &Path) -> Option<PathBuf> {
    let dir = ruta.parent()?;
    let nombre = ruta.file_name()?.to_string_lossy().to_string();
    let destino = dir.join(format!("{nombre}.bak-{}", marca_tiempo()));
    fs::rename(ruta, &destino).ok().map(|_| destino)
}

/// Lee el config: respaldo si está corrupto, migración con respaldo si faltan campos base, §8.1.
pub fn cargar(ruta: &Path, packs_validos: &[String]) -> (Config, Vec<String>) {
    let mut avisos: Vec<String> = Vec::new();
    if !ruta.exists() {
        return (Config::default(), avisos);
    }
    let texto = match fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(_) => {
            avisos.push(format!("no se pudo leer {}; se usan los valores por defecto", ruta.display()));
            return (Config::default(), avisos);
        }
    };
    let json: Value = match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(_) => {
            respaldar(ruta);
            avisos.push("config.json ilegible: se respaldó como .bak-<timestamp> y se usan valores por defecto".into());
            return (Config::default(), avisos);
        }
    };

    // schema_version más nueva: no se toca el archivo (ni respaldo) y se avisa (§8.1).
    if let Some(ver) = json.get("schema_version").and_then(Value::as_i64) {
        if ver > SCHEMA_VERSION as i64 {
            avisos.push(format!(
                "config con schema_version {ver} más nueva que la app; se usa en memoria sin sobrescribir"
            ));
            let mut cfg = Config::default();
            cfg.no_sobrescribir = true;
            return (cfg, avisos);
        }
    }
    // Migración con respaldo si falta `schema_version` o `instancias` (R-13).
    let falta_version = json.get("schema_version").and_then(Value::as_i64).is_none();
    let falta_instancias = json.get("instancias").and_then(Value::as_array).is_none();
    if falta_version || falta_instancias {
        respaldar(ruta);
        avisos.push("config.json migrado: se respaldó el original como .bak-<timestamp>".into());
    }

    let (cfg, mut a) = crate::config_validacion::validar_config(&json, packs_validos);
    avisos.append(&mut a);
    (cfg, avisos)
}

/// Escritura atómica: `config.json.tmp` + `fs::rename` sobre el definitivo (§8.1).
pub fn escribir(ruta: &Path, cfg: &Config) -> Result<(), String> {
    if cfg.no_sobrescribir {
        return Ok(());
    }
    if let Some(dir) = ruta.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = ruta.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&tmp, texto).map_err(|e| format!("no se pudo escribir {}: {e}", tmp.display()))?;
    fs::rename(&tmp, ruta).map_err(|e| format!("no se pudo renombrar {}: {e}", tmp.display()))
}

/// Estado en memoria + escritura agrupada ≈300 ms. El cascarón es la única fuente de verdad.
pub struct Almacen {
    cfg: Mutex<Config>,
    ruta: Option<PathBuf>,
    ultima: Mutex<Option<Instant>>,
    pendiente: Mutex<bool>,
    aviso_escritura: Mutex<bool>,
}

impl Almacen {
    pub fn nuevo(cfg: Config, ruta: Option<PathBuf>) -> Self {
        Almacen {
            cfg: Mutex::new(cfg),
            ruta,
            ultima: Mutex::new(None),
            pendiente: Mutex::new(false),
            aviso_escritura: Mutex::new(false),
        }
    }

    pub fn ruta(&self) -> Option<&PathBuf> {
        self.ruta.as_ref()
    }

    pub fn config(&self) -> Config {
        self.cfg.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// Modifica el config en memoria bajo el candado y devuelve lo que decida el closure.
    pub fn modificar<T>(&self, f: impl FnOnce(&mut Config) -> T) -> T {
        let mut cfg = self.cfg.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut cfg)
    }

    /// Marca un cambio y escribe agrupado: si pasaron ≥300 ms de la última escritura, escribe ya;
    /// si no, queda pendiente para que el vaciado periódico lo escriba sin perder el último valor.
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
            if let Ok(mut p) = self.pendiente.lock() {
                *p = true;
            }
            Ok(())
        }
    }

    /// Escritura diferida: si quedó un cambio agrupado pendiente, lo escribe ya.
    pub fn vaciar_si_pendiente(&self) {
        let pendiente = self.pendiente.lock().map(|p| *p).unwrap_or(false);
        if pendiente {
            let _ = self.vaciar();
        }
    }

    /// Fuerza la escritura del estado vigente (al soltar, al cambiar un valor o al salir).
    /// Un fallo se avisa una vez por sesión sin tumbar la app (§8.1).
    pub fn vaciar(&self) -> Result<(), String> {
        let Some(ruta) = &self.ruta else { return Ok(()) };
        let cfg = self.config();
        match escribir(ruta, &cfg) {
            Ok(()) => {
                if let Ok(mut p) = self.pendiente.lock() {
                    *p = false;
                }
                Ok(())
            }
            Err(e) => {
                if let Ok(mut avisado) = self.aviso_escritura.lock() {
                    *avisado = true;
                }
                Err(e)
            }
        }
    }

    /// `true` si ya se avisó del fallo de escritura en esta sesión.
    pub fn escritura_fallo_avisado(&self) -> bool {
        self.aviso_escritura.lock().map(|a| *a).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_validacion::instancia_por_defecto;
    use uuid::Uuid;

    fn packs() -> Vec<String> {
        vec!["bugs-bunny".into(), "shrek-donkey".into()]
    }

    #[test]
    fn defaults_sin_archivo() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", Uuid::new_v4()));
        let (c, avisos) = cargar(&dir.join("config.json"), &packs());
        assert_eq!(c.schema_version, 1);
        assert!(c.instancias.is_empty());
        assert!(avisos.is_empty());
    }

    #[test]
    fn corrupto_se_respalda_y_sigue() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("config.json");
        fs::write(&ruta, "basura{").unwrap();
        let (cfg, avisos) = cargar(&ruta, &packs());
        assert_eq!(cfg.schema_version, 1);
        assert!(avisos.iter().any(|s| s.contains("respaldó")));
        let respaldos = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".bak-"))
            .count();
        assert!(respaldos >= 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migracion_respalda() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("config.json");
        fs::write(&ruta, r#"{"arranque_con_windows": false}"#).unwrap();
        let (cfg, _) = cargar(&ruta, &packs());
        assert_eq!(cfg.instancias.len(), 1);
        assert_eq!(cfg.instancias[0].personaje, "bugs-bunny");
        assert!(dir.join("config.json.bak-x").exists() == false);
        let respaldos = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("config.json.bak-"))
            .count();
        assert_eq!(respaldos, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn escritura_atomica_y_vuelta() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", Uuid::new_v4()));
        let ruta = dir.join("config.json");
        let mut cfg = Config::default();
        cfg.instancias.push(instancia_por_defecto(540, 700, "", 1080));
        escribir(&ruta, &cfg).unwrap();
        let (leido, _) = cargar(&ruta, &packs());
        assert_eq!(leido.instancias.len(), 1);
        assert_eq!(leido.instancias[0].tamano_cm, 10.0);
        assert!(!dir.join("config.json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn schema_mayor_no_sobrescribe() {
        let dir = std::env::temp_dir().join(format!("cp-cfg-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("config.json");
        fs::write(&ruta, r#"{"schema_version": 2, "futuro": 1}"#).unwrap();
        let (cfg, avisos) = cargar(&ruta, &packs());
        assert!(cfg.no_sobrescribir);
        assert!(avisos.iter().any(|s| s.contains("schema_version 2")));
        escribir(&ruta, &cfg).unwrap();
        assert_eq!(fs::read_to_string(&ruta).unwrap(), r#"{"schema_version": 2, "futuro": 1}"#);
        let _ = fs::remove_dir_all(&dir);
    }
}
