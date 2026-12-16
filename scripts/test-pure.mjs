// Corre los tests unitarios de los módulos Rust puros (config, validación, instancias,
// runtime, arranque) en un crate aislado: en hp no hay WebKitGTK ni pkg-config para compilar
// el cascarón Tauri completo. Uso: `npm run test:pure`.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";

const modulos = ["config", "config_validacion", "instancias", "runtime", "arranque"];
const dir = mkdtempSync(join(tmpdir(), "companion-pets-pure-"));
mkdirSync(join(dir, "src"));
for (const m of modulos) cpSync(`src-tauri/src/${m}.rs`, join(dir, "src", `${m}.rs`));

writeFileSync(
  join(dir, "Cargo.toml"),
  `[package]
name = "companion-pets-pure"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4"] }
dirs = "6"
`
);
writeFileSync(join(dir, "src", "lib.rs"), modulos.map((m) => `pub mod ${m};`).join("\n") + "\n");

const cargoEnHome = join(homedir(), ".cargo", "bin", "cargo");
const cargo = existsSync(cargoEnHome) ? cargoEnHome : "cargo";
const rutaCargo = cargo === "cargo" ? process.env.PATH ?? "" : `${join(homedir(), ".cargo", "bin")}:${process.env.PATH ?? ""}`;

const r = spawnSync(cargo, ["test", "--offline"], { cwd: dir, stdio: "inherit", env: { ...process.env, PATH: rutaCargo } });
if (r.error) {
  console.error(`no se pudo lanzar cargo: ${r.error.message}`);
  process.exit(127);
}
process.exit(r.status ?? 1);
