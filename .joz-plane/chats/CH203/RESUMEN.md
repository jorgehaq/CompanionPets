# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · SDD 008 firmado, implementación en curso)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) desde un panel ⋮, y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Las 10 incógnitas Q-01…Q-10 están cerradas. No hay bloqueantes de decisión.
- **Work mode activado: `ejecutar-sdd-v3`.** Plan en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets` (rama `dev`).
- **Cadena 021 (plan 021, implementación por `codigo → pruebas → cierre`):** la cola dio **021 (preparar) y 022 (codigo · 001-esqueleto) completed, ambas en hp y con `cwd: .`** pese a `node: pc` en el bloque. JOZ-PLANE añadió la tarea `preparar` que el bloque no pedía.
  - 022 dejó el esqueleto **compilando en hp**: `npm run build` verde, 12 pruebas de packs-core pasando, servidor Vite respondiendo 200; los 65 CA quedan en deuda porque Tauri y `medir.ps1` no corren en hp.
  - 021 comprobó que en **pc no hay cargo ni la carpeta del repo**: falta clonar (hp tiene commits por subir) e instalar Q-04 (Node 22 LTS, Rust `msvc`, VS Build Tools 2022 C++, WebView2).
  - Comprobado en 018: `ls src src-tauri packs tools package.json` → rc=2; en hp `command -v cargo` no devuelve nada.
- **Freno de Jorge a 021–026 y revisión de prompts (18:50):** Jorge paró la cadena para que TARS revisara las tareas restantes. TARS reportó; Jorge ordenó **soltar el freno** y TARS envió `reanudar: 021-…` (la cadena sigue con 024, 025, 026 tal cual están: hp y sin toolchain en pc).
- **Correcciones propuestas por TARS para 024 y 025 (aún no aplicadas):** `node: pc` + su cwd; `024` añadir `npm run tauri build` exit 0, `CompanionPets.exe` en `src-tauri\target\release\` y `powershell -File .\tools\medir.ps1`; `025` añadir `medir.ps1 -Que ram -Mascotas 10` (PT-11, Q-02) y corregir la cifra del SDD si no cuadra; `026` puede quedarse en hp. Los `timeout` (5400 s) están bien.
- **Incidente de lectura del agente en 023:** leyó `003-interfaz-empaquetado.md` y tramos del SDD 008 (§11, §14), creó un `examples/` no pedido y luego borró `scripts/verificar-packs-prueba.mjs` y `config.rs.tmp`. **Atribución: no fue el agente** — obedeció al lote y al encargo; la mía fue la tarea y la del paso `preparar`, con lotes que remiten a secciones del SDD en vez de ser autosuficientes; JOZ-PLANE no impone límite duro de `Read`.
  - Corrección acordada: **listas cerradas de lectura** en cada tarea («puedes leer: {item}, su fila del índice, las skills, los archivos que {item} nombre; PROHIBIDO leer otros; si lo necesitas, detente y reporta; no crear archivos fuera de los nombrados»), y **lotes 003/004 re-emitidos autosuficientes** (citan dentro de sí la forma del manifest, PK-01…PK-10, cifras D17) antes de que corran 024 y 025.
- **Qué pasó con 018 (origen del problema):** 3/3 en ~14 min sin código. (1) JOZ-PLANE no expandió el «por cada» de `codigo` al crear la cadena (los lotes los iba a crear `preparar`), y `codigo` quedó omitido. (2) JOZ-PLANE no propagó `node: pc`/`cwd`: las tres tareas salieron en hp. (3) Mío: el modo pide comprobar la coherencia antes de encolar y esto eran dos planes (preparar; luego `codigo` con lotes en disco). Dejó índice `000-indice-ejecucion.md`, lotes 001–003, `019-informe-pruebas.md`, `trazabilidad-018.md` (65/65 CA, 0 faltantes, todos en deuda) y README.
- **Valores firmados**: nombre `CompanionPets` (Q-01) · RAM base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, techo de diseño; lo corrige PT-11 en pc) · `Run` de HKCU, sin admin y reversible (Q-03) · Node 22 LTS, Rust `msvc` estable, VS Build Tools 2022 (C++), WebView2 de Windows 11 (Q-04) · conservar campos desconocidos del `config.json` (Q-05, PT-29) · ruta en pc `C:\Users\jorge\Documents\PJ\companion-pets` (Q-06) · ≤ 4 px y ≤ 250 ms = clic, tolerancia +4 px (Q-07, PT-23) · tope = 70 % del alto útil (Q-09) · sí a `nombre` por mascota, no a «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor, sin `localhost`, sin internet; Tauri = cascarón Rust + HTML/CSS/TS pintado por WebView2; Node solo construye.
- **Consolidado 001 actualizado** (Tauri confirmado; «Por confirmar» = «Nada»). `contexto/` tiene `003-como-leer-el-sdd.md`, `glosario.md` y el consolidado **003 «El stack Tauri (Node y Rust)»**.
- **8 skills activas en el catálogo de JOZ-PLANE y en este chat**: tauri-escritorio, sprites-2d, config-json-seguro, probador-windows, empaquetar-windows, implementar-ficha-sdd, interface-design, joz-house-style. Las 5 de proyecto están también en `.joz-plane/skills/` y `CLAUDE.md` de 61 líneas en la raíz (tarea 017). Descartadas las web/React/backend (ver decisiones previas).
- **Repo `jorgehaq/CompanionPets` como `origin`** de hp, rama `dev`; `main` sin tocar (tarea 016).
- El curso `012-WORKANA/Dec 15, 2.30 PM_.md` no es de este proyecto; PROYECTO.md guardado como propuesta, no está en ningún consolidado.
- **Vista previa de JOZ-PLANE sin configurar** (no hay `vista` en `.joz-plane/config.json` ni `package.json`; TARS dijo que la lista y apagada, declarada en la configuración).
- Acceso a JOZ-PLANE en tailnet: `http://100.98.40.113:5303/`; Jorge no encontró usuario/contraseña.
- Sospechas (sin confirmar): `sdd` parece duplicado/alias de `ejecutar-sdd-v3` · cómo elige JOZ-PLANE el nodo de una tarea (por qué no propaga `node`) · el bloque del plan 021 tiene un typo en el cwd (`C:\-frontUsers\...`) aunque las notas dicen la ruta correcta · los bloques de pensamiento largos del agente en 023 (~18,7 k tok en 2m 32s; ~12,4 k en 1m 39s) son el patrón que el 👁 marca como atención, no atascado.

## Decisiones Tomadas
- 2026-12-10 · Stack: Tauri (frontend web + cascarón Rust). Descartados Electron (~150 MB y RAM alta), .NET WPF/WinUI y Python/PySide6.
- 2026-12-10 · Dibujo del conejo: sprites PNG con fondo transparente animados por tiempos aleatorios, no SVG/CSS.
- 2026-12-10 · Orden de trabajo: primero el SDD, Jorge lo ajusta y aprueba, y solo después se implementa. El SDD se documenta en hp; implementación y pruebas en el nodo pc (Windows 11).
- 2026-12-10 · Higiene de código: separación por responsabilidades y archivos bajo ~400 líneas.
- 2026-12-10 · RNF: tema oscuro con contraste WCAG AA (4,5:1 / 3:1), estructura por responsabilidades y RAM baja.
- 2026-12-10 · 5 fichas; «catálogo de personajes» es frontera propia (el contrato del pack).
- 2026-12-10 · Orden de implementación: 005 (contrato del pack) → 001 (ventana) → 002 (acciones) → 003 (configuración) → 004 (empaquetado y medición de RAM, que fija Q-02).
- 2026-12-10 · Un criterio de aceptación sin comando que lo mida no se da por aprobado: queda «manual» o «sin verificar», nunca en verde.
- 2026-12-10 · D17 cerrada: parpadeo 3–7 s / párpado cerrado 120 ms; zanahoria 20–60 s / masticación 1–2 s.
- 2026-12-10 · Alcance = motor: N instancias, configuración y panel ⋮ por mascota más ajuste global mínimo. Personalidad de Bugs = la aprobada. «Hablar por IA» como punto de extensión sin implementar.
- 2026-12-10 · Tamaño por mascota: al usuario en cm (5 / 10 / hasta 20) y guardado como proporción del alto de pantalla.
- 2026-12-14 · Nombre `CompanionPets` (`%APPDATA%\CompanionPets\`, `CompanionPets.exe`); Q-02…Q-10 con sus valores firmados (arriba).
- 2026-12-14 · Repo GitHub `jorgehaq/CompanionPets` como `origin` de hp; `main` no se toca, trabaja en `dev`.
- 2026-12-14 · Skills del proyecto y `CLAUDE.md` en hp; 2026-12-15 también en el catálogo de JOZ-PLANE (activadas) más `implementar-ficha-sdd`, `interface-design`, `joz-house-style`.
- 2026-12-15 · **§18 firmada**; work mode **`ejecutar-sdd-v3`** activado y usado para el plan de implementación, todo en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets`.
- 2026-12-15 · Al ver que el plan 018 cerró sin código, se lanzó otro plan solo con `codigo → pruebas → cierre` en pc (no se repite `preparar`; `despliegue` se omite por no haber checks en `.joz-plane/config.json`).
- 2026-12-15 · Jorge frenó la cadena 021 para revisar los prompts de 024–026; tras el reporte, decidió soltarla (TARS envió `reanudar: 021-…`).
- 2026-12-15 · Regla nueva acordada para adelante: toda tarea lleva **lista cerrada de lectura** y prohíbe crear archivos no nombrados; los lotes que remitían al SDD deben re-emitirse autosuficientes.

## Pendientes
- [ ] (Deseable) Re-emitir 024 (lote 003) y 025 (pruebas) con `node: pc`, cwd de pc, lista cerrada de lectura y puertas de Tauri/PowerShell antes de que corran; 026 (cierre) puede quedarse en hp.
- [ ] Preparar **pc**: clonar el repo (hp tiene commits por subir), instalar Q-04 (Node 22 LTS, Rust `msvc`, VS Build Tools 2022, WebView2).
- [ ] Medir Q-02 en pc con PT-11 y corregir la cifra si no cuadra.
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe) antes de tocar la UI (ficha 001).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben los comandos de los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada» al llegar al paso (no al crear la cadena); propagar `node`/`cwd` del plan a todas sus tareas; y un límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Revisar por qué JOZ-PLANE ejecutó tareas con `node: hp` cuando el plan decía pc.

## Próximo Paso
Que la cadena 021 siga y cierre sus tareas restantes; si se quiere código real compilado en Windows, primero re-emitir 024/025 a pc con lectura cerrada y preparar pc (clon + toolchain Q-04). Luego Jorge revisa el resultado y decide sobre el brief visual.

## Bloqueos
Ninguno de decisión. (Riesgo vigente: con la cadena reanudada tal cual, 024 y 025 correrán en hp y todo lo que exige Tauri/PowerShell/`medir.ps1` quedará en deuda hasta preparar pc.)
