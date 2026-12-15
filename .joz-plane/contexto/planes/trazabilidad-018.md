# Trazabilidad — plan `018-implementar-companionpets-motor-de-masc` (cierre, 2026-12-15)

> Cierre del SDD `008-convertir-el-sdd-de-una-mascota-bugs-bu` sobre el mapa
> `.joz-plane/contexto/planes/000-indice-ejecucion.md`.
> Regla de este documento: **verde solo con prueba corrida en esta sesión**; lo que no se corrió
> o no existe se anota como **deuda** con su error literal. No se reimplementó nada.

## 0. Veredicto en una línea

**El SDD está documentado, pero el plan `018` quedó bloqueado: no existe una línea de código de
la app.** El paso `implementar` nunca se ejecutó (solo corrieron `preparar`, `pruebas` y este
`cierre`). Los **65 CA** del índice, los **34 RF** y los **12 PT** sin CA propio quedan como
**deuda**, no como verdes. Las fichas y el SDD siguen siendo la especificación firmada.

Evidencia de este turno (comandos y salida literal en hp):

| Comando | Salida |
|---|---|
| `ls src src-tauri packs tools package.json README.md` | `ls: cannot access 'src': No such file or directory` (y los otros cinco, igual); `rc=2` |
| `git log --oneline -3` | `08e2cc8 chore(joz): 019 Maratón de pruebas y parches` · `72b16e0 chore(joz): 018 Índice y lotes` · `1fcfef3 chore(joz): punto de partida …` |
| `grep -oE 'CA-[0-9]{3}-[0-9]+' …/000-indice-ejecucion.md \| sort -u \| wc -l` | `65` |
| `find . -path ./.git -prune -o -type f -print` | solo `.joz-plane/`, `CLAUDE.md`, `.gitignore`; ningún `.ts`, `.rs`, `package.json` ni `README.md` en la raíz |
| `grep -c "CA-" .joz-plane/contexto/planes/trazabilidad-018.md` | ver §8 (criterio de terminado) |

La prueba completa de la maratón (los 65 CA con su error literal) está en
`.joz-plane/contexto/planes/019-informe-pruebas.md` §5; aquí se resume por CA con su destino.

## 1. Requisitos funcionales RF-001…RF-034

Todos: **estado = deuda** (sin implementación). «Dónde» nombra el archivo que el lote crea y la
ficha que lo exige; el detalle de prueba está en el CA de la tabla §2.

| RF | Qué exige (resumen) | Ficha | Dónde queda (archivo planificado) | CA que lo prueba | Estado |
|---|---|---|---|---|---|
| RF-001 | Descubre packs en 2 rutas; gana usuario | 005 | `src-tauri/src/packs.rs` | CA-005-1, CA-005-2, CA-005-3 | deuda |
| RF-002 | Pack inválido no se lista, la app sigue | 005 | `packs.rs` (validador puro) | CA-005-4, CA-005-5 | deuda |
| RF-003 | Catálogo en bandeja y ⋮ con nombre/miniatura | 005 | `comandos.rs`, `bandeja.rs`, `panel.ts` | CA-005-2, CA-005-9 | deuda |
| RF-004 | El pack no ejecuta código | 005 | `packs.rs` (PK-04/PK-07) | CA-005-6 | deuda |
| RF-005 | Acciones genéricas del pack | 002 | `src/animacion.ts` | CA-005-7, CA-002-5 | deuda |
| RF-006 | Tipo desconocido no tumba el pack | 002 | `packs.rs` (PK-10), panel global | CA-005-8, CA-002-6 | deuda |
| RF-007 | N instancias, techo 10 | 003 | `instancias.rs` | CA-003-5, PT-35 | deuda |
| RF-008 | `id` opaco + `nombre`; índice no es identidad | 003 | `config.rs`, `instancias.rs` | CA-003-6, PT-35 | deuda |
| RF-009 | Añadir mascota sin tapar a otra | 003 | `bandeja.rs`, `instancias.rs` | CA-003-9, PT-34 | deuda |
| RF-010 | Cambiar personaje conserva posición/tamaño/opacidad | 003 | `instancias.rs`, `panel.ts` | PT-36 | deuda |
| RF-011 | Quitar sin tocar a las demás; última → bandeja viva | 003 | `instancias.rs` | CA-003-6, CA-003-7 | deuda |
| RF-012 | Arrastrar trae al frente sin persistir z-order | 001 | `ventana.rs` | CA-001-11 | deuda |
| RF-013 | Ventana transparente, sin bordes ni sombra | 001 | `ventana.rs`, `tauri.conf.json` | CA-001-1 | deuda |
| RF-014 | Click-through por píxel (alfa +4 px) | 001 | `src/hittest.ts`, `ventana.rs` | CA-001-3, CA-001-4 | deuda |
| RF-015 | Arrastre 1:1 | 001 | `src/instancia.ts`, `ventana.rs` | CA-001-5 | deuda |
| RF-016 | Memoria de posición y monitor; huérfana conserva | 001 | `config.rs`, `ventana.rs` | CA-001-7, CA-001-8, CA-001-9, PT-28 | deuda |
| RF-017 | Tamaño en cm 5–20 por instancia | 003 | `config.rs`, `panel.ts` | CA-003-10, CA-001-2 | deuda |
| RF-018 | Cambio de monitor conserva proporción y recalcula cm | 003 | `config.rs`, `ventana.rs` | CA-003-11 | deuda |
| RF-019 | Siempre encima conmutable por instancia | 001 | `ventana.rs` | CA-001-10 | deuda |
| RF-020 | Ritmo por instancia | 002 | `src/animacion-timers.ts` | CA-002-4 | deuda |
| RF-021 | Opacidad 0,3–1,0 sin afectar al panel | 003 | `src/estilos.css`, `panel.ts` | CA-003-12, PT-39 | deuda |
| RF-022 | Acciones según rangos del manifest y ritmo | 002 | `animacion.ts`, `animacion-timers.ts` | CA-002-2, CA-002-3, CA-002-4 | deuda |
| RF-023 | Personalidad de Bugs (D17) en el pack de fábrica | 002 | `packs/bugs-bunny/manifest.json` | CA-002-1 | deuda |
| RF-024 | Reducir animaciones apaga respiración, no parpadeo/zanahoria | 002 | `src/animacion.ts`, `estilos.css` | CA-002-7 | deuda |
| RF-025 | Sin bucle continuo por frame | 002 | `animacion.ts` | CA-002-8 | deuda |
| RF-026 | Panel ⋮ con sus 7 controles | 003 | `src/panel.ts` | CA-003-8, CA-003-15, CA-003-16 | deuda |
| RF-027 | Bandeja con 3 entradas exactas | 003 | `src-tauri/src/bandeja.rs` | CA-003-9 | deuda |
| RF-028 | Arranque con Windows reversible | 004 | `src-tauri/src/arranque.rs` | CA-004-5 | deuda |
| RF-029 | Cero red | 004 | `tauri.conf.json`, `Cargo.toml` (sin plugins de red) | CA-004-6 | deuda |
| RF-030 | `config.json` versionado, atómico y agrupado | 003 | `src-tauri/src/config.rs` | CA-003-1, CA-003-2, CA-003-3, CA-003-4 | deuda |
| RF-031 | Recuperación: `.bak-*`, sin permiso → memoria + aviso | 003 | `config.rs` | CA-003-13 | deuda |
| RF-032 | Salir desde la bandeja, sin huérfanos | 003 | `bandeja.rs`, `main.rs` | CA-001-14, CA-003-17 | deuda |
| RF-033 | Instancia única | 001 | `src-tauri/src/main.rs` | CA-001-12 | deuda |
| RF-034 | No roba el foco al arrancar | 001 | `ventana.rs`, `main.rs` | CA-001-13 | deuda |

Cobertura: 34/34 RF tienen ficha y CA asignado (0 huérfanos).

## 2. Criterios de aceptación CA por ficha (65/65)

Leyenda de prueba: **hp-auto** = comando ejecutable en hp; **pc-auto** = comando en pc
(`tools\medir.ps1` o PowerShell); **manual** = a ojo/acción humana; **pc-only** = build en pc.
Estado de todos: **deuda** (no existe el código; error de referencia:
`ls: cannot access 'src': No such file or directory` / `npm error code ENOENT … Could not read
package.json`). «Dónde» = archivo planificado según `000-indice-ejecucion.md` §1.

### 2.1 Ficha 005 — catálogo de packs (11 CA)

| CA | Qué exige | Dónde queda | Prueba (comando del índice) | Tipo | Estado |
|---|---|---|---|---|---|
| CA-005-1 | Pack de fábrica válido | `packs/bugs-bunny/`, `src-tauri/src/packs.rs`, `tools/medir.ps1` | `medir.ps1 -Que validar-packs` | pc-auto | deuda |
| CA-005-2 | Pack usuario descubierto | `packs.rs`, `comandos.rs` | `medir.ps1 -Que packs` | pc-auto | deuda |
| CA-005-3 | Prioridad del usuario | `packs.rs` | `medir.ps1 -Que packs -Id bugs-bunny` | pc-auto | deuda |
| CA-005-4 | Pack roto no tumba la app | `packs.rs`, `bandeja.rs` | `medir.ps1 -Que descartes` + `Get-Process -Name CompanionPets` | pc-auto + manual | deuda |
| CA-005-5 | Rechazo con motivo exacto (PK-01…07) | `packs.rs`, `packs-prueba/` | `medir.ps1 -Que descartes` | pc-auto | deuda |
| CA-005-6 | Pack no ejecuta código | `packs.rs` (PK-04/PK-07) | `medir.ps1 -Que descartes` | pc-auto | deuda |
| CA-005-7 | Acciones genéricas (burro) | `packs/shrek-donkey/`, `src/animacion.ts` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | pc-auto + manual | deuda |
| CA-005-8 | Acción desconocida avisa | `packs.rs` (PK-10) | `medir.ps1 -Que descartes -Acciones` | pc-auto | deuda |
| CA-005-9 | Catálogo sin descartados | `bandeja.rs`, `panel.ts` | `medir.ps1 -Que catalogo` | pc-auto + manual | deuda |
| CA-005-10 | Contrato genérico (burro) | `packs/shrek-donkey/` | instanciar/cambiar/quitar + `git status --short src-tauri src` | manual/pc | deuda |
| CA-005-11 | Validación pura testeable | `src-tauri/src/packs.rs` (+ tests) | `npm run test -- packs` o `cargo test` | hp-auto si runner TS; si no pc-auto | deuda |

### 2.2 Ficha 001 — ventana y arrastre (14 CA)

| CA | Qué exige | Dónde queda | Prueba | Tipo | Estado |
|---|---|---|---|---|---|
| CA-001-1 | Ventana transparente sin bordes ni sombra | `ventana.rs`, `tauri.conf.json` | `medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` | pc-auto | deuda |
| CA-001-2 | Rect = dibujo | `ventana.rs`, `config.rs` | `medir.ps1 -Que rect -Instancia <id>` | pc-auto | deuda |
| CA-001-3 | Click-through en transparente | `src/hittest.ts`, `ventana.rs` | `medir.ps1 -Que clic-fondo` | pc-auto | deuda |
| CA-001-4 | Cuerpo interactivo abre ⋮ | `src/instancia.ts` | `medir.ps1 -Que clic-cuerpo` | pc-auto | deuda |
| CA-001-5 | Arrastre 1:1 | `ventana.rs`, `instancia.ts` | `medir.ps1 -Que arrastre -Dx 200 -Dy 120` | pc-auto | deuda |
| CA-001-6 | Clic vs. arrastre (≤4 px, ≤250 ms) | `src/instancia.ts` | `medir.ps1 -Que clic-vs-arrastre` | pc-auto + manual (PT-23) | deuda |
| CA-001-7 | Posición recordada | `config.rs`, `ventana.rs` | `medir.ps1 -Que posiciones` | pc-auto | deuda |
| CA-001-8 | Monitor recordado | `config.rs` | `medir.ps1 -Que posiciones` | pc-auto (2 monitores) | deuda |
| CA-001-9 | Monitor desconectado no sobrescribe | `ventana.rs`, `config.rs` | `Get-Content "$env:APPDATA\CompanionPets\config.json"` | pc-auto/manual | deuda |
| CA-001-10 | Siempre encima por instancia | `ventana.rs` | `medir.ps1 -Que zorder -Instancia <id>` | pc-auto | deuda |
| CA-001-11 | Arrastrar trae al frente sin persistir | `ventana.rs` | `medir.ps1 -Que zorder -Solapadas 3` | pc-auto | deuda |
| CA-001-12 | Instancia única | `main.rs` | lanzar `.exe` dos veces → `(Get-Process -Name CompanionPets).Count` = `1` | pc-auto | deuda |
| CA-001-13 | No roba el foco | `ventana.rs`, `main.rs` | `medir.ps1 -Que foco -Ventana "Sin título: Bloc de notas"` | pc-auto | deuda |
| CA-001-14 | Salir no deja nada vivo | `main.rs`, `bandeja.rs` | `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | pc-auto | deuda |

### 2.3 Ficha 002 — animación y sprites (11 CA)

| CA | Qué exige | Dónde queda | Prueba | Tipo | Estado |
|---|---|---|---|---|---|
| CA-002-1 | Bugs D17 en el manifest | `packs/bugs-bunny/manifest.json` | `Get-Content …manifest.json \| ConvertFrom-Json …` / `jq` | hp-auto + pc-auto | deuda |
| CA-002-2 | Parpadeo en pantalla | `animacion.ts`, `animacion-timers.ts` | manual 60 s | manual | deuda |
| CA-002-3 | Zanahoria en pantalla | `animacion.ts`, `animacion-timers.ts` | manual 3 min | manual | deuda |
| CA-002-4 | Ritmo solo escala su instancia | `animacion-timers.ts` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 60` | pc-auto | deuda |
| CA-002-5 | Pack con acciones inventadas | `packs/shrek-donkey/`, `animacion.ts` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | pc-auto | deuda |
| CA-002-6 | Tipo desconocido no tumba | `packs.rs`, `panel.ts` | `medir.ps1 -Que descartes` + proceso vivo | pc-auto | deuda |
| CA-002-7 | Reducir animaciones | `animacion.ts`, `estilos.css` | `medir.ps1 -Que respiracion -Instancia <id>` | pc-auto + manual | deuda |
| CA-002-8 | Sin `requestAnimationFrame` continuo | `src/*.ts` | `grep -rn "requestAnimationFrame" src/` | static-hp | deuda (sin `src/`) |
| CA-002-9 | CPU en reposo con 10 ≤ 3 % | `animacion*.ts`, `ventana.rs` | `Get-Counter '\Process(CompanionPets*)\% Processor Time' …` | pc-auto | deuda |
| CA-002-10 | Sprite sheets coherentes | `packs/bugs-bunny/sprites/` | `medir.ps1 -Que sprites -Pack packs\bugs-bunny` | pc-auto | deuda |
| CA-002-11 | Quitar cancela temporizadores | `animacion-timers.ts`, `instancias.rs` | `medir.ps1 -Que eventos -Instancia <id>` 60 s | pc-auto | deuda |

### 2.4 Ficha 003 — configuración y persistencia (17 CA)

| CA | Qué exige | Dónde queda | Prueba | Tipo | Estado |
|---|---|---|---|---|---|
| CA-003-1 | JSON con `schema_version` | `config.rs` | `Get-Content …config.json \| ConvertFrom-Json \| Select-Object schema_version` | pc-auto | deuda |
| CA-003-2 | Persistencia de 7 valores por mascota | `config.rs`, `panel.ts` | cambiar controles + posición, reabrir, `Get-Content …config.json` | pc-auto | deuda |
| CA-003-3 | No escribe sin cambios | `config.rs` (agrupado) | `(Get-Item …config.json).LastWriteTime` ×2 (60 s) | pc-auto | deuda |
| CA-003-4 | Escritura atómica `.tmp` + rename | `config.rs` | `Get-ChildItem … -Filter "*.tmp"` durante arrastre | pc-auto | deuda |
| CA-003-5 | Techo de 10 con aviso | `instancias.rs`, `bandeja.rs` | añadir 11 → `.instancias.Count` = `10` | pc-auto | deuda |
| CA-003-6 | Quitar del medio no corre las demás | `instancias.rs` | quitar 2.ª de 3 → `Select -Expand instancias` | pc-auto | deuda |
| CA-003-7 | Quitar la última deja la app viva | `instancias.rs`, `bandeja.rs` | `Get-Process -Name CompanionPets` + icono | pc-auto | deuda |
| CA-003-8 | ⋮ de 7 controles y nada más | `panel.ts`, `panel.html` | `medir.ps1 -Que panel -Instancia <id>` | pc-auto + manual | deuda |
| CA-003-9 | Bandeja con 3 entradas exactas | `bandeja.rs` | `medir.ps1 -Que bandeja` | pc-auto | deuda |
| CA-003-10 | 10 cm = 378 px (1080 útiles) | `config.rs`, `ventana.rs` | `medir.ps1 -Que alto -Instancia <id>` | pc-auto | deuda |
| CA-003-11 | Proporción sobrevive cambio de monitor | `config.rs`, `ventana.rs` | 1080→1440 → `Get-Content …config.json` | pc-auto | deuda |
| CA-003-12 | Opacidad no afecta al panel | `estilos.css`, `panel.ts` | `medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | pc-auto | deuda |
| CA-003-13 | Corrupto se respalda `.bak-*` | `config.rs` | `Set-Content … "basura{"` → reabrir → `Get-ChildItem …*.bak-*` | pc-auto | deuda |
| CA-003-14 | Contraste oscuro (4,5:1 / 3:1, sin solo-color) | `src/tema.css`, `src/estilos.css`, `tools/medir.ps1` | `medir.ps1 -Que contraste` | pc-auto | deuda |
| CA-003-15 | Foco, teclado y etiquetas | `panel.ts`, `panel.html` | `medir.ps1 -Que foco` + manual | pc-auto + manual | deuda |
| CA-003-16 | Tamaño anunciado como número («10 cm») | `panel.ts` | manual + `medir.ps1 -Que panel -Instancia <id>` | pc-auto + manual | deuda |
| CA-003-17 | Salir solo desde la bandeja | `panel.ts` (sin Salir), `bandeja.rs` | `medir.ps1 -Que panel` + Salir + `Get-Process` | pc-auto | deuda |

### 2.5 Ficha 004 — empaquetado y arranque (12 CA)

| CA | Qué exige | Dónde queda | Prueba | Tipo | Estado |
|---|---|---|---|---|---|
| CA-004-1 | Release compila y produce `.exe` | `package.json`, `src-tauri/Cargo.toml`, `src-tauri/target/` | `npm run tauri build` + `Get-Item …CompanionPets.exe` | pc-only (hp sin cargo) | deuda |
| CA-004-2 | `.exe` 5–10 MB | build release | `(Get-Item …CompanionPets.exe).Length / 1MB` | pc-only | deuda |
| CA-004-3 | Existe instalador `.msi` + NSIS | `tauri.conf.json` bundle | `Get-ChildItem …bundle -Recurse -Include *.msi,*.exe` | pc-only | deuda |
| CA-004-4 | `packs\` junto al `.exe` | `tauri.conf.json` resources / script postbuild | `Get-ChildItem .\src-tauri\target\release\packs -Directory` | pc-only | deuda |
| CA-004-5 | Arranque Windows reversible | `arranque.rs` | `Get-ItemProperty HKCU:\…\Run` (activar/desactivar) | pc-auto + manual (PT-19) | deuda |
| CA-004-6 | Cero red | `Cargo.toml`, `tauri.conf.json` | `medir.ps1 -Que red -Minutos 5` | pc-auto | deuda |
| CA-004-7 | RAM 0/1/10 | `main.rs`, `ventana.rs` | `medir.ps1 -Que ram -Mascotas 0\|1\|10` | pc-auto | deuda |
| CA-004-8 | CPU con 10 ≤ 3 % | `animacion*.ts` | `Get-Counter '\Process(CompanionPets*)\% Processor Time' …` | pc-auto | deuda |
| CA-004-9 | Sin crecimiento 8 h | motor + ventanas | `medir.ps1 -Que ram -Mascotas 10 -Horas 8` | pc-auto (largo) | deuda |
| CA-004-10 | Desinstalar conserva config | instalador | desinstalar → `Test-Path …config.json` + CA-004-5 | manual (PT-22) | deuda |
| CA-004-11 | SmartScreen documentado | `README.md` | `Select-String -Path .\README.md -Pattern "SmartScreen"` | static-hp | **parcial**: README raíz creado en este cierre con el aviso; la app no existe → deuda de CA |
| CA-004-12 | Nombre `CompanionPets` en un solo sitio | `src-tauri/tauri.conf.json`, `package.json` | `Select-String … -Pattern "CompanionPets"` | static-hp | deuda (sin `package.json`/`tauri.conf.json`) |

### 2.6 PT del SDD §14 sin CA propio (12 PT)

| PT | Qué comprueba | Dónde queda | Prueba | Tipo | Estado |
|---|---|---|---|---|---|
| PT-28 | Instancia huérfana conserva posición | `config.rs`, `packs.rs` | renombrar pack en uso → `Get-Content config.json` → `instancias_huerfanas` | pc-auto | deuda |
| PT-29 | Campos desconocidos se conservan (Q-05) | `config.rs` | añadir `"campo_futuro": 1`, cambiar tamaño, releer JSON | pc-auto | deuda |
| PT-30 | Reinstalar conserva mascotas | instalador + `%APPDATA%` | instalar con 3 mascotas → JSON las 3 | pc-auto | deuda |
| PT-31 | `.exe` movido de carpeta | empaquetado | copiar `.exe`+`packs\` → arranca; solo `.exe` → packs de usuario | manual | deuda |
| PT-32 | Prioridad usuario sobre fábrica | `packs.rs` | `medir.ps1 -Que packs -Id bugs-bunny` | pc-auto | deuda |
| PT-33 | Los 10 códigos `PK-*` | `packs.rs`, `packs-prueba/` | batería de packs + `medir.ps1 -Que descartes` | pc-auto | deuda |
| PT-34 | Catálogo sin descartados + miniatura | `bandeja.rs`, `panel.ts` | `medir.ps1 -Que catalogo` + abrir «Añadir mascota» | pc-auto + manual | deuda |
| PT-35 | La instancia es la unidad | `instancias.rs` | dos bugs (5 y 15 cm) → `medir.ps1 -Que instancias` dos filas | pc-auto | deuda |
| PT-36 | Independencia entre instancias | `instancias.rs`, `panel.ts` | 3 mascotas, cambiar ritmo/opacidad/encima de una | pc-auto | deuda |
| PT-37 | Dos paneles con lo suyo y nada más | `panel.ts`, `bandeja.rs` | `medir.ps1 -Que panel` y `-Que bandeja` | pc-auto + manual | deuda |
| PT-38 | ~400 líneas por archivo | todos los `.ts`/`.rs` | `Get-ChildItem .\src,.\src-tauri\src -Recurse -Include *.ts,*.tsx,*.rs \| … N -gt 400` | static-hp (`find`/`wc -l`) | deuda (sin fuentes) |
| PT-39 | Opacidad del personaje, no del panel | `estilos.css`, `panel.ts` | `medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | pc-auto | deuda |

## 3. Requisitos no funcionales (RNF)

| RNF | Qué exige | Dónde queda | Verificación | Estado |
|---|---|---|---|---|
| RNF-PLATAFORMA | Windows 11 x64, Tauri 2 + Rust `msvc`, WebView2 | `tauri.conf.json`, `Cargo.toml` | CA-004-1…3 en pc | deuda |
| RNF-RAM | base ≤ 60 MB, ≤ 40 MB/mascota, 10 ≤ 460 MB (Q-02) | `ventana.rs`, `main.rs` | CA-004-7, CA-004-9 | deuda |
| RNF-RENDIMIENTO | CPU reposo ≤ 3 % con 10; sin bucle rAF | `animacion*.ts` | CA-002-8, CA-002-9, CA-004-8 | deuda |
| RNF-ROBUSTEZ | pack roto / JSON corrupto no tumban; `.bak-*` | `packs.rs`, `config.rs` | CA-005-4, CA-003-13 | deuda |
| RNF-PRIVACIDAD | cero red y cero telemetría | `Cargo.toml`, `tauri.conf.json` | CA-004-6 | deuda |
| RNF-TEMA | tema oscuro en tokens; 4,5:1 / 3:1; sin solo-color | `src/tema.css`, `src/estilos.css` | CA-003-14 | deuda |
| RNF-ACCESIBILIDAD | foco visible, teclado, etiquetas textuales | `panel.ts`, `panel.html` | CA-003-15, CA-003-16 | deuda |
| RNF-ESTRUCTURA | archivos ≤ ~400 líneas, por responsabilidad | `src/`, `src-tauri/src/` | PT-38 | deuda |
| RNF-IDIOMA | interfaz y mensajes solo en español | `panel.ts`, `bandeja.rs` | manual (CA-003-8, CA-003-9) | deuda |
| RNF-TAMANO | `.exe` 5–10 MB | build release | CA-004-2 | deuda |

## 4. Fuera de alcance (no se implementa; del SDD §3.2 y fichas)

- Voz, TTS o IA conversacional (D28): solo se documenta el contrato de extensión (§12).
- Tienda, descarga o instalador de packs; editor de sprites/packs.
- Otros sistemas operativos (Linux/macOS no se prueban).
- Red, cuentas, nube, sincronización, telemetría, actualizaciones automáticas.
- Backend, app móvil, versión web publicada.
- Reacciones a eventos del escritorio (hora, notificaciones, clics externos).
- Temas claros, i18n o selector de idioma.
- Firma digital / cuenta de desarrollador (solo se documenta SmartScreen).
- Ganar a apps a pantalla completa exclusiva; gestión avanzada de escritorios virtuales o DPI mixtos.
- Límite de instancias distinto de 10 o configurable.
- Persistencia en base de datos o en el Registro (salvo la clave `Run`).
- Acción «centrar» en el ⋮ (Q-10).
- Vista previa `vista` en `.joz-plane/config.json`: la app no arranca (no hay código); no se declara.

## 5. Deudas, en orden de desbloqueo

1. **D-01 (bloqueante de todo): falta el paso `implementar`.** No existe `package.json`, `src/`,
   `src-tauri/`, `packs/`, `tools/`, `README.md` de raíz ni `.joz-plane/config.json`. Los 3 lotes
   de `planes/lotes/` (001→002→003) no se ejecutaron. Sin esto, los 65 CA y 12 PT no tienen objeto.
2. **D-02: hp no tiene cargo** (`command -v cargo` → exit 1): el plan de este repo escribe código en
   hp y verifica en pc. Los CA `pc-auto`/`pc-only` deben correrse en pc.
3. **D-03: pc no tiene el proyecto** (`C:\Users\jorge\Documents\PJ\companion-pets` no existe; ver
   019 §2 #11–#12). Hay que clonar/sincronizar el repo y cumplir Q-04 (Node 22 LTS, Rust `msvc`,
   VS Build Tools 2022).
4. **D-04: `packs\` junto al `.exe`** (CA-004-4) depende de cómo Tauri 2 copie `bundle.resources`;
   se confirma en pc.
5. **D-05: runner de tests del contrato de packs** (CA-005-11): se fija al implementar (Rust
   `cargo test` como fuente de verdad; si hay copia TS, `npm run test`).
6. **D-06: `.joz-plane/config.json`** no existe; cuando el lote 1 deje frontend servible en Vite se
   decidirá si se declara `vista` (la app no tiene servidor; WebView2 carga `dist/`).

## 6. Criterios manuales (sin comando automatizable; requieren ojo humano en pc)

- **CA-002-2** — parpadeo en pantalla (60 s: 8–20 parpadeos, ojo cerrado ≤ ~200 ms).
- **CA-002-3** — zanahoria en pantalla (3 min: 3–9, masticación 1–2 s).
- **CA-001-6 / PT-23** — ajuste del umbral clic vs. arrastre en los bordes.
- **CA-005-4, CA-005-7, CA-005-9, CA-005-10** — verificación visual del catálogo, eventos del burro y
  contrato genérico (además de su comando).
- **CA-003-8, CA-003-9, CA-003-15, CA-003-16, CA-003-17** — panel ⋮, bandeja, foco con Tab/Esc, «10 cm»
  como texto y ausencia de Salir en el ⋮.
- **CA-004-5 / PT-19** — arranque con Windows tras reiniciar sesión.
- **CA-004-10 / PT-22** — desinstalar conserva `config.json` y borra la entrada de arranque.
- **PT-31** — `.exe` movido de carpeta.
- **PT-24** — DPI mixto (lo que haga Windows se acepta y se prueba).
- **PT-21** — texto exacto de SmartScreen/antivirus en pc limpio.
- **CA-002-7** — con «reducir animaciones», comprobar a ojo que sigue parpadeando y comiendo.

## 7. Qué se tocó en este cierre

- **Nuevo:** `.joz-plane/contexto/planes/trazabilidad-018.md` (este archivo).
- **Nuevo:** `README.md` en la raíz — cómo arrancar (requisitos, comandos de §13, estado honesto:
  sin código todavía) y aviso de SmartScreen.
- **No se tocó** código (no existe), ni las fichas, ni el SDD, ni `.joz-plane/config.json` (no se
  declara `vista`), ni `000-indice-ejecucion.md`, ni `019-informe-pruebas.md`.

## 8. Criterio de terminado (de la tarea 020) — corrido en esta sesión

- «la trazabilidad existe en `.joz-plane/contexto` cubriendo todos los criterios del índice»:
  - `grep -c "CA-" .joz-plane/contexto/planes/trazabilidad*` → **121** (≥ 65 del índice).
  - `grep -oE 'CA-[0-9]{3}-[0-9]+' …/trazabilidad-018.md | sort -u | wc -l` → **65**;
    `…/000-indice-ejecucion.md | sort -u | wc -l` → **65**; `comm -23 índice trazabilidad | wc -l` → **0**.
  - RF únicos en la trazabilidad: **34** (34/34 del SDD); PT referenciados: 17 (los 12 sin CA propio
    de §2.6 + los citados en los CA); RNF: 10 (todos los del SDD).
- «el README explica cómo arrancar»: `README.md` de la raíz (98 líneas) con requisitos en pc,
  comandos reales de §13, rutas, arranque con Windows, packs y el estado actual sin código;
  `grep -c SmartScreen README.md` → **2**.
- Archivos nuevos en este cierre (sin commit, lo hace JOZ-PLANE): `README.md` y
  `.joz-plane/contexto/planes/trazabilidad-018.md`.
