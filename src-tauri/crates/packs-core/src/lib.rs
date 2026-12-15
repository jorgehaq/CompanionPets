//! Contrato del pack (ficha 005): tipos del veredicto, validación pura y descubrimiento.
//! Sin Tauri ni ventanas: solo `serde`/`serde_json` y el sistema de archivos de lectura.

mod descubrir;
mod validacion;

pub use descubrir::descubrir;
pub use validacion::validar_manifest;

use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};
use std::path::PathBuf;

pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Aviso {
    pub codigo: String,
    pub mensaje: String,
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
    pub respiracion: Respiracion,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccionValida {
    pub id: String,
    pub tipo: String,
    pub es_base: bool,
    pub sprite: String,
    pub frames: u32,
    pub duracion_frame_ms: u32,
    pub cada_min_s: Option<f64>,
    pub cada_max_s: Option<f64>,
    pub veces: u32,
    /// Tiene rango válido → temporizador; si no, `loop` permanente (ficha 002).
    pub es_puntual: bool,
}

/// Veredicto válido con el contrato completo (ficha 005, §11.2).
#[derive(Debug, Clone, PartialEq)]
pub struct PackValido {
    pub id: String,
    pub nombre: String,
    pub autor: String,
    /// `(alto, base)` nativos en píxeles del sprite.
    pub tamano_nativo_px: (u32, u32),
    /// `(x, y)` en fracción 0–1.
    pub pivote: (f64, f64),
    pub acciones: Vec<AccionValida>,
    pub accion_base: String,
    pub personalidad: Personalidad,
    /// Carpeta del pack tal cual está en disco.
    pub ruta: PathBuf,
    /// Sprite de la acción base, relativo a la carpeta del pack.
    pub miniatura: String,
    pub avisos: Vec<Aviso>,
    /// `"fabrica"` o `"usuario"`: de dónde salió el pack.
    pub origen: String,
}

/// Serializa con `tamano_nativo_px` y `pivote` como objetos, como los espera el frontend.
impl Serialize for PackValido {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct TamanoJson {
            alto: u32,
            base: u32,
        }
        #[derive(Serialize)]
        struct PivoteJson {
            x: f64,
            y: f64,
        }
        let mut st = serializer.serialize_struct("PackValido", 12)?;
        st.serialize_field("id", &self.id)?;
        st.serialize_field("nombre", &self.nombre)?;
        st.serialize_field("autor", &self.autor)?;
        st.serialize_field(
            "tamano_nativo_px",
            &TamanoJson { alto: self.tamano_nativo_px.0, base: self.tamano_nativo_px.1 },
        )?;
        st.serialize_field("pivote", &PivoteJson { x: self.pivote.0, y: self.pivote.1 })?;
        st.serialize_field("acciones", &self.acciones)?;
        st.serialize_field("accion_base", &self.accion_base)?;
        st.serialize_field("personalidad", &self.personalidad)?;
        st.serialize_field("ruta", &self.ruta.to_string_lossy())?;
        st.serialize_field("miniatura", &self.miniatura)?;
        st.serialize_field("avisos", &self.avisos)?;
        st.serialize_field("origen", &self.origen)?;
        st.end()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PackDescartado {
    pub carpeta: String,
    pub codigo: String,
    /// Texto de §11.3 sin el prefijo «pack descartado: <carpeta> —».
    pub motivo: String,
}

impl PackDescartado {
    /// Línea que se enseña en el panel global (§11.3).
    pub fn linea(&self) -> String {
        format!("pack descartado: {} — {}", self.carpeta, self.motivo)
    }
}

pub enum ResultadoPack {
    Valido(PackValido),
    Descartado(PackDescartado),
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Catalogo {
    pub validos: Vec<PackValido>,
    pub descartados: Vec<PackDescartado>,
    pub avisos: Vec<Aviso>,
}

/// Entrada corta del catálogo para `listar_packs` y la bandeja (§9.4).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PackCatalogo {
    pub id: String,
    pub nombre: String,
    pub miniatura: String,
    pub ruta: String,
    pub origen: String,
}
