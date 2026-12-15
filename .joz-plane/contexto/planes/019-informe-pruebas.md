# 020 — Informe de la maratón de pruebas (`pruebas`, plan `018-implementar-companionpets-motor-de-masc`)

**Fecha:** 2026-12-15 · **Nodo:** hp · **Carpeta:** `/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny`

## 1. Veredicto en una línea

**Bloqueado: no hay código que probar.** El plan `018` tiene 3 pasos (`preparar`, `implementar`,
`pruebas`) y se omitió `implementar`: el repo solo tiene documentación (`.joz-plane/`, `CLAUDE.md`,
`.gitignore`). Ningún CA del índice puede quedar en verde; los 65 quedan como **deuda** con su error
literal de esta sesión. No se maquilló ninguna prueba ni se escribió código de la app en este paso.

## 2. Evidencia recogida (literal, esta sesión)

| # | Comando | Resultado literal |
|---|---|---|
| 1 | `ls src src-tauri packs tools package.json README.md` | `ls: cannot access 'src': No such file or directory` (y los cinco siguientes, igual) |
| 2 | `npm run build` | `npm error code ENOENT` … `Could not read package.json: … open '…/package.json'` |
| 3 | `npm run test` | `npm error code ENOENT` … `Could not read package.json` |
| 4 | `cd src-tauri && cargo test` | sin salida: `src-tauri` no existe (y `command -v cargo` → exit 1) |
| 5 | `grep -rn "requestAnimationFrame" src/` | `ugrep: warning: src/: No such file or directory` |
| 6 | `jq '.acciones' packs/bugs-bunny/manifest.json` | `jq: error: Could not open file packs/bugs-bunny/manifest.json: No such file or directory` |
| 7 | `find src src-tauri -type f \( -name '*.ts' -o -name '*.rs' \)` | `bfs: error: src: No such file or directory` |
| 8 | `grep -c "SmartScreen" README.md` | `ugrep: warning: README.md: No such file or directory` |
| 9 | `grep -n "CompanionPets" src-tauri/tauri.conf.json package.json` | `ugrep: warning: … No such file or directory` (ambos) |
| 10 | `jq '.scripts' package.json` | `jq: error: Could not open file package.json: No such file or directory` |
| 11 | `ssh pc` → `Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'` | `Set-Location : Cannot find path 'C:\Users\jorge\Documents\PJ\companion-pets' because it does not exist.` |
| 12 | `ssh pc` → `Get-ChildItem 'C:\Users\jorge\Documents\PJ' -Recurse -Depth 5 -Include tauri.conf.json,package.json` | sin salida (no hay proyecto CompanionPets en pc) |
| 13 | `git ls-tree --name-only HEAD` | `.gitignore` · `.joz-plane` · `CLAUDE.md` |
| 14 | `git log --oneline` (últimos) | `72b16e0 chore(joz): 018 Índice y lotes` · `1fcfef3 chore(joz): punto de partida del plan 018…`; no existe commit de `implementar` |
| 15 | `git ls-remote --heads origin` | solo `dev` en `6009efd`; `main` local vacía |

## 3. Causa raíz (agrupación)

- **R-1 · Falta el paso `implementar`.** `.joz-plane/chats/CH203/tasks/` contiene `018-preparar`,
  `019-pruebas`, `020-cierre`: no hay tarea `implementar`. Los 3 lotes de `planes/lotes/` (001–003)
  no se ejecutaron; el handoff del índice lo dice: «Falta: paso `implementar`».
- **R-2 · Sin implementación, los 65 CA y los PT quedan sin objeto.** Todo comando del índice falla en
  el primer paso (archivo inexistente) — ver tabla §2.
- **R-3 · Entorno hp parcial.** Aunque existiera el código, en hp no hay `cargo` (CA-005-11, CA-004-1…);
  la verificación real es pc-only (§0 del índice). pc está accesible por Tailscale y no tiene el proyecto.
- **R-4 · Sin `vista` en `.joz-plane/config.json`.** No existe `.joz-plane/config.json` (y no debe
  declararse vista: la app no arranca porque no existe). No se tocó.

## 4. Plan de parches (corto, no ejecutado en este paso)

No procede parchear: no hay código que parchear. El plan correcto es ejecutar el paso omitido:

1. Lanzar un paso `implementar` con los 3 lotes (`001-esqueleto` → `002-nucleo-packs-ventana` →
   `003-interfaz-empaquetado`) en hp (escritura del código) con su verificación hp-auto al cierre de cada lote.
2. Re-ejecutar este paso `pruebas` cuando exista `package.json` / `src/` / `src-tauri/` / `packs/` / `tools/`.
3. En pc: clonar/sincronizar el repo en `C:\Users\jorge\Documents\PJ\companion-pets\`, instalar Node 22 LTS +
   Rust msvc + VS Build Tools 2022 y correr los comandos `pc-auto` del índice (los 65 CA de §2).

## 5. Deuda — los 65 CA del índice con su error literal

Todos con el mismo estado: **deuda (bloqueado por R-1)**. Error literal de referencia para todos:
`ls: cannot access 'src': No such file or directory` / `npm error code ENOENT … Could not read package.json`
/ `Set-Location : Cannot find path 'C:\Users\jorge\Documents\PJ\companion-pets' because it does not exist.`

### Ficha 005 — catálogo de packs (11 CA)
- CA-005-1 (`medir.ps1 -Que validar-packs`): deuda — `tools/medir.ps1` y `packs/` inexistentes.
- CA-005-2 (`-Que packs`): deuda — sin `packs/` ni `src-tauri/`.
- CA-005-3 (`-Que packs -Id bugs-bunny`): deuda — sin `packs/`.
- CA-005-4 (pack roto no tumba): deuda — sin binario ni `packs-prueba/`.
- CA-005-5 (5 packs de prueba; `-Que descartes`): deuda — sin `packs-prueba/` ni `medir.ps1`.
- CA-005-6 (pack no ejecuta código): deuda — sin `packs-prueba/` ni validador.
- CA-005-7 (`-Que eventos`): deuda — sin `src/` ni `src-tauri/`.
- CA-005-8 (`tipo:"speak"`): deuda — sin validador.
- CA-005-9 (`-Que catalogo`): deuda — sin `packs/`.
- CA-005-10 (contrato genérico burro): deuda — sin `packs/shrek-donkey/`.
- CA-005-11 (`npm run test -- packs`): deuda — `npm error code ENOENT … package.json`; además `cargo` no existe en hp (`command -v cargo` → exit 1).

### Ficha 001 — ventana y arrastre (14 CA)
- CA-001-1 (`-Que pixel`): deuda — sin binario `CompanionPets.exe` ni `tools/medir.ps1`.
- CA-001-2 (`-Que rect`): deuda — sin `src-tauri/src/ventana.rs` ni binario.
- CA-001-3 (`-Que clic-fondo`): deuda — sin binario.
- CA-001-4 (`-Que clic-cuerpo`): deuda — sin binario.
- CA-001-5 (`-Que arrastre`): deuda — sin binario.
- CA-001-6 (`-Que clic-vs-arrastre`): deuda — sin binario.
- CA-001-7 (`-Que posiciones`): deuda — sin `config.rs` ni binario.
- CA-001-8 (monitor recordado): deuda — sin binario.
- CA-001-9 (monitor desconectado): deuda — sin binario.
- CA-001-10 (`-Que zorder`): deuda — sin binario.
- CA-001-11 (`-Que zorder -Solapadas 3`): deuda — sin binario.
- CA-001-12 (instancia única): deuda — sin `.exe` ni `Get-Process -Name CompanionPets`.
- CA-001-13 (`-Que foco`): deuda — sin binario.
- CA-001-14 (Salir no deja nada vivo): deuda — sin binario.

### Ficha 002 — animación y sprites (11 CA)
- CA-002-1 (Bugs D17 en manifest): deuda — `jq: error: Could not open file packs/bugs-bunny/manifest.json: No such file or directory`.
- CA-002-2 (parpadeo en pantalla): deuda (manual) — sin app que mirar.
- CA-002-3 (zanahoria en pantalla): deuda (manual) — sin app que mirar.
- CA-002-4 (`-Que eventos` con 2 mascotas): deuda — sin `src/animacion*.ts`.
- CA-002-5 (pack con acciones inventadas): deuda — sin `packs/shrek-donkey/`.
- CA-002-6 (tipo desconocido no tumba): deuda — sin validador ni app.
- CA-002-7 (`-Que respiracion`): deuda — sin app.
- CA-002-8 (`grep requestAnimationFrame`): deuda — `ugrep: warning: src/: No such file or directory` (no hay `src/` que grepear).
- CA-002-9 (CPU con 10 ≤ 3 %): deuda — sin proceso `CompanionPets`.
- CA-002-10 (`-Que sprites`): deuda — sin `packs/bugs-bunny/sprites/`.
- CA-002-11 (quitar cancela temporizadores): deuda — sin app.

### Ficha 003 — configuración y persistencia (17 CA)
- CA-003-1 (`config.json schema_version`): deuda — sin app ni `%APPDATA%\CompanionPets\config.json`.
- CA-003-2 (7 valores persistidos): deuda — sin app.
- CA-003-3 (no escribe sin cambios): deuda — sin app.
- CA-003-4 (escritura atómica): deuda — sin `src-tauri/src/config.rs`.
- CA-003-5 (techo de 10): deuda — sin app.
- CA-003-6 (quitar del medio): deuda — sin `src-tauri/src/instancias.rs`.
- CA-003-7 (quitar última deja app viva): deuda — sin app.
- CA-003-8 (`-Que panel` 7 controles): deuda — sin `src/panel.ts`.
- CA-003-9 (`-Que bandeja` 3 entradas): deuda — sin `src-tauri/src/bandeja.rs`.
- CA-003-10 (`-Que alto` 10 cm = 378 px): deuda — sin app.
- CA-003-11 (proporción sobrevive monitor): deuda — sin app.
- CA-003-12 (`-Que alpha`): deuda — sin app.
- CA-003-13 (corrupto se respalda): deuda — sin `config.rs`.
- CA-003-14 (`-Que contraste`): deuda — sin `src/tema.css` ni `medir.ps1`.
- CA-003-15 (`-Que foco` + manual): deuda — sin `src/panel.ts`.
- CA-003-16 (tamaño anunciado como número): deuda — sin `src/panel.ts`.
- CA-003-17 (`-Que panel` + Salir): deuda — sin `src/panel.ts` ni `bandeja.rs`.

### Ficha 004 — empaquetado y arranque (12 CA)
- CA-004-1 (`npm run tauri build`): deuda — sin `package.json`/`src-tauri/` y sin `cargo` en hp.
- CA-004-2 (`.exe` 5–10 MB): deuda — sin `src-tauri/target/release/CompanionPets.exe`.
- CA-004-3 (instalador `.msi`+NSIS): deuda — sin `src-tauri/target/release/bundle/`.
- CA-004-4 (`packs\` junto al `.exe`): deuda — sin `src-tauri/target/release/packs/`.
- CA-004-5 (arranque Windows reversible): deuda — sin `src-tauri/src/arranque.rs`.
- CA-004-6 (`-Que red`): deuda — sin binario.
- CA-004-7 (`-Que ram` 0/1/10): deuda — sin binario.
- CA-004-8 (CPU con 10): deuda — sin proceso `CompanionPets`.
- CA-004-9 (sin crecimiento 8 h): deuda — sin binario.
- CA-004-10 (desinstalar conserva config): deuda — sin instalador.
- CA-004-11 (`grep SmartScreen README.md`): deuda — `ugrep: warning: README.md: No such file or directory`.
- CA-004-12 (`CompanionPets` en `tauri.conf.json` y `package.json`): deuda — ambos archivos inexistentes.

### PT del SDD §14 sin CA propio (PT-28…PT-39, 12 PT)
- PT-28 (huérfana conserva posición): deuda — sin `config.rs`/`packs.rs`.
- PT-29 (campos desconocidos, Q-05): deuda — sin `config.rs`.
- PT-30 (reinstalar conserva mascotas): deuda — sin instalador.
- PT-31 (`.exe` movido de carpeta): deuda — sin `.exe`.
- PT-32 (prioridad usuario): deuda — sin `packs.rs`.
- PT-33 (10 códigos `PK-*`): deuda — `test` no existe (`npm error code ENOENT`).
- PT-34 (catálogo sin descartados + miniatura): deuda — sin catálogo.
- PT-35 (la instancia es la unidad): deuda — sin `instancias.rs`.
- PT-36 (independencia entre instancias): deuda — sin app.
- PT-37 (dos paneles con lo suyo): deuda — sin `panel.ts`/`bandeja.rs`.
- PT-38 (~400 líneas/archivo): deuda — `bfs: error: src: No such file or directory` (no hay `.ts`/`.rs`).
- PT-39 (opacidad del personaje, no del panel): deuda — sin app.

## 6. Pruebas de navegador que exige el SDD

El SDD 008 y las 5 fichas **no piden pruebas de navegador ni Playwright**: el SDD dice que CompanionPets
no es una app web (sin servidor, sin `localhost`; WebView2 carga `dist/` dentro del `.exe`) y §14 usa
`tools\medir.ps1` (PowerShell + UI Automation) y manual. No hay prueba de navegador que escribir; las
que sí se exigen (`medir.ps1` con todos los `-Que`) pertenecen al lote 3, no implementado.

## 7. Qué se tocó en este paso

- **Solo** este informe: `.joz-plane/contexto/planes/019-informe-pruebas.md`.
- No se creó código de la app (no es el alcance de `pruebas`), no se declaró `vista` en
  `.joz-plane/config.json` (la app no arrancaría), no se modificó ninguna prueba ni la especificación.

## 8. Terminado cuando (de la tarea `019`)

- «la suite completa y los criterios del índice salen en verde **o quedan anotados como deuda con su error
  literal** y el informe está en `.joz-plane/contexto`» → los 65 CA y 12 PT quedan anotados como deuda con
  su error literal (§5); el informe está en `.joz-plane/contexto/planes/019-informe-pruebas.md`.
