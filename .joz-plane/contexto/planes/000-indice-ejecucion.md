# 000 — Índice de ejecución (plan `018-implementar-companionpets-motor-de-masc`)

> Lectura única de `.joz-plane/contexto` hecha en el paso `preparar` (2026-12-15).
> Fuentes leídas completas: `001-decisiones`, `002-requerimiento`, `003-como-leer`, `glosario`,
> `sdd/008` (§0–§19) y las 5 fichas `sdd/features/001…005`.
> Este archivo y los lotes de `planes/lotes/` sustituyen la relectura de las fichas.
> **Las fichas 001–005 se contradecían entre sí en algunos detalles; el SDD manda** (CLAUDE.md).
> Cada deferencia queda anotada en la columna «Duda» del lote o en la tabla de conflictos del final.

## 0. Restricción de entorno que manda sobre todo el plan

El SDD (§13, RNF-PLATAFORMA, Q-06) dice: **el código se compila y se prueba en `pc` (Windows 11 x64)**,
raíz `C:\Users\jorge\Documents\PJ\companion-pets\`, y en `hp` (Linux, este nodo) **no hay Rust/cargo**
(`command -v cargo` → sin salida, verificado en este paso).

Consecuencias para los pasos `implementar`, `pruebas` y `cierre`:

1. El código se escribe en esta carpeta (fuente de verdad en git). La verificación real
   (`npm run tauri dev`, `npm run tauri build`, `tools\medir.ps1`, todo CA en pc) **no puede correr en hp**.
   Se declara «sin verificar en hp» y se ejecuta en pc; jamás «verde» desde hp.
2. En hp sí se puede correr sin navegador y sin Rust:
   - `npm run test -- packs` / `npm run test` (batería TS/Rust de validación pura del manifest, si se escribe en TS o con un runner de Node) — con Node 20.20.2 instalado en hp; Node 22 LTS es Q-04 en pc.
   - `npm run build` / `tsc --noEmit` del frontend (Vite/TypeScript).
   - Comprobaciones estáticas: `Select-String`/`grep` de `requestAnimationFrame` (CA-002-8), `~/400` líneas (PT-38), `CompanionPets` en `tauri.conf.json` y `package.json` (CA-004-12), `SmartScreen` en README (CA-004-11), coherencia del `manifest.json` de fábrica (CA-002-1).
   - `tools/medir.ps1` se escribe en hp pero solo corre en pc (PowerShell en Windows).
3. Todo lo que exige ventana, WebView2, DWM, HKCU, `%APPDATA%`, proceso `CompanionPets` o `Get-Counter`
   es **manual/sin verificar en hp** y su comando queda en este índice para que el paso `pruebas` lo corra en pc.

Lotes: 3 archivos en `planes/lotes/` (esqueleto → núcleo → interfaz y empaquetado). Teccho 6; usamos 3
porque el SDD ya está agrupado en 5 fichas y el orden de dependencia del SDD (§19) es uno solo:
**005 → 001 → 002 → 003 → 004**. El lote 1 es el walking skeleton (Tauri mínimo envuelve una página, arranca,
muestra el sprite base de Bugs y la bandeja), y los lotes 2 y 3 cubren el resto sin partir por reflejo.

## 1. Tabla maestra de fichas → lote, archivos, criterios y tipo de verificación

Leyenda de verificación: **hp-auto** = se puede correr en hp con salida; **pc-auto** = comando en pc
(PowerShell/medir.ps1) y hay que correrlo allí; **manual** = a ojo/acción humana; **static-hp** = grep/línea en hp.

| Ficha | Alcance (una línea) | Lote | Archivos a crear/tocar (raíz en pc: `C:\Users\jorge\Documents\PJ\companion-pets\`) | Depende de |
|---|---|---|---|---|
| **005** catálogo de packs | Contrato `manifest.json`, descubrimiento en 2 rutas, validación pura con `PK-01…PK-10`, catálogo en bandeja y ⋮, pack de fábrica Bugs y burro de Shrek de prueba | **2** | `src-tauri/src/packs.rs` (validación pura + descubrimiento), `src-tauri/src/comandos.rs` (listar_packs/get_estado), `packs/bugs-bunny/manifest.json`, `packs/bugs-bunny/sprites/{base,parpadeo,zanahoria}.png`, `packs/shrek-donkey/manifest.json` (+sprites), `packs-prueba/` (5 carpetas PK-01…PK-07), tests del contrato (`src-tauri/tests/packs_*.rs` o `src/lib/packs.test.ts`) | Lote 1 |
| **001** ventana y arrastre | Ventana transparente por instancia, hit-test alfa +4 px, arrastre 1:1, clic vs. arrastre, posición/monitor recordados, always-on-top, instancia única, foco | **2 y 3** | Rust: `src-tauri/src/ventana.rs`, `src-tauri/src/instancias.rs`, `src-tauri/src/main.rs`, `src-tauri/src/arranque.rs`, `src-tauri/src/comandos.rs`; Web: `src/instancia.ts` (arrastre/click), `src/hittest.ts`, `src/styles.css` | Lote 1 |
| **002** animación y sprites | Motor de acciones genéricas (loop/puntual/desconocido), temporizadores + CSS `steps()`, respiración, ritmo por instancia, reducir animaciones | **3** | `src/animacion.ts`, `src/animacion-timers.ts`, `src/instancia.ts`, `src/styles.css`, `packs/bugs-bunny/manifest.json` (cifras D17), `packs/shrek-donkey/manifest.json` (orejas/rebuzno/cola) | Lote 2 (packs + ventana) |
| **003** configuración y persistencia | `config.json` versionado con `instancias[]` + huérfanas, validación fila a fila, atómica y agrupada, respaldo corrupto, ⋮ de 7 controles, bandeja global de 3 entradas, tema oscuro medido | **3** | Rust: `src-tauri/src/config.rs`, `src-tauri/src/bandeja.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/instancias.rs`; Web: `src/panel.ts`, `src/tema.css`, `src/panel.html`; `src-tauri/tauri.conf.json` (ventana), `src-tauri/capabilities/` | Lote 2 |
| **004** empaquetado y arranque | Build release en pc, `.exe` 5–10 MB, `.msi`+NSIS, `packs\` junto al `.exe`, arranque HKCU reversible, SmartScreen en README, RAM 0/1/10 y CPU ≤ 3 % | **3** | `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/arranque.rs`, `README.md`, `tools/medir.ps1`, `src-tauri/src/main.rs` (instancia única) | Lotes 1–2 |
| **Transversal** tema oscuro | Tokens `--fondo #121212`…, contraste medido 4,5:1 / 3:1, `solo-color=0` | **3** | `src/tema.css`, `src/styles.css`, `src/panel.ts`, `tools/medir.ps1` (`-Que contraste`) | Lote 2 |
| **Transversal** estructura | Archivos ≤ ~400 líneas, módulos por responsabilidad | todos | todos los `.rs`/`.ts` | — |
| **Transversal** `tools\medir.ps1` | Herramienta única para todos los `-Que` | **1** (esqueleto) y **3** (completa) | `tools/medir.ps1` | Lote 1 |

## 2. Criterios de aceptación — comando exacto y verificación

### 2.1 Ficha 005 (catálogo de packs) — lote 2

| CA | Qué exige | Comando exacto (pc) | Verde si | Verificación en hp |
|---|---|---|---|---|
| CA-005-1 | Pack de fábrica válido | `powershell -File .\tools\medir.ps1 -Que validar-packs` | `bugs-bunny` válido, 0 descartados en `packs\` | pc-auto |
| CA-005-2 | Pack usuario descubierto | copiar pack válido a `%APPDATA%\CompanionPets\packs\`, reabrir; `powershell -File .\tools\medir.ps1 -Que packs` | `id` en catálogo con `nombre` y miniatura | pc-auto |
| CA-005-3 | Prioridad usuario | `... -Que packs -Id bugs-bunny` | una entrada y `ruta` de usuario | pc-auto |
| CA-005-4 | Pack roto no tumba app | manifest inválido en `%APPDATA%\…\packs\`, reabrir; `Get-Process -Name CompanionPets` | proceso responde, catálogo sin él, panel global con `PK-0x` | pc-auto + manual |
| CA-005-5 | Rechazo con motivo exacto | 5 packs de prueba (PK-01,02,04,05,07); `... -Que descartes` | una línea por pack con `<carpeta>` y texto §11.3 | pc-auto |
| CA-005-6 | Pack no ejecuta código | manifest con `"script":"run.bat"` y sprite `..\base.png`; `... -Que descartes` | PK-04 y PK-07; cero procesos hijos | pc-auto |
| CA-005-7 | Acciones genéricas (burro) | `... -Que eventos -Instancia <id burro> -Segundos 180` | eventos `orejas`, `rebuzno`, `cola` dentro de rangos; `git status` sin cambios en `src-tauri` | pc-auto + manual |
| CA-005-8 | Acción desconocida | pack con `tipo:"speak"`, reabrir; `... -Que descartes -Acciones` | pack válido + «acción <id> ignorada» con `tipo` | pc-auto |
| CA-005-9 | Catálogo sin descartados | `... -Que catalogo` | `id` descartados no aparecen en bandeja ni ⋮ | pc-auto + manual |
| CA-005-10 | Contrato genérico (burro) | copiar burro, instanciar, cambiar tamaño, quitar; `git status --short src-tauri src` | sin cambios de código | manual/pc |
| CA-005-11 | Validación pura testeable | `npm run test -- packs` | batería del módulo `packs` pasa; no abre ventanas | **hp-auto** si el runner es Node/TS; pc-auto si es Rust (`cargo test`) |

### 2.2 Ficha 001 (ventana y arrastre) — lotes 2 y 3

| CA | Qué exige | Comando exacto (pc) | Verde si | Verificación en hp |
|---|---|---|---|---|
| CA-001-1 | Ventana transparente sin bordes ni sombra | `powershell -File .\tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` | `IGUAL` (diff ≤ 3/canal) | pc-auto |
| CA-001-2 | Rect = dibujo (panel cerrado) | `... -Que rect -Instancia <id>` | ancho = alto×base/alto (±2 px); alto = proporcion_alto×alto_util (±2 px) | pc-auto |
| CA-001-3 | Click-through transparente | `... -Que clic-fondo` | clic a ventana de atrás; panel no se abre | pc-auto |
| CA-001-4 | Cuerpo interactivo | `... -Que clic-cuerpo` | abre el ⋮ de esa instancia; ninguna otra cambia | pc-auto |
| CA-001-5 | Arrastre 1:1 | `... -Que arrastre -Dx 200 -Dy 120` | Δx 200±1, Δy 120±1, tamaño sin cambios | pc-auto |
| CA-001-6 | Clic vs. arrastre | `... -Que clic-vs-arrastre` | clic ≤4 px/≤250 ms abre panel; 40 px mueve y no abre | pc-auto + manual (PT-23) |
| CA-001-7 | Posición recordada | mover, Salir, relanzar; `... -Que posiciones` | iguales al JSON (±0 px) | pc-auto |
| CA-001-8 | Monitor recordado | mover a 2.º monitor, reiniciar; `... -Que posiciones` | cada instancia con su `monitor` y x/y | pc-auto (requiere 2 monitores) |
| CA-001-9 | Monitor desconectado | 2 pantallas: mover, desconectar, reabrir; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | en primario, `monitor`/x/y originales intactos en JSON | pc-auto/manual |
| CA-001-10 | Siempre encima por instancia | `... -Que zorder -Instancia <id>` con navegador delante | activa→encima; apagada→detrás; otras iguales | pc-auto |
| CA-001-11 | Arrastrar trae al frente sin persistir | `... -Que zorder -Solapadas 3` | la de atrás pasa delante; JSON sin campo de orden | pc-auto |
| CA-001-12 | Instancia única | lanzar el `.exe` dos veces; `(Get-Process -Name CompanionPets).Count` | `1` | pc-auto |
| CA-001-13 | No roba foco | con Bloc de notas en primer plano; `... -Que foco -Ventana "Sin título: Bloc de notas"` | foco sigue en el Bloc de notas | pc-auto |
| CA-001-14 | Salir no deja nada vivo | «Salir»; `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | sin líneas | pc-auto |

### 2.3 Ficha 002 (animación y sprites) — lote 3

| CA | Qué exige | Comando exacto | Verde si | Verificación en hp |
|---|---|---|---|---|
| CA-002-1 | Bugs D17 en el manifest | `Get-Content .\packs\bugs-bunny\manifest.json \| ConvertFrom-Json \| Select-Object -ExpandProperty acciones \| Format-Table id,tipo,frames,duracion_frame_ms,cada_min_s,cada_max_s` | `parpadeo` 2 frames/120/3/7; `zanahoria` 8/20/60 | **hp-auto** (con `jq`/node sobre el JSON) + pc-auto |
| CA-002-2 | Parpadeo en pantalla | manual 60 s | 8–20 parpadeos, ojo cerrado ≤ ~200 ms | manual |
| CA-002-3 | Zanahoria en pantalla | manual 3 min | 3–9 zanahorias, masticación 1–2 s | manual |
| CA-002-4 | Ritmo solo escala su instancia | `... -Que eventos -Instancia <id> -Segundos 60` con 2 mascotas | rápido sube, lento baja, la otra ±0 | pc-auto |
| CA-002-5 | Pack con acciones inventadas | copiar burro a `packs\`, reabrir; `... -Que eventos -Instancia <id> -Segundos 180` | eventos de `orejas`, `rebuzno`, `cola` dentro de sus rangos | pc-auto |
| CA-002-6 | Tipo desconocido no tumba | pack con `tipo:"speak"`, reabrir | proceso vivo, se anima con las demás, panel global dice «acción <id> ignorada» | pc-auto |
| CA-002-7 | Reducir animaciones | activar en Windows, reabrir; `... -Que respiracion -Instancia <id>` | «respiración: desactivada»; manual: sigue parpadeando y comiendo | pc-auto + manual |
| CA-002-8 | Sin `requestAnimationFrame` continuo | `Select-String -Path .\src\*.ts,.\src\**\*.ts -Pattern "requestAnimationFrame"` | ninguna línea (o justificada en comentario) | **static-hp** (`grep -rn`) |
| CA-002-9 | CPU en reposo con 10 | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | media ≤ 3 % | pc-auto |
| CA-002-10 | Sprite sheets coherentes | `powershell -File .\tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` | ancho = ancho_pose×frames (±0), alto igual (±0), esquina alfa 0 | pc-auto |
| CA-002-11 | Quitar cancela temporizadores | quitar instancia en vuelo; `... -Que eventos -Instancia <id>` 60 s | «instancia inexistente», sin errores en consola | pc-auto |

### 2.4 Ficha 003 (configuración y persistencia) — lote 3

| CA | Qué exige | Comando exacto | Verde si | Verificación en hp |
|---|---|---|---|---|
| CA-003-1 | JSON con `schema_version` | `Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json \| Select-Object schema_version` | `1` | pc-auto |
| CA-003-2 | Persistencia de 7 valores por mascota | cambiar 6 controles + posición, Salir, relanzar; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | JSON con nombre, personaje, tamaño, ritmo, opacidad, siempre encima y posición; app los muestra igual | pc-auto |
| CA-003-3 | No escribe sin cambios | `(Get-Item "$env:APPDATA\CompanionPets\config.json").LastWriteTime` ×2 separadas 60 s | misma fecha | pc-auto |
| CA-003-4 | Escritura atómica | `Get-ChildItem "$env:APPDATA\CompanionPets\" -Filter "*.tmp"` durante arrastre | ningún `.tmp` huérfano; JSON parsea siempre | pc-auto |
| CA-003-5 | Techo de 10 | añadir 11; `(Get-Content ... \| ConvertFrom-Json).instancias.Count` | `10` y motivo en panel global | pc-auto |
| CA-003-6 | Quitar del medio no corre las demás | quitar 2.ª de 3; `... Select -Expand instancias` | las dos restantes conservan todo | pc-auto |
| CA-003-7 | Quitar última deja app viva | quitar todas; `Get-Process -Name CompanionPets` | proceso vivo + icono de bandeja | pc-auto |
| CA-003-8 | ⋮ de 7 controles y nada más | `... -Que panel -Instancia <id>` | 7 controles con etiqueta textual; ningún ajuste de otra | pc-auto + manual |
| CA-003-9 | Bandeja con 3 entradas exactas | `... -Que bandeja` | «Añadir mascota», «Arrancar con Windows», «Salir» y nada más | pc-auto |
| CA-003-10 | 10 cm = 378 px | poner 10 cm; `... -Que alto -Instancia <id>` | 378±2 px en 1080 útiles; cm recalculado 10±0,1 | pc-auto |
| CA-003-11 | Proporción sobrevive monitor | mover 1080→1440; `Get-Content "$env:APPDATA\CompanionPets\config.json"` | `proporcion_alto` igual; `tamano_cm` recalculado | pc-auto |
| CA-003-12 | Opacidad no afecta panel | 0,35; `... -Que alpha -Instancia <id> -Panel abierto` | personaje alfa ≈0,35; panel 1,0 | pc-auto |
| CA-003-13 | Corrupto se respalda | `Set-Content ... "basura{"` → reabrir → `Get-ChildItem "$env:APPDATA\CompanionPets\*.bak-*"` | ≥1 `.bak-*` y JSON nuevo parsea | pc-auto |
| CA-003-14 | Contraste oscuro | `... -Que contraste` | texto ≥4,5:1; grande/controles ≥3:1; `solo-color=0` | pc-auto |
| CA-003-15 | Foco, teclado, etiquetas | `... -Que foco` + manual | anillo visible en cada control; Tab recorre 7; Esc cierra | pc-auto + manual |
| CA-003-16 | Tamaño anunciado como número | manual + `... -Que panel -Instancia <id>` | «10 cm» como texto | pc-auto + manual |
| CA-003-17 | Salir solo desde bandeja | `... -Que panel -Instancia <id>` + Salir + `Get-Process ...` | ⋮ sin Salir/Añadir/Arrancar; tras Salir sin procesos | pc-auto |

### 2.5 Ficha 004 (empaquetado y arranque) — lote 3

| CA | Qué exige | Comando exacto | Verde si | Verificación en hp |
|---|---|---|---|---|
| CA-004-1 | Release compila y produce `.exe` | `npm run tauri build` → `Get-Item .\src-tauri\target\release\CompanionPets.exe` | sin error y archivo existe | pc-only (hp no tiene cargo) |
| CA-004-2 | `.exe` 5–10 MB | `(Get-Item .\src-tauri\target\release\CompanionPets.exe).Length / 1MB` | 5–10 | pc-only |
| CA-004-3 | Existe instalador | `Get-ChildItem .\src-tauri\target\release\bundle -Recurse -Include *.msi,*.exe` | ≥1 `.msi` y ≥1 NSIS | pc-only |
| CA-004-4 | `packs` junto al `.exe` | `Get-ChildItem .\src-tauri\target\release\packs -Directory` | `bugs-bunny` con manifest y `sprites\` | pc-only |
| CA-004-5 | Arranque Windows reversible | activar → `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run`; desactivar → repetir | activa: entrada con ruta del `.exe`; desactiva: no existe en Run ni Programador | pc-auto + manual (PT-19) |
| CA-004-6 | Cero red | `... -Que red -Minutos 5` | cero conexiones salientes del proceso e hijos WebView2 | pc-auto |
| CA-004-7 | RAM 0/1/10 | `... -Que ram -Mascotas 0|1|10` | imprime `WorkingSet64` sumado y terna escrita en §7 con fecha y pantalla | pc-auto |
| CA-004-8 | CPU con 10 ≤ 3 % | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | media ≤ 3 % | pc-auto |
| CA-004-9 | Sin crecimiento 8 h | `... -Que ram -Mascotas 10 -Horas 8` o dos mediciones separadas 8 h | final ≤ inicial × 1,10 | pc-auto (largo) |
| CA-004-10 | Desinstalar conserva config | desinstalar → `Test-Path "$env:APPDATA\CompanionPets\config.json"` + comando CA-004-5 | `True` y sin entrada de arranque | manual (PT-22) |
| CA-004-11 | SmartScreen documentado | `Select-String -Path .\README.md -Pattern "SmartScreen"` | ≥1 línea con el aviso y cómo continuar | **static-hp** |
| CA-004-12 | Nombre en un solo sitio | `Select-String -Path .\src-tauri\tauri.conf.json,.\package.json -Pattern "CompanionPets"` | aparece en ambos; sin restos de `BugsBunnyPet` | **static-hp** |

### 2.6 Pruebas PT del SDD (§14) que no tienen CA numerado propio o cruzan fichas

| PT | Qué | Tipo | Comando/cómo | Lote |
|---|---|---|---|---|
| PT-28 | Instancia huérfana conserva posición | comando | renombrar carpeta de pack en uso, reabrir; `Get-Content config.json` → fila en `instancias_huerfanas` con x/y; restaurar → vuelve | 2/3 (config + packs) |
| PT-29 | Campos desconocidos se conservan (Q-05) | comando | añadir `"campo_futuro": 1` a una instancia, cambiar tamaño desde ⋮, releer JSON → sigue | 3 |
| PT-30 | Reinstalar conserva mascotas | comando | instalar con 3 mascotas; JSON las 3 con posiciones | 3 (pc) |
| PT-31 | `.exe` movido de carpeta | manual | copiar `.exe`+`packs\` → arranca; copiar solo `.exe` → packs de usuario + aviso | 3 |
| PT-32 | Prioridad usuario sobre fábrica | comando | `medir.ps1 -Que packs -Id bugs-bunny` | 2 |
| PT-33 | Los 10 códigos `PK-*` | comando | batería de packs; `-Que descartes` | 2 |
| PT-34 | Catálogo sin descartados + miniatura | comando + manual | `-Que catalogo` + abrir «Añadir mascota» | 2 |
| PT-35 | La instancia es la unidad | comando | dos bugs distintos (5 y 15 cm) → `-Que instancias` dos filas | 3 |
| PT-36 | Independencia entre instancias | comando | 3 mascotas, cambiar ritmo/opacidad/encima de una → otras intactas | 3 |
| PT-37 | Dos paneles con lo suyo y nada más | comando + manual | `-Que panel` y `-Que bandeja` | 3 |
| PT-38 | ~400 líneas/archivo | comando | `Get-ChildItem .\src,.\src-tauri\src -Recurse -Include *.ts,*.tsx,*.rs \| ForEach-Object { [pscustomobject]@{F=$_.FullName;N=(Get-Content $_).Count} } \| Where-Object { $_.N -gt 400 }` | todos (**static-hp** con `find`/`wc -l`) |
| PT-39 | Opacidad del personaje, no del panel | comando | `-Que alpha -Instancia <id> -Panel abierto` | 3 |

## 2.6.1 Mapa PT → CA (para que ningún PT del SDD §14 quede sin destino)

| PT | CA que lo verifica | Tipo | PT | CA que lo verifica | Tipo |
|---|---|---|---|---|---|
| PT-01 | CA-001-1 | pc-auto | PT-21 | CA-004-11 + manual | manual/static-hp |
| PT-02 | CA-001-3 | pc-auto | PT-22 | CA-004-10 | manual |
| PT-03 | CA-001-5 | pc-auto | PT-23 | CA-001-6 (umbral) | manual |
| PT-04 | CA-001-7, CA-001-8 | pc-auto | PT-24 | manual (DPI mixto) | manual |
| PT-05 | CA-002-1 + CA-002-2/3 | comando + manual | PT-25 | CA-002-10 | pc-auto |
| PT-06 | CA-002-5, CA-005-7, CA-005-10 | comando + manual | PT-26 | CA-002-4 | pc-auto |
| PT-07 | CA-005-4 | pc-auto | PT-27 | CA-002-7 | pc-auto + manual |
| PT-08 | CA-003-5 | pc-auto | PT-28 | tabla 2.6 | pc-auto |
| PT-09 | CA-003-10, CA-003-11 | pc-auto | PT-29 | tabla 2.6 | pc-auto |
| PT-10 | CA-003-2, CA-003-3, CA-003-4 | pc-auto | PT-30 | tabla 2.6 | pc-auto |
| PT-11 | CA-004-7 | pc-auto | PT-31 | tabla 2.6 | manual |
| PT-12 | CA-002-9, CA-004-8 | pc-auto | PT-32 | tabla 2.6 | pc-auto |
| PT-13 | CA-004-2 | pc-only | PT-33 | tabla 2.6 | pc-auto |
| PT-14 | CA-003-14 | pc-auto | PT-34 | tabla 2.6 | pc-auto + manual |
| PT-15 | CA-003-15, CA-003-16 | pc-auto + manual | PT-35 | tabla 2.6 | pc-auto |
| PT-16 | CA-004-6 | pc-auto | PT-36 | tabla 2.6 | pc-auto |
| PT-17 | CA-001-14 | pc-auto | PT-37 | tabla 2.6 | pc-auto + manual |
| PT-18 | CA-001-12 | pc-auto | PT-38 | tabla 2.6 | **static-hp** |
| PT-19 | CA-004-5 | manual + pc-auto | PT-39 | tabla 2.6 | pc-auto |
| PT-20 | CA-003-13 | pc-auto | | | |

## 3. Comandos de arranque esperados (para `package.json` y README)

```powershell
npm install
npm run tauri dev        # desarrollo (requiere pc + Rust msvc)
npm run tauri build      # release → src-tauri\target\release\CompanionPets.exe
npm run test             # batería del contrato de packs (sin ventanas)
powershell -File .\tools\medir.ps1 -Que <que>
```

En hp solo son ejecutables `npm install` (si hay red/registry) y `npm run test` /
`npm run build` (frontend) — **no** `npm run tauri dev|build` (sin cargo, y el binario es de Windows).

## 4. Conflictos detectados en la lectura única (el SDD manda)

| # | Dónde | Conflicto | Resolución que se implementa | Duda para el paso de código |
|---|---|---|---|---|
| 1 | Ficha 003 flujo 1 vs. §4 CU-01 y §8.1 | Ficha 003 dice «si no existe [config.json], genera defaults: una instancia del pack de fábrica en el centro»; CU-01 dice «si no hay ninguna instancia guardada, arranca con **una** instancia del pack de fábrica». El CA-003-7 exige que quitar todas deje 0 instancias (bandeja viva). | Defaults solo cuando el archivo **no existe o no tiene `instancias`**: una instancia de fábrica centrada. Si el JSON existe con `instancias: []`, se respeta el vacío (0 mascotas + bandeja). | confirmar en `pruebas` que arrancar con `instancias: []` no re-crea una mascota |
| 2 | Ficha 002 (cifras D17) vs. tabla §11.4 | Ficha 002 dice «zanahoria: 8 frames, 200 ms/frame = 1,6 s» y a la vez «masticada 1–2 s»; §11.4 dice 200 ms (1,6 s en total) y `cada_min_s: 20 / cada_max_s: 60`. | Manifest de fábrica: `frames: 8`, `duracion_frame_ms: 200`, `cada_min_s: 20`, `cada_max_s: 60`, `veces: 1`. La «masticación 1–2 s» es el tramo en pantalla de 1,6 s (cae dentro). `parpadeo`: 2 frames, `duracion_frame_ms: 120` (ojo cerrado 120 ms), `cada_min_s: 3`, `cada_max_s: 7`. | — |
| 3 | Ficha 002 flujo 8 vs. §8.1 | Valores de `ritmo` en JSON sin tilde (`lento`, `normal`, `rapido`); etiquetas con tilde. | JSON sin tilde; UI «Lento · Normal · Rápido». | — |
| 4 | Ficha 001 CA-001-2 vs. §9.1 | Rect = dibujo **con el panel cerrado**; con panel abierto la ventana crece 280 px y vuelve al cerrar. | `ventana.rs`: `redimensionar_para_panel(id, abierto)`; hit-test cubre el panel abierto. | — |
| 5 | `CLAUDE.md` y ficha 003 vs. `VISTA_PREVIA` de las tareas | El SDD dice «nada de localhost, backend, servidor»; la vista previa de JOZ-PLANE pide `vista: {cmd, ruta}` con un servidor de desarrollo. | La app no tiene servidor: la vista previa **puede** ser Vite (`vite --port {puerto} --host`), pero eso es un servidor de *desarrollo del frontend*, no de la app empaquetada (WebView2 carga `dist/`). El paso `implementar` decide: si declara `vista`, es `npx vite --port {puerto} --host 0.0.0.0` sobre `src/` con datos de prueba en navegador (sin Tauri, sin red real). | **duda anotada**: declarar `vista` en `config.json` cuando el lote 1 tenga frontend servible en Vite; si el lote 1 no usa Vite, no se declara |
| 6 | Ficha 005 CA-005-11 | «`npm run test -- packs` (o el runner que se fije al implementar)» — el runner no está fijado. | Se fija **Vitest** (o `node --test` + `tsx`) para la validación **en TS** si el módulo `packs` se escribe también en TS para el frontend; y `cargo test` para la validación **en Rust** (fuente de verdad). El paso de código decide uno solo y lo documenta; lo mínimo: la validación pura en Rust con `cargo test` y, si hay copia TS, probarla con `npm run test`. | **duda anotada**: evitar dos implementaciones de la misma validación; preferir Rust (`cargo test`) y exponer el resultado por IPC; en hp `cargo test` no corre → CA-005-11 queda pc-auto |
| 7 | Ficha 004 CA-004-4 | `packs\` junto al `.exe` en `target\release\packs` — Tauri copia `resources`/`bundle.resources` en el instalador, no necesariamente en `target\release\`. | En `tauri.conf.json` declarar `bundle.resources: ["../packs/**"]` y verificar el path real que produce Tauri 2; si Tauri 2 no deja `target\release\packs\`, un script `postbuild` lo copia junto al `.exe`. | **duda anotada** para el lote 3 (se resuelve en pc) |
| 8 | Ficha 003 CA-003-17 y `Salir` | El ⋮ no tiene Salir; solo bandeja (§9.2, §16.4). | `panel.ts` sin ninguna entrada global; `bandeja.rs` con exactamente 3 entradas. | — |
| 9 | `%APPDATA%` | En hp no existe `%APPDATA%`; las rutas de config son de Windows. | Todo el código Rust usa `dirs::config_dir()`/`app_data_dir` de Tauri (en Windows = `%APPDATA%\CompanionPets\`), nunca una ruta literal. | — |
| 10 | Idiomas/estilo | RNF-IDIOMA solo español; comentarios cortos en español, ≤400 líneas (CLAUDE.md + joz-house-style). | Aplicar en todos los lotes; `tools/medir.ps1` en español también. | — |

## 5. Handoff

- **Hecho:** lectura única de `.joz-plane/contexto` completo; índice de ejecución (este archivo); 3 lotes en
  `planes/lotes/`.
- **Archivos tocados:** `.joz-plane/contexto/planes/000-indice-ejecucion.md`,
  `.joz-plane/contexto/planes/lotes/001-esqueleto.md`, `002-nucleo-packs-ventana.md`,
  `003-interfaz-empaquetado.md`.
- **Falta:** paso `implementar` (código por lotes, en orden 1→2→3; verificación real en pc),
  `pruebas` (correr CA/PT en pc; hp-auto lo que aplique), `cierre` (trazabilidad + README).
- **Dudas abiertas (no bloquean):** #5 vista previa Vite, #6 runner de tests de packs, #7 copia de `packs\`
  junto al `.exe`.
