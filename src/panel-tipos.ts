// Tipos compartidos del panel ⋮: los siete controles en el orden de §9.2 y su reporte.

export type IdControl = "nombre" | "personaje" | "tamano_cm" | "ritmo" | "opacidad" | "siempre_encima" | "quitar";

export interface ControlPanel {
  id: IdControl;
  etiqueta: string;
}

// Orden §9.2: cualquier añadido o reorden cambia lo que se mide en `-Que panel` (CA-003-8).
export const CONTROLES_PANEL: ControlPanel[] = [
  { id: "nombre", etiqueta: "Nombre" },
  { id: "personaje", etiqueta: "Personaje" },
  { id: "tamano_cm", etiqueta: "Tamaño" },
  { id: "ritmo", etiqueta: "Ritmo" },
  { id: "opacidad", etiqueta: "Opacidad" },
  { id: "siempre_encima", etiqueta: "Siempre encima" },
  { id: "quitar", etiqueta: "Quitar esta mascota" },
];

export interface ControlReporte {
  id: IdControl;
  etiqueta: string;
  tipo: string;
  valor: string;
  texto: string;
}

export interface EstadoPanel {
  abierto: boolean;
  controles: ControlReporte[];
}
