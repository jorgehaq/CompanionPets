# 025 — Informe de la maratón de pruebas y parches

**Fecha:** 2026-12-15 · **Nodo:** hp · **Plan:** `021-implementar-companionpets-en-pc-ejecuta` · paso `pruebas`
**Carpeta:** `/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny`

## 1. Veredicto en una línea

El código existe y **todo lo que corre en hp sale en verde** (build, 25 tests de `packs-core`, 18 tests
puros de `config`/`instancias`/`runtime`/`arranque`, estáticos, catálogo de packs, y la vista demo medida en
navegador con un medidor único). Se encontró y parcheó **un fallo real** del modo demo (parpadeo cada 240 ms).
Los **65 CA tienen su parte pc-only en deuda** con error literal: hp no tiene WebKitGTK/pkg-config ni
PowerShell, y pc no tiene `cargo` ni la carpeta del proyecto. No se maquilló ningún verde.

## 2. Entorno (sonda de esta sesión, literal)

| Nodo | Hay | Falta (error literal) |
|---|---|---|
| hp | Node 20.20.2, npm, Vite 6.4.6, `~/.cargo/bin/cargo 1.100.0`, Playwright (cache npx) | `cargo check --offline --manifest-path src-tauri/Cargo.toml` → `error: failed to run custom build command for 'gobject-sys v0.22.9'` / `The pkg-config command could not be found.`; `command -v pwsh` → vacío; `pkg-config` no instalado (rc=127) |
| pc (`ssh pc`) | Node v24.18.1 | PowerShell: `Get-Command : The term 'cargo' is not recognized as the name of a cmdlet…`; `Test-Path 'C:\Users\jorge\Documents\PJ\companion-pets'` → `False` |

## 3. Fallos encontrados y parches (bucle cerrado)

### R-1 · Modo demo: `parpadeo` y `zanahoria` corrían como `loop` continuo (parcheado)

- **Síntoma:** en la vista demo (Vite, sin Tauri) el contador `data-eventos` subía `parpadeo` ~1 cada 100 ms
  (medido: `{"parpadeo":4,"orejas":1}` en 0,5 s tras cambiar de personaje; 55 parpadeos en 12 s en ritmo
  `normal`; `ritmo=rapido` y `lento` daban exactamente lo mismo).
- **Causa:** `MotorAnimacion` (`src/animacion.ts`) decidía las acciones puntuales con `accion.es_puntual`, un
  campo que **solo añade `packs-core`** al validar. En demo el manifest se importa crudo con
  `import bugs from "../packs/bugs-bunny/manifest.json"` (`src/demo.ts`), sin `es_puntual`; el motor las tomaba
  por `loop` (capa superpuesta que anima `frames × duracion_frame_ms` y no para: 2×120 ms = 240 ms).
- **Arreglo:** `esAccionPuntual(accion)` en `src/animacion.ts` deriva la puntualidad igual que `packs-core`
  (`tipo === "puntual"` y ambos rangos presentes) cuando el flag no viene; los tres puntos de decisión usan
  esa función. En Tauri el campo de `packs-core` sigue mandando.
- **Verificación (esta sesión, Playwright headless contra `npm run dev`):**
  - Antes: `/tmp/dbg.mjs` → `delays: [240, 1600, 240, …]` (parpadeo cada 240 ms).
  - Después: `node scripts/medir-ui.mjs --url http://127.0.0.1:5399/ --solo verificacion` →
    `{"parpadeos_2s_normal":0,"ok":true,"controles":7,"errores":[]}`.
  - `--solo ritmo` (4 s cada uno): `rapido {"parpadeo":1}`, `normal {"parpadeo":1}`, `lento {}`; con la
    medición previa de 12 s: `normal` 55→ pasó a 1 parpadeo/3–7 s; en el tráfico de 4 s de `normal` la
    ventana aleatoria de 3–7 s puede caer sin disparo (documentado en el propio informe como medición corta).
- **Archivo:** `src/animacion.ts` (332 líneas, ≤ 400).

### R-2 · Sin fallos de compilación ni de tests

`npm run build` (`tsc --noEmit && vite build`) rc=0; `npm run test -- packs` (25 tests `packs-core`) rc=0;
`npm run test:pure` (18 tests unitarios Rust de módulos puros) rc=0; catálogo de packs da los códigos
`PK-01…PK-10` esperados; estáticos (CA-002-8, CA-004-11/12, CA-001-12 static, PT-38) verdes.

### R-3 · Sin herramienta única de navegador (añadida)

No existía un medidor único para la vista demo en hp; las sesiones 023/024 usaban scripts sueltos en `/tmp`.
Se creó **`scripts/medir-ui.mjs`** (registrado en `package.json` como `medir-ui`), que levanta Vite si no se
pasa `--url`, corre Playwright headless y mide panel, foco, contraste, opacidad, `prefers-reduced-motion`,
ritmo y la regresión R-1, imprimiendo solo cifras.

### R-4 · Los tests Rust de los módulos puros no se podían correr en hp (añadido runner)

`cargo test -p packs-core` no incluía `config.rs`, `config_validacion.rs`, `instancias.rs`, `runtime.rs` ni
`arranque.rs`; el cascarón Tauri completo no compila en hp (sin pkg-config/WebKitGTK). Se creó
**`scripts/test-pure.mjs`** (`npm run test:pure`), que copia esos cinco módulos puros a un crate temporal con
`serde`/`serde_json`/`uuid`/`dirs` y corre `cargo test --offline`: **18 passed; 0 failed** (config 5,
config_validacion 5, instancias 8).

## 4. Suites y criterios — resultado de esta sesión (comando → salida literal)

### 4.1 Verde en hp (con prueba en esta sesión)

| Check | Comando | Salida |
|---|---|---|
| Build (typecheck + Vite) | `npm run build` | `✓ built in 820ms` · rc=0 |
| Tests packs (CA-005-11) | `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` | `test result: ok. 21 passed; 0 failed` · `4 passed; 0 failed` (descubrimiento) · rc=0 |
| Tests Rust puros | `npm run test:pure` | `test result: ok. 18 passed; 0 failed` · rc=0 |
| CA-005-1 (parte hp) | `node -e "…m.id!=='bugs-bunny'…"` | `bugs-bunny valido` rc=0 |
| CA-002-1 (D17) | `node -e "…D17 OK…"` | `D17 OK` rc=0 |
| CA-002-8 | `grep -rn "requestAnimationFrame" src/` | sin líneas (rc=1) |
| CA-004-11 | `grep -c "SmartScreen" README.md` | `2` |
| CA-004-12 | `grep -n "CompanionPets" src-tauri/tauri.conf.json package.json` y `grep -rn "BugsBunnyPet" …` | 3 líneas `CompanionPets`; `BugsBunnyPet` rc=1 (sin restos) |
| CA-001-12 (static hp) | `grep -n "single_instance\|single-instance" src-tauri/Cargo.toml src-tauri/src/main.rs` | `Cargo.toml:22` + `main.rs:21` |
| PT-38 (~400 líneas) | `find src src-tauri/src -type f \( -name '*.ts' -o -name '*.rs' \) -exec wc -l {} + \| awk '$1>400 && $2!="total"'` | sin líneas (máx. 393 en `src-tauri/src/config.rs`; `tests/` de packs-core: 383) |
| Catálogo de packs (equivalente hp de CA-005-3/5/8/9, PT-32/33) | `src-tauri/target/debug/examples/catalogo packs packs-prueba/<caso>` | cada caso da su código: `PK-01…PK-10`; `pk-06-duplicado` → usuario gana `bugs-bunny:usuario` y aviso `PK-06`; `pk-10-speak` → pack válido, aviso `PK-10 personaje Bugs Bunny: acción hablar ignorada (tipo speak desconocido)`; `packs` solo → `bugs-bunny, shrek-donkey` sin descartados |
| Sprites (equivalente hp de CA-002-10) | script node que lee IHDR/IDAT | `bugs-bunny`: 260×480, 520×480, 2080×480, alto único 480, esquina alfa 0; `shrek-donkey`: 300/900/1200/1200×480, alto 480, alfa 0 |
| Reproducibilidad de sprites | `node scripts/generar-sprites.mjs` en copia temporal + `cmp` | 8/8 `IGUAL` (identidad byte a byte) |
| Índice (CA §2.8) | `grep -oE 'CA-[0-9]{3}-[0-9]+' … \| sort -u \| wc -l` · `ls lots/*.md \| wc -l` | `65` · `3` |
| Vista previa viva | `curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:5399/` | `200` |

### 4.2 Medidas de la vista demo en navegador (hp-browser, no sustituyen `medir.ps1`)

`node scripts/medir-ui.mjs --url http://127.0.0.1:5399/ --solo todo` → `errores: []`

- **Panel (equivalente demo de CA-003-8/16):** `panelVisible: true`; 7 controles en orden §9.2
  (`nombre, personaje, tamano_cm, ritmo, opacidad, siempre_encima, quitar`); etiquetas `Nombre, Personaje,
  Tamaño, Ritmo, Opacidad, Siempre encima, Quitar esta mascota`; `tamanoTexto: "10 cm"`; `Esc` → `panelTrasEsc:
  false`, `focoTrasEsc: "cuerpo"`.
- **Foco (equivalente demo de CA-003-15):** Tab recorre los controles; todos con
  `outline: solid rgb(245, 197, 66)` (anillo `--acento`).
- **Contraste (equivalente demo de CA-003-14):** 10 pares medidos (`getComputedStyle`), mínimo **6.14:1**
  (`.panel-peligro` `--error` sobre `--superficie`); texto normal ≥ 4,5:1; `solo-color`: los estados llevan
  texto/símbolo (`Activado/Desactivado`, `✓`, `●/○`).
- **Opacidad (equivalente demo de CA-003-12/PT-39):** `{"sprite":"0.35","panel":"1"}`.
- **Reducir animaciones (equivalente demo de CA-002-7):** `emulateMedia reducedMotion: reduce` →
  `{"respiracion":"off","animacion":"none"}`; `no-preference` → `{"respiracion":"on","animacion":"respirar"}`.
  Con `reduce`, 8 s de observación: `ev1: {"parpadeo":1}` (sigue parpadeando; solo se apaga la respiración).
- **Ritmo (equivalente demo de CA-002-4):** 4 s por ritmo → `rapido {"parpadeo":1}`, `normal {"parpadeo":1}`,
  `lento {}`; la ventana de 3–7 s de `normal` puede no caer en 4 s (medición de 12 s previa al parche sirvió
  para detectar R-1). El valor exacto por instancia se verifica en pc con `medir.ps1 -Que eventos`.

### 4.3 Deuda pc-only (con error literal de esta sesión)

Los **65 CA** tienen su verificación pc-only (o manual) pendiente. Error literal común de entorno:
`error: failed to run custom build command for 'gobject-sys v0.22.9'` / `The pkg-config command could not be
found.` (hp) y `The term 'cargo' is not recognized…` / `Test-Path … companion-pets` → `False` (pc);
`pwsh`: no instalado en hp, así que `tools/medir.ps1` no se puede ejecutar aquí.

| Ficha | CA en deuda pc-only | Cómo se comprueba cuando pc tenga proyecto + toolchain |
|---|---|---|
| 001 (14) | CA-001-1…14 (excepto la parte static de CA-001-12, verde en hp) | `medir.ps1 -Que pixel/rect/clic-*/arrastre/posiciones/zorder/foco`, `(Get-Process).Count=1`, `Get-Process` vacío |
| 002 (11) | CA-002-2/3 (manual), CA-002-4/5/6/7/9/10/11 (`medir.ps1 -Que eventos/respiracion/sprites`, `Get-Counter`) | CA-002-1 y CA-002-8 verdes en hp; CA-002-10 y CA-002-11 tienen equivalente hp |
| 003 (17) | CA-003-1…17 | `config.json` en `%APPDATA%`, `medir.ps1 -Que panel/bandeja/alto/alpha/contraste/foco`, `Get-Item LastWriteTime`, `.bak-*` |
| 004 (12) | CA-004-1…10 (CA-004-5/9/10 manual/8 h) | `npm run tauri build`, `.exe` 5–10 MB, `bundle/msi`+NSIS, `target/release/packs`, HKCU `Run`, `-Que red/ram`, `Get-Counter` |
| 005 (11) | CA-005-2/3/4/5/6/7/8/9/10 pc; CA-005-1 y 11 tienen parte hp verde; CA-005-4/7/9/10 manual | copiar packs de prueba a `%APPDATA%\CompanionPets\packs\`, `medir.ps1 -Que packs/descartes/catalogo/eventos` |

**Manual (nunca verde desde hp):** CA-002-2/3, CA-001-6/PT-23, CA-001-8/9, CA-004-5/PT-19, CA-004-10/PT-22,
CA-004-9 (8 h), CA-002-7 (a ojo), CA-005-10 y partes visuales de CA-005-4/7/9, CA-003-2/3/8/9/13/15/16/17.

## 5. Plan de parches corto (lo ejecutado)

1. Medir la demo en navegador y aislar el doble disparo de `parpadeo` → `esAccionPuntual` en `src/animacion.ts`.
2. Re-medir: `medir-ui.mjs` `--solo verificacion` (`ok:true`) y `--solo todo` (`errores:[]`).
3. Añadir `scripts/medir-ui.mjs` (medidor único de navegador) y `scripts/test-pure.mjs` (tests puros Rust en hp);
   registrar `medir-ui` y `test:pure` en `package.json`.
4. Re-correr build, `npm run test -- packs`, `npm run test:pure` y estáticos → todo verde.
5. No tocar nada de pc-only: queda como deuda con el error literal de §3/§4.3 para `cierre`.

## 6. Archivos tocados en esta tarea

- `src/animacion.ts` — `esAccionPuntual` + uso en los 3 puntos de decisión (R-1).
- `scripts/medir-ui.mjs` — **nuevo**, medidor único de la vista demo en navegador (Playwright headless).
- `scripts/test-pure.mjs` — **nuevo**, corre en hp los tests unitarios de los módulos Rust puros.
- `package.json` — scripts `medir-ui` y `test:pure`.
- `.joz-plane/contexto/planes/025-informe-pruebas.md` — este informe.

## 7. Handoff para `cierre`

- **Hecho:** suite hp verde (`npm run build`, `npm run test -- packs` 25/25, `npm run test:pure` 18/18, estáticos,
  catálogo, sprites, vista demo medida); R-1 parcheado y verificado; informe escrito.
- **Falta (sólo pc):** clonar/sincronizar el repo en `C:\Users\jorge\Documents\PJ\companion-pets\` e instalar
  Node 22 LTS + Rust `msvc` + VS Build Tools 2022; luego correr `npm run tauri build` y las ramas de
  `tools\medir.ps1` y los manuales. Hasta entonces, todo lo pc-only sigue **deuda**, no verde.
- **Nota para `cierre`:** la deuda pc-only es la misma brecha del índice (#11): no debe maquillarse; anotar el
  error literal del entorno (`pkg-config`/`gobject-sys` en hp, `cargo` y proyecto ausentes en pc).
