//! Descubrimiento en las dos rutas (ficha 005, §10.3): fábrica y usuario.
//! El usuario se escanea después y gana por `id`; un pack descartado nunca impide seguir.

use crate::validacion::validar_texto;
use crate::{Aviso, Catalogo, PackDescartado, PackValido, ResultadoPack};
use std::fs;
use std::path::{Path, PathBuf};

fn leer_directorios(raiz: &Path) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(raiz) else { return Vec::new() };
    let mut dirs: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// Escanea una ruta: cada subcarpeta es un pack candidato.
/// Devuelve válidos, descartados y avisos ya etiquetados con `origen` (`fabrica` | `usuario`).
fn escanear(raiz: &Path, origen: &str) -> (Vec<PackValido>, Vec<PackDescartado>, Vec<Aviso>) {
    let mut validos: Vec<PackValido> = Vec::new();
    let mut descartados: Vec<PackDescartado> = Vec::new();
    let avisos: Vec<Aviso> = Vec::new();

    for dir in leer_directorios(raiz) {
        let carpeta = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let manifest = dir.join("manifest.json");
        let texto = match fs::read_to_string(&manifest) {
            Ok(t) => t,
            Err(_) => {
                descartados.push(PackDescartado {
                    carpeta,
                    codigo: "PK-01".into(),
                    motivo: "no tiene manifest.json".into(),
                });
                continue;
            }
        };
        match validar_texto(&texto, &dir, &carpeta, origen) {
            ResultadoPack::Valido(p) => validos.push(p),
            ResultadoPack::Descartado(d) => descartados.push(d),
        }
    }
    (validos, descartados, avisos)
}

/// Descubre packs en `dir_fabrica` y `dir_usuario`.
/// Gana usuario por `id`; si el tapado es de fábrica se avisa (PK-06 queda para el no-usuario).
pub fn descubrir(dir_fabrica: Option<&Path>, dir_usuario: Option<&Path>) -> Catalogo {
    let (fabrica_validos, fabrica_descartados, mut avisos) = match dir_fabrica {
        Some(d) => escanear(d, "fabrica"),
        None => (vec![], vec![], vec![]),
    };
    let (usuario_validos, usuario_descartados, avisos_usuario) = match dir_usuario {
        Some(d) => escanear(d, "usuario"),
        None => (vec![], vec![], vec![]),
    };
    avisos.extend(avisos_usuario);

    let mut validos: Vec<PackValido> = Vec::new();
    let mut descartados: Vec<PackDescartado> = Vec::new();

    // Primero la fábrica, filtrando los ids que el usuario tapará después.
    let ids_usuario: std::collections::BTreeSet<String> = usuario_validos.iter().map(|p| p.id.clone()).collect();
    for p in fabrica_validos {
        if ids_usuario.contains(&p.id) {
            avisos.push(Aviso {
                codigo: "PK-06".into(),
                mensaje: format!(
                    "el pack de fábrica {} ({}) quedó tapado por el de usuario",
                    p.id, p.nombre
                ),
            });
            continue;
        }
        for a in &p.avisos {
            avisos.push(a.clone());
        }
        validos.push(p);
    }

    // Luego el usuario: un id repetido entre dos carpetas de usuario, la primera gana y la otra PK-06.
    for p in usuario_validos {
        if let Some(prev) = validos.iter().find(|v| v.id == p.id) {
            descartados.push(PackDescartado {
                carpeta: p.ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                codigo: "PK-06".into(),
                motivo: format!("el personaje {} ya existe en {}", p.id, prev.ruta.display()),
            });
            continue;
        }
        for a in &p.avisos {
            avisos.push(a.clone());
        }
        validos.push(p);
    }

    for d in fabrica_descartados.into_iter().chain(usuario_descartados) {
        avisos.push(Aviso { codigo: d.codigo.clone(), mensaje: d.linea() });
        descartados.push(d);
    }
    validos.sort_by(|a, b| a.id.cmp(&b.id));

    Catalogo { validos, descartados, avisos }
}
