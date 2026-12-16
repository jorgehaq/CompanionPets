import bugs from "../packs/bugs-bunny/manifest.json";
import donkey from "../packs/shrek-donkey/manifest.json";
import type { EstadoCascaron, Instancia, PackManifest, Ritmo } from "./tipos";
import type { PuentePanel } from "./panel";

// Solo modo navegador: fabrica el mismo `EstadoCascaron` que devolverá `get_estado` (§9.4) usando
// los manifests reales de los packs de fábrica, para que la pantalla no dependa de Tauri en hp.
const packsDemo = [bugs as PackManifest, donkey as PackManifest];

export function estadoDemo(): EstadoCascaron {
  return {
    config: {
      schema_version: 1,
      arranque_con_windows: false,
      instancias: [
        {
          id: "demo-bugs-bunny",
          nombre: null,
          personaje: packsDemo[0].id,
          x: 120,
          y: 640,
          monitor: "\\\\.\\DISPLAY1",
          tamano_cm: 10,
          proporcion_alto: 0.35,
          ritmo: "normal",
          opacidad: 1,
          siempre_encima: true,
        },
      ],
      instancias_huerfanas: [],
    },
    packs_validos: packsDemo,
    packs_descartados: [],
    avisos: [],
  };
}

// URL del sprite relativa a la raíz servida por Vite (en demo) o a los recursos del .exe.
export function rutaSpriteDemo(packId: string, sprite: string): string {
  return `./packs/${packId}/${sprite}`;
}

const REDONDEO_OPACIDAD = (v: number): number => Math.round(Math.round(v / 0.05) * 0.05 * 100) / 100;

/** El cascarón simulado del navegador: misma validación de rangos que `instancias.rs` (§8.1).
 *  Muta la instancia demo y devuelve el valor aplicado; el panel se encarga de repintar. */
export function puentePanelDemo(inst: Instancia): PuentePanel {
  // Copia local: el cascarón real nunca muta el objeto que el frontend ya tiene en mano.
  let estado: Instancia = { ...inst };
  const aplicar = (parcial: Partial<Instancia>): Instancia => {
    estado = { ...estado, ...parcial };
    return { ...estado };
  };
  return {
    setNombre: async (nombre) => {
      const limpio = nombre?.trim().slice(0, 40) || null;
      return aplicar({ nombre: limpio });
    },
    setPersonaje: async (personaje) => aplicar({ personaje }),
    setTamanoCm: async (cm) => {
      const recortado = Math.min(20, Math.max(5, Math.round(cm)));
      const proporcion = Math.min(0.95, Math.max(0.05, (recortado * 96) / 2.54 / 1080));
      aplicar({ tamano_cm: recortado, proporcion_alto: proporcion });
      return { tamano_cm: recortado, proporcion_alto: proporcion };
    },
    setRitmo: async (ritmo: Ritmo) => aplicar({ ritmo }),
    setOpacidad: async (op) => aplicar({ opacidad: Math.min(1, Math.max(0.3, REDONDEO_OPACIDAD(op))) }),
    setSiempreEncima: async (encima) => aplicar({ siempre_encima: encima }),
    quitar: async () => {} // el panel llama a su `alQuitar` tras el IPC
  };
}
