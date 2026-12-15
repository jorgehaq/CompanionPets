# 000 — Índice de ejecución (plan `021-implementar-companionpets-en-pc-ejecuta`)

> Lectura única de `.joz-plane/contexto` hecha en el paso `preparar` (2026-12-15).
> Fuentes leídas completas: `001-decisiones`, `002-requerimiento`, `003-como-leer`, `glosario`,
> `sdd/008` (§0–§19) y las 5 fichas `sdd/features/001…005`.
> Este archivo y los 3 lotes de `planes/lotes/` sustituyen la relectura de las fichas.
> **El SDD manda** (CLAUDE.md); las fichas se contradicen en detalles y la resolución está en §4.

## 0. Restricción de entorno (sonda de esta sesión, 2026-12-15)

| Nodo | Qué hay | Qué NO hay |
|---|---|---|
| **hp** (donde corren esta cadena y las tareas 021–026, `node: hp`) | Node `v20.20.2`, `npm`, registry accesible (`npm ping` → PONG 401 ms, rc=0), `git`. `~/.cargo/bin/cargo` → cargo 1.100.0 / rustc 1.100.0 (shim rustup; no está en el `PATH` no interactivo). | `pkg-config`, `webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0` → **Tauri no compila en hp**. Sin WebView2, sin ventana, sin PowerShell/Windows. |
| **pc** (Windows 11, `ssh pc`) | Node `v24.18.1`, npm `11.16.0`, git (`C:\Program Files\Git\cmd\git.exe`), `C:\Users\jorge\Documents\PJ` existe. | `cargo`/`rustc` (no hay `~/.cargo`), el proyecto `C:\Users\jorge\Documents\PJ\companion-pets` **no existe aún**. |

Consecuencias para los lotes y las tareas 022–026 (todas con `node: hp` y `cwd: .` en su frontmatter,
aunque el plan se llame «en pc»):

1. **El código se escribe en esta carpeta** (fuente de verdad en git). En hp se valida lo que no necesita
   Windows ni Tauri: `npm run build` (typecheck + Vite), `npm run test` (runner Node; la batería de packs
   delega a `cargo test -p packs-core` usando `~/.cargo/bin/cargo`, sin dependencias de Tauri), greps
   estáticos (`requestAnimationFrame`, `SmartScreen`, `CompanionPets`, `wc -l`).
2. **Lo que exige Windows/Tauri es `pc-only`:** `npm run tauri dev`, `npm run tauri build`,
   `tools\medir.ps1` (PowerShell), `%APPDATA%`, HKCU, `Get-Process`, `Get-Counter`. Se escribe en hp pero no
   se da por verde en hp: queda anotado «sin verificar en hp · pendiente en pc» para `pruebas`/`cierre`.
   `pruebas`/`cierre` deben reportar la brecha (pc sin cargo y sin proyecto) en vez de maquillar un verde.
3. **Vista previa viva en hp:** el lote 1 deja el frontend servible con Vite en modo navegador (sin Tauri,
   datos de demo desde `packs/bugs-bunny/manifest.json`) y declara `"vista"` en `.joz-plane/config.json`.
   Es un servidor de *desarrollo del frontend*, no de la app (la app empaquetada carga `dist/` en WebView2).

## 1. Tabla maestra: ficha → lote, archivos y verificación

Raíz del código en pc: `C:\Users\jorge\Documents\PJ\companion-pets\` (Q-06). En hp: la raíz de esta
carpeta. Rutas relativas a la raíz.

| Ficha | Alcance en una línea | Lote | Archivos a crear/tocar | Verificación |
|---|---|---|---|---|
| **001** ventana y arrastre | Una `WebviewWindow` transparente por instancia, hit-test alfa +4 px, arrastre 1:1, clic vs. arrastre, posición/monitor recordados, always-on-top, instancia única, foco | 1 (esqueleto) · 2 (motor) · 3 (cierre y medición) | `src-tauri/src/ventana.rs`, `src-tauri/src/instancias.rs`, `src-tauri/src/main.rs`, `src-tauri/src/comandos.rs`, `src/instancia.ts`, `src/hit-test.ts`, `src/estilos.css`, `src-tauri/capabilities/default.json` | 13 CA: hp-static (`CA-001-12` por código) · pc-auto `medir.ps1` · manual `CA-001-6/PT-23`, `CA-001-8/9/PT-24` |
| **002** animación y sprites | Motor de acciones genéricas (loop/puntual/desconocido), temporizadores + CSS `steps()`, respiración, ritmo por instancia, reducir animaciones | 3 (motor Web) · 2 (packs con cifras D17) | `src/animacion.ts`, `src/animacion-frames.ts`, `src/eventos.ts`, `src/estilos.css`, `packs/bugs-bunny/manifest.json`, `packs/shrek-donkey/manifest.json` | 11 CA: hp-auto `CA-002-1` (node/jq), `CA-002-8` (grep) · pc-auto `medir.ps1`/`Get-Counter` · manual `CA-002-2/3` |
| **003** configuración y persistencia | `config.json` versionado con `instancias[]` + huérfanas, validación fila a fila, atómica y agrupada, respaldo corrupto, panel ⋮ de 7 controles, bandeja de 3 entradas, tema oscuro medido | 1 (esqueleto `config.rs` + tokens) · 2 (Rust completo) · 3 (panel/bandeja/tema) | `src-tauri/src/config.rs`, `src-tauri/src/instancias.rs`, `src-tauri/src/bandeja.rs`, `src-tauri/src/arranque.rs`, `src-tauri/src/comandos.rs`, `src/panel.ts`, `src/tema.css`, `src/estilos.css`, `src/tipos.ts` | 17 CA: pc-auto `medir.ps1`/JSON · manual `CA-003-2/3/4/13/15/16/17/8/9` · `CA-003-14` requiere contraste medido |
| **004** empaquetado y arranque | Release en pc, `.exe` 5–10 MB, `.msi`+NSIS, `packs\` junto al `.exe`, arranque HKCU reversible, SmartScreen en README, RAM 0/1/10 y CPU ≤ 3 % | 1 (`tauri.conf.json`, README semilla, `medir.ps1` esqueleto) · 3 (empaquetado, arranque, README completo, `medir.ps1` completo) | `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/arranque.rs`, `src-tauri/src/bandeja.rs`, `README.md`, `tools/medir.ps1` | 12 CA: hp-static `CA-004-11/12` · pc-only `CA-004-1..4/6..9` · manual `CA-004-5/10`, PT-21/22/31 |
| **005** catálogo de packs | Contrato `manifest.json`, descubrimiento en 2 rutas, validación pura con `PK-01…PK-10`, catálogo en bandeja y ⋮, pack de fábrica Bugs y burro de Shrek de prueba | 1 (pack mínimo `bugs-bunny` + `base.png`) · 2 (contrato completo, packs de prueba, `packs-core`) · 3 (selector en bandeja/⋮) | `src-tauri/crates/packs-core/{Cargo.toml,src/lib.rs,tests/validacion.rs}`, `src-tauri/src/packs.rs`, `src-tauri/src/comandos.rs`, `packs/bugs-bunny/**`, `packs/shrek-donkey/**`, `packs-prueba/**`, `scripts/generar-sprites.mjs`, `scripts/test-packs.mjs` | 11 CA: hp-auto `CA-005-1` (JSON), `CA-005-11` (`npm run test -- packs` → `cargo test -p packs-core`) · pc-auto `medir.ps1` · manual `CA-005-4/7/9/10` |
| **Transversal** tema oscuro | Tokens `--fondo #121212`…, contraste ≥ 4,5:1 / 3:1, `solo-color=0`, `prefers-reduced-motion` | 1 (tokens base) · 3 (tema completo y medición) | `src/tema.css`, `src/estilos.css`, `tools/medir.ps1` (`-Que contraste`) | `CA-003-14` (pc-auto), `CA-002-7` (pc-auto + manual) |
| **Transversal** estructura | Cada `.ts`/`.rs` ≤ ~400 líneas; módulos por responsabilidad | todos | todos los `.ts`/`.rs` | `PT-38` (hp-auto `find … | xargs wc -l`; pc: comando PowerShell del índice) |
| **Transversal** `tools\medir.ps1` | Herramienta única para todos los `-Que` | 1 (esqueleto con ramas) · 2 (`validar-packs`, `packs`, `descartes`, `catalogo`) · 3 (completa) | `tools/medir.ps1` | pc-only (PowerShell) |

## 2. Criterios de aceptación — comando exacto, verde y tipo

Leyenda: **hp-auto** = corre en hp y la salida decide; **static-hp** = grep/línea en hp; **pc-auto** =
PowerShell/`medir.ps1`/`Get-Process` en pc (hoy `sin verificar en hp · pendiente en pc`); **manual** = ojo
o acción humana en pc.

### 2.1 Ficha 005 — catálogo de packs (lote 2; CA-005-1 y 11 también en lote 1/2)

| CA | Comando exacto (pc salvo nota) | Verde si | Tipo |
|---|---|---|---|
| CA-005-1 | en hp: `node -e "const m=require('./packs/bugs-bunny/manifest.json'); if(m.id!=='bugs-bunny') process.exit(1); console.log('bugs-bunny valido')"` · en pc: `powershell -File .\tools\medir.ps1 -Que validar-packs` | `bugs-bunny` válido y 0 descartados en `packs\` | hp-auto (JSON) + pc-auto |
| CA-005-2 | copiar `packs\shrek-donkey` a `%APPDATA%\CompanionPets\packs\`, reabrir; `powershell -File .\tools\medir.ps1 -Que packs` | `shrek-donkey` en el catálogo con `nombre` y `miniatura` | pc-auto |
| CA-005-3 | copiar `bugs-bunny` a `%APPDATA%\CompanionPets\packs\`, reabrir; `powershell -File .\tools\medir.ps1 -Que packs -Id bugs-bunny` | una sola entrada, `ruta` de usuario | pc-auto |
| CA-005-4 | copiar `packs-prueba\pk-04-script` a `%APPDATA%\CompanionPets\packs\`, reabrir; `Get-Process -Name CompanionPets` | proceso vivo, no en catálogo, aviso con `PK-04` | pc-auto + manual |
| CA-005-5 | copiar `packs-prueba\pk-01-sin-manifest`, `pk-02-sin-version`, `pk-04-script`, `pk-05-falta`, `pk-07-sprite` a `%APPDATA%\CompanionPets\packs\`; reabrir; `powershell -File .\tools\medir.ps1 -Que descartes` | una línea por pack con `<carpeta>` y el texto de §11.3, códigos `PK-01,02,04,05,07` | pc-auto |
| CA-005-6 | copiar `packs-prueba\pk-04-script` y `pk-04-ruta`; `powershell -File .\tools\medir.ps1 -Que descartes`; `Get-Process -Name CompanionPets` | `PK-04` y `PK-07`; sin procesos hijos nuevos | pc-auto |
| CA-005-7 | copiar `packs\shrek-donkey` a `%APPDATA%\CompanionPets\packs\`, instanciar; `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id burro> -Segundos 180` | eventos `orejas`, `rebuzno`, `cola` dentro de sus rangos; `git status --short src-tauri src` vacío | pc-auto + manual |
| CA-005-8 | copiar `packs-prueba\pk-10-speak` a `%APPDATA%\CompanionPets\packs\`, reabrir; `powershell -File .\tools\medir.ps1 -Que descartes -Acciones` | pack válido y «acción <id> ignorada» con `tipo speak` | pc-auto |
| CA-005-9 | `powershell -File .\tools\medir.ps1 -Que catalogo` | ningún `id` descartado en catálogo, bandeja ni ⋮ | pc-auto + manual |
| CA-005-10 | instanciar el burro, cambiar cm y quitarlo; `git status --short src-tauri src` | sin cambios de código; el burro se lista, anima, redimensiona y quita | manual/pc |
| CA-005-11 | en hp: `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` · en pc: `npm run test -- packs` | `cargo test -p packs-core` imprime casos y pasa; no abre ventanas | hp-auto (si el registro de crates responde) + pc-auto |

### 2.2 Ficha 001 — ventana y arrastre (lotes 1–3)

| CA | Comando exacto (pc) | Verde si | Tipo |
|---|---|---|---|
| CA-001-1 | `powershell -File .\tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` | `IGUAL` (diff ≤ 3/canal) | pc-auto |
| CA-001-2 | `powershell -File .\tools\medir.ps1 -Que rect -Instancia <id>` (panel cerrado) | ancho = alto×base/alto (±2 px); alto = proporcion_alto×alto_util (±2 px) | pc-auto |
| CA-001-3 | `powershell -File .\tools\medir.ps1 -Que clic-fondo` | clic llega a la ventana de atrás; panel no se abre | pc-auto |
| CA-001-4 | `powershell -File .\tools\medir.ps1 -Que clic-cuerpo` | abre el ⋮ de esa instancia; ninguna otra cambia | pc-auto |
| CA-001-5 | `powershell -File .\tools\medir.ps1 -Que arrastre -Dx 200 -Dy 120` | Δx 200±1, Δy 120±1, tamaño sin cambios | pc-auto |
| CA-001-6 | `powershell -File .\tools\medir.ps1 -Que clic-vs-arrastre` + manual (PT-23) | clic ≤4 px/≤250 ms abre panel; 40 px mueve y no abre | pc-auto + manual |
| CA-001-7 | mover, «Salir», relanzar; `powershell -File .\tools\medir.ps1 -Que posiciones` | coordenadas iguales al JSON (±0 px) | pc-auto |
| CA-001-8 | mover a 2.º monitor, reiniciar; `powershell -File .\tools\medir.ps1 -Que posiciones` | cada instancia con su `monitor` y x/y | pc-auto (2 monitores) |
| CA-001-9 | con 2 pantallas: mover, desconectar, reabrir; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | en primario y `monitor`/x/y originales intactos en JSON | pc-auto/manual |
| CA-001-10 | `powershell -File .\tools\medir.ps1 -Que zorder -Instancia <id>` con navegador delante | activa→encima; apagada→detrás; otras iguales | pc-auto |
| CA-001-11 | `powershell -File .\tools\medir.ps1 -Que zorder -Solapadas 3` | la de atrás pasa delante; JSON sin campo de orden | pc-auto |
| CA-001-12 | lanzar `.exe` dos veces; `(Get-Process -Name CompanionPets).Count` · hp-static: `grep -n "single_instance\|single-instance" src-tauri/Cargo.toml src-tauri/src/main.rs` | `1` · grep con ≥1 línea de instancia única | pc-auto + static-hp |
| CA-001-13 | con Bloc de notas en primer plano; `powershell -File .\tools\medir.ps1 -Que foco -Ventana "Sin título: Bloc de notas"` | foco sigue en el Bloc de notas | pc-auto |
| CA-001-14 | «Salir»; `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | sin líneas | pc-auto |

### 2.3 Ficha 002 — animación y sprites (lote 2 packs, lote 3 motor)

| CA | Comando exacto | Verde si | Tipo |
|---|---|---|---|
| CA-002-1 | en hp: `node -e "const a=require('./packs/bugs-bunny/manifest.json').acciones; const g=id=>a.find(x=>x.id===id); const ok=g('parpadeo').frames===2&&g('parpadeo').duracion_frame_ms===120&&g('parpadeo').cada_min_s===3&&g('parpadeo').cada_max_s===7&&g('zanahoria').frames===8&&g('zanahoria').cada_min_s===20&&g('zanahoria').cada_max_s===60; console.log(ok?'D17 OK':'D17 FAIL'); process.exit(ok?0:1)"` · en pc: `Get-Content .\packs\bugs-bunny\manifest.json \| ConvertFrom-Json \| Select-Object -ExpandProperty acciones \| Format-Table id,tipo,frames,duracion_frame_ms,cada_min_s,cada_max_s` | `D17 OK` · tabla con `parpadeo 2/120/3/7` y `zanahoria 8/20/60` | hp-auto + pc-auto |
| CA-002-2 | manual 60 s en ritmo normal | 8–20 parpadeos, ojo cerrado ≤ ~200 ms | manual |
| CA-002-3 | manual 3 min | 3–9 zanahorias, masticación 1–2 s | manual |
| CA-002-4 | `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 60` con 2 mascotas a ritmos distintos | rápido sube, lento baja, la otra ±0 | pc-auto |
| CA-002-5 | copiar el burro a `packs\` o usuario, reabrir; `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | `orejas`, `rebuzno`, `cola` dentro de rangos | pc-auto |
| CA-002-6 | copiar `packs-prueba\pk-10-speak`, reabrir; `Get-Process -Name CompanionPets` + aviso | proceso vivo, se anima, aviso «acción <id> ignorada» | pc-auto |
| CA-002-7 | activar «Reducir animaciones» en Windows, reabrir; `powershell -File .\tools\medir.ps1 -Que respiracion -Instancia <id>` + manual | «respiración: desactivada»; sigue parpadeando y comiendo | pc-auto + manual |
| CA-002-8 | en hp: `grep -rn "requestAnimationFrame" src/` | sin líneas (o solo en comentario justificado) | static-hp |
| CA-002-9 | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | media ≤ 3 % | pc-auto |
| CA-002-10 | `powershell -File .\tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` | por acción: ancho = ancho_pose×frames (±0), alto igual (±0), esquina alfa 0 | pc-auto |
| CA-002-11 | quitar instancia en vuelo; `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 60` | «instancia inexistente», sin errores de consola | pc-auto |

### 2.4 Ficha 003 — configuración y persistencia (lotes 1–3)

| CA | Comando exacto | Verde si | Tipo |
|---|---|---|---|
| CA-003-1 | `Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json \| Select-Object schema_version` | `1` | pc-auto |
| CA-003-2 | cambiar los 6 controles editables (con `nombre`) y mover; «Salir»; relanzar; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | JSON con los 7 valores (nombre, personaje, tamaño, ritmo, opacidad, siempre encima, posición) y la app igual | pc-auto + manual |
| CA-003-3 | `(Get-Item "$env:APPDATA\CompanionPets\config.json").LastWriteTime` dos veces separadas 60 s sin tocar | misma fecha | pc-auto + manual |
| CA-003-4 | `Get-ChildItem "$env:APPDATA\CompanionPets\" -Filter "*.tmp"` durante arrastre + parseo del JSON | sin `.tmp` huérfanos; JSON siempre parsea | pc-auto |
| CA-003-5 | añadir 11 desde la bandeja; `(Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json).instancias.Count` | `10` y motivo en panel global | pc-auto |
| CA-003-6 | con 3 instancias anotadas, quitar la 2.ª; `Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json \| Select-Object -ExpandProperty instancias` | las 2 restantes conservan todos sus valores | pc-auto |
| CA-003-7 | quitar todas; `Get-Process -Name CompanionPets` | proceso vivo + icono de bandeja | pc-auto |
| CA-003-8 | `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` + manual | 7 controles con etiqueta textual; ningún ajuste ajeno | pc-auto + manual |
| CA-003-9 | `powershell -File .\tools\medir.ps1 -Que bandeja` | exactamente «Añadir mascota», «Arrancar con Windows», «Salir» | pc-auto (menú) + manual |
| CA-003-10 | poner 10 cm; `powershell -File .\tools\medir.ps1 -Que alto -Instancia <id>` | 378±2 px en 1080 útiles; cm recalculado 10±0,1 | pc-auto |
| CA-003-11 | mover de 1080 a 1440 útiles; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | `proporcion_alto` igual; `tamano_cm` recalculado; ⋮ lo muestra | pc-auto |
| CA-003-12 | opacidad 0,35; `powershell -File .\tools\medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | personaje alfa ≈0,35; panel 1,0 | pc-auto |
| CA-003-13 | escribir `basura{` en `config.json`, reabrir; `Get-ChildItem "$env:APPDATA\CompanionPets\*.bak-*"` | ≥1 `.bak-*`; JSON nuevo parsea | pc-auto |
| CA-003-14 | `powershell -File .\tools\medir.ps1 -Que contraste` | texto ≥4,5:1; grande/controles ≥3:1; `solo-color=0` | pc-auto |
| CA-003-15 | `powershell -File .\tools\medir.ps1 -Que foco` + manual | anillo visible en cada control, orden §9.2; Tab recorre 7; Esc cierra y devuelve foco | pc-auto + manual |
| CA-003-16 | `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` + manual | «10 cm» como texto, no solo slider | pc-auto + manual |
| CA-003-17 | `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>`; «Salir» desde bandeja; `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | ⋮ sin «Salir»/«Añadir mascota»/«Arrancar con Windows»; sin procesos tras Salir | pc-auto + manual |

### 2.5 Ficha 004 — empaquetado y arranque (lotes 1 y 3)

| CA | Comando exacto | Verde si | Tipo |
|---|---|---|---|
| CA-004-1 | `npm run tauri build` → `Get-Item .\src-tauri\target\release\CompanionPets.exe` | sin error; archivo existe | pc-only |
| CA-004-2 | `(Get-Item .\src-tauri\target\release\CompanionPets.exe).Length / 1MB` | entre 5 y 10 | pc-only |
| CA-004-3 | `Get-ChildItem .\src-tauri\target\release\bundle -Recurse -Include *.msi,*.exe` | ≥1 `.msi` y ≥1 NSIS | pc-only |
| CA-004-4 | `Get-ChildItem .\src-tauri\target\release\packs -Directory` | `bugs-bunny` con `manifest.json` y `sprites\` | pc-only |
| CA-004-5 | activar → `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run`; desactivar → repetir | activa: entrada con ruta del `.exe`; desactiva: sin entrada en Run ni Programador | pc-auto + manual (PT-19) |
| CA-004-6 | `powershell -File .\tools\medir.ps1 -Que red -Minutos 5` | cero conexiones salientes del proceso e hijos WebView2 | pc-auto |
| CA-004-7 | `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 0`, `-Mascotas 1`, `-Mascotas 10` | imprime `WorkingSet64` sumado; terna `base`/`total_1`/`total_10` escrita en §7 del SDD con fecha y pantalla; base ≤ 60 MB, ≤ 40 MB/mascota, 10 ≤ 460 MB | pc-auto |
| CA-004-8 | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | media ≤ 3 % | pc-auto |
| CA-004-9 | `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10 -Horas 8` | final ≤ inicial × 1,10 | pc-auto (largo) |
| CA-004-10 | desinstalar; `Test-Path "$env:APPDATA\CompanionPets\config.json"` + comando CA-004-5 | `True` y sin entrada de arranque | manual (PT-22) |
| CA-004-11 | en hp: `grep -c "SmartScreen" README.md` · en pc: `Select-String -Path .\README.md -Pattern "SmartScreen"` | ≥1 línea con el aviso y cómo continuar | static-hp |
| CA-004-12 | en hp: `grep -n "CompanionPets" src-tauri/tauri.conf.json package.json && ! grep -rn "BugsBunnyPet" src-tauri/tauri.conf.json package.json` | `CompanionPets` en ambos; sin restos de `BugsBunnyPet` | static-hp |

### 2.6 PT del SDD §14 sin CA propio o que cruzan fichas

| PT | Comando exacto / cómo | Verde si | Tipo | Lote |
|---|---|---|---|---|
| PT-28 | renombrar carpeta de pack en uso, reabrir; `Get-Content "$env:APPDATA\CompanionPets\config.json"`; restaurar y reabrir | fila en `instancias_huerfanas` con x/y; vuelve al restaurar | pc-auto | 2/3 |
| PT-29 | añadir a mano `"campo_futuro": 1` a una instancia, cambiar tamaño en ⋮, releer JSON | `campo_futuro` sigue | pc-auto | 2 |
| PT-30 | instalar con 3 mascotas; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | las 3 con posiciones | pc-auto | 3 |
| PT-31 | copiar `.exe`+`packs\` a otra carpeta → arranca; copiar solo `.exe` → packs de usuario + aviso | según ficha 004 | manual | 3 |
| PT-32 | duplicar `bugs-bunny` en usuario; `powershell -File .\tools\medir.ps1 -Que packs -Id bugs-bunny` | una entrada, de usuario | pc-auto | 2 |
| PT-33 | `packs-prueba\*` en usuario; `powershell -File .\tools\medir.ps1 -Que descartes` | una línea por código con texto §11.3 | pc-auto | 2 |
| PT-34 | `powershell -File .\tools\medir.ps1 -Que catalogo` + abrir «Añadir mascota» | sin descartados; con miniatura | pc-auto + manual | 2/3 |
| PT-35 | dos instancias `bugs-bunny` a 5 y 15 cm, reabrir; `powershell -File .\tools\medir.ps1 -Que instancias` | dos filas con `id` distintos y valores propios | pc-auto | 2/3 |
| PT-36 | 3 mascotas; cambiar ritmo/opacidad/encima de la 1.ª; `powershell -File .\tools\medir.ps1 -Que instancias` | 1.ª nueva, otras intactas | pc-auto | 2/3 |
| PT-37 | `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` y `-Que bandeja` | 7 controles del ⋮; 3 entradas de bandeja | pc-auto + manual | 3 |
| PT-38 | hp: `find src src-tauri/src -type f \( -name '*.ts' -o -name '*.rs' \) -exec wc -l {} + \| awk '$1>400 && $2!="total"'` · pc: `Get-ChildItem .\src,.\src-tauri\src -Recurse -Include *.ts,*.tsx,*.rs \| ForEach-Object { [pscustomobject]@{F=$_.FullName;N=(Get-Content $_).Count} } \| Where-Object { $_.N -gt 400 }` | sin líneas | static-hp | todos |
| PT-39 | `powershell -File .\tools\medir.ps1 -Que alpha -Instancia <id> -Panel abierto` con opacidad 0,35 | personaje ≈0,35; panel 1,0 | pc-auto | 3 |

**Mapa PT → CA (resumen):** PT-01→CA-001-1 · PT-02→CA-001-3 · PT-03→CA-001-5 · PT-04→CA-001-7/8 ·
PT-05→CA-002-1/2/3 · PT-06→CA-002-5/CA-005-7/10 · PT-07→CA-005-4 · PT-08→CA-003-5 · PT-09→CA-003-10/11 ·
PT-10→CA-003-2/3/4 · PT-11→CA-004-7 · PT-12→CA-002-9/CA-004-8 · PT-13→CA-004-2 · PT-14→CA-003-14 ·
PT-15→CA-003-15/16 · PT-16→CA-004-6 · PT-17→CA-001-14 · PT-18→CA-001-12 · PT-19→CA-004-5 · PT-20→CA-003-13 ·
PT-21→CA-004-11 · PT-22→CA-004-10 · PT-23→CA-001-6 · PT-24→CA-001-8/9 · PT-25→CA-002-10 · PT-26→CA-002-4 ·
PT-27→CA-002-7 · PT-28→§2.6 · PT-29→§2.6 · PT-30→§2.6 · PT-31→§2.6 · PT-32→§2.6 · PT-33→§2.6 · PT-34→§2.6 ·
PT-35→§2.6 · PT-36→§2.6 · PT-37→§2.6 · PT-38→§2.6 · PT-39→§2.6.

### 2.7 Qué queda siempre manual (nunca «verde» desde hp)

CA-002-2 (parpadeo a ojo) · CA-002-3 (zanahoria a ojo) · CA-001-6/PT-23 (umbral de bordes) · CA-001-8/9 y
PT-24 (segundo monitor / DPI mixto si no hay 2 pantallas) · CA-004-5/PT-19 (reinicio de sesión) ·
CA-004-10/PT-22 (desinstalar) · PT-21 (SmartScreen en pc limpio) · PT-31 (`.exe` movido) · CA-004-9 (8 h) ·
CA-002-7 (a ojo, sigue parpadeando) · CA-005-10 (contrato genérico) y partes visuales de CA-005-4/7/9,
CA-003-2/3/8/9/13/15/16/17, CA-001-6.

### 2.8 Criterios de aceptación del índice y de los lotes

- Índice legible y con comando exacto por CA automatizable (esta tarea).
- `ls .joz-plane/contexto/planes/lotes/*.md | wc -l` = **3** (entre 3 y 6).
- Cobertura: 65/65 CA (14+11+17+12+11) presentes en este archivo (`grep -oE 'CA-[0-9]{3}-[0-9]+'` únicos).

## 3. Comandos de arranque esperados

```powershell
npm install
npm run tauri dev        # pc con Rust msvc (hoy pc sin cargo)
npm run tauri build      # pc → src-tauri\target\release\CompanionPets.exe
npm run test -- packs    # pc/hp: cargo test -p packs-core (validación pura, sin ventanas)
npm run build            # hp/pc: tsc --noEmit && vite build
powershell -File .\tools\medir.ps1 -Que <que>
```

En hp funcionan `npm install`, `npm run build`, `npm run test -- packs` (con `~/.cargo/bin` en el PATH) y
`npm run dev -- --port <p> --host 0.0.0.0` (vista previa Vite). No funcionan `npm run tauri dev|build`
(sin WebKitGTK) ni `medir.ps1`.

## 4. Conflictos, decisiones y dudas (el SDD manda; lo ambiguo se anota)

| # | Dónde | Conflicto / duda | Resolución que se implementa |
|---|---|---|---|
| 1 | Ficha 003 flujo 1 vs. CA-003-7 | Defaults si no existe config; pero quitar todas deja 0 mascotas | Defaults solo si el archivo no existe o no trae `instancias`; `instancias: []` se respeta (0 mascotas + bandeja) |
| 2 | Ficha 002 vs. §11.4 | `zanahoria` 8 frames × 200 ms = 1,6 s (cabe en «1–2 s») | Manifest: `zanahoria` 8/200/20/60/`veces:1`; `parpadeo` 2/120/3/7/`veces:1` |
| 3 | Ficha 002 flujo 8 vs. §8.1 | `ritmo` sin tilde en JSON | JSON `lento`/`normal`/`rapido`; UI «Lento · Normal · Rápido» |
| 4 | Ficha 001 CA-001-2 vs. §9.1 | Rect = dibujo con panel cerrado | `ventana.rs`: `redimensionar_para_panel(id, abierto)` (+280 px); hit-test cubre el panel |
| 5 | Vista previa vs. «sin servidor» | `vista` pide servidor de desarrollo | Lote 1 declara `vista` con Vite solo para desarrollo del frontend en navegador (modo demo sin Tauri); el `.exe` sigue cargando `dist/` en WebView2 sin red |
| 6 | CA-005-11 | Runner de tests no fijado | Decidido: validación pura en crate Rust `src-tauri/crates/packs-core` (sin Tauri, solo `serde`/`serde_json`); `npm run test -- packs` = `node scripts/test-packs.mjs` → `cargo test -p packs-core`. Sin copia TS duplicada |
| 7 | CA-004-4 | `packs\` junto al `.exe` en `target\release` | `tauri.conf.json` `bundle.resources: ["../packs/**"]` + script `postbuild`/build.rs que copie a `target\release\packs` si Tauri 2 no lo deja; se verifica en pc |
| 8 | CA-003-17 | `Salir` solo en bandeja | `panel.ts` sin nada global; `bandeja.rs` con exactamente 3 entradas |
| 9 | `%APPDATA%` | No existe en hp | Rust usa `app_data_dir()`/`dirs`; nunca ruta literal |
| 10 | Idioma/estructura | RNF-IDIOMA, ~400 líneas | Español; ≤400 líneas por `.ts`/`.rs`; comentarios cortos de porqué |
| 11 | Plan 021 vs. entorno | Las tareas 022–026 traen `node: hp` y el plan se llama «en pc»; pc no tiene cargo ni la carpeta del proyecto | Se implementa y valida lo hp-auto en hp (build, tests, estáticos, vista Vite); Tauri/medir.ps1 quedan etiquetados pc-only y pendientes de ejecutar en pc (`pruebas`/`cierre` lo reportan como brecha, no como verde) |
| 12 | `.joz-plane/config.json` | No existe todavía | Lote 1 lo crea con `"vista": {"cmd": "npm run dev -- --port {puerto} --host 0.0.0.0", "ruta": "/"}` cuando el frontend sirva la primera pantalla |
| 13 | `cargo` en hp | No está en el PATH, pero `~/.cargo/bin/cargo` (1.100.0) existe | `scripts/test-packs.mjs` lo busca en PATH y en `~/.cargo/bin`; en hp se puede anteponer `PATH="$HOME/.cargo/bin:$PATH"` |
| 14 | Ficha 002 CA-002-4 | Factor de `ritmo` no fijado en el SDD | Decidido: `lento: 2`, `normal: 1`, `rapido: 0.5` (escala solo intervalos, no la duración por frame) |
| 15 | Ficha 003 CA-003-9 | Avisos sin romper las 3 entradas | Avisos fuera del menú contado (tooltip/notificación o submenú dentro de «Añadir mascota») |
| 16 | `set_nombre` | No está en la tabla §9.4 pero Q-10 lo pide | Se añade comando `set_nombre(id, nombre\|null)` con la misma forma de entrada/salida |
| 17 | Brief visual | No existe `.joz-plane/contexto/diseno/brief.md` y la regla exige brief antes de la UI | Lote 1 lo escribe (tokens, escala, tipografía `--sans`/`--mono`, estados) antes de `src/estilos.css`; la app no copia la escala de JOZ-PLANE |
| 18 | Ficha 004 PT-21 | Texto exacto de SmartScreen no se conoce hasta pc | README documenta el aviso esperado («Más información ▸ Ejecutar de todas formas»); `pruebas` en pc anota el literal |

## 5. Handoff

- **Hecho:** lectura única de `.joz-plane/contexto`; índice reescrito para plan 021; 3 lotes alineados con
  el entorno real (hp sin Tauri, pc sin Rust/proyecto) y con puertas de salida separadas hp-auto / pc-only.
- **Archivos tocados:** `.joz-plane/contexto/planes/000-indice-ejecucion.md`,
  `.joz-plane/contexto/planes/lotes/001-esqueleto.md`, `002-nucleo-packs-ventana.md`,
  `003-interfaz-empaquetado.md`.
- **Falta:** tareas 022→024 (código por lotes, en hp; la vista Vite debe quedar viva tras el lote 1),
  025 (pruebas: hp-auto sí; pc-only queda como deuda si pc sigue sin cargo/proyecto), 026 (cierre y README).
- **Dudas abiertas (no bloquean):** #7 copia de `packs\` a `target\release` (se resuelve en pc con el build);
  #11 ejecución real en pc (sin cargo hoy); #18 literal de SmartScreen.
