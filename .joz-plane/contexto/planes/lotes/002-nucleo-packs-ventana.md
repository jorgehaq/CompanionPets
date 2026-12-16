# Lote 002 — Núcleo: catálogo de packs, instancias y ventana

> Orden: **2 de 3**. Sobre el esqueleto del lote 1: implementa el **contrato del pack** completo (ficha 005),
> el **estado de instancias** en Rust con validación fila a fila (ficha 003, parte Rust) y el **motor de
> ventanas** con hit-test alfa, arrastre 1:1, clic vs. arrastre, multi-monitor, always-on-top e instancia
> única (ficha 001). **No toca** `src/panel.ts`, `src/animacion*.ts`, `src/tema.css`, `tools/medir.ps1`
> completo ni `README.md` (son del lote 3).

## Qué fichas cubre

| Ficha | Qué entra |
|---|---|
| **005** | Entera: descubrimiento en `packs\` (junto al `.exe`) y `%APPDATA%\CompanionPets\packs\`, validación pura con `PK-01…PK-10`, prioridad usuario sobre fábrica, catálogo (válidos + descartados + acciones ignoradas), pack de fábrica completo y pack del burro de Shrek como prueba. |
| **001** | Entera salvo la medición en pc: hit-test por máscara alfa (+4 px), `set_ignore_cursor_events`, arrastre nativo `startDragging()`, clic vs. arrastre (≤4 px / ≤250 ms), z-order al arrastrar, `set_posicion` al soltar con `x/y/monitor`, monitor ausente → recolocar sin sobrescribir, instancia única (2.º lanzamiento trae al frente sin foco), no roba foco al arrancar, `salir` limpio. |
| **003** | Parte Rust: validación de `config.json` fila a fila según §8.1 (rangos, defaults, recorte, ids duplicados → uuid nuevo, >10 se recortan, huérfanas, migración con `.bak`, corrupto → `.bak-<ts>` + defaults, `schema_version` mayor → avisa sin sobrescribir, conservar campos desconocidos Q-05) y todos los comandos IPC de §9.4 en `comandos.rs`. |

## Archivos que crea o modifica (rutas reales)

Rust (modifica los del lote 1 salvo los nuevos):
- `src-tauri/crates/packs-core/src/lib.rs` — **amplía**: validación pura completa (`validar_manifest(json: &Value, dir: &Path) -> ResultadoPack`) + descubrimiento (`descubrir(dir_fabrica, dir_usuario) -> Catalogo`) si no necesita Tauri; si toca disco, la parte de lectura queda en `packs.rs`.
- `src-tauri/crates/packs-core/src/validacion.rs` — **nuevo** si hace falta: reglas de campo y códigos `PK-01…PK-10` (textos §11.3).
- `src-tauri/crates/packs-core/tests/validacion.rs` — **nuevo** (`cargo test -p packs-core`): un caso por `PK-01…PK-10`, prioridad usuario, `cada_max_s < cada_min_s`, `frames>1` con duración 0, `veces<=0`, `pivote` fuera de rango recortado, `personalidad` por defecto, `id` inválido, acción `speak` ignorada. **Validación pura, sin ventanas.**
- `src-tauri/src/packs.rs` — amplía: descubrimiento de las dos rutas y llamada a `packs-core`.
- `src-tauri/src/config.rs` — amplía: validación §8.1 completa, `instancias_huerfanas`, respaldo `.bak-<ts>`, conservación de campos desconocidos (merge sobre `serde_json::Value`, Q-05), migración; escritura atómica agrupada ≈300 ms.
- `src-tauri/src/instancias.rs` — **nuevo**: alta (techo 10, posición libre sin tapar exactamente a otra: desplazar 40 px en diagonal desde el centro, tope 10 intentos), baja, `set_nombre`, `set_personaje`, `set_tamano_cm` (cm↔proporción con `alto_util` del monitor, tope 70 % Q-09), `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, cambio de monitor recalcula `tamano_cm` conservando `proporcion_alto`.
- `src-tauri/src/ventana.rs` — amplía: `crear_ventana`, `hit_test_alfa` (decodifica PNG base con `image`, máscara alfa + tolerancia 4 px), `set_ignore_cursor_events` por `mousemove`, `startDragging`, `redimensionar_para_panel(id, abierto)` (reserva 280 px), multi-monitor (`available_monitors`, `monitor_from_point`), `recolocar_si_monitor_ausente` sin tocar la posición guardada.
- `src-tauri/src/comandos.rs` — amplía: `listar_packs`, `crear_instancia`, `quitar_instancia`, `set_nombre`, `set_personaje`, `set_tamano_cm`, `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, `abrir_panel`, `cerrar_panel`, `salir` con las firmas del índice (§9.4); `get_estado` devuelve `{ config, packs_validos, packs_descartados, avisos }`; `set_tamano_cm` devuelve `{ tamano_cm, proporcion_alto }`.
- `src-tauri/src/main.rs` — arranque: descubrir packs → cargar config → reconciliar huérfanas → crear ventanas → bandeja; instancia única.

Web (`src/`):
- `src/instancia.ts` — mousedown/mouseup del cuerpo: umbral 4 px / 250 ms → `abrir_panel`; si no, `startDragging()`; al soltar `set_posicion`.
- `src/hit-test.ts` — respaldo del hit-test por alfa en el frontend (mousemove → Rust) si se apoya ahí.
- `src/estilos.css` — `cursor` y transparencia del sprite (sin `-webkit-app-region`).

Packs y herramientas:
- `packs/bugs-bunny/sprites/parpadeo.png` (520×480, 2 frames en fila) y `zanahoria.png` (2080×480, 8 frames) — generados por `scripts/generar-sprites.mjs`.
- `packs/shrek-donkey/manifest.json` — **nuevo**: `id: "shrek-donkey"`, `nombre: "Burro de Shrek"`, acciones `base` (loop, es_base), `orejas` (puntual, 8–15 s), `rebuzno` (puntual, 45–120 s), `cola` (loop continuo); `personalidad` propia; `tamano_nativo_px` de sus sprites.
- `packs/shrek-donkey/sprites/*.png` — **nuevos** (vía `scripts/generar-sprites.mjs`).
- `packs-prueba/` — carpetas de prueba (no se copian a `packs\`): `pk-01-sin-manifest/` (solo `.txt`), `pk-02-sin-version/manifest.json` (sin `format_version`), `pk-03-version-futura/` (`format_version: 2`), `pk-04-script/` (`"script": "run.bat"`), `pk-04-ruta/` (sprite `..\base.png` → PK-07), `pk-05-falta/` (sin `tamano_nativo_px`), `pk-05-id-malo/` (`id: "Bugs Bunny"` → PK-05), `pk-06-duplicado/` (mismo `id` que `bugs-bunny`), `pk-07-sprite/` (sprite inexistente), `pk-08-frames/` (frames 3, duración 0), `pk-09-doble-base/` (dos `es_base: true`), `pk-10-speak/` (acción `tipo: "speak"` + válido).
- `scripts/test-packs.mjs` — `npm run test -- packs` → `cargo test -p packs-core` (busca `cargo` en PATH y en `~/.cargo/bin`).
- `tools/medir.ps1` — implementa ya `validar-packs`, `packs`, `descartes`, `catalogo`, `instancias` reales.

## Contratos, tipos y esquemas que deja escritos

### Rust (`packs-core`) — veredictos
```rust
pub struct AccionValida {
    pub id: String, pub tipo: String, pub es_base: bool, pub sprite: String,
    pub frames: u32, pub duracion_frame_ms: u32,
    pub cada_min_s: Option<f64>, pub cada_max_s: Option<f64>, pub veces: u32,
    pub es_puntual: bool,            // tiene rango válido → temporizador; si no, loop
}
pub struct PackValido {
    pub id: String, pub nombre: String, pub autor: String,
    pub tamano_nativo_px: (u32, u32),   // (alto, base)
    pub pivote: (f64, f64),
    pub acciones: Vec<AccionValida>,
    pub accion_base: String,
    pub personalidad: Personalidad,     // pose_base, respiracion{activa, amplitud_px, periodo_s}
    pub ruta: PathBuf,                  // carpeta del pack (origen: fabrica|usuario)
    pub miniatura: String,              // sprite de la acción base (ruta relativa)
    pub avisos: Vec<Aviso>,             // PK-09/PK-10 no fatales, pivote recortado…
}
pub enum ResultadoPack { Valido(PackValido), Descartado(PackDescartado) }
pub struct PackDescartado { pub carpeta: String, pub codigo: String, pub motivo: String } // texto §11.3
pub struct Catalogo { pub validos: Vec<PackValido>, pub descartados: Vec<PackDescartado>, pub avisos: Vec<Aviso> }
```
Reglas duras: `format_version` entero == 1; `id` `^[a-z0-9][a-z0-9-]{1,40}$`; `acciones` 1–20; exactamente
una base (ninguna → primera + aviso; >1 → PK-09); `sprite` `.png` relativo, sin `..`, dentro de la carpeta y
existente; claves prohibidas en cualquier nivel (`script`, `exec`, `command`, `bat`, `ps1`) y rutas absolutas
(`C:\`, `\\`, `/` inicial) → PK-04; `tipo` desconocido (fuera de `loop`/`puntual`) → PK-10, solo esa acción se
ignora y el pack sigue.

### `config.json` validado (Rust `config.rs`)
Misma forma que `src/tipos.ts` del lote 1. Reglas §8.1: `schema_version: 1`; >1 avisa y no sobrescribe;
`instancias` 0–10 (exceso se recorta con aviso); `id` vacío/duplicado → uuid nuevo; `nombre` ≤40 o `null`;
`personaje` inexistente → fila a `instancias_huerfanas`; `tamano_cm` 5–20 entero (recorte);
`proporcion_alto` 0,05–0,95 (fuera → recalcular desde cm); `ritmo` ∈ {lento, normal, rapido}, otro →
normal; `opacidad` 0,3–1,0 paso 0,05 (recorte); `siempre_encima` booleano o `true`; conservar campos
desconocidos en la raíz y en cada instancia (Q-05).

### Conversión (Rust `instancias.rs`, pura y testeable)
`px_visibles = proporcion_alto × alto_util_px`; `cm = px_visibles × 2.54 / 96`; tope de cm
`min(20, 0.70 × alto_util_px × 2.54 / 96)`; ancho = `alto × base / alto_nativo`. `alto_util` = área de
trabajo del monitor en píxeles lógicos (sin barra de tareas; escala del SO aplicada una vez).

### IPC (§9.4) — todas las firmas implementadas en este lote salvo `set_arranque` (lote 3)
Entradas/salidas tal cual la tabla del §9.4; `get_estado` devuelve `{ config, packs_validos,
packs_descartados, avisos }`; `set_tamano_cm` devuelve `{ tamano_cm, proporcion_alto }`; `set_nombre(id,
nombre|null)` añadido por Q-10.

## Puerta de salida (terminado cuando)

1. **hp-auto:** `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` → `cargo test -p packs-core` pasa
   (CA-005-11); `npm run build` sin errores; `grep -rn "requestAnimationFrame" src/` vacío; `grep -rn "PK-"`
   cubre los 10 códigos; `wc -l` ≤ 400 en cada `.rs`/`.ts` (PT-38).
2. **hp-static:** `node -e` sobre `packs/bugs-bunny/manifest.json` → `D17 OK` (CA-002-1);
   `node scripts/generar-sprites.mjs` deja `parpadeo.png` 520×480 y `zanahoria.png` 2080×480 con alfa 0 en
   esquina (equivalente de CA-002-10 en hp).
3. **pc-only (sin verificar en hp · pendiente en pc):** `npm run tauri dev`; `-Que validar-packs`
   (CA-005-1), `-Que descartes` (CA-005-5/6/8), `-Que packs`/`catalogo` (CA-005-2/3/9); `-Que clic-fondo`,
   `-Que clic-cuerpo`, `-Que clic-vs-arrastre`, `-Que arrastre -Dx 200 -Dy 120`, `-Que posiciones`, `-Que foco`,
   `-Que zorder -Instancia <id>`, `-Que zorder -Solapadas 3` (CA-001-2…CA-001-13); doble lanzamiento →
   `(Get-Process -Name CompanionPets).Count` = 1 (CA-001-12); crear 2 instancias y quitar la del medio
   (CA-003-6); 11.ª rechazada (CA-003-5); huérfana (PT-28); campo desconocido (PT-29).

> Todo el punto 3 es **pc-only**; en hp se registra «sin verificar en hp».

## Dudas del lote (no bloquean)

- Posición libre al alta (RF-009): desplazar 40 px en diagonal desde el centro hasta encontrar hueco (tope 10).
- Hit-test: `set_ignore_cursor_events(true)` es de ventana completa; para click-through por píxel se alterna
  en `mousemove` (frontend → Rust) con la máscara alfa; documentar el mecanismo elegido en `ventana.rs`.
- Multi-monitor DPI distinto (PT-24) queda manual/sin verificar si no hay dos pantallas.
- `packs-core` no depende de Tauri para que `cargo test` corra en hp sin WebKitGTK.

## Estado

- Hecho: lote 002 implementado en hp. HP-auto verde: `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` → `cargo test -p packs-core` 25/25 ok (validación 21 + descubrimiento 4, `tests/validacion.rs` 383 líneas + `tests/descubrimiento.rs` 117); `npm run build` ok; `grep -rn requestAnimationFrame src/` vacío; los 10 códigos `PK-01…PK-10` presentes en las fuentes; ningún `.ts`/`.rs` > 400 líneas. HP-static verde: `node -e` D17 → `D17 OK`; `node scripts/generar-sprites.mjs` deja `parpadeo.png` 520×480 y `zanahoria.png` 2080×480 con alfa 0 en la esquina (y los sprites del burro 300/900/1200×480); `packs/shrek-donkey/manifest.json` valida (base/orejas 8–15/rebuzno 45–120/cola loop); `packs-prueba/` con las 12 carpetas confirmadas contra `catalogo` (PK-01,02,03,04-script,07-ruta,05-falta,05-id-malo,PK-06 al duplicar,07-sprite,08-frames,09-doble-base y PK-10 en `pk-10-speak`). Corregido del commit huérfano: `EstadoDto.avisos` ya no es un `Mutex` clonable (no compilaba), `tauri` con feature `protocol-asset` (lo exige `convertFileSrc`), `ventana.rs` comparaba `String == &String`, se añadió `packs.rs` y `main.rs` descubre por `packs::descubrir`, `tauri.conf.json` mapea `{"../packs": "packs"}` (el glob dejaba `$RESOURCE/_up_/packs`), y el guardado agrupado ya no pierde el último cambio dentro de los 300 ms (`vaciar_si_pendiente`). `config.rs`/`config_validacion.rs`/`instancias.rs` compilan y pasan sus 18 tests unitarios en un crate aislado (misma API `uuid`/`dirs`/`serde_json`).
- Archivos tocados: `packs/shrek-donkey/manifest.json`, `packs-prueba/**` (12 carpetas), `scripts/generar-sprites.mjs` (ya del commit huérfano), `src-tauri/crates/packs-core/{examples/catalogo.rs, tests/descubrimiento.rs, tests/validacion.rs}`, `src-tauri/src/{main.rs, packs.rs (nuevo), comandos.rs, config.rs, ventana.rs, instancias.rs (huérfano), config_validacion.rs (huérfano)}`, `src-tauri/{Cargo.toml, tauri.conf.json}`, `src/{main.ts, instancia.ts, hit-test.ts, estilos.css}`, `tools/medir.ps1`; eliminado `src-tauri/src/config.rs.tmp`. `.joz-plane/chats/CH203/RESUMEN.md` y `src-tauri/Cargo.lock` aparecen modificados en el árbol (ajeno al lote: `RESUMEN.md` ya venía cambiado en el árbol; el lock solo suma `http-range` por la feature `protocol-asset`).
- Contratos expuestos: `packs_core::{descubrir, validar_manifest, ResultadoPack, PackValido, PackDescartado, Catalogo, PackCatalogo, AccionValida, Personalidad, Respiracion, Aviso}` con `PackValido` serializado en la forma JSON que espera `src/tipos.ts`; ejemplo `catalogo` (`cargo run -p packs-core --example catalogo -- <dir_fabrica> <dir_usuario>`) que usan las ramas `validar-packs|packs|descartes|catalogo` de `medir.ps1`. IPC (§9.4): `get_estado`, `listar_packs`, `crear_instancia`, `quitar_instancia`, `set_nombre`, `set_personaje`, `set_tamano_cm` (`TamanoDto{tamano_cm, proporcion_alto}`), `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, `abrir_panel`/`cerrar_panel` (`PanelDto{ancho,alto,abierto}`), `hit_test`, `iniciar_arrastre`, `salir`. Rust: `config::{Config, Instancia, Almacen::nuevo/modificar/marcar/vaciar/vaciar_si_pendiente, cargar(..,packs_validos), escribir}`, `config_validacion::{validar_config, instancia_por_defecto, proporcion_desde_cm}`, `instancias::{alta, baja, set_*, pose_efectiva, reconciliar_huerfanas, cm_maximo, cm_a_proporcion}`, `ventana::{crear_ventana, aplicar_instancia, redimensionar_para_panel, aplicar_hit_test, iniciar_sonda_hit_test, traer_al_frente, cerrar_todas}`, `packs::{rutas, descubrir}`. Web: `src/instancia.ts` (`UMBRAL_CLIC_PX=4`, `UMBRAL_CLIC_MS=250`, `conectarGesto`, `puenteDemo`) y `src/hit-test.ts` (`conectarHitTest`).
- Falta: **pc-only sin verificar en hp** (no hay WebKitGTK/WebView2 ni PowerShell): `cargo check` del cascarón Tauri no corrió en hp (falla en `glib-sys`: no hay `pkg-config`), así que todo `src-tauri/src/*` excepto los tres módulos puros queda **sin compilar** aquí; `npm run tauri dev|build`, `medir.ps1` (sus ramas `validar-packs|packs|descartes|catalogo` llaman a `cargo` y no hay pwsh en hp), `-Que validar-packs|descartes|packs|catalogo`, y todos los CA-001-2…13 / CA-003-5/6 / PT-28/29. Lote 3: `src/panel.ts`, `src/animacion*.ts`, `src/eventos.ts`, `bandeja.rs` completo (submenú de packs y avisos), `arranque.rs`, `README.md`, resto de `tools/medir.ps1`. Ojo: las ramas `medir.ps1` usan el ejemplo `catalogo` con `cargo run`; si en pc no hay cargo habría que compilarlo antes (el script busca también `target\debug\examples\catalogo.exe`).
