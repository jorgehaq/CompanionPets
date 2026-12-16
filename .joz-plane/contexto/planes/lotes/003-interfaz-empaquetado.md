# Lote 003 — Interfaz, animación, empaquetado y medición

> Orden: **3 de 3**. Sobre el lote 2 (catálogo + ventana + IPC + config): el **motor de acciones**
> (ficha 002), el **panel ⋮ de 7 controles y la bandeja global** con tema oscuro medido (ficha 003),
> y el **empaquetado, arranque con Windows, README y `tools\medir.ps1` completo** (ficha 004).
> Es el lote que cierra la cadena y deja medir RAM/CPU/contraste en pc.

## Qué fichas cubre

| Ficha | Qué entra |
|---|---|
| **002** | Motor de acciones genéricas: acción base siempre; `puntual` con temporizador aleatorio en `[cada_min_s, cada_max_s]` × factor de `ritmo`; `veces` repeticiones; vuelta a base; `loop` no-base en marcha mientras la instancia está en base; frames por CSS `steps()` (sin `requestAnimationFrame`); respiración CSS con `amplitud_px`/`periodo_s`; «reducir animaciones» desactiva solo la respiración; cambio de ritmo cancela y reprograma solo esa instancia; cambio de personaje reinicia; quitar cancela todo. |
| **003** | Panel ⋮ de 7 controles (nombre, personaje, tamaño cm con presets 5·10·20 + slider, ritmo segmentado, opacidad, siempre encima, quitar con confirmación en el panel); bandeja con exactamente 3 entradas (Añadir mascota, Arrancar con Windows, Salir) y sus avisos; tema oscuro completo con contraste medido; foco/teclado (`Tab`, `Esc`). |
| **004** | `npm run tauri build` release, `.exe` 5–10 MB, `.msi` + NSIS, `packs\` junto al `.exe`, arranque con Windows vía HKCU `Run` reversible y reconciliado con el SO, README con SmartScreen/desinstalación/packs, `tools\medir.ps1` con todos los `-Que` implementados, medición RAM 0/1/10 y CPU ≤ 3 %. |
| **001** (cierre) | Verificación en pc de los CA de ventana; ajuste de umbrales PT-23 si hace falta. |

## Archivos que crea o modifica (rutas reales)

Web:
- `src/animacion.ts` — **nuevo**: `class MotorAnimacion` por instancia (`construir(manifest, contenedor, ritmo, reducido)`, `setRitmo`, `cambiarPersonaje(manifest)`, `setReducido`, `estado`, `destruir`), temporizadores con `setTimeout` aleatorio; `FACTOR_RITMO = { lento: 2, normal: 1, rapido: 0.5 }` (decisión #14); nada de `requestAnimationFrame`.
- `src/animacion-frames.ts` — **nuevo** (si hace falta partir): avance de frames con CSS `@keyframes` + `steps(frames)` y `animation-duration: frames × duracion_frame_ms`.
- `src/panel.ts` — **nuevo**: pinta el panel ⋮ (7 controles), estados normal/hover/activo/foco/deshabilitado/error, confirmación interna de «Quitar», `Tab`/`Esc`, anuncia cm como texto; manda intención por IPC y pinta el valor devuelto; ningún ajuste global.
- `src/panel.html` — **nuevo** solo si el panel va en su propia ventana/webview; si va dentro de la misma página, no se crea.
- `src/tema.css` — **amplía**: tokens completos RNF-TEMA y scrollbar, estados con texto/icono además de color.
- `src/estilos.css` — integra `tema.css`; `opacity` solo sobre el sprite (no sobre el panel); `@media (prefers-reduced-motion: reduce)` + flag de Windows para respiración.
- `src/eventos.ts` — **nuevo**: registra eventos de animación por instancia (contadores `data-eventos`/IPC) para `medir.ps1 -Que eventos`.

Rust:
- `src-tauri/src/bandeja.rs` — amplía: menú `Añadir mascota` (submenú con packs válidos, deshabilitado con motivo a 10), `Arrancar con Windows` (check), `Salir`; avisos (packs descartados, acciones ignoradas, techo, huérfanas, error de escritura) fuera del menú contado (notificación/tooltip o dentro de «Añadir mascota») para no romper CA-003-9.
- `src-tauri/src/arranque.rs` — **nuevo**: alta/baja en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (crate `winreg`), reconciliación con el SO al arrancar, `set_arranque` devuelve estado real; fallo → revierte y avisa.
- `src-tauri/src/comandos.rs` — cierra `set_arranque`; `abrir_panel`/`cerrar_panel` llaman `ventana::redimensionar_para_panel`.
- `src-tauri/src/ventana.rs` — `set_opacidad` solo sobre la capa del sprite; `set_always_on_top`; redimensionado con panel.

Empaquetado y docs:
- `src-tauri/tauri.conf.json` — confirma `bundle.targets: ["msi","nsis"]`, `bundle.resources: ["../packs/**"]`, iconos; `productName: "CompanionPets"`.
- `package.json` — `postbuild`/script que copie `packs\` a `target\release\packs` si Tauri 2 no lo deja (duda #7 del índice); `test` (runner fijado).
- `README.md` — **amplía**: requisitos pc (Node 22 LTS, Rust msvc, VS Build Tools 2022), comandos, instalación por usuario, aviso SmartScreen («Más información ▸ Ejecutar de todas formas», R-03), antivirus, desinstalación conserva `config.json` y packs de usuario, `.exe` movido sin `packs\`, límites (pantalla completa R-05), cero red.
- `tools/medir.ps1` — **completa** las ramas pendientes: `eventos`, `respiracion`, `sprites`, `panel` (7 controles con etiqueta), `bandeja` (3 entradas), `clic-fondo`, `clic-cuerpo`, `arrastre`, `clic-vs-arrastre`, `zorder`, `alpha`, `alto`, `contraste` (WCAG con luminancia relativa, `solo-color=0`), `red` (`Get-NetTCPConnection` por PID e hijos WebView2), `ram` (suma `WorkingSet64` de `CompanionPets*` + hijos WebView2, `-Mascotas 0|1|10`, `-Horas`), `cpu`, `descartes`/`catalogo`/`validar-packs`/`packs` (afinadas), `sprites` (lee PNG con .NET `System.Drawing`: ancho = ancho_pose×frames, alto igual, esquina alfa 0), `instancias`, `posiciones`, `rect`, `pixel`, `foco`.

## Contratos, tipos y esquemas que deja escritos

### Motor de acciones (`src/animacion.ts`)
```ts
export const FACTOR_RITMO: Record<Ritmo, number> = { lento: 2, normal: 1, rapido: 0.5 };

export interface EstadoAnimacion {
  accionActual: string;          // id de la acción en curso (la base si nada más corre)
  eventos: Record<string, number>; // contadores para medir.ps1 -Que eventos
  respiracion: boolean;          // false si «reducir animaciones»
}
export class MotorAnimacion {
  constructor(manifest: PackManifest, raiz: HTMLElement, ritmo: Ritmo, reducido: boolean);
  setRitmo(ritmo: Ritmo): void;              // cancela y reprograma SOLO esa instancia
  cambiarPersonaje(m: PackManifest): void;   // descarta acción en curso y reprograma
  setReducido(activo: boolean): void;
  estado(): EstadoAnimacion;
  destruir(): void;                          // cancela todos los temporizadores y animaciones CSS
}
```
Reglas: disparo = `uniforme(min, max) * FACTOR_RITMO[ritmo]` segundos; duración por frame **no** se escala;
`veces` repeticiones; al terminar vuelve a la base y reprograma; `loop` no-base queda en marcha simultánea
mientras la instancia está en base; ignora acciones con `es_puntual == false` en el temporizador;
`document.hidden`/suspensión → al volver reprograma (no acumula atrasos).

### Panel (`src/panel.ts`)
```ts
export interface ControlPanel { id: "nombre"|"personaje"|"tamano_cm"|"ritmo"|"opacidad"|"siempre_encima"|"quitar"; etiqueta: string; }
export const CONTROLES_PANEL: ControlPanel[] = [/* orden §9.2, exactamente 7 */];
```
Cada cambio → IPC → pintar valor devuelto; error de guardado → texto en `--error` y rol/aria + icono;
«Quitar» → confirmación dentro del panel (dos botones: «Quitar» / «Cancelar»); `Esc` cierra y devuelve foco.

### Bandeja (`bandeja.rs`)
Tres `MenuItem`: «Añadir mascota» (submenú de packs válidos; `enabled=false` a 10 con `text` que diga el
motivo), «Arrancar con Windows» (`CheckMenuItem`), «Salir». Avisos → items no clicables o globo/menú «Avisos»
fuera del menú contado; **si se añade un 4.º ítem de menú, CA-003-9 falla**.

### Arranque (`arranque.rs`)
```rust
pub fn leer_so() -> bool;                     // consulta HKCU Run
pub fn aplicar(activar: bool) -> Result<bool, String>;  // borra la entrada al desactivar
```
Nombre del valor: `CompanionPets`, datos = ruta del `.exe` actual entre comillas. Al arrancar,
`config.arranque_con_windows` se reconcilia con `leer_so()`.

### `tools/medir.ps1` — interfaz
`param([ValidateSet("pixel","rect","clic-fondo","clic-cuerpo","arrastre","clic-vs-arrastre","posiciones","zorder","foco","panel","bandeja","alto","alpha","contraste","ram","cpu","red","eventos","respiracion","sprites","validar-packs","packs","descartes","catalogo","instancias")] [string]$Que, [string]$Instancia, [string]$Ventana, [string]$Punto, [int]$Dx, [int]$Dy, [int]$Mascotas, [int]$Segundos, [int]$Minutos, [int]$Horas, [string]$Pack, [string]$Id, [switch]$Acciones, [switch]$Solapadas, [switch]$Panel)`
Salida siempre en texto plano con las cifras y palabras que exige cada CA («IGUAL», «Δx 200», «instancia
inexistente», «respiración: desactivada», «solo-color=0»…).

## Puerta de salida (terminado cuando)

1. **hp-auto:** `npm run build` sin errores; `grep -rn "requestAnimationFrame" src/` vacío (CA-002-8);
   `grep -c "SmartScreen" README.md` ≥ 1 (CA-004-11); `grep -n "CompanionPets" src-tauri/tauri.conf.json
   package.json` y sin `BugsBunnyPet` (CA-004-12); `wc -l` ≤ 400 en todos los `.rs`/`.ts` (PT-38);
   `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` verde (CA-005-11); `node -e` del manifest →
   `D17 OK` (CA-002-1).
2. **hp-vista:** `npm run dev -- --port <p> --host 0.0.0.0` sirve la primera pantalla con panel y animación
   en modo demo (sigue viva la vista previa del lote 1).
3. **pc-only build (sin verificar en hp · pendiente en pc):** `npm run tauri build` →
   `CompanionPets.exe` (CA-004-1), 5–10 MB (CA-004-2), `bundle\msi` + NSIS (CA-004-3),
   `target\release\packs\bugs-bunny` (CA-004-4).
4. **pc-only medición (pendiente en pc):** `-Que contraste` (CA-003-14), `-Que foco` (CA-003-15),
   `-Que panel` (CA-003-8/16/17), `-Que bandeja` (CA-003-9), `-Que alto` 10 cm→378±2 (CA-003-10), `-Que alpha`
   (CA-003-12/PT-39), `-Que sprites` (CA-002-10), `-Que eventos` (CA-002-4/5/11), `-Que respiracion`
   (CA-002-7), `-Que ram -Mascotas 0|1|10` (CA-004-7 + terna en §7 del SDD), `Get-Counter` 60 s ≤ 3 %
   (CA-002-9/CA-004-8), `-Que red -Minutos 5` (CA-004-6), HKCU Run activar/desactivar (CA-004-5).
5. **pc manual (pendiente en pc):** PT-05(b) parpadeos/zanahorias (CA-002-2/3), PT-19 reinicio de sesión,
   PT-21 SmartScreen, PT-22 desinstalar, PT-23 umbrales, PT-24 multi-monitor, PT-31 `.exe` movido,
   CA-005-10 burro sin cambios de código, CA-003-2/3/4/13 persistencia/atomicidad/corrupto,
   CA-001-7/8/9 posición/monitor, CA-004-9 8 h.
6. **Cierre:** terna de RAM de PT-11 escrita en §7 del SDD con fecha y pantalla; deudas con error literal
   anotadas para `pruebas`.

> Puntos 3–6 son **pc-only**; en hp solo corren 1 y 2.

## Dudas del lote (no bloquean)

- Factor de `ritmo` (`lento 2×`, `rapido 0.5×`) decidido en el índice (#14), no fijado por el SDD.
- Avisos de la bandeja sin romper CA-003-9 (3 entradas exactas): fuera del menú de 3 ítems.
- `set_nombre` no está en la tabla §9.4 del SDD pero Q-10 pide `nombre` editable en el ⋮: comando adicional.
- Copia de `packs\` a `target\release\packs` (duda #7 del índice).
- Vista previa Vite (`vista` en `.joz-plane/config.json`), duda #12 del índice.

## Estado

- Hecho: lote 003 implementado en hp. HP-auto verde: `npm run build` (tsc + vite) sin errores; `grep -rn "requestAnimationFrame" src/` vacío (CA-002-8); `grep -c "SmartScreen" README.md` = 2 (CA-004-11); `grep -n "CompanionPets" src-tauri/tauri.conf.json package.json` con coincidencias y sin `BugsBunnyPet` (CA-004-12); `wc -l` ≤ 400 en todo `.ts`/`.rs` (máx. 393); `npm run test -- packs` → `cargo test -p packs-core` verde; `node -e` D17 → `D17 OK` (CA-002-1); `npm run dev -- --port 5199 --host 0.0.0.0` sirve `/` 200 y en navegador (Playwright headless) el panel muestra los 7 controles en orden §9.2 con etiqueta y «10 cm» como texto, `Esc` cierra y quita la confirmación, quitar con confirmación borra la mascota, opacidad 0,35 solo sobre el sprite (panel 1,0), cambio de personaje a burro recarga el sprite, ritmo rápido sube parpadeos/zanahorias, `prefers-reduced-motion` deja `data-respiracion=off` y sigue animando las acciones (CA-002-7 en demo), eventos en `data-eventos`.
- Archivos tocados: `src/animacion.ts`, `src/animacion-frames.ts`, `src/eventos.ts`, `src/panel.ts`, `src/panel-ui.ts`, `src/panel-tipos.ts`, `src/demo.ts`, `src/main.ts`, `src/estilos.css`, `src-tauri/src/bandeja.rs`, `src-tauri/src/arranque.rs` (nuevo), `src-tauri/src/runtime.rs` (nuevo), `src-tauri/src/comandos.rs`, `src-tauri/src/ventana.rs`, `src-tauri/src/main.rs`, `src-tauri/Cargo.toml`, `package.json`, `scripts/copiar-packs.mjs` (nuevo), `tools/medir.ps1`, `README.md`.
- Contratos expuestos: Web — `MotorAnimacion(manifest, raiz, ritmo, reducido, {resolverUrl, alEvento})` con `setRitmo/cambiarPersonaje/setTamano/setReducido/estado/destruir` y `FACTOR_RITMO = {lento:2, normal:1, rapido:0.5}`; `crearRegistroEventos(raiz)` (`data-eventos`); `crearPanel(host, op)` con `CONTROLES_PANEL` (7 en orden §9.2), `estado()`, `abrir/cerrar/actualizar`. Rust — `arranque::{leer_so, aplicar, VALOR, CLAVE_RUN}`; `runtime::{RuntimeArchivo, InstanciaRuntime, PanelRuntime, BandejaRuntime, ruta_runtime, escribir, desde_datos}` en `%APPDATA%\CompanionPets\runtime.json`; IPC nuevos `set_arranque(activar) -> bool` (estado real, `rename_all = "snake_case"` en `set_tamano_cm`) e `informar_runtime(id, datos)`; `bandeja::{instalar, refrescar}` con 3 entradas exactas («Añadir mascota» submenú de packs, «Arrancar con Windows» check, «Salir») y avisos en tooltip + runtime; `ventana::{alto_ventana, rects_runtime, PANEL_ALTO=522}` (la ventana crece hacia arriba al abrir el panel). `tools/medir.ps1` con las 25 ramas implementadas; lee `config.json` + `runtime.json` + ventanas (user32) y los tokens de `src/tema.css`.
- Falta: **pc-only sin verificar en hp**: `npm run tauri build` (CA-004-1..4; el cascarón Rust no compila en hp: sin WebKitGTK/pkg-config; `runtime.rs`/`arranque.rs` sí compilaron aparte con `cargo check --offline`), todas las ramas de `medir.ps1` (sin PowerShell en hp), HKCU `Run` (CA-004-5), RAM/CPU/red (CA-004-6..9), y los manuales (PT-05b, PT-19, PT-21, PT-22, PT-23, PT-24, PT-31) y la terna de PT-11 en §7 del SDD. Riesgo a mirar en pc: la ventana del panel anclado arriba (`y_ventana`) y el hit-test cuando el panel abierto es más alto que el dibujo (`.panel` `position: fixed; top: 8px; right: 8px` dentro de `.ventana-instancia`).
