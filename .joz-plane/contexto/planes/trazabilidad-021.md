# Trazabilidad — plan `021-implementar-companionpets-en-pc-ejecuta` (cierre, 2026-12-15)

> Mapa: `.joz-plane/contexto/planes/000-indice-ejecucion.md` (65 CA, 34 RF, 12 PT, 10 RNF).
> Regla: **verde solo con prueba corrida en esta sesión**; se pega el comando y su resultado.
> Lo que exige Windows-UI/Tauri/PowerShell queda como **deuda pc-only** con el error literal del entorno;
> lo que solo se ve a ojo queda como **manual**. No se reimplementó ni se arregló nada en este cierre.
> El código vive en hp (esta carpeta) desde el plan 021; pc aún no tiene carpeta ni Rust (`cargo`).

## 0. Veredicto en una línea

La app existe (Tauri 2 + motor de packs, 3 lotes escritos y parcheados en 025) y **todo lo que corre en hp
sale verde**: `npm run build` rc=0, `npm run test -- packs` 25/25, `npm run test:pure` 18/18, estáticos y
vista demo medida en navegador. **Los 65 CA tienen su parte pc-only en deuda** (hp sin WebKitGTK/pkg-config,
pc sin `cargo` ni `C:\Users\jorge\Documents\PJ\companion-pets`); los manuales siguen sin correr.

## 1. Entorno (sonda de esta sesión, literal)

| Nodo | Hay | Falta / error literal |
|---|---|---|
| hp | Node 20.20.2, npm, `~/.cargo/bin/cargo` 1.100.0, Playwright | `command -v pkg-config` → rc=1 · `command -v pwsh` → rc=1 |
| pc (`ssh pc`) | — | `Test-Path 'C:\Users\jorge\Documents\PJ\companion-pets'` → `False` |

## 2. Criterios de aceptación (65/65)

Leyenda de tipo: **hp-auto** = comando ejecutable en hp; **static-hp** = grep/línea en hp; **pc-auto** =
PowerShell/`medir.ps1` en pc; **manual** = ojo/acción humana; **pc-only** = build en pc.
Estado: **verde (hp)** = corrido esta sesión con resultado; **demo medido** = equivalente demo en navegador
(`scripts/medir-ui.mjs`, no sustituye `medir.ps1`); **deuda pc** = implementado, falta correr en pc.

### 2.1 Ficha 005 — catálogo de packs (11 CA)

| CA | Dónde queda implementado | Prueba (comando del índice) | Tipo | Estado |
|---|---|---|---|---|
| CA-005-1 | `packs/bugs-bunny/manifest.json`; `src-tauri/crates/packs-core/src/validacion.rs::validar_manifest`; `tools/medir.ps1 -Que validar-packs` | `node -e "…m.id!=='bugs-bunny'…"` · pc: `medir.ps1 -Que validar-packs` | hp-auto + pc-auto | verde (hp): `bugs-bunny valido` rc=0 · pc: deuda |
| CA-005-2 | `packs-core/src/descubrir.rs::descubrir`; `src-tauri/src/packs.rs::descubrir`; `src-tauri/src/comandos.rs::listar_packs` | pc: `medir.ps1 -Que packs` | pc-auto | deuda pc |
| CA-005-3 | `descubrir.rs::descubrir` (usuario gana por `id`); `packs-prueba/pk-06-duplicado` | pc: `medir.ps1 -Que packs -Id bugs-bunny` | pc-auto | deuda pc · ejemplo `src-tauri/target/debug/examples/catalogo packs` → `validos: bugs-bunny, shrek-donkey`, `descartados: []` (rc=0) |
| CA-005-4 | `validacion.rs:80` (`PK-04` scripts); `src-tauri/src/bandeja.rs` avisos | pc: `medir.ps1 -Que descartes` + `Get-Process -Name CompanionPets` | pc-auto + manual | deuda pc |
| CA-005-5 | `validacion.rs` (`PK-01`…`PK-07`); `packs-prueba/pk-01-sin-manifest`, `pk-02-sin-version`, `pk-04-script`, `pk-05-falta`, `pk-07-sprite` | pc: `medir.ps1 -Que descartes` | pc-auto | deuda pc |
| CA-005-6 | `validacion.rs:8-24` claves prohibidas (`PK-04`) y rutas absolutas (`PK-07`); `packs-prueba/pk-04-ruta` | pc: `medir.ps1 -Que descartes` + `Get-Process` | pc-auto | deuda pc |
| CA-005-7 | `packs/shrek-donkey/manifest.json` (`orejas`, `rebuzno`, `cola`); `src/animacion.ts::MotorAnimacion` | pc: `medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | pc-auto + manual | deuda pc |
| CA-005-8 | `validacion.rs` aviso `PK-10`; `packs-prueba/pk-10-speak` | pc: `medir.ps1 -Que descartes -Acciones` | pc-auto | deuda pc |
| CA-005-9 | `src-tauri/src/comandos.rs::listar_packs`; `src-tauri/src/bandeja.rs`; `src/panel.ts` | pc: `medir.ps1 -Que catalogo` | pc-auto + manual | deuda pc |
| CA-005-10 | `packs/shrek-donkey/**` (contrato genérico) | instanciar / cambiar cm / quitar + `git status --short src-tauri src` | manual/pc | deuda pc |
| CA-005-11 | `src-tauri/crates/packs-core/{src,tests}`; `scripts/test-packs.mjs` | `npm run test -- packs` | hp-auto + pc-auto | verde (hp): `21 passed` (validacion) + `4 passed` (descubrimiento) · rc=0 |

### 2.2 Ficha 001 — ventana y arrastre (14 CA)

| CA | Dónde queda implementado | Prueba | Tipo | Estado |
|---|---|---|---|---|
| CA-001-1 | `src-tauri/src/ventana.rs::crear_ventana`; `src-tauri/tauri.conf.json` (`transparent`, `decorations:false`, `shadow:false`) | `medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` | pc-auto | deuda pc |
| CA-001-2 | `ventana.rs::rect_para` / `ancho_ventana` / `alto_ventana` | `medir.ps1 -Que rect -Instancia <id>` | pc-auto | deuda pc |
| CA-001-3 | `ventana.rs::Mascara::es_cuerpo` (`TOLERANCIA_PX = 4.0`), `set_ignore_cursor_events`, `iniciar_sonda_hit_test`; `src/hit-test.ts::conectarHitTest` | `medir.ps1 -Que clic-fondo` | pc-auto | deuda pc |
| CA-001-4 | `src/instancia.ts::conectarGesto`; `src/panel.ts::crearPanel` | `medir.ps1 -Que clic-cuerpo` | pc-auto | deuda pc |
| CA-001-5 | `ventana.rs::aplicar_instancia`; `comandos.rs::iniciar_arrastre`; `instancia.ts::conectarGesto` | `medir.ps1 -Que arrastre -Dx 200 -Dy 120` | pc-auto | deuda pc |
| CA-001-6 | `src/instancia.ts::esClic` / `decidirAlSoltar` (`UMBRAL_CLIC_PX = 4`, `UMBRAL_CLIC_MS = 250`) | `medir.ps1 -Que clic-vs-arrastre` + PT-23 | pc-auto + manual | deuda pc |
| CA-001-7 | `src-tauri/src/config.rs::escribir`; `comandos.rs::set_posicion` | `medir.ps1 -Que posiciones` | pc-auto | deuda pc |
| CA-001-8 | `src-tauri/src/instancias.rs::monitor_existe` / `pose_efectiva`; tests puros en `instancias.rs` | `medir.ps1 -Que posiciones` (2 monitores) | pc-auto | deuda pc (2 pantallas) |
| CA-001-9 | `instancias.rs::pose_efectiva` (recoloca sin sobrescribir) | `Get-Content "$env:APPDATA\CompanionPets\config.json"` → JSON intacto | pc-auto + manual | deuda pc · test puro `monitor_ausente_recoloca_sin_sobrescribir` verde en `npm run test:pure` |
| CA-001-10 | `ventana.rs::set_always_on_top`; `comandos.rs::set_siempre_encima` | `medir.ps1 -Que zorder -Instancia <id>` | pc-auto | deuda pc |
| CA-001-11 | `ventana.rs::traer_al_frente_ventana` | `medir.ps1 -Que zorder -Solapadas 3` | pc-auto | deuda pc |
| CA-001-12 | `src-tauri/src/main.rs:21` plugin single-instance; `src-tauri/Cargo.toml:22` | `(Get-Process -Name CompanionPets).Count` = 1 · hp: `grep -n "single_instance\|single-instance" src-tauri/Cargo.toml src-tauri/src/main.rs` | pc-auto + static-hp | static verde (hp): `main.rs:21` + `Cargo.toml:22` · pc: deuda |
| CA-001-13 | `ventana.rs:182` `.focused(false)`; `main.rs` oculta `principal` | `medir.ps1 -Que foco -Ventana "Sin título: Bloc de notas"` | pc-auto | deuda pc |
| CA-001-14 | `comandos.rs::salir`; `bandeja.rs` (Salir) | `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | pc-auto | deuda pc |

### 2.3 Ficha 002 — animación y sprites (11 CA)

| CA | Dónde queda implementado | Prueba | Tipo | Estado |
|---|---|---|---|---|
| CA-002-1 | `packs/bugs-bunny/manifest.json` (`parpadeo` 2/120/3-7, `zanahoria` 8/200/20-60) | `node -e "…D17 OK…"` | hp-auto + pc-auto | verde (hp): `D17 OK` rc=0 |
| CA-002-2 | `src/animacion.ts::MotorAnimacion` (rangos `cada_min_s…cada_max_s`, `FACTOR_RITMO`); `src/animacion-frames.ts` | manual 60 s | manual | manual |
| CA-002-3 | `src/animacion.ts` (zanahoria 20–60 s, `veces:1`); `animacion-frames.ts::animarFrames` | manual 3 min | manual | manual |
| CA-002-4 | `src/animacion.ts::FACTOR_RITMO` (`lento:2, normal:1, rapido:0.5`) / `setRitmo` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 60` | pc-auto | deuda pc · demo medido (`medir-ui --solo todo`): 4 s → `rapido {parpadeo:1}`, `normal {}`, `lento {}` (ventana corta) |
| CA-002-5 | `packs/shrek-donkey/manifest.json` (`orejas 8–15s`, `rebuzno 45–120s`, `cola` loop); `animacion.ts` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | pc-auto | deuda pc |
| CA-002-6 | `validacion.rs` aviso `PK-10`; `bandeja.rs` avisos; `panel.ts` | `medir.ps1 -Que descartes -Acciones` + `Get-Process` | pc-auto | deuda pc |
| CA-002-7 | `animacion.ts::setReducido`; `src/estilos.css:110,116` (`prefers-reduced-motion` y `data-respiracion="off"`) | `medir.ps1 -Que respiracion -Instancia <id>` + manual | pc-auto + manual | deuda pc · demo medido: `reduce` → `respiracion off, animacion none`; normal → `respiracion on, animacion respirar` |
| CA-002-8 | `src/animacion.ts` (timers `setTimeout` + CSS `steps()`) | `grep -rn "requestAnimationFrame" src/` | static-hp | verde (hp): sin líneas, rc=1 |
| CA-002-9 | `animacion.ts` (sin rAF); `ventana.rs` | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | pc-auto | deuda pc |
| CA-002-10 | `packs/bugs-bunny/sprites/{base,parpadeo,zanahoria}.png`; `scripts/generar-sprites.mjs` | `medir.ps1 -Que sprites -Pack packs\bugs-bunny` | pc-auto | deuda pc (025 midió PNG en hp: 260/520/2080–480, alto 480, alfa 0) |
| CA-002-11 | `src/animacion.ts::destruir`; `comandos.rs::quitar_instancia` | `medir.ps1 -Que eventos -Instancia <id> -Segundos 60` | pc-auto | deuda pc |

### 2.4 Ficha 003 — configuración y persistencia (17 CA)

| CA | Dónde queda implementado | Prueba | Tipo | Estado |
|---|---|---|---|---|
| CA-003-1 | `src-tauri/src/config.rs::SCHEMA_VERSION` / `escribir` | `Get-Content …config.json \| ConvertFrom-Json \| Select-Object schema_version` | pc-auto | deuda pc |
| CA-003-2 | `config.rs::escribir`; `config_validacion.rs`; `src/panel.ts` | cambiar 6 controles + mover, reabrir, `Get-Content …config.json` | pc-auto + manual | deuda pc |
| CA-003-3 | `config.rs:13` (`AGRUPAR = 300 ms`), `Almacen::marcar` | `(Get-Item …config.json).LastWriteTime` ×2 (60 s) | pc-auto | deuda pc |
| CA-003-4 | `config.rs:206-207` (`config.json.tmp` + `fs::rename`) | `Get-ChildItem … -Filter "*.tmp"` + parseo | pc-auto | deuda pc · test puro `escritura_atomica_y_vuelta` verde en `npm run test:pure` |
| CA-003-5 | `instancias.rs:14` (`MAX_INSTANCIAS = 10`) / `alta`; `bandeja.rs::motivo_techo` | añadir 11 → `.instancias.Count` = 10 | pc-auto | deuda pc · test puro `alta_techo_diez_y_posicion_libre` verde en `test:pure` |
| CA-003-6 | `instancias.rs::baja` | quitar 2.ª de 3 → `Select-Object -ExpandProperty instancias` | pc-auto | deuda pc · test puro `baja_y_errores` verde en `test:pure` |
| CA-003-7 | `bandeja.rs::instalar`; `instancias.rs::baja` | quitar todas → `Get-Process -Name CompanionPets` + bandeja | pc-auto | deuda pc |
| CA-003-8 | `src/panel.ts::crearPanel`; `src/panel-ui.ts::CONTROLES_PANEL` (7) | `medir.ps1 -Que panel -Instancia <id>` + manual | pc-auto + manual | deuda pc · demo medido: 7 controles en orden (`nombre, personaje, tamano_cm, ritmo, opacidad, siempre_encima, quitar`) |
| CA-003-9 | `src-tauri/src/bandeja.rs:11-13` (`ETIQUETA_ANADIR`, `ETIQUETA_ARRANQUE`, `ETIQUETA_SALIR`) | `medir.ps1 -Que bandeja` | pc-auto | deuda pc |
| CA-003-10 | `instancias.rs::cm_a_proporcion` / `proporcion_a_cm` | `medir.ps1 -Que alto -Instancia <id>` | pc-auto | deuda pc · test puro `conversion_10cm_en_1080_da_035` verde en `test:pure` |
| CA-003-11 | `instancias.rs::al_cambiar_monitor` | 1080→1440 → `Get-Content …config.json` | pc-auto | deuda pc · test puro `cambio_de_monitor_conserva_proporcion_y_recalcula_cm` verde en `test:pure` |
| CA-003-12 | `src/estilos.css:131-133` (`opacity` solo en sprite); `panel.ts` | `medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | pc-auto | deuda pc · demo medido: `{"sprite":"0.35","panel":"1"}` |
| CA-003-13 | `config.rs::respaldar` / `cargar` (`.bak-<timestamp>`) | `Set-Content … "basura{"` → reabrir → `Get-ChildItem …*.bak-*` | pc-auto | deuda pc · test puro `corrupto_se_respalda_y_sigue` verde en `test:pure` |
| CA-003-14 | `src/tema.css` (`--fondo #121212`, `--texto #E8E8E8`, `--acento #F5C542`, `--error #FF6B6B`); `src/estilos.css` | `medir.ps1 -Que contraste` | pc-auto | deuda pc · demo medido (`medir-ui`): 10 pares, mínimo **6.14:1** (`.panel-peligro`), texto ≥ 7.88:1; estados con texto/símbolo |
| CA-003-15 | `src/panel.ts` (`Tab`/`Esc`, foco a `cuerpo`); `estilos.css` outline `--acento` | `medir.ps1 -Que foco` + manual | pc-auto + manual | deuda pc · demo medido: todos los controles con `outline: solid rgb(245,197,66)`; `panelTrasEsc: false`, `focoTrasEsc: "cuerpo"` |
| CA-003-16 | `src/panel-ui.ts::formatoCm` | `medir.ps1 -Que panel -Instancia <id>` + manual | pc-auto + manual | deuda pc · demo medido: `tamanoTexto: "10 cm"` |
| CA-003-17 | `src/panel.ts` (sin Salir); `bandeja.rs` (Salir solo aquí) | `medir.ps1 -Que panel` + Salir + `Get-Process` | pc-auto + manual | deuda pc |

### 2.5 Ficha 004 — empaquetado y arranque (12 CA)

| CA | Dónde queda implementado | Prueba | Tipo | Estado |
|---|---|---|---|---|
| CA-004-1 | `package.json` (`tauri`); `src-tauri/Cargo.toml` (`[[bin]] CompanionPets`); `src-tauri/tauri.conf.json` | `npm run tauri build` → `Get-Item …\release\CompanionPets.exe` | pc-only | deuda pc |
| CA-004-2 | `Cargo.toml` `[profile.release]` (`opt-level="s"`, `lto`, `strip`) | `(Get-Item …CompanionPets.exe).Length / 1MB` 5–10 | pc-only | deuda pc |
| CA-004-3 | `tauri.conf.json` `bundle.targets: ["msi","nsis"]` | `Get-ChildItem .\src-tauri\target\release\bundle -Recurse -Include *.msi,*.exe` | pc-only | deuda pc |
| CA-004-4 | `tauri.conf.json` `bundle.resources: {"../packs":"packs"}`; `scripts/copiar-packs.mjs` | `Get-ChildItem .\src-tauri\target\release\packs -Directory` | pc-only | deuda pc (duda #7: confirmar en pc) |
| CA-004-5 | `src-tauri/src/arranque.rs` (`winreg`, clave `Run`) | `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` (activar/desactivar) | pc-auto + manual (PT-19) | deuda pc |
| CA-004-6 | `tauri.conf.json` sin plugins de red; `Cargo.toml` sin cliente HTTP | `medir.ps1 -Que red -Minutos 5` | pc-auto | deuda pc |
| CA-004-7 | `tools/medir.ps1 -Que ram`; `ventana.rs` (N ventanas) | `medir.ps1 -Que ram -Mascotas 0|1|10` | pc-auto | deuda pc |
| CA-004-8 | `animacion.ts` (temporizadores); `ventana.rs` | `Get-Counter '\Process(CompanionPets*)\% Processor Time' …` media ≤ 3 % | pc-auto | deuda pc |
| CA-004-9 | motor + ventanas | `medir.ps1 -Que ram -Mascotas 10 -Horas 8` | pc-auto (largo) | deuda pc |
| CA-004-10 | instalador (`bundle\msi` / NSIS) | desinstalar → `Test-Path "$env:APPDATA\CompanionPets\config.json"` + CA-004-5 | manual (PT-22) | manual |
| CA-004-11 | `README.md` (aviso SmartScreen «Más información ▸ Ejecutar de todas formas», antivirus, sin firma) | `grep -c "SmartScreen" README.md` | static-hp | verde (hp): `2` |
| CA-004-12 | `src-tauri/tauri.conf.json:3,16`; `package.json:5` (`CompanionPets`) | `grep -n "CompanionPets" …` · `! grep -rn "BugsBunnyPet" …` | static-hp | verde (hp): 3 líneas `CompanionPets`; `BugsBunnyPet` rc=1 |

### 2.6 PT del SDD §14 sin CA propio (12 PT + PT-38)

| PT | Dónde queda implementado | Prueba | Tipo | Estado |
|---|---|---|---|---|
| PT-28 | `instancias.rs::reconciliar_huerfanas`; `config.rs` (`instancias_huerfanas`) | renombrar pack en uso → `config.json` → restaurar | pc-auto | deuda pc · test puro `reconcilia_huerfanas_en_ambos_sentidos` verde (`test:pure`) |
| PT-29 | `config.rs` (`desconocidos: Value`); `config_validacion.rs:135-141` | añadir `"campo_futuro": 1`, cambiar tamaño, releer | pc-auto | deuda pc · test puro `campos_desconocidos_raiz_e_instancia` verde (`test:pure`) |
| PT-30 | instalador + `%APPDATA%` | instalar con 3 mascotas → JSON las 3 | pc-auto | deuda pc |
| PT-31 | `src-tauri/src/packs.rs::rutas` (junto al `.exe` + usuario) | copiar `.exe`+`packs\` vs solo `.exe` | manual | manual |
| PT-32 | `descubrir.rs::descubrir` | `medir.ps1 -Que packs -Id bugs-bunny` | pc-auto | deuda pc |
| PT-33 | `validacion.rs` (`PK-01`…`PK-10`); `packs-prueba/**` | `medir.ps1 -Que descartes` | pc-auto | deuda pc |
| PT-34 | `bandeja.rs`; `panel.ts` | `medir.ps1 -Que catalogo` + abrir «Añadir mascota» | pc-auto + manual | deuda pc |
| PT-35 | `instancias.rs::alta` / `ids_unicos` | dos bugs (5 y 15 cm) → `medir.ps1 -Que instancias` | pc-auto | deuda pc |
| PT-36 | `instancias.rs::set_ritmo` / `set_opacidad` / `set_siempre_encima` | 3 mascotas, cambiar la 1.ª → `-Que instancias` | pc-auto | deuda pc |
| PT-37 | `panel.ts` (7); `bandeja.rs` (3) | `medir.ps1 -Que panel` y `-Que bandeja` | pc-auto + manual | deuda pc |
| PT-38 | todos los `.ts`/`.rs` | `find src src-tauri/src -type f \( -name '*.ts' -o -name '*.rs' \) -exec wc -l {} + \| awk '$1>400 && $2!="total"'` | static-hp | verde (hp): sin líneas, rc=0 |
| PT-39 | `estilos.css:131-133` (opacidad solo sprite); `panel.ts` | `medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | pc-auto | deuda pc · demo medido `{"sprite":"0.35","panel":"1"}` |

## 3. Requisitos funcionales RF-001…RF-034

| RF | Qué exige (resumen) | Dónde queda implementado | CA que lo prueba | Estado |
|---|---|---|---|---|
| RF-001 | Descubre packs en 2 rutas; gana usuario | `packs-core/src/descubrir.rs`; `src-tauri/src/packs.rs` | CA-005-1/2/3 | implementado · pc deuda |
| RF-002 | Pack inválido no se lista; app sigue | `packs-core/src/validacion.rs`; `bandeja.rs` | CA-005-4/5 | implementado · pc deuda |
| RF-003 | Catálogo en bandeja y ⋮ | `comandos.rs::listar_packs`; `bandeja.rs`; `panel.ts` | CA-005-2/9 | implementado · pc deuda |
| RF-004 | El pack no ejecuta código | `validacion.rs:8-24` (`PK-04`/`PK-07`) | CA-005-6 | implementado · pc deuda |
| RF-005 | Acciones genéricas del pack | `src/animacion.ts::MotorAnimacion`; `animacion-frames.ts` | CA-005-7, CA-002-5 | implementado · pc deuda |
| RF-006 | Tipo desconocido no tumba el pack | `validacion.rs` (`PK-10`); `bandeja.rs` avisos | CA-005-8, CA-002-6 | implementado · pc deuda |
| RF-007 | N instancias, techo 10 | `instancias.rs::alta` (`MAX_INSTANCIAS=10`) | CA-003-5, PT-35 | test puro verde · pc deuda |
| RF-008 | `id` opaco + `nombre`; índice no es identidad | `config.rs` (`Instancia`); `instancias.rs` | CA-003-6, PT-35 | test puro verde · pc deuda |
| RF-009 | Añadir mascota sin tapar a otra | `instancias.rs::posicion_libre`; `bandeja.rs` | CA-003-9, PT-34 | implementado · pc deuda |
| RF-010 | Cambiar personaje conserva posición/tamaño/opacidad | `instancias.rs::set_personaje` | PT-36 | implementado · pc deuda |
| RF-011 | Quitar sin tocar a las demás; última → bandeja viva | `instancias.rs::baja`; `bandeja.rs` | CA-003-6/7 | test puro verde · pc deuda |
| RF-012 | Arrastrar trae al frente sin persistir z-order | `ventana.rs::traer_al_frente_ventana` | CA-001-11 | implementado · pc deuda |
| RF-013 | Ventana transparente sin bordes ni sombra | `ventana.rs::crear_ventana`; `tauri.conf.json` | CA-001-1 | implementado · pc deuda |
| RF-014 | Click-through por píxel (alfa +4 px) | `ventana.rs::Mascara::es_cuerpo`; `src/hit-test.ts` | CA-001-3/4 | implementado · pc deuda |
| RF-015 | Arrastre 1:1 | `instancia.ts::conectarGesto`; `ventana.rs::aplicar_instancia` | CA-001-5 | implementado · pc deuda |
| RF-016 | Memoria de posición y monitor; huérfana conserva | `config.rs`; `instancias.rs::pose_efectiva` / `reconciliar_huerfanas` | CA-001-7/8/9, PT-28 | test puro verde · pc deuda |
| RF-017 | Tamaño en cm 5–20 por instancia | `instancias.rs::set_tamano_cm`; `panel.ts` | CA-003-10, CA-001-2 | test puro verde · pc deuda |
| RF-018 | Cambio de monitor conserva proporción y recalcula cm | `instancias.rs::al_cambiar_monitor` | CA-003-11 | test puro verde · pc deuda |
| RF-019 | Siempre encima conmutable por instancia | `ventana.rs::set_always_on_top`; `comandos.rs::set_siempre_encima` | CA-001-10 | implementado · pc deuda |
| RF-020 | Ritmo por instancia | `src/animacion.ts::FACTOR_RITMO` / `setRitmo` | CA-002-4 | demo medido · pc deuda |
| RF-021 | Opacidad 0,3–1,0 sin afectar al panel | `estilos.css:131-133`; `panel.ts` | CA-003-12, PT-39 | demo medido · pc deuda |
| RF-022 | Acciones según rangos del manifest y ritmo | `animacion.ts`; `animacion-frames.ts` | CA-002-2/3/4 | demo medido (R-1 arreglado en 025) · manual |
| RF-023 | Personalidad de Bugs (D17) en el pack de fábrica | `packs/bugs-bunny/manifest.json` | CA-002-1 | verde (hp) `D17 OK` |
| RF-024 | Reducir animaciones apaga respiración, no parpadeo/zanahoria | `animacion.ts::setReducido`; `estilos.css:110,116` | CA-002-7 | demo medido · pc deuda |
| RF-025 | Sin bucle continuo por frame | `animacion.ts` (timers + CSS) | CA-002-8 | verde (hp) |
| RF-026 | Panel ⋮ con sus 7 controles | `src/panel.ts`; `panel-ui.ts::CONTROLES_PANEL` | CA-003-8/15/16 | demo medido · pc deuda |
| RF-027 | Bandeja con 3 entradas exactas | `src-tauri/src/bandeja.rs:11-13` | CA-003-9 | implementado · pc deuda |
| RF-028 | Arranque con Windows reversible | `src-tauri/src/arranque.rs` (`winreg`, `Run`) | CA-004-5 | implementado · pc deuda |
| RF-029 | Cero red | `tauri.conf.json`; `Cargo.toml` (sin HTTP) | CA-004-6 | implementado · pc deuda |
| RF-030 | `config.json` versionado, atómico y agrupado | `config.rs` (`SCHEMA_VERSION`, `escribir`, `Almacen::marcar`) | CA-003-1/2/3/4 | test puro verde · pc deuda |
| RF-031 | Recuperación: `.bak-*`, sin permiso → memoria + aviso | `config.rs::respaldar` / `escritura_fallo_avisado` | CA-003-13 | test puro verde · pc deuda |
| RF-032 | Salir desde la bandeja, sin huérfanos | `comandos.rs::salir`; `bandeja.rs` (Salir) | CA-001-14, CA-003-17 | implementado · pc deuda |
| RF-033 | Instancia única | `main.rs:21` plugin single-instance | CA-001-12 | static verde (hp) · pc deuda |
| RF-034 | No roba el foco al arrancar | `ventana.rs:182` `.focused(false)`; `main.rs` | CA-001-13 | implementado · pc deuda |

Cobertura: 34/34 RF con ficha, código y CA asignado (0 huérfanos).

## 4. Requisitos no funcionales (RNF)

| RNF | Qué exige | Dónde queda implementado | Verificación | Estado |
|---|---|---|---|---|
| RNF-PLATAFORMA | Windows 11 x64, Tauri 2 + Rust `msvc`, WebView2 | `tauri.conf.json`; `Cargo.toml`; `README.md` | CA-004-1…3 | deuda pc |
| RNF-RAM | base ≤ 60 MB, ≤ 40 MB/mascota, 10 ≤ 460 MB (Q-02) | `ventana.rs` (1 ventana/instancia); `main.rs` | CA-004-7, CA-004-9 | deuda pc |
| RNF-RENDIMIENTO | CPU reposo ≤ 3 % con 10; sin rAF | `animacion.ts`; `estilos.css` | CA-002-8, CA-002-9, CA-004-8 | CA-002-8 verde (hp); resto deuda pc |
| RNF-ROBUSTEZ | pack roto / JSON corrupto no tumban; `.bak-*` | `validacion.rs`; `config.rs::respaldar` | CA-005-4, CA-003-13 | test puro verde · pc deuda |
| RNF-PRIVACIDAD | cero red y cero telemetría | `Cargo.toml`; `tauri.conf.json` | CA-004-6 | deuda pc |
| RNF-TEMA | tema oscuro en tokens; 4,5:1 / 3:1; sin solo-color | `src/tema.css`; `src/estilos.css` | CA-003-14 | demo medido mínimo 6.14:1 · pc deuda |
| RNF-ACCESIBILIDAD | foco visible, teclado, etiquetas textuales | `panel.ts`; `estilos.css`; `panel-ui.ts` | CA-003-15, CA-003-16 | demo medido · pc deuda |
| RNF-ESTRUCTURA | archivos ≤ ~400 líneas, por responsabilidad | `src/`; `src-tauri/src/` | PT-38 | verde (hp): sin archivos > 400 |
| RNF-IDIOMA | interfaz y mensajes solo en español | `panel.ts`; `bandeja.rs`; `README.md` | manual (CA-003-8, CA-003-9) | manual |
| RNF-TAMANO | `.exe` 5–10 MB | `Cargo.toml` `[profile.release]` | CA-004-2 | deuda pc |

## 5. Qué quedó fuera (del SDD §3.2 y fichas; no se implementa)

- Voz, TTS o IA conversacional (D28): solo se documenta el contrato de extensión (§12).
- Tienda, descarga o instalador de packs; editor de sprites/packs.
- Otros sistemas operativos (Linux/macOS no se prueban).
- Red, cuentas, nube, sincronización, telemetría, actualizaciones automáticas.
- Backend, app móvil, versión web publicada.
- Reacciones a eventos del escritorio (hora, notificaciones, clics externos).
- Temas claros, i18n o selector de idioma.
- Firma digital / cuenta de desarrollador (solo se documenta SmartScreen).
- Ganar a apps a pantalla completa exclusiva; escritorios virtuales o DPI mixtos avanzados.
- Límite de instancias distinto de 10 o configurable.
- Persistencia en base de datos o en el Registro (salvo la clave `Run`).
- Acción «centrar» en el ⋮ (Q-10).
- Vista previa `vista`: sí se declara en `.joz-plane/config.json` (demo Vite), **no** es un servidor de la app.

## 6. Deudas (en orden de desbloqueo)

1. **D-01 · pc sin proyecto ni Rust (bloquea los 65 CA pc-only).**
   - `ssh pc` → `Test-Path 'C:\Users\jorge\Documents\PJ\companion-pets'` → `False`.
   - `ssh pc` → `Get-Command cargo` → `The term 'cargo' is not recognized as the name of a cmdlet…`.
   - Falta: clonar el repo en `C:\Users\jorge\Documents\PJ\companion-pets\` (rama `dev`) e instalar Q-04:
     Node 22 LTS, Rust `msvc`, VS Build Tools 2022 (C++), WebView2.
2. **D-02 · hp no puede compilar Tauri ni correr `medir.ps1`.** `command -v pkg-config` → rc=1
   (`gobject-sys`/WebKitGTK, informe 025 §2); `command -v pwsh` → rc=1.
3. **D-03 · `packs\` junto al `.exe` (CA-004-4)** depende de cómo Tauri 2 copie `bundle.resources`;
   `scripts/copiar-packs.mjs` (`npm run posttauri`) es el respaldo; confirmar en pc.
4. **D-04 · Medir tras instalar en pc:** `npm run tauri build`, `tools\medir.ps1 -Que <rama>`,
   `-Que ram -Mascotas 0|1|10`, `Get-Counter`, `-Que contraste`, `-Que red`, `-Que instancias`,
   `-Que posiciones`, y la copia de packs a `%APPDATA%\CompanionPets\packs\`.
5. **D-05 · Manuales pendientes en pc** (§7).
6. **D-06 · No hay fallos de código abiertos en hp:** R-1 (doble parpadeo del modo demo) quedó parcheado
   y verificado en 025 (`medir-ui --solo verificacion` → `ok:true`).

## 7. Criterios manuales (sin comando automatizable; requieren pc con ventana)

- **CA-002-2** — parpadeo en pantalla (60 s: 8–20, ojo cerrado ≤ ~200 ms).
- **CA-002-3** — zanahoria en pantalla (3 min: 3–9, masticación 1–2 s).
- **CA-001-6 / PT-23** — umbral clic vs. arrastre en los bordes.
- **CA-001-8/9 / PT-24** — segundo monitor / DPI mixto si no hay 2 pantallas.
- **CA-005-4, CA-005-7, CA-005-9, CA-005-10** — catálogo, eventos del burro y contrato genérico.
- **CA-003-2/3/8/9/13/15/16/17** — persistencia a ojo, panel ⋮, bandeja, foco, «10 cm» como texto, ausencia de Salir en ⋮.
- **CA-004-5 / PT-19** — arranque con Windows tras reiniciar sesión.
- **CA-004-10 / PT-22** — desinstalar conserva `config.json` y borra la entrada de arranque.
- **PT-31** — `.exe` movido de carpeta.
- **PT-21** — texto exacto de SmartScreen/antivirus en pc limpio.
- **CA-002-7 (a ojo)** — con «reducir animaciones» sigue parpadeando y comiendo.
- **CA-004-9** — 8 h de reposo sin crecer > 10 %.
- **RNF-IDIOMA** — revisión visual de textos en español.

## 8. README — cómo arrancar

`README.md` de la raíz (126 líneas) explica:
- requisitos en pc (Q-04): Node 22 LTS, Rust `msvc`, VS Build Tools 2022 C++, WebView2;
- comandos literales de §13: `npm install`, `npm run tauri dev`, `npm run tauri build`,
  `Get-Item …CompanionPets.exe`, `Get-Content "$env:APPDATA\CompanionPets\config.json"`,
  `Get-Process -Name CompanionPets | Select-Object WorkingSet64`, `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10`;
- comandos sin ventana: `npm run build`, `npm run test -- packs`, `npm run test:pure`,
  `npm run medir-ui`, `npm run dev -- --port 5173 --host 0.0.0.0`;
- rutas en pc, SmartScreen («Más información ▸ Ejecutar de todas formas»), `packs\` movido (PT-31),
  arranque con Windows, packs y contrato `manifest.json`.
En hp corren hoy: `npm install`, `npm run build`, `npm run test -- packs` (con `~/.cargo/bin` en `PATH`),
`npm run test:pure` y la demo Vite. Tauri y `medir.ps1` son pc-only.

## 9. Criterio de terminado (de la tarea 026) — corrido en esta sesión

| Comando | Resultado |
|---|---|
| `grep -c "CA-" .joz-plane/contexto/planes/trazabilidad*` | ≥ 65 (ver §12); `trazabilidad-021.md` cubre los 65 del índice |
| `grep -oE 'CA-[0-9]{3}-[0-9]+' .joz-plane/contexto/planes/trazabilidad-021.md \| sort -u \| wc -l` | 65 |
| `comm -23 <(índice CAs únicos) <(trazabilidad-021 CAs únicos)` | 0 líneas |
| `ls .joz-plane/contexto/planes/lotes/*.md \| wc -l` | `3` |
| `grep -c "SmartScreen" README.md` | `2` |
| `npm run build` | `✓ built in 800ms`, rc=0 |
| `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` | `21 passed` + `4 passed`, rc=0 |
| `npm run test:pure` | `18 passed`, rc=0 |
| `node scripts/medir-ui.mjs --solo todo` | `errores: []`, rc=0 |

## 10. Qué se tocó en este cierre

- **Nuevo:** `.joz-plane/contexto/planes/trazabilidad-021.md` (este archivo).
- **Editado:** `README.md` (enlace a esta trazabilidad y nota de comandos hp: `test:pure` y `medir-ui`).
- **No se tocó** código (`src/`, `src-tauri/`, `tools/`, `scripts/`), ni fichas, ni SDD, ni el índice,
  ni `.joz-plane/config.json`. Un criterio en rojo se anota arriba (D-01…D-06), no se arregla aquí.

## 11. Handoff

- **Hecho:** trazabilidad 65/65 CA + 34 RF + 12 PT + 10 RNF con archivo/función y comando por criterio;
  entorno pc re-sondeado (sin proyecto ni cargo); README enlazado.
- **Falta fuera de hp:** clonar en pc e instalar Q-04, correr `npm run tauri build` y las ramas de
  `tools\medir.ps1`; luego los manuales de §7. Hasta entonces los CA pc-only siguen **deuda pc**, no verdes.

## 12. Salida literal del criterio de terminado (este turno)

```
$ grep -c "CA-" .joz-plane/contexto/planes/trazabilidad*
.joz-plane/contexto/planes/trazabilidad-021.md:121
.joz-plane/contexto/planes/trazabilidad-018.md:121
$ grep -oE "CA-[0-9]{3}-[0-9]+" .joz-plane/contexto/planes/trazabilidad-021.md | sort -u | wc -l
65
$ comm -23 <(indice) <(trazabilidad-021) | wc -l    # CA del índice sin cubrir
0
$ grep -oE "RF-[0-9]{3}" .joz-plane/contexto/planes/trazabilidad-021.md | sort -u | wc -l
34
$ ls .joz-plane/contexto/planes/lotes/*.md | wc -l
3
$ grep -c "SmartScreen" README.md
2
```

`npm run build` rc=0 (`✓ built in 800ms`) · `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` rc=0
(`21 passed` + `4 passed`) · `npm run test:pure` rc=0 (`18 passed`) · `node scripts/medir-ui.mjs --solo todo`
rc=0 (`errores: []`).
