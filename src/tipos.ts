export type Ritmo = "lento" | "normal" | "rapido";

export interface Instancia {
  id: string;
  nombre: string | null;
  personaje: string; // pack.id
  x: number;
  y: number;
  monitor: string;
  tamano_cm: number; // 5..20
  proporcion_alto: number; // 0.05..0.95
  ritmo: Ritmo;
  opacidad: number; // 0.3..1.0
  siempre_encima: boolean;
}

export interface Config {
  schema_version: number; // 1
  arranque_con_windows: boolean;
  instancias: Instancia[];
  instancias_huerfanas: Instancia[];
}

export interface Accion {
  id: string;
  tipo?: string;
  es_base: boolean;
  sprite: string;
  frames: number;
  duracion_frame_ms: number;
  cada_min_s?: number;
  cada_max_s?: number;
  veces?: number;
}

export interface PackManifest {
  format_version: number;
  id: string;
  nombre: string;
  autor?: string;
  descripcion?: string;
  tamano_nativo_px: { alto: number; base: number };
  pivote: { x: number; y: number };
  acciones: Accion[];
  personalidad: {
    pose_base: string;
    respiracion: { activa: boolean; amplitud_px: number; periodo_s: number };
  };
}

export interface PackCatalogo {
  id: string;
  nombre: string;
  miniatura: string;
  ruta: string;
}

export interface PackDescartado {
  carpeta: string;
  codigo: string;
  motivo: string;
}

// Respuesta de `get_estado` (§9.4): el cascarón es la única fuente de verdad.
export interface EstadoCascaron {
  config: Config;
  packs_validos: PackManifest[];
  packs_descartados: PackDescartado[];
  avisos: string[];
}
