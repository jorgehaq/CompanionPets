//! Batería pura del contrato de packs (ficha 005): un caso por PK-01…PK-10 y los bordes del manifest.
//! No abre ventanas ni necesita Tauri; corre con `cargo test -p packs-core`.

use packs_core::{descubrir, validar_manifest, ResultadoPack};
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

fn validar(dir: &Path, carpeta: &str, json: &Value) -> ResultadoPack {
    validar_manifest(json, dir, carpeta, "fabrica")
}

#[test]
fn pack_valido_basico() {
    let raiz = temp_dir("ok");
    let dir = pack_dir(&raiz, "bugs", &sprites_por_defecto());
    match validar(&dir, "bugs", &manifest_bugs()) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.id, "bugs-bunny");
            assert_eq!(p.tamano_nativo_px, (480, 260));
            assert_eq!(p.pivote, (0.5, 1.0));
            assert_eq!(p.accion_base, "base");
            assert_eq!(p.miniatura, "sprites/base.png");
            assert_eq!(p.personalidad.pose_base, "base");
            assert_eq!(p.acciones.len(), 2);
            assert!(!p.acciones[0].es_puntual);
            assert!(p.acciones[1].es_puntual);
            assert_eq!(p.acciones[1].frames, 2);
            assert_eq!(p.acciones[1].duracion_frame_ms, 120);
            assert!(p.avisos.is_empty(), "avisos inesperados: {:?}", p.avisos);
        }
        ResultadoPack::Descartado(d) => panic!("debió ser válido: {d:?}"),
    }
    let _ = fs::remove_dir_all(&raiz);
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
fn pk02_sin_format_version() {
    let raiz = temp_dir("pk02");
    let dir = pack_dir(&raiz, "pk-02-sin-version", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v.as_object_mut().unwrap().remove("format_version");
    match validar(&dir, "pk-02-sin-version", &v) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-02");
            assert_eq!(d.motivo, "manifest sin format_version");
        }
        _ => panic!("debió descartarse PK-02"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk02_version_no_entera() {
    let raiz = temp_dir("pk02b");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["format_version"] = json!("1");
    match validar(&dir, "x", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-02"),
        _ => panic!("versión no entera debe dar PK-02"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk03_version_futura() {
    let raiz = temp_dir("pk03");
    let dir = pack_dir(&raiz, "pk-03-version-futura", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["format_version"] = json!(2);
    match validar(&dir, "pk-03-version-futura", &v) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-03");
            assert_eq!(d.motivo, "hecho para una versión más nueva de la app");
        }
        _ => panic!("debió descartarse PK-03"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk04_clave_de_ejecucion() {
    let raiz = temp_dir("pk04");
    let dir = pack_dir(&raiz, "pk-04-script", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["script"] = json!("run.bat");
    match validar(&dir, "pk-04-script", &v) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-04");
            assert_eq!(d.motivo, "manifest ilegible o no permitido");
        }
        _ => panic!("debió descartarse PK-04"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk04_clave_prohibida_anidada_y_ruta_absoluta() {
    let raiz = temp_dir("pk04b");
    let dir = pack_dir(&raiz, "n", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["extra"] = json!({ "nivel": { "command": "calc" } });
    assert!(matches!(validar(&dir, "n", &v), ResultadoPack::Descartado(d) if d.codigo == "PK-04"));
    let mut v2 = manifest_bugs();
    v2["acciones"][0]["sprite"] = json!("C:\\Windows\\evil.png");
    assert!(matches!(validar(&dir, "n", &v2), ResultadoPack::Descartado(d) if d.codigo == "PK-04"));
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
fn pk05_falta_tamano_nativo() {
    let raiz = temp_dir("pk05");
    let dir = pack_dir(&raiz, "pk-05-falta", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v.as_object_mut().unwrap().remove("tamano_nativo_px");
    match validar(&dir, "pk-05-falta", &v) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-05");
            assert!(d.motivo.starts_with("le falta"), "motivo: {}", d.motivo);
        }
        _ => panic!("debió descartarse PK-05"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk05_id_invalido() {
    let raiz = temp_dir("pk05b");
    let dir = pack_dir(&raiz, "pk-05-id-malo", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["id"] = json!("Bugs Bunny");
    match validar(&dir, "pk-05-id-malo", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-05"),
        _ => panic!("debió descartarse PK-05"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk05_accion_id_repetido() {
    let raiz = temp_dir("pk05c");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1]["id"] = json!("base");
    match validar(&dir, "x", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-05"),
        _ => panic!("repetido debe dar PK-05"),
    }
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
fn pk07_sprite_inexistente() {
    let raiz = temp_dir("pk07");
    let dir = pack_dir(&raiz, "pk-07-sprite", &["sprites/base.png"]);
    match validar(&dir, "pk-07-sprite", &manifest_bugs()) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-07");
            assert_eq!(d.motivo, "falta el sprite sprites/parpadeo.png");
        }
        _ => panic!("debió descartarse PK-07"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk07_ruta_fuera_de_la_carpeta() {
    let raiz = temp_dir("pk07b");
    let dir = pack_dir(&raiz, "pk-04-ruta", &[]);
    let mut v = manifest_bugs();
    v["acciones"][0]["sprite"] = json!("..\\base.png");
    match validar(&dir, "pk-04-ruta", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-07"),
        _ => panic!("ruta con .. debe dar PK-07"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk07_sprite_no_png() {
    let raiz = temp_dir("pk07c");
    let dir = pack_dir(&raiz, "x", &["sprites/base.png"]);
    fs::write(dir.join("sprites/parpadeo.gif"), b"GIF89a").unwrap();
    let mut v = manifest_bugs();
    v["acciones"][1]["sprite"] = json!("sprites/parpadeo.gif");
    match validar(&dir, "x", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-07"),
        _ => panic!("no png debe dar PK-07"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk08_frames_y_duracion() {
    let raiz = temp_dir("pk08");
    let dir = pack_dir(&raiz, "pk-08-frames", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1]["frames"] = json!(3);
    v["acciones"][1]["duracion_frame_ms"] = json!(0);
    match validar(&dir, "pk-08-frames", &v) {
        ResultadoPack::Descartado(d) => {
            assert_eq!(d.codigo, "PK-08");
            assert!(d.motivo.contains("parpadeo"));
        }
        _ => panic!("frames > 1 con duración 0 debe dar PK-08"),
    }
    let mut v2 = manifest_bugs();
    v2["acciones"][0]["frames"] = json!(0);
    assert!(matches!(validar(&dir, "x", &v2), ResultadoPack::Descartado(d) if d.codigo == "PK-08"));
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk09_doble_base() {
    let raiz = temp_dir("pk09");
    let dir = pack_dir(&raiz, "pk-09-doble-base", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1]["es_base"] = json!(true);
    match validar(&dir, "pk-09-doble-base", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-09"),
        _ => panic!("dos bases debe dar PK-09"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk09_rangos_invertidos() {
    let raiz = temp_dir("pk09b");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1]["cada_min_s"] = json!(10);
    v["acciones"][1]["cada_max_s"] = json!(5);
    match validar(&dir, "x", &v) {
        ResultadoPack::Descartado(d) => assert_eq!(d.codigo, "PK-09"),
        _ => panic!("cada_max_s < cada_min_s debe dar PK-09"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn sin_base_usa_la_primera_y_avisa() {
    let raiz = temp_dir("sinbase");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][0]["es_base"] = json!(false);
    match validar(&dir, "x", &v) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.accion_base, "base");
            assert!(p.avisos.iter().any(|a| a.codigo == "PK-09"));
        }
        _ => panic!("sin base debe cargar con aviso"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pk10_accion_desconocida_se_ignora() {
    let raiz = temp_dir("pk10");
    let dir = pack_dir(&raiz, "pk-10-speak", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"].as_array_mut().unwrap().push(json!({
        "id": "hablar", "tipo": "speak", "es_base": false,
        "sprite": "sprites/base.png", "frames": 1, "duracion_frame_ms": 0
    }));
    match validar(&dir, "pk-10-speak", &v) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.acciones.len(), 2, "speak no entra en las acciones válidas");
            assert!(p.avisos.iter().any(|a| a.codigo == "PK-10"
                && a.mensaje.contains("hablar") && a.mensaje.contains("speak")));
        }
        _ => panic!("pack con speak debe seguir siendo válido"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn veces_cero_usa_uno_y_avisa() {
    let raiz = temp_dir("veces");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1]["veces"] = json!(0);
    match validar(&dir, "x", &v) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.acciones[1].veces, 1);
            assert!(p.avisos.iter().any(|a| a.codigo == "PK-09"));
        }
        _ => panic!("veces <= 0 se corrige a 1 con aviso"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn pivote_fuera_de_rango_se_recorta() {
    let raiz = temp_dir("pivote");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["pivote"] = json!({ "x": 1.5, "y": -0.2 });
    match validar(&dir, "x", &v) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.pivote, (1.0, 0.0));
            assert!(p.avisos.iter().any(|a| a.codigo == "PK-09"));
        }
        _ => panic!("pivote se recorta"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn personalidad_ausente_usa_defaults() {
    let raiz = temp_dir("pers");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v.as_object_mut().unwrap().remove("personalidad");
    match validar(&dir, "x", &v) {
        ResultadoPack::Valido(p) => {
            assert_eq!(p.personalidad.pose_base, "base");
            assert!(p.personalidad.respiracion.activa);
            assert_eq!(p.personalidad.respiracion.amplitud_px, 2.0);
            assert_eq!(p.personalidad.respiracion.periodo_s, 4.0);
        }
        _ => panic!("personalidad ausente es válida"),
    }
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn puntual_sin_rango_se_trata_como_loop_y_avisa() {
    let raiz = temp_dir("puntual");
    let dir = pack_dir(&raiz, "x", &sprites_por_defecto());
    let mut v = manifest_bugs();
    v["acciones"][1].as_object_mut().unwrap().remove("cada_min_s");
    v["acciones"][1].as_object_mut().unwrap().remove("cada_max_s");
    match validar(&dir, "x", &v) {
        ResultadoPack::Valido(p) => {
            assert!(!p.acciones[1].es_puntual);
            assert!(p.avisos.iter().any(|a| a.codigo == "PK-09"));
        }
        _ => panic!("puntual sin rango se degrada a loop"),
    }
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
