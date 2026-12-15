# Lote 001 — Esqueleto que arranca (walking skeleton)

> Orden: **1 de 3**. Cubre el mínimo que ya se puede VER funcionando de punta a punta:
> proyecto Tauri 2 que compila y arranca en pc, ventana transparente sin decoración con **un** pack de
> fábrica (`bugs-bunny`) pintando su `base.png`, `config.json` mínimo con una instancia, bandeja con el
> icono y las tres entradas, y la herramienta única `tools\medir.ps1` con sus primeros `-Que`.
> Sin esto los lotes 2 y 3 no tienen dónde colgarse.

## Qué fichas cubre (parcialmente; el resto en lotes 2 y 3)

| Ficha | Parte que entra aquí |
|---|---|
| **001** | Ventana transparente, sin bordes ni sombra, siempre encima, `skipTaskbar`, tamaño del sprite por `tamano_cm`/`proporcion_alto` (rect = dibujo), posición x/y/monitor; instancia única; salida limpia. |
| **003** | Esqueleto de `config.json` con `schema_version: 1`, lectura al arrancar (defaults si no existe), escritura atómica `.tmp`+rename; tema oscuro de tokens (`--fondo #121212`, `--texto #E8E8E8`…). |
| **004** | `package.json`, `src-tauri/tauri.conf.json` con nombre `CompanionPets`, `main.rs`; `README.md` semilla; `tools/medir.ps1` con `-Que pixel`, `rect`, `posiciones`, `ram`, `red`, `foco`, `zorder`, `alpha`, `alto`, `contraste`, `instancias` (esqueleto de cada uno). |
| **005** | Solo la carpeta `packs/bugs-bunny/` con un `manifest.json` mínimo válido y `sprites/base.png` (los otros sprites y la validación completa van al lote 2). |

## Archivos que crea (rutas reales; raíz en pc `C:\Users\jorge\Documents\PJ\companion-pets\`)

Frontend:
- `package.json` — `name: companion-pets`, `productName: CompanionPets`, scripts `dev`, `build`, `test`, `tauri`.
- `index.html` — entrada Vite de la ventana de instancia.
- `vite.config.ts` — `base: './'`, sin devServer fijo (puerto por `PORT`/`{puerto}` si `vista` se declara).
- `tsconfig.json`, `src/main.ts` — arranque del frontend de instancia.
- `src/estilos.css` — `html, body { background: transparent; }` y tokens oscuros base (`--fondo`, `--texto`, `--acento`, `--error`, `--borde-control`, `--borde`, `--texto-tenue`).
- `src/tipos.ts` — ver «Contratos» abajo.

Cascarón Rust:
- `src-tauri/Cargo.toml` — `name = "companion-pets"`, bin `CompanionPets`, dependencias `tauri = "2"`, `serde`, `serde_json`, `uuid`, `image`, `serde_with` (si hace falta), `tauri-plugin-single-instance` (o instancia única manual con `Mutex`/named mutex).
- `src-tauri/build.rs` — `tauri_build::build()`.
- `src-tauri/tauri.conf.json` — `productName: "CompanionPets"`, `identifier: "com.companionpets.app"`, `app.windows` con `transparent: true`, `decorations: false`, `shadow: false`, `skipTaskbar: true`, `alwaysOnTop: true`, `visible: false` inicial; `bundle.active: true`, `bundle.resources: ["../packs/**"]`; `bundle.targets: ["msi", "nsis"]`.
- `src-tauri/capabilities/default.json` — permisos `core:default`, `core:window:default` (startDragging, setAlwaysOnTop, setPosition, setSize, setIgnoreCursorEvents…).
- `src-tauri/src/main.rs` — `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, init de Tauri, setup (carga config, crea ventanas guardadas, bandeja).
- `src-tauri/src/config.rs` — `leer()`/`escribir()` atómica y agrupada (estructura completa del modelo en lote 3, aquí solo el esqueleto funcional).
- `src-tauri/src/ventana.rs` — `crear_ventana(instancia, pack)`, `aplicar_rect`, `set_always_on_top`.
- `src-tauri/src/comandos.rs` — `get_estado` (versión mínima) y `salir`.
- `src-tauri/src/bandeja.rs` — icono + menú con «Añadir mascota», «Arrancar con Windows», «Salir» (manejadores mínimos; «Añadir» y «Arrancar» se completan en el lote 3).

Packs:
- `packs/bugs-bunny/manifest.json` — contrato completo de §11.2 con las cifras de D17 (base/parpadeo/zanahoria/personalidad) y `tamano_nativo_px: {alto:480, base:260}` (el PNG base deberá tener esa proporción).
- `packs/bugs-bunny/sprites/base.png` — PNG con alfa, 260×480 (o múltiplo coherente), fondo transparente real.
- `packs/bugs-bunny/sprites/parpadeo.png` — 520×480 (2 frames).
- `packs/bugs-bunny/sprites/zanahoria.png` — 2080×480 (8 frames).

Herramientas y documentación:
- `tools/medir.ps1` — esqueleto con `-Que` por parámetro (`ValidateSet`) y ramas `pixel`, `rect`, `posiciones`, `ram`, `red`, `foco`, `zorder`, `alpha`, `alto`, `contraste`, `instancias`, `eventos`, `respiracion`, `sprites`, `validar-packs`, `packs`, `descartes`, `catalogo`, `panel`, `bandeja`, `clic-fondo`, `clic-cuerpo`, `arrastre`, `clic-vs-arrastre`. En este lote solo `pixel`, `rect`, `posiciones`, `ram`, `instancias` imprimen algo real; el resto imprime «sin implementar en lote 1» y se completa en lote 3.
- `README.md` — cómo instalar/arrancar en pc (se amplía en lote 3 con SmartScreen/desinstalación).
- `.joz-plane/config.json` — **solo si** el frontend es servible con Vite en hp: `"vista": {"cmd": "npx vite --port {puerto} --host 0.0.0.0", "ruta": "/"}` (ver duda #5 del índice). Si no se declara, anotar por qué.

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

### IPC (§9.4) — firmas que el frontend consumirá
`get_estado`, `listar_packs`, `crear_instancia`, `quitar_instancia`, `set_personaje`, `set_tamano_cm`,
`set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, `set_arranque`, `abrir_panel`,
`cerrar_panel`, `salir`. En este lote existen `get_estado` y `salir`; el resto se añade en lotes 2–3
**sin cambiar nombres ni forma** de entradas/salidas.

### Estado que la página espera del cascarón
La ventana de instancia recibe por `get_estado` (o query/`eval` inicial) `{ instancia, manifest }` para
pintar el sprite base. El lote 2 sustituye el empalme por el motor de acciones.

### `config.json` (lote 1 mínimo)
Ruta real en Windows: `%APPDATA%\CompanionPets\config.json`; en Rust vía `app_data_dir()`/`dirs`.
Escritura: `config.json.tmp` + `fs::rename`. Agrupado ≈ 300 ms con un hilo/timer.

## Puerta de salida (terminado cuando)

1. Compila y arranca en pc: `npm install && npm run tauri dev` (o `npm run tauri build` → `.exe`).
2. Humo de arranque: aparece una ventana transparente con el sprite base de Bugs, sin marco, siempre encima;
   la bandeja tiene icono; `Get-Content "$env:APPDATA\CompanionPets\config.json"` muestra `schema_version: 1`
   y una instancia `bugs-bunny`, `tamano_cm: 10`, `proporcion_alto: 0.35`.
3. `powershell -File .\tools\medir.ps1 -Que rect -Instancia <id>` imprime alto ≈ 378 px en 1080 útiles (±2)
   y ancho = alto × 260/480.
4. `powershell -File .\tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` imprime `IGUAL`.
5. `Get-Process -Name CompanionPets` tras «Salir» no devuelve líneas.
6. En hp (si aplica): `npm run build` (tsc + vite) sin errores; lógica pura en `npm run test` si se fijó runner.

> En hp no hay cargo: los puntos 1–5 son **pc-only** y se registran «sin verificar en hp».

## Dudas del lote (no bloquean)

- R-01 (transparencia negra/borde fantasma): comprobar con `-Que pixel` en pc el primer día; si falla, plan B
  (recorte por región/color clave) antes de seguir al lote 2.
- Copia de `packs\` junto al `.exe` (`target\release\packs`): verificar el comportamiento real de Tauri 2; si no
  la deja, script `postbuild`.
- Vista previa (`config.json` → `vista`): decidir si se declara con Vite.

## Handoff (se rellena al cerrar el lote)

- Hecho:
- Archivos tocados:
- Falta:
