# Lote 002 — Núcleo: catálogo de packs, instancias y ventana

> Orden: **2 de 3**. Sobre el esqueleto del lote 1: implementa el **contrato del pack** completo (ficha 005),
> el **estado de instancias** en Rust con validación fila a fila (parte de la 001/003) y el **motor de
> ventanas** con hit-test alfa, arrastre 1:1, clic vs. arrastre, multi-monitor, always-on-top e instancia
> única (ficha 001). Deja el catálogo y los tipos listos para que el lote 3 pinte paneles y anime.
> **No toca** `src/panel.ts`, `src/animacion*.ts`, `src/tema.css`, `tools/medir.ps1` completo ni README
> (son del lote 3).

## Qué fichas cubre

| Ficha | Qué entra |
|---|---|
| **005** | Entera: descubrimiento en `packs\` (junto al `.exe`) y `%APPDATA%\CompanionPets\packs\`, validación pura con `PK-01…PK-10`, prioridad usuario sobre fábrica, catálogo (válidos + descartados + acciones ignoradas), pack de fábrica completo y pack del burro de Shrek como prueba. |
| **001** | Entera salvo la medición en pc: hit-test por máscara alfa (+4 px), `set_ignore_cursor_events`, arrastre nativo `startDragging()`, clic vs. arrastre (≤4 px / ≤250 ms), z-order al arrastrar, `set_posicion` al soltar con `x/y/monitor`, monitor ausente → recolocar sin sobrescribir, instancia única (segundo lanzamiento trae al frente sin foco), no roba foco al arrancar, `salir` limpio. |
| **003** | Parte Rust: validación de `config.json` fila a fila según §8.1 (rangos, defaults, recorte, ids duplicados → uuid nuevo, >10 se recortan, huérfanas, migración con `.bak`, corrupto → `.bak-<ts>` + defaults, `schema_version` mayor → avisa sin sobrescribir), y todos los comandos IPC de §9.4 en `comandos.rs`. |

## Archivos que crea o modifica (rutas reales)

Rust (modifica los del lote 1 salvo los nuevos):
- `src-tauri/src/packs.rs` — **nuevo**, validación pura (`validar_manifest(json: &Value, dir: &Path) -> ResultadoPack`) + descubrimiento (`descubrir(dir_fabrica, dir_usuario) -> Catalogo`).
- `src-tauri/src/packs_validacion.rs` — **nuevo** si `packs.rs` se acerca a ~400 líneas: reglas de campo, códigos `PK-*`.
- `src-tauri/src/config.rs` — amplía: validación §8.1 completa, `instancias_huerfanas`, respaldo `.bak-<ts>`, conservación de campos desconocidos (Q-05, `serde_json::Value` merge), migración; escritura atómica agrupada ≈ 300 ms.
- `src-tauri/src/instancias.rs` — **nuevo**: alta (techo 10, posición libre sin tapar exactamente a otra), baja, `set_personaje`, `set_tamano_cm` (cm↔proporción con `alto_util` del monitor, tope 70 % Q-09), `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, cambio de monitor recalcula `tamano_cm` conservando `proporcion_alto`.
- `src-tauri/src/ventana.rs` — amplía: `crear_ventana`, `hit_test_alfa` (decodifica PNG base con `image`, máscara alfa + tolerancia 4 px), `set_ignore_cursor_events` por región/`mousemove`, `startDragging`, `redimensionar_para_panel(id, abierto)` (reserva el hueco de 280 px), multi-monitor (`monitor_from_point`/enumeración `available_monitors`), `recolocar_si_monitor_ausente` sin tocar la posición guardada.
- `src-tauri/src/comandos.rs` — amplía: `listar_packs`, `crear_instancia`, `quitar_instancia`, `set_personaje`, `set_tamano_cm`, `set_ritmo`, `set_opacidad`, `set_siempre_encima`, `set_posicion`, `abrir_panel`, `cerrar_panel`, `salir` con las firmas del índice (§9.4).
- `src-tauri/src/main.rs` — arranque: descubrir packs → cargar config → reconciliar huérfanas → crear ventanas → bandeja; instancia única.

Web (modifica/añade en `src/`):
- `src/instancia.ts` — mousedown/mouseup del cuerpo: umbral 4 px / 250 ms → `abrir_panel`; si no, `startDragging()`; al soltar `set_posicion`.
- `src/hit-test.ts` — si el hit-test se apoya en el frontend (mouseenter/leave del canvas con máscara alfa como respaldo del `set_ignore_cursor_events` nativo).
- `src/estilos.css` — `-webkit-app-region` no; `cursor` y transparencia del sprite.

Packs:
- `packs/bugs-bunny/manifest.json` — final (cifras D17 exactas, ver contrato).
- `packs/bugs-bunny/sprites/{base,parpadeo,zanahoria}.png` — definitivos con el layout del sheet.
- `packs/shrek-donkey/manifest.json` — **nuevo**: `id: "shrek-donkey"`, `nombre: "Burro de Shrek"`, acciones `base` (loop, es_base), `orejas` (puntual, 8–15 s), `rebuzno` (puntual, 45–120 s), `cola` (loop continuo); `personalidad` propia; `tamano_nativo_px` de sus sprites.
- `packs/shrek-donkey/sprites/*.png` — **nuevos**.
- `packs-prueba/pk-01-sin-manifest/` (carpeta con solo un `.txt`), `pk-02-sin-version/manifest.json` (sin `format_version`), `pk-04-script/manifest.json` (`"script": "run.bat"`), `pk-04-ruta/manifest.json` (sprite `..\base.png` → PK-07), `pk-05-falta/manifest.json` (sin `tamano_nativo_px`), `pk-07-sprite/manifest.json` (sprite inexistente), `pk-08-frames/manifest.json` (frames 3, duracion 0), `pk-09-doble-base/manifest.json` (dos `es_base: true`), `pk-10-speak/manifest.json` (acción `tipo: "speak"` + válido). **No se copian a `packs\`**: viven en `packs-prueba/` y `medir.ps1 -Que descartes` los copia temporalmente o los valida en sitio.

Pruebas del contrato:
- `src-tauri/tests/packs_validacion.rs` — **nuevo** (`cargo test`): un caso por `PK-01…PK-10`, prioridad usuario, `cada_max_s < cada_min_s`, `frames>1` con duración 0, `veces<=0`, `pivote` fuera de rango recortado, `personalidad` por defecto, `id` inválido, acción `speak` ignorada. **Validación pura, sin ventanas.**
- (alternativa si se decide TS) `src/packs.test.ts` — solo si la validación también se usa en el frontend; evitar duplicar la fuente de verdad (duda #6 del índice).

## Contratos, tipos y esquemas que deja escritos

### Rust (`packs.rs`) — veredictos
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
Misma forma que `src/tipos.ts` del lote 1. Reglas §8.1 implementadas: `schema_version: 1`; >1 avisa y no
sobrescribe; `instancias` 0–10 (exceso se recorta con aviso); `id` vacío/duplicado → uuid nuevo; `nombre`
≤40 o `null`; `personaje` inexistente → fila a `instancias_huerfanas`; `tamano_cm` 5–20 entero (recorte);
`proporcion_alto` 0,05–0,95 (fuera → recalcular desde cm); `ritmo` ∈ {lento, normal, rapido}, otro →
normal; `opacidad` 0,3–1,0 paso 0,05 (recorte); `siempre_encima` booleano o `true`; conservar campos
desconocidos en la raíz y en cada instancia (Q-05).

### Conversión (Rust `instancias.rs`, pura y testeable)
`px_visibles = proporcion_alto × alto_util_px`; `cm = px_visibles × 2.54 / 96`; tope de cm
`min(20, 0.70 × alto_util_px × 2.54 / 96)`; ancho = `alto × base / alto_nativo`. `alto_util` = área de
trabajo del monitor en píxeles lógicos (sin barra de tareas; escala del SO aplicada una vez).

### IPC (§9.4) — todas las firmas quedan implementadas en este lote
Entradas/salidas tal cual la tabla del §9.4; `get_estado` devuelve `{ config, packs_validos, packs_descartados, avisos }`;
`set_tamano_cm` devuelve `{ tamano_cm, proporcion_alto }`; `set_arranque` se implementa en lote 3.

## Puerta de salida (terminado cuando)

1. **hp-auto:** `grep -rn "PK-" src-tauri/src/packs*.rs` cubre los 10 códigos; `grep -n "requestAnimationFrame" -r src/` vacío; `npm run build` sin errores; `wc -l` de cada `.rs`/`.ts` ≤ 400 (PT-38).
2. **pc-auto (cargo test):** `cargo test` en `src-tauri/` → la batería de `packs_validacion` pasa (CA-005-11).
3. **pc (humo):** `npm run tauri dev`; `powershell -File .\tools\medir.ps1 -Que validar-packs` → `bugs-bunny` válido, 0 descartados (CA-005-1).
4. **pc:** copiar `packs-prueba/*` a `%APPDATA%\CompanionPets\packs\` → `-Que descartes` imprime una línea por `PK-*` con texto §11.3 (CA-005-5, CA-005-6, CA-005-8); `-Que packs` / `-Que catalogo` (CA-005-2, CA-005-3, CA-005-9; `medir.ps1` debe implementar ya estas ramas en este lote).
5. **pc:** `-Que clic-fondo`, `-Que clic-cuerpo`, `-Que clic-vs-arrastre`, `-Que arrastre -Dx 200 -Dy 120`, `-Que posiciones`, `-Que foco`, `-Que zorder -Instancia <id>`, `-Que zorder -Solapadas 3`; doble lanzamiento → `(Get-Process -Name CompanionPets).Count` = 1 (CA-001-2…CA-001-13).
6. **pc:** crear 2 instancias de `bugs-bunny`, quitar la del medio; JSON con valores intactos de las demás (CA-003-6); 11.ª rechazada (CA-003-5).

> **Todo el punto 2–6 es pc-only o requiere Windows**; en hp se registra «sin verificar en hp» salvo el 1.

## Dudas del lote (no bloquean)

- D5 (índice): runner único de tests. Recomendación: Rust `cargo test` como fuente de verdad de la
  validación; `npm run test` solo si hay copia TS. Anotar el elegido en README.
- Posición libre al alta (RF-009): «que no tape exactamente a otra» — implementación: desplazar 40 px en
  diagonal desde el centro hasta encontrar un hueco (tope 10 intentos; luego aceptar).
- Hit-test: `set_ignore_cursor_events(true)` es de ventana completa; para click-through por píxel se
  alterna en `mousemove` (frontend → Rust) con la máscara alfa, o se usa `window.set_ignore_cursor_events`
  con regiones si Tauri 2 lo permite. Documentar el mecanismo elegido en `ventana.rs` (comentario de una línea).
- Multi-monitor DPI distinto (PT-24) queda manual/sin verificar si no hay dos pantallas.

## Handoff (se rellena al cerrar el lote)

- Hecho:
- Archivos tocados:
- Falta:
