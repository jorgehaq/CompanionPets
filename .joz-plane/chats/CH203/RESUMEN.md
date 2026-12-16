# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · app compila y arranca en pc; falta arrastre y panel)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas; sin bloqueantes de decisión.
- **Work mode activado: `ejecutar-sdd-v3`.**
- **Cadena 021 terminada 6/6** (índice + 3 lotes · 022 esqueleto · 023 packs-core/config/instancias/ventana · 024 interfaz/panel/empaquetado · 025 pruebas · 026 cierre); motor en `origin` dev; verde en hp: `npm run build`, `test -- packs` 21+4, `test:pure` 18, `medir-ui --solo todo`; trazabilidad 65 CA, 0 sin cubrir (34 RF, 10 RNF).
- **App compilada y corriendo en el escritorio de Jorge:** `tauri build rc=0` (051, 16:03) con `CompanionPets.exe` (3.661.824 B, 16:03:29) y MSI/NSIS. Jorge la abrió y **ve el conejo en pantalla**: un Bugs Bunny con smoking y varita, que "flota" (orejas moviéndose) y luego se reemplaza por zanahorias que caen.
- **El cierre al arrancar NO era la app:** la tarea corría en la **sesión 0 de servicios** (`SessionId=0`); ahí WebView2 devuelve `Invalid window handle` (`0x80070578`) y `CompanionPets.exe` muere (`0xc0000409`, evento 15:02). En el escritorio de Jorge (sesión 1) sí arranca. Diagnóstico: tarea 044.
- **Jorge probó el `.exe` de 16:03: el arrastre NO funciona y el clic derecho NO abre el panel.** Ya no hay tres puntos (quitados). El hit-test y el arrastre se rehicieron (076/050/051) pero aún no responden con el ratón.
- **Sprites reemplazados por imágenes reales (049):** `base.png` (260×480, 51 KB), `parpadeo.png` (520×480, 52 KB) y `zanahoria.png` (2080×480, 8 frames, 435 KB) desde un `Bugs-Bunny.png` 1440×1791 y `carrot-4972.png`; `npm run test -- packs` rc=0. Copiados a pc en la 051 y ya visibles en el `.exe`. La apariencia la vio Jorge: "raro" (conejo con smoking/varita y zanahorias cayendo que sustituyen al conejo).
- **`tools\medir.ps1` ya se lee con BOM UTF-8** (`parse errors: 0`, tarea 042). Resultados en pc (042): `validar-packs` rc=0 · `sprites` rc=0 · `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (el resto de ratios AA pasan: 15,29 · 7,88 · 11,55 · 3,68 · etc.) · `-Que instancias` rc=1 (no existía `config.json`).
- **La medición de RAM/Q-02 no se obtuvo:** la tarea 052 esperó 8 min a que `CompanionPets` apareciera, no lo encontró y salió failed a las 16:12. Ahora Jorge tiene la app abierta.
- **Las 4 bloqueadas de TASKS (035, 037, 039, 041) ya están canceladas** (16:02–16:03, por jorgehaq@gmail.com).
- **Smart App Control ya está Off en pc** (`VerifiedAndReputablePolicyState: 0`), build sin reiniciar; reversible según la FAQ oficial.
- **Tarea 029 (agente en pc) falló con 401 de LiteLLM local** (`cc` / `deepseek/deepseek-v4.1-flash`), 0 comandos; afecta al agente de pc, no a `kind: shell` ni a hp. Revisar clave de `cc` en pc (`ai-doctor` / `claude-routes`); el chat no lee secretos.
- **Clon y toolchain en pc:** `C:\Users\jorge\Documents\PJ\companion-pets`, rama `dev`; worker admin (`winget` disponible); Node 24.18.1, npm 11.16.0, git, PowerShell 5.1, WebView2 159.0.4402.55, Rust 1.100.1, VS Build Tools 2022 C++ (rc=0). `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva (las tareas shell lo añaden).
- **Valores firmados**: `CompanionPets` (Q-01) · RAM ≤ 60 MB base, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, techo de diseño; lo corrige PT-11) · `Run` de HKCU sin admin y reversible (Q-03) · Node 22 LTS, Rust `msvc` estable, VS Build Tools 2022 (C++), WebView2 (Q-04; en pc quedo Node 24 por última LTS) · conservar campos desconocidos del `config.json` (Q-05, PT-29) · ruta de pc (Q-06) · ≤ 4 px y ≤ 250 ms = clic (Q-07, PT-23) · tope = 70 % del alto útil (Q-09) · sí a `nombre` por mascota, no a «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor, sin `localhost`, sin internet; Tauri = cascarón Rust + HTML/CSS/TS pintado por WebView2; Node solo construye.
- **Consolidado 001 actualizado** (Tauri confirmado; «Por confirmar» = «Nada»). `contexto/` tiene `003-como-leer-el-sdd.md`, `glosario.md`, consolidado 003 «El stack Tauri (Node y Rust)».
- **8 skills activas** en JOZ-PLANE y en este chat; las 5 de proyecto también en `.joz-plane/skills/` y `CLAUDE.md` (61 líneas) en la raíz.
- **Repo `jorgehaq/CompanionPets` como `origin`** de hp, rama `dev`; `main` sin tocar.
- **Correcciones acordadas para adelante (no aplicadas al modo):** lista cerrada de lectura en cada tarea; lotes autosuficientes; `codigo`/`preparar` con `modelo: main`; `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- **Incidente de lectura (023):** no fue el agente; la falta fue la tarea y el paso `preparar`. **Por qué se fue a hp en 018/021:** JOZ-PLANE no propagó `node: pc`/`cwd` ni expandió el «por cada».
- **Incidentes de contexto:** 047 falló con `context_length_exceeded` por abrir imágenes PNG como texto; 048 la volcó un script mío mal escrito (no por internet). 049 lo resolvió con tarea `kind: shell`.
- El curso `012-WORKANA/Dec 15, 2.30 PM_.md` no es de este proyecto; PROYECTO.md guardado como propuesta, no está en ningún consolidado.
- **Vista previa de JOZ-PLANE**: lista y apagada (`npm run dev -- --port {puerto} --host 0.0.0.0`); el 👁 de TASKS la enciende.
- Acceso a JOZ-PLANE en tailnet: `http://100.98.40.113:5303/`; Jorge no encontró usuario/contraseña.
- Sospechas (sin confirmar): causa del fallo del arrastre (¿hit-test sigue en ignorar cursor, o falla el movimiento de la ventana?) · por qué el clic derecho no abre el panel · por qué los sprites "raros" (elección de imagen/smoking) · `sdd` parece duplicado/alias de `ejecutar-sdd-v3` · cómo elige JOZ-PLANE el nodo de una tarea.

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
- 2026-12-14 · Nombre `CompanionPets` (`%APPDATA%\CompanionPets\`, `CompanionPets.exe`); Q-02…Q-10 con sus valores firmados.
- 2026-12-14 · Repo GitHub `jorgehaq/CompanionPets` como `origin` de hp; `main` no se toca, trabaja en `dev`.
- 2026-12-14 · Skills del proyecto y `CLAUDE.md` en hp; 2026-12-15 también en el catálogo de JOZ-PLANE (activadas).
- 2026-12-15 · **§18 firmada**; work mode **`ejecutar-sdd-v3`** activado, todo en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets`.
- 2026-12-15 · Tras 018 sin código, se lanzó otro plan solo con `codigo → pruebas → cierre`; `despliegue` omitido por no haber checks en `.joz-plane/config.json`.
- 2026-12-15 · Jorge frenó la cadena 021 para revisar prompts de 024–026 y luego ordenó soltarla.
- 2026-12-15 · Regla nueva: toda tarea lleva lista cerrada de lectura y prohíbe crear archivos no nombrados.
- 2026-12-16 · Correr la app de verdad en pc (no es una prueba aparte): clon y toolchain en pc; hp solo compila typecheck y tests puros.
- 2026-12-16 · Q-04 en pc se resuelve con la última LTS al instalar → Node 24.18.1; Rust por usuario con rustup (sin admin); VS Build Tools 2022; el worker de pc es admin.
- 2026-12-16 · El build en pc se lanza como tarea `kind: shell` mientras el agente de pc dé 401 (no necesita modelo).
- 2026-12-16 · Sacar en pc: apagar Smart App Control (FC Jorge) con el build desbloqueado sin reiniciar.
- 2026-12-16 · Mismo parche en pc y en hp (`Mutex<BandejaRuntime>`, `state.monitores(&app)`, `icon.ico` en `tauri.conf.json`); `icon.ico` se genera del `icon.png`; hp es fuente de verdad.
- 2026-12-16 · `tools\medir.ps1` se arregla con BOM UTF-8 (sin tocar la lógica), porque PowerShell 5.1 lo lee como ANSI.
- 2026-12-16 · **Jorge descarta el botón ⋮:** el panel se abre/clic izquierdo corto sobre el conejo y con **clic derecho** sobre él; con el panel abierto, clic derecho lo cierra.
- 2026-12-16 · **Arrastre movido por el cascarón, no por `startDragging`:** `EstadoApp.arrastres` guarda el offset cursor−ventana; la sonda de 40 ms mueve la ventana; `soltar_arrastre` lo libera. Hit-test con respaldo rectangular completo si la máscara no tiene píxeles cargados.
- 2026-12-16 · **Sprites reales descargados de internet** (uso personal de Jorge, no se publica): Bugs Bunny PNG transparente y zanahoria PNG; se encajan a las medidas del manifest. Nunca tocar `src/`, `src-tauri/`, `scripts/generar-sprites.mjs`, `packs/shrek-donkey`, `packs-prueba/` en esa tarea.
- 2026-12-16 · Las tareas 035, 037, 039 y 041 se cancelan (no se relanzan): repetían un parche ya aplicado y dependían de una tarea `failed`.

## Pendientes
- [ ] Con la app abierta en el escritorio de Jorge: correr `-Que ram` y `-Que instancias` (la 052 falló porque la app no estaba abierta en esos 8 min; la medición no se obtuvo).
- [ ] Arreglar el **arrastre**: con el `.exe` de 16:03 Jorge confirma que el conejo no se mueve con el ratón.
- [ ] Arreglar el **panel con clic derecho** (y el clic izquierdo corto): Jorge confirma que no abre.
- [ ] Revisar los **sprites**: se ven un conejo con smoking y varita y unas zanahorias que caen y sustituyen al conejo (Jorge: "muy random"); él espera a Bugs Bunny comiendo zanahorias (p. ej. sacadas de un bolsillo).
- [ ] Corregir el indicador «ritmo activo» del tema oscuro (único fallo de `-Que contraste`, `solo-color=1`).
- [ ] Con la app viva: `-Que ram -Mascotas 0` y `-Que ram -Mascotas 10` (PT-11) y sacar la cifra de Q-02; corregir el SDD si no cuadra (para 10 mascotas hay que sembrar 10 instancias).
- [ ] Arreglar la clave de `cc` en pc (401 de LiteLLM) si se quieren tareas de agente en pc (`ai-doctor` / `claude-routes`; secretos no se leen desde el chat).
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben comandos para los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] Editar el modo/encargo: listas cerradas de lectura, `modelo: main` en `preparar` y `codigo`, `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada», propagar `node`/`cwd` del plan a todas sus tareas, y límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Declarar checks en `.joz-plane/config.json` si se quiere que `despliegue` corra (hoy se omite).
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`).

## Próximo Paso
Con la app abierta en el escritorio de Jorge, lanzar en pc la medición de RAM e instancias (Q-02/PT-11) y, a la vez, diagnosticar el arrastre y el clic derecho con la app viva (distinguir si el hit-test sigue en «ignorar cursor» o si falla el movimiento de ventana); después, revisar por qué los sprites elegidos son un conejo con smoking y las zanahorias que caen.

## Bloqueos
- **Arrastre y clic derecho no funcionan en el `.exe` de 16:03** (Jorge lo probó con la app abierta): causa sin confirmar; con la app viva se puede distinguir el hit-test del movimiento de ventana.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
- **La cifra de Q-02 no se midió todavía:** la tarea 052 falló porque la app no estaba abierta entonces; Jorge la abrió después.
