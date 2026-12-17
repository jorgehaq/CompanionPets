//! Operaciones sobre las instancias (ficha 003, parte Rust): alta, baja, ajustes y conversión cm ↔ proporción.
//! Todo es puro sobre `Config`; `ventana.rs` aplica la geometría y `comandos.rs` publica el IPC.

use crate::config::{Config, Instancia, MAX_INSTANCIAS};
use crate::config_validacion::proporcion_desde_cm;
use std::collections::BTreeSet;

/// 70 % del alto útil como tope de tamaño (Q-09).
pub const TOPE_ALTO: f64 = 0.70;
pub const TAMANO_MIN: f64 = 5.0;
pub const TAMANO_MAX: f64 = 20.0;
/// Alta: desplazamiento en diagonal desde el centro hasta encontrar hueco (RF-009).
pub const PASO_ALTA: i32 = 40;
pub const INTENTOS_ALTA: u32 = 10;

/// Rect visible de un monitor en píxeles lógicos (área de trabajo, sin barra de tareas).
#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub nombre: String,
    pub x: i32,
    pub y: i32,
    pub ancho: u32,
    pub alto: u32,
}

/// Pose que se aplica en pantalla. Si el monitor guardado no está, se recoloca en el primario
/// **sin tocar** la fila del JSON (D30).
#[derive(Debug, Clone, PartialEq)]
pub struct PoseEfectiva {
    pub x: i32,
    pub y: i32,
    pub monitor: String,
    pub recolocada: bool,
}

/// cm máximo real: 70 % del alto útil en cm, con techo de 20 (Q-09).
pub fn cm_maximo(alto_util_px: u32) -> f64 {
    (TOPE_ALTO * alto_util_px as f64 * 2.54 / 96.0).min(TAMANO_MAX)
}

pub fn cm_a_proporcion(cm: f64, alto_util_px: u32) -> f64 {
    proporcion_desde_cm(cm.clamp(TAMANO_MIN, TAMANO_MAX.min(cm_maximo(alto_util_px))), alto_util_px)
}

pub fn proporcion_a_cm(proporcion: f64, alto_util_px: u32) -> f64 {
    proporcion * alto_util_px as f64 * 2.54 / 96.0
}

/// Alto visible en px lógicos: proporción × alto útil, con tope del 70 %.
pub fn px_visibles(proporcion: f64, alto_util_px: u32) -> f64 {
    (proporcion * alto_util_px as f64).min(TOPE_ALTO * alto_util_px as f64)
}

/// Ancho visible = alto × base / alto nativo.
pub fn ancho_visible(alto_px: f64, base: u32, alto_nativo: u32) -> f64 {
    alto_px * base as f64 / alto_nativo.max(1) as f64
}

/// Centro horizontal del monitor primario para una ventana de `ancho` y alto `alto` (§8.1).
pub fn centro_para(monitor: &MonitorInfo, ancho: i32, alto: i32) -> (i32, i32) {
    (monitor.x + (monitor.ancho as i32 - ancho) / 2, monitor.y + (monitor.alto as i32 - alto) / 2)
}

pub fn monitor_existe(nombre: &str, monitores: &[MonitorInfo]) -> bool {
    monitores.iter().any(|m| m.nombre == nombre)
}

fn monitor_para<'a>(nombre: &str, monitores: &'a [MonitorInfo]) -> Option<&'a MonitorInfo> {
    monitores.iter().find(|m| m.nombre == nombre)
}

/// Alto útil del monitor de la instancia o, si no está, del primario.
pub fn alto_util_de(nombre: &str, monitores: &[MonitorInfo]) -> u32 {
    monitor_para(nombre, monitores)
        .or_else(|| monitores.first())
        .map(|m| m.alto)
        .unwrap_or(1080)
}

/// Pose que se debe pintar: la guardada si su monitor existe; si no, centrada en el primario.
/// La fila del JSON no se reescribe en la recolocación (RF-016, CA-001-9).
pub fn pose_efectiva(inst: &Instancia, monitores: &[MonitorInfo], ancho: i32, alto: i32) -> PoseEfectiva {
    if inst.monitor.is_empty() {
        if let Some(primario) = monitores.first() {
            let (x, y) = centro_para(primario, ancho, alto);
            return PoseEfectiva { x, y, monitor: primario.nombre.clone(), recolocada: false };
        }
    }
    if monitor_existe(&inst.monitor, monitores) {
        return PoseEfectiva { x: inst.x, y: inst.y, monitor: inst.monitor.clone(), recolocada: false };
    }
    match monitores.first() {
        Some(primario) => {
            let (x, y) = centro_para(primario, ancho, alto);
            PoseEfectiva { x, y, monitor: primario.nombre.clone(), recolocada: true }
        }
        None => PoseEfectiva { x: inst.x, y: inst.y, monitor: inst.monitor.clone(), recolocada: false },
    }
}

/// Cambia de monitor conservando `proporcion_alto` y recalculando `tamano_cm` (§8.4, CA-003-11).
pub fn al_cambiar_monitor(inst: &mut Instancia, monitor_nuevo: &str, monitores: &[MonitorInfo]) {
    let alto_util = alto_util_de(monitor_nuevo, monitores);
    let cm = proporcion_a_cm(inst.proporcion_alto, alto_util);
    let maximo = cm_maximo(alto_util);
    inst.tamano_cm = (cm.clamp(TAMANO_MIN, maximo) * 10.0).round() / 10.0;
    inst.monitor = monitor_nuevo.to_string();
}

/// Busca hueco desplazando en diagonal desde el centro: no tapa exactamente a otra (RF-009).
pub fn posicion_libre(cfg: &Config, monitor: &MonitorInfo, ancho: i32, alto: i32) -> (i32, i32) {
    let (cx, cy) = centro_para(monitor, ancho, alto);
    for intento in 0..INTENTOS_ALTA {
        let d = PASO_ALTA * intento as i32;
        let x = (cx + d).min(monitor.x + monitor.ancho as i32 - ancho).max(monitor.x);
        let y = (cy + d).min(monitor.y + monitor.alto as i32 - alto).max(monitor.y);
        let ocupada = cfg
            .instancias
            .iter()
            .chain(cfg.instancias_huerfanas.iter())
            .any(|i| i.x == x && i.y == y && (i.monitor.is_empty() || i.monitor == monitor.nombre));
        if !ocupada {
            return (x, y);
        }
    }
    (cx, cy)
}

/// Alta de una instancia (RF-009): techo de 10, valores por defecto y posición libre.
pub fn alta(
    cfg: &mut Config,
    personaje: &str,
    monitores: &[MonitorInfo],
    ancho: i32,
    alto: i32,
) -> Result<Instancia, String> {
    if cfg.instancias.len() >= MAX_INSTANCIAS {
        return Err(format!(
            "techo de {MAX_INSTANCIAS} mascotas alcanzado: quita una antes de añadir otra"
        ));
    }
    let Some(primario) = monitores.first() else {
        return Err("no hay ningún monitor disponible".into());
    };
    let (x, y) = posicion_libre(cfg, primario, ancho, alto);
    let alto_util = primario.alto;
    let id = uuid::Uuid::new_v4().to_string();
    let inst = Instancia {
        id: id.clone(),
        nombre: None,
        personaje: personaje.to_string(),
        x,
        y,
        monitor: primario.nombre.clone(),
        tamano_cm: 10.0,
        proporcion_alto: cm_a_proporcion(10.0, alto_util),
        ritmo: "normal".into(),
        opacidad: 1.0,
        siempre_encima: true,
        desconocidos: serde_json::Value::Object(Default::default()),
    };
    cfg.instancias.push(inst.clone());
    Ok(inst)
}

pub fn baja(cfg: &mut Config, id: &str) -> Result<Instancia, String> {
    let pos = cfg.instancias.iter().position(|i| i.id == id).ok_or_else(|| "instancia inexistente".to_string())?;
    Ok(cfg.instancias.remove(pos))
}

fn buscar_mut<'a>(cfg: &'a mut Config, id: &str) -> Result<&'a mut Instancia, String> {
    cfg.instancias.iter_mut().find(|i| i.id == id).ok_or_else(|| "instancia inexistente".to_string())
}

pub fn set_nombre(cfg: &mut Config, id: &str, nombre: Option<String>) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    inst.nombre = nombre
        .map(|s| s.trim().chars().take(40).collect::<String>())
        .filter(|s| !s.is_empty());
    Ok(inst.clone())
}

pub fn set_personaje(cfg: &mut Config, id: &str, personaje: &str, packs_validos: &[String]) -> Result<Instancia, String> {
    if !packs_validos.iter().any(|p| p == personaje) {
        return Err(format!("pack inválido o inexistente: {personaje}"));
    }
    let inst = buscar_mut(cfg, id)?;
    inst.personaje = personaje.to_string();
    Ok(inst.clone())
}

/// `set_tamano_cm`: recorta a 5–20 (y al tope del 70 %), fija `proporcion_alto` y devuelve ambas.
pub fn set_tamano_cm(cfg: &mut Config, id: &str, tamano_cm: f64, alto_util_px: u32) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    let maximo = cm_maximo(alto_util_px);
    let cm = tamano_cm.round().clamp(TAMANO_MIN, maximo);
    inst.tamano_cm = cm;
    inst.proporcion_alto = cm_a_proporcion(cm, alto_util_px);
    Ok(inst.clone())
}

pub fn set_ritmo(cfg: &mut Config, id: &str, ritmo: &str) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    inst.ritmo = match ritmo {
        "lento" | "normal" | "rapido" => ritmo.to_string(),
        otro => return Err(format!("ritmo desconocido: {otro}")),
    };
    Ok(inst.clone())
}

pub fn set_opacidad(cfg: &mut Config, id: &str, opacidad: f64) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    let pasos = (opacidad / 0.05).round() * 0.05;
    inst.opacidad = (pasos.clamp(0.3, 1.0) * 100.0).round() / 100.0;
    Ok(inst.clone())
}

pub fn set_siempre_encima(cfg: &mut Config, id: &str, encima: bool) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    inst.siempre_encima = encima;
    Ok(inst.clone())
}

/// Pie del dibujo en píxeles lógicos: `y_actual + alto_actual`. Anclar ahí al cambiar el alto
/// mantiene el pie quieto: `y_nuevo = pie - alto_nuevo`. Si el rect no se lee, cae a `pose_y`.
pub fn y_anclada_al_pie(pose_y: i32, alto_actual: Option<i32>, alto_nuevo: i32) -> i32 {
    match alto_actual {
        Some(previo) if previo > 0 && previo != alto_nuevo => pose_y + previo - alto_nuevo,
        _ => pose_y,
    }
}

/// Persiste solo la `y` de una instancia (anclaje al pie al cambiar el tamaño).
pub fn set_posicion_y(cfg: &mut Config, id: &str, y: i32) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    inst.y = y;
    Ok(inst.clone())
}

/// `set_posicion` al soltar el arrastre: si el monitor existe se persiste x/y/monitor;
/// si no existe, la fila conserva la posición original (D30).
pub fn set_posicion(
    cfg: &mut Config,
    id: &str,
    x: i32,
    y: i32,
    monitor: &str,
    monitores: &[MonitorInfo],
) -> Result<Instancia, String> {
    let inst = buscar_mut(cfg, id)?;
    if monitores.is_empty() || monitor_existe(monitor, monitores) {
        inst.x = x;
        inst.y = y;
        if !monitor.is_empty() {
            let anterior = inst.monitor.clone();
            let alto_anterior = alto_util_de(&anterior, monitores);
            let alto_nuevo = alto_util_de(monitor, monitores);
            if !anterior.is_empty() && anterior != monitor && alto_anterior != alto_nuevo {
                al_cambiar_monitor(inst, monitor, monitores);
            } else {
                inst.monitor = monitor.to_string();
            }
        }
    }
    Ok(inst.clone())
}

/// Reconciliación al arrancar: saca a huérfanas las filas cuyo pack no está y devuelve a
/// instancias las huérfanas cuyo pack volvió (RF-016, PT-28).
pub fn reconciliar_huerfanas(cfg: &mut Config, packs_validos: &[String], avisos: &mut Vec<String>) {
    let mut activas: Vec<Instancia> = Vec::new();
    let mut quedan: Vec<Instancia> = Vec::new();
    for inst in cfg.instancias.drain(..) {
        if packs_validos.iter().any(|p| p == &inst.personaje) {
            activas.push(inst);
        } else {
            avisos.push(format!("instancia {} sin pack {}: quedó en huérfanas", inst.id, inst.personaje));
            quedan.push(inst);
        }
    }
    cfg.instancias = activas;
    for huérfana in cfg.instancias_huerfanas.drain(..) {
        if cfg.instancias.len() < MAX_INSTANCIAS && packs_validos.iter().any(|p| p == &huérfana.personaje) {
            cfg.instancias.push(huérfana);
        } else {
            quedan.push(huérfana);
        }
    }
    cfg.instancias_huerfanas = quedan;
}

/// Reglas de identidad únicas: garantiza ids únicos tras cargar el config.
pub fn ids_unicos(cfg: &Config) -> bool {
    let mut vistos = BTreeSet::new();
    cfg.instancias.iter().chain(cfg.instancias_huerfanas.iter()).all(|i| vistos.insert(i.id.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn monitores() -> Vec<MonitorInfo> {
        vec![
            MonitorInfo { nombre: "\\\\.\\DISPLAY1".into(), x: 0, y: 0, ancho: 1920, alto: 1040 },
            MonitorInfo { nombre: "\\\\.\\DISPLAY2".into(), x: 1920, y: 0, ancho: 2560, alto: 1400 },
        ]
    }

    fn fila(id: &str) -> Instancia {
        fila_con(id, "bugs-bunny", "\\\\.\\DISPLAY1", 100, 200)
    }

    fn fila_con(id: &str, personaje: &str, monitor: &str, x: i32, y: i32) -> Instancia {
        let v = json!({
            "id": id, "personaje": personaje, "x": x, "y": y, "monitor": monitor,
            "tamano_cm": 10, "proporcion_alto": 0.35, "ritmo": "normal", "opacidad": 1.0,
            "siempre_encima": true
        });
        Instancia::desde_json(&v, id.to_string())
    }

    fn cfg_con(filas: Vec<Instancia>) -> Config {
        let mut cfg = Config::default();
        cfg.instancias = filas;
        cfg
    }

    #[test]
    fn conversion_10cm_en_1080_da_035() {
        let p = cm_a_proporcion(10.0, 1080);
        assert!((p - 0.35).abs() < 0.001, "proporción {p}");
        assert!((proporcion_a_cm(p, 1080) - 10.0).abs() < 0.05);
        assert!((px_visibles(p, 1080) - 378.0).abs() < 0.5);
    }

    #[test]
    fn tope_70_en_pantalla_pequena() {
        assert!(cm_maximo(768) < 20.0);
        assert!((cm_maximo(1080) - 20.0).abs() < 0.01);
        assert!(cm_a_proporcion(20.0, 768) <= 0.70 + 1e-9);
    }

    #[test]
    fn set_tamano_recorta_y_actualiza_proporcion() {
        let mut cfg = cfg_con(vec![fila("a")]);
        let inst = set_tamano_cm(&mut cfg, "a", 99.0, 1080).unwrap();
        assert_eq!(inst.tamano_cm, 20.0);
        assert!((inst.proporcion_alto - 0.70).abs() < 0.01);
        let inst = set_tamano_cm(&mut cfg, "a", 1.0, 1080).unwrap();
        assert_eq!(inst.tamano_cm, 5.0);
    }

    #[test]
    fn alta_techo_diez_y_posicion_libre() {
        let mut cfg = Config::default();
        let mut posiciones = Vec::new();
        for _ in 0..10 {
            let i = alta(&mut cfg, "bugs-bunny", &monitores(), 180, 378).unwrap();
            assert!(!posiciones.contains(&(i.x, i.y)), "posición repetida {:?}", (i.x, i.y));
            posiciones.push((i.x, i.y));
        }
        assert!(alta(&mut cfg, "bugs-bunny", &monitores(), 180, 378).unwrap_err().contains("techo"));
    }

    #[test]
    fn baja_y_errores() {
        let mut cfg = cfg_con(vec![fila("a"), fila("b")]);
        baja(&mut cfg, "a").unwrap();
        assert_eq!(cfg.instancias.len(), 1);
        assert_eq!(baja(&mut cfg, "a").unwrap_err(), "instancia inexistente");
    }

    #[test]
    fn monitor_ausente_recoloca_sin_sobrescribir() {
        let inst = fila_con("a", "bugs-bunny", "\\\\.\\DISPLAY9", 10, 20);
        let pose = pose_efectiva(&inst, &monitores(), 180, 378);
        assert!(pose.recolocada);
        assert_eq!(pose.monitor, "\\\\.\\DISPLAY1");
        assert_eq!(inst.x, 10);
        assert_eq!(inst.monitor, "\\\\.\\DISPLAY9");
    }

    #[test]
    fn cambio_de_monitor_conserva_proporcion_y_recalcula_cm() {
        let mut cfg = cfg_con(vec![fila("a")]);
        let inst = set_posicion(&mut cfg, "a", 2000, 400, "\\\\.\\DISPLAY2", &monitores()).unwrap();
        assert_eq!(inst.monitor, "\\\\.\\DISPLAY2");
        assert_eq!(inst.proporcion_alto, 0.35);
        let esperado = 0.35 * 1400.0 * 2.54 / 96.0;
        assert!((inst.tamano_cm - esperado).abs() < 0.2, "cm {}", inst.tamano_cm);
    }

    #[test]
    fn reconcilia_huerfanas_en_ambos_sentidos() {
        let mut cfg = Config::default();
        cfg.instancias = vec![fila("viva"), fila_con("id", "fantasma", "", 1, 2)];
        cfg.instancias_huerfanas = vec![fila_con("vuelve", "shrek-donkey", "", 5, 6)];
        let mut avisos = Vec::new();
        reconciliar_huerfanas(&mut cfg, &["bugs-bunny".into(), "shrek-donkey".into()], &mut avisos);
        assert_eq!(cfg.instancias.len(), 2);
        assert!(cfg.instancias.iter().any(|i| i.id == "vuelve"));
        assert_eq!(cfg.instancias_huerfanas.len(), 1);
        assert_eq!(cfg.instancias_huerfanas[0].id, "id");
        assert!(avisos.iter().any(|a| a.contains("huérfanas")));
        assert!(ids_unicos(&cfg));
    }

    #[test]
    fn ancla_el_pie_al_cambiar_el_alto() {
        // Pie en y+alto: al crecer, la y sube; al menguar, baja; con el mismo alto no se mueve.
        assert_eq!(y_anclada_al_pie(600, Some(378), 189), 789);
        assert_eq!(y_anclada_al_pie(600, Some(189), 378), 411);
        assert_eq!(y_anclada_al_pie(600, Some(378), 378), 600);
        assert_eq!(y_anclada_al_pie(600, None, 189), 600);
    }
}
