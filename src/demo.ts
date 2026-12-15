import manifest from "../packs/bugs-bunny/manifest.json";
import type { EstadoCascaron, PackManifest } from "./tipos";

// Solo modo navegador: fabrica el mismo `EstadoCascaron` que devolverá `get_estado` (§9.4) usando
// el manifest real del pack de fábrica, para que la pantalla no dependa de Tauri en hp.
const packDemo = manifest as PackManifest;

export function estadoDemo(): EstadoCascaron {
  return {
    config: {
      schema_version: 1,
      arranque_con_windows: false,
      instancias: [
        {
          id: "demo-bugs-bunny",
          nombre: null,
          personaje: packDemo.id,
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
    packs_validos: [packDemo],
    packs_descartados: [],
    avisos: [],
  };
}

// URL del sprite relativa a la raíz servida por Vite (en demo) o a los recursos del .exe.
export function rutaSpriteDemo(sprite: string): string {
  return `./packs/${packDemo.id}/${sprite}`;
}
