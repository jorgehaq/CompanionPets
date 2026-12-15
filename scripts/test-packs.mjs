// Runner de `npm run test -- packs`: compila y corre la batería pura del crate `packs-core`.
// Busca cargo en el PATH y, si no está (hp no interactivo), en ~/.cargo/bin.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const esPacks = args.length === 0 || args.includes("packs");

if (!esPacks) {
  console.log("uso: npm run test -- packs");
  process.exit(0);
}

const cargoEnHome = join(homedir(), ".cargo", "bin", "cargo");
const cargo = existsSync(cargoEnHome) ? cargoEnHome : "cargo";
const rutaCargo = cargo === "cargo" ? process.env.PATH ?? "" : `${join(homedir(), ".cargo", "bin")}:${process.env.PATH ?? ""}`;

const r = spawnSync(cargo, ["test", "-p", "packs-core", "--manifest-path", "src-tauri/Cargo.toml"], {
  stdio: "inherit",
  env: { ...process.env, PATH: rutaCargo },
});

if (r.error) {
  console.error(`no se pudo lanzar cargo: ${r.error.message}`);
  process.exit(127);
}
process.exit(r.status ?? 1);
