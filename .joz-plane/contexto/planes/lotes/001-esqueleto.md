# Lote 001 — Esqueleto que arranca (walking skeleton)

> Orden: **1 de 3**. Camino mínimo que ya se puede VER funcionando de punta a punta en **hp** (y que en
> **pc** compila con Tauri cuando pc tenga Rust): el proyecto levanta con Vite, muestra la primera pantalla
> real (el sprite base de Bugs Bunny en una ventana transparente con el panel ⋮ visible y el tema oscuro),
> responde a los comandos y deja los contratos escritos para los lotes 2 y 3.
> Base de este lote: `.joz-plane/contexto/planes/000-indice-ejecucion.md` (§0 entorno, §4 decisiones).

## Qué fichas cubre (parcialmente; el resto en lotes 2 y 3)

| Ficha | Parte que entra aquí |
|---|---|
| **001** | Ventana transparente sin decoración ni sombra, `alwaysOnTop`/`skipTaskbar`, tamaño por `tamano_cm`/`proporcion_alto`, rect = dibujo, instancia única, salida limpia. En hp se ve en modo demo (navegador, sin Tauri). |
| **003** | `config.json` con `schema_version: 1`, `instancias[]` + `instancias_huerfanas`, lectura al arrancar (defaults si no existe), escritura atómica `.tmp`+rename; tokens del tema oscuro (`--fondo #121212`, `--texto #E8E8E8`, `--acento #F5C542`, `--borde-control #6E6E6E`, `--error #FF6B6B`, `--borde #3A3A3A`, `--texto-tenue #A8A8A8`). |
| **004** | `package.json`, `src-tauri/tauri.conf.json` con `productName: "CompanionPets"` y `bundle.resources: ["../packs/**"]`, `Cargo.toml`, `build.rs`, `capabilities/default.json`, `README.md` semilla, `tools/medir.ps1` con todas las ramas declaradas (esqueleto; las reales en lote 2/3). |
| **005** | Carpeta `packs/bugs-bunny/` con `manifest.json` **completo** (cifras D17) y `sprites/base.png` 260×480 con alfa; `scripts/generar-sprites.mjs` genera el PNG de la pose base (el resto de sprites y el validador completo van al lote 2). |

## Archivos que crea (rutas reales; raíz en pc `C:\Users\jorge\Documents\PJ\companion-pets\`, raíz en hp esta carpeta)

Frontend:
- `package.json` — `name: companion-pets`, `productName: CompanionPets`, scripts `dev`, `build`, `test`, `tauri`.
- `index.html` — entrada Vite de la ventana de instancia (incluye panel ⋮ y tema).
- `vite.config.ts` — `base: './'`, sin puerto fijo (toma `PORT`/`--port {puerto}`).
- `tsconfig.json` — TypeScript estricto (`strict: true`, sin `any` en frontera).
- `src/main.ts` — arranque del frontend: detecta modo Tauri (`window.__TAURI_INTERNALS__`) o modo demo (navegador, datos desde `packs/bugs-bunny/manifest.json`) y pinta la primera pantalla.
- `src/tipos.ts` — contratos TS (ver abajo).
- `src/estilos.css` — `html, body { background: transparent }`, enlaza `tema.css`, sprite (recorte de un frame) y opacidad solo sobre el sprite.
- `src/tema.css` — tokens RNF-TEMA y foco (`outline` 2 px `--acento`), `color-scheme: dark`.
- `.joz-plane/contexto/diseno/brief.md` — **nuevo**: dirección visual (paleta medida, escala tipográfica, densidad, estados) redactado antes del CSS (decisión #17 del índice).
- `src/demo.ts` — **nuevo** (solo modo navegador): instancia + manifest falsos para que Vite muestre la pantalla sin Tauri; no se usa en el `.exe`.

Cascarón Rust:
- `src-tauri/Cargo.toml` — `name = "companion-pets"`, bin `CompanionPets`, `tauri = "2"` (feature `tray-icon`), `serde`, `serde_json`, `uuid` (v4), `image`, `tauri-plugin-single-instance`, `dirs`; `[workspace] members = ["crates/packs-core"]`.
- `src-tauri/crates/packs-core/Cargo.toml` + `src/lib.rs` — **nuevo**: crate puro (solo `serde`/`serde_json`) para la validación del manifest (lote 1: solo la estructura `Manifest`/`Accion` y `validar_minimo`; el contrato completo va al lote 2). `npm run test -- packs` lo compila sin Tauri.
- `src-tauri/build.rs` — `tauri_build::build()`.
- `src-tauri/tauri.conf.json` — `productName: "CompanionPets"`, `identifier: "com.companionpets.app"`, `app.windows` `transparent: true`, `decorations: false`, `shadow: false`, `skipTaskbar: true`, `alwaysOnTop: true`, `visible: false` inicial; `bundle.active: true`, `bundle.targets: ["msi","nsis"]`, `bundle.resources: ["../packs/**"]`.
- `src-tauri/capabilities/default.json` — `core:default`, `core:window:default` (startDragging, setAlwaysOnTop, setPosition, setSize, setIgnoreCursorEvents…).
- `src-tauri/src/main.rs` — `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, arranque: cargar `config`, descubrir packs (mínimo), crear ventanas, bandeja; registra `tauri-plugin-single-instance`.
- `src-tauri/src/config.rs` — modelo + defaults + lectura/escritura atómica (`.tmp` + rename) + agrupada ≈300 ms (validación completa en lote 2).
- `src-tauri/src/ventana.rs` — `crear_ventana`, `aplicar_rect`, `set_always_on_top` (mínimo).
- `src-tauri/src/comandos.rs` — `get_estado` y `salir` (firmas de §9.4).
- `src-tauri/src/bandeja.rs` — icono + menú con «Añadir mascota», «Arrancar con Windows», «Salir» (3 entradas exactas; manejadores mínimos, se completan en lote 3).

Packs y herramientas:
- `packs/bugs-bunny/manifest.json` — contrato §11.2 con D17: `base` (loop, es_base, 1 frame, 0 ms), `parpadeo` (puntual, 2×120 ms, 3–7 s, veces 1), `zanahoria` (puntual, 8×200 ms, 20–60 s, veces 1), `personalidad.pose_base: "base"`, `respiracion {activa:true, amplitud_px:2, periodo_s:4}`, `tamano_nativo_px {alto:480, base:260}`, `pivote {x:0.5,y:1.0}`.
- `packs/bugs-bunny/sprites/base.png` — 260×480, RGBA con fondo transparente real (alfa 0 en esquinas).
- `scripts/generar-sprites.mjs` — script Node (sin dependencias) que escribe los PNG de base (y en lote 2 parpadeo/zanahoria) para que los sprites sean reproducibles desde el repo.
- `tools/medir.ps1` — esqueleto: `param([ValidateSet(...)] [string]$Que, …)` con todas las ramas (`pixel`, `rect`, `posiciones`, `ram`, `red`, `foco`, `zorder`, `alpha`, `alto`, `contraste`, `instancias`, `eventos`, `respiracion`, `sprites`, `validar-packs`, `packs`, `descartes`, `catalogo`, `panel`, `bandeja`, `clic-fondo`, `clic-cuerpo`, `arrastre`, `clic-vs-arrastre`, `cpu`, `validar-packs`); en este lote solo `instancias` imprime algo real; el resto responde «sin implementar en lote 1» y se completa en lote 3.
- `README.md` — semilla: requisitos, comandos, rutas (se amplía en lote 3 con SmartScreen/desinstalación/packs).
- `.joz-plane/config.json` — `{"vista": {"cmd": "npm run dev -- --port {puerto} --host 0.0.0.0", "ruta": "/"}}` (la vista previa Vite en hp; decisión #5).

## Contratos, tipos y esquemas que deja escritos para los siguientes lotes

### TypeScript (`src/tipos.ts`)
```ts
export type Ritmo = "lento" | "normal" | "rapido";

export interface Instancia {
  id: string;
  nombre: string | null;
  personaje: string;          // pack.id
  x: number; y: number;
  monitor: string;
  tamano_cm: number;          // 5..20
  proporcion_alto: number;    // 0.05..0.95
  ritmo: Ritmo;
  opacidad: number;           // 0.3..1.0
  siempre_encima: boolean;
}

export interface Config {
  schema_version: number;     // 1
  arranque_con_windows: boolean;
  instancias: Instancia[];
  instancias_huerfanas: Instancia[];
}

export interface Accion {
  id: string; tipo?: string; es_base: boolean; sprite: string;
  frames: number; duracion_frame_ms: number;
  cada_min_s?: number; cada_max_s?: number; veces?: number;
}
export interface PackManifest {
  format_version: number; id: string; nombre: string; autor?: string; descripcion?: string;
  tamano_nativo_px: { alto: number; base: number };
  pivote: { x: number; y: number };
  acciones: Accion[];
  personalidad: { pose_base: string; respiracion: { activa: boolean; amplitud_px: number; periodo_s: number } };
}
export interface PackCatalogo { id: string; nombre: string; miniatura: string; ruta: string; }
export interface PackDescartado { carpeta: string; codigo: string; motivo: string; }
```

### IPC (§9.4) — firmas que el frontend consumirá (sin cambiar nombres en lotes 2–3)
`get_estado`, `listar_packs`, `crear_instancia`, `quitar_instancia`, `set_nombre`, `set_personaje`,
`set_tamano_cm`, `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, `set_arranque`,
`abrir_panel`, `cerrar_panel`, `salir`. En este lote existen `get_estado` y `salir`; el resto se añade en
lotes 2–3.

### Estado que la página espera del cascarón
`get_estado` devuelve `{ config, packs_validos, packs_descartados, avisos }`. En modo demo, `src/demo.ts`
fabrica el mismo objeto desde `packs/bugs-bunny/manifest.json`.

### `config.json` (lote 1 mínimo)
Ruta en Windows: `%APPDATA%\CompanionPets\config.json` (vía `app_data_dir()`/`dirs`); en hp el modo demo no
escribe disco. Escritura: `config.json.tmp` + `fs::rename`, agrupada ≈300 ms.

### `packs-core` (Rust puro)
`pub fn validar_minimo(json: &serde_json::Value) -> Result<Manifest, (String, String)>` (código `PK-xx`,
motivo). El lote 2 amplía a `validar_manifest(json, dir)` con `PK-01…PK-10`.

## Puerta de salida (terminado cuando)

1. **hp-auto:** `npm install` y `npm run build` (tsc + vite) sin errores; `node -e` sobre
   `packs/bugs-bunny/manifest.json` imprime `D17 OK`; `node scripts/generar-sprites.mjs` produce
   `packs/bugs-bunny/sprites/base.png` de 260×480 con esquina alfa 0 (comprobado con `file`/script);
   `npm run test -- packs` compila `packs-core` (`PATH="$HOME/.cargo/bin:$PATH"`) o queda anotado si el
   registro de crates no responde.
2. **Vista viva (hp):** `npm run dev -- --port <p> --host 0.0.0.0` sirve `/` con la primera pantalla real
   (sprite de Bugs, panel ⋮ visible, tema oscuro) y `.joz-plane/config.json` declara `vista`.
3. **hp-static:** `wc -l` de cada `.ts`/`.rs` ≤ 400; `grep -n "CompanionPets" src-tauri/tauri.conf.json
   package.json` con coincidencias y sin `BugsBunnyPet`.
4. **pc-only (sin verificar en hp; se registra «pendiente en pc»):** `npm run tauri dev` compila y arranca;
   `Get-Content "$env:APPDATA\CompanionPets\config.json"` muestra `schema_version: 1` y una instancia
   `bugs-bunny` a 10 cm / 0.35; `-Que rect` da 378±2 px; `-Que pixel … 8,8` da `IGUAL`; tras «Salir»,
   `Get-Process -Name CompanionPets` vacío.

> En hp no hay WebKitGTK/WebView2 ni PowerShell: los puntos 4 son **pc-only** y se declaran sin verificar.

## Dudas del lote (no bloquean)

- R-01 (transparencia negra/borde fantasma): comprobar con `-Que pixel` en pc el primer día; plan B
  (recorte por región) antes de seguir al lote 2.
- `cargo` en hp no está en el PATH: `scripts/test-packs.mjs` antepone `~/.cargo/bin` si existe.
- La vista previa Vite es modo demo del frontend, no un servidor de la app (decisión #5 del índice).

## Estado

- Hecho: esqueleto completo lote 1; `npm install` + `npm run build` (tsc + vite) verde; `D17 OK`; `base.png` 260×480 RGBA con alfa 0 en esquinas; `npm run test -- packs` → 12 tests `packs-core` ok; `npm run dev -- --port 5199 --host 0.0.0.0` sirve `/` (200) con sprite y manifest; `.joz-plane/config.json` declara `vista`; `wc -l` de todo `.ts`/`.rs` ≤ 400 (máx. 398); `CompanionPets` en `tauri.conf.json` y `package.json`, sin `BugsBunnyPet`.
- Archivos tocados: `package.json`, `index.html`, `vite.config.ts`, `tsconfig.json`, `src/{main.ts,tipos.ts,estilos.css,tema.css,demo.ts}`, `.joz-plane/contexto/diseno/brief.md`, `.joz-plane/config.json`, `src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,icons/icon.png}`, `src-tauri/src/{main.rs,config.rs,ventana.rs,comandos.rs,bandeja.rs}`, `src-tauri/crates/packs-core/{Cargo.toml,src/lib.rs}`, `packs/bugs-bunny/{manifest.json,sprites/base.png}`, `scripts/{generar-sprites.mjs,test-packs.mjs}`, `tools/medir.ps1`, `README.md`.
- Contratos expuestos: `src/tipos.ts` (Instancia, Config, Accion, PackManifest, PackCatalogo, PackDescartado, EstadoCascaron) e IPC `get_estado` (devuelve `{config, packs_validos, packs_descartados, avisos}`) y `salir`; en Rust `config::{Config, Instancia, Almacen, cargar/escribir/parsear/serializar}` con escritura atómica `.tmp`+rename y agrupada 300 ms; `ventana::{crear_ventana, aplicar_rect, set_always_on_top, rect_para}`; `comandos::{descubrir_packs, rutas_de_packs}`; `packs_core::{Manifest, Accion, validar_minimo}` (PK-02/03/04/05/08/09); `bandeja::instalar` con las 3 entradas exactas; `tools/medir.ps1` con todas las ramas (`instancias` real, resto «sin implementar en lote 1»).
- Falta: pc-only sin verificar en hp (`npm run tauri dev|build`, `medir.ps1 -Que rect|pixel|posiciones`, `%APPDATA%`): en hp no hay WebKitGTK/WebView2 ni PowerShell; el cascarón Rust no se compila aquí. Lotes 2–3: validación PK-01…PK-10 con sprites en disco, sprites parpadeo/zanahoria, `listar_packs` + comandos `set_*`/`crear_instancia`, motor de acciones, panel editable, arranque con Windows, `medir.ps1` completo.
- Notas: `vite.config.ts` toma `PORT` (o `--port`) con 1420 por defecto (lo espera `tauri dev`); `scripts/test-packs.mjs` antepone `~/.cargo/bin` al PATH; `src/demo.ts` usa el manifest real con import JSON.
