// Asegura `target\release\packs\` junto al `.exe` tras `npm run tauri build` (CA-004-4, duda #7).
// Si Tauri 2 ya lo dejó, no duplica: copia solo lo que falte o esté desactualizado.
import { cpSync, existsSync, mkdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const raiz = join(dirname(fileURLToPath(import.meta.url)), "..");
const origen = join(raiz, "packs");
const destino = join(raiz, "src-tauri", "target", "release", "packs");

if (!existsSync(origen)) {
  console.log("copiar-packs: no existe packs/, nada que copiar");
  process.exit(0);
}
if (!existsSync(join(raiz, "src-tauri", "target", "release"))) {
  console.log("copiar-packs: no hay target/release (build en otro nodo); se omite");
  process.exit(0);
}
const reciente = (a, b) => existsSync(a) && existsSync(b) && statSync(a).mtimeMs <= statSync(b).mtimeMs;
const manifestOrigen = join(origen, "bugs-bunny", "manifest.json");
const manifestDestino = join(destino, "bugs-bunny", "manifest.json");
if (reciente(manifestOrigen, manifestDestino)) {
  console.log("copiar-packs: target/release/packs ya está al día");
  process.exit(0);
}
mkdirSync(destino, { recursive: true });
cpSync(origen, destino, { recursive: true, force: true });
console.log(`copiar-packs: packs/ copiado a ${destino}`);
