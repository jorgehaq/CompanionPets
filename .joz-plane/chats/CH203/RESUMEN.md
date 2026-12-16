# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · app compila y corre en pc; el ratón no llega a la ventana y Q-02 se pasa)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6** (022 esqueleto · 023 packs/config/instancias/ventana · 024 interfaz/panel/empaquetado · 025 pruebas · 026 cierre). Motor en `origin` dev; verde en hp: `npm run build`, `test -- packs`, `test:pure`, `medir-ui --solo todo`; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en el escritorio de Jorge (sesión 1):** `CompanionPets.exe` de 16:03 (3.661.824 B) + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la **sesión 0 de servicios** (`Invalid window handle`), no de la app (044).
- **Jorge probó el `.exe` de 16:03:** ve un Bugs Bunny con smoking y varita que "flota" (respiración ±2 px / orejas) y luego se reemplaza por zanahorias que caen; **el arrastre no funciona y el clic derecho no abre el panel**; los ⋮ ya no están. `runtime.json` (053): 1 instancia bugs-bunny 10 cm, x=1200 y=507 en DISPLAY1, ventana 205×378, panel cerrado, 61 parpadeos, 7 zanahorias.
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480 (8 frames de 200 ms, cada 20–60 s) recortados de un PNG de Bugs y uno de zanahoria; el manifest usa la zanahoria en lugar de la pose base → por eso "se reemplaza el conejo". Jorge: "muy random"; él espera a Bugs comiendo zanahorias sacadas de un bolsillo.
- **Causa del ratón mudo: sin medir.** Dos sondas fallaron (054: typo mío en el script; 055: `EnumWindows` no listó ventanas del pid, «no pude parsear rect»); nunca se leyó `WS_EX_TRANSPARENT`.
- **Cambio aplicado: 056 (hp) + 058 (pc, 16:57, completed).** Todas las llamadas `set_ignore_cursor_events(...)` de `src-tauri/src/ventana.rs` pasan a `false` (ventana siempre receptiva); 058 copió el archivo y recompiló en pc. El rc del build aún no se leyó del log.
- **RAM medida (053 y 055, app viva, 1 instancia):** `CompanionPets.exe` 28,8 MB + 7 hijos `msedgewebview2` ≈ 398 MB (119,6 · 38 · 67,3 · 68,7 · 12,4 · 71,4 · 19,4) → `medir.ps1 -Que ram`: **439,5 MB, base 439,5 MB (tope 60 MB) FALLA** (rc=1). Los otros `msedgewebview2` del listado no son hijos de la app. El peso es del motor WebView2, no del conejo.
- **Consecuencia:** Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple ya con una mascota; corregir el SDD con la cifra medida (o intentar bajar procesos) queda a decisión de Jorge, sin responder.
- **`tools\medir.ps1` ya lee con BOM UTF-8 (042)**; `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (único ratio que falla).
- **Tareas 035, 037, 039, 041 canceladas** (16:03, repetían un parche ya aplicado). Incidentes de script: 048 y 057 (typos míos), 047 (`context_length_exceeded` por PNG como texto), 049 con `kind: shell`.
- **Smart App Control Off en pc** (`VerifiedAndReputablePolicyState: 0`), build sin reiniciar. Toolchain pc: Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`), 0 comandos (029); `kind: shell` sí funciona. Clave por revisar (`ai-doctor` / `claude-routes`).
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` (003, glosario, consolidado 003) al día. 8 skills activas; `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales encontradas) · vista previa apagada · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno al proyecto · incidente de lectura en 023 (falló la tarea y `preparar`) · por qué 018/021 fue a hp (no se propagó `node`/`cwd` ni «por cada»).
- Sospechas (sin confirmar): que los 7 hijos de WebView2 sean inevitables por ventana → 10 mascotas ≈ 10 veces ese árbol · si el cambio de 058 basta para que lleguen `pointerdown`/`contextmenu` · por qué los sprites "raros" (elección de imagen con smoking) · `sdd` alias de `ejecutar-sdd-v3`.

## Decisiones Tomadas
- 2026-12-10 · Stack: Tauri (frontend web + cascarón Rust). Descartados Electron, .NET WPF/WinUI y Python/PySide6.
- 2026-12-10 · Dibujo: sprites PNG transparentes animados por tiempos aleatorios, no SVG/CSS.
- 2026-12-10 · Primero SDD aprobado por Jorge y luego implementación; SDD en hp, implementación y pruebas en pc.
- 2026-12-10 · Separación por responsabilidades, archivos bajo ~400 líneas; tema oscuro WCAG AA y RAM baja.
- 2026-12-10 · 5 fichas; «catálogo de personajes» = contrato del pack; orden 005 → 001 → 002 → 003 → 004.
- 2026-12-10 · Un CA sin comando que lo mida queda «manual» o «sin verificar», nunca en verde.
- 2026-12-10 · D17: parpadeo 3–7 s / párpado 120 ms; zanahoria 20–60 s / masticación 1–2 s.
- 2026-12-10 · Alcance = motor (N instancias, panel por mascota, ajuste global mínimo); «hablar por IA» punto de extensión; tamaño en cm guardado como proporción del alto.
- 2026-12-14 · Nombre `CompanionPets`; Q-02…Q-10 firmados; repo `jorgehaq/CompanionPets` `origin`, rama `dev`.
- 2026-12-15 · §18 firmada; work mode `ejecutar-sdd-v3`, todo en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets`. Regla: toda tarea lleva lista cerrada de lectura.
- 2026-12-16 · Correr la app de verdad en pc (hp solo typecheck y tests puros); Q-04 en pc con Node 24 LTS; Rust por rustup sin admin; worker de pc admin.
- 2026-12-16 · Builds en pc como tarea `kind: shell` mientras el agente dé 401; Smart App Control Off con build sin reiniciar.
- 2026-12-16 · Mismo parche en pc y hp; hp fuente de verdad; `icon.ico` generado del `icon.png`; `medir.ps1` con BOM UTF-8.
- 2026-12-16 · Jorge descarta el botón ⋮: panel con clic izquierdo corto o **clic derecho** sobre el conejo; con el panel abierto, clic derecho lo cierra.
- 2026-12-16 · Arrastre por el cascarón (`EstadoApp.arrastres` + sonda de 40 ms + `soltar_arrastre`), no por `startDragging`; respaldo rectangular en `Mascara::es_cuerpo`.
- 2026-12-16 · Sprites reales descargados de internet (uso personal, no se publica), encajados a las medidas del manifest.
- 2026-12-16 · Tareas 035, 037, 039 y 041 canceladas y no relanzadas.
- 2026-12-16 · **Se quita el modo «ignorar cursor»**: todas las llamadas `set_ignore_cursor_events` a `false` en `ventana.rs`; se acepta que la zona transparente también reciba clic a cambio de poder agarrar el conejo (si molesta, se afina luego por silueta).

## Pendientes
- [ ] Con el `.exe` del rebuild de 058: abrirlo y probar arrastre con clic izquierdo sostenido y panel con **clic derecho** (Jorge).
- [ ] Confirmar el rc del `tauri build` de 058 en el log.
- [ ] Decidir Q-02: corregir el SDD con la cifra medida (439,5 MB con 1 instancia) o intentar bajar procesos de WebView2 y remedir.
- [ ] Rediseñar la acción de la zanahoria (que salga de un bolsillo, no 8 frames del mismo PNG) y revisar si se cambia la imagen del conejo con smoking/varita.
- [ ] Corregir el indicador «ritmo activo» del tema oscuro (`solo-color=1`, único fallo de `-Que contraste`).
- [ ] Medir `-Que ram -Mascotas 0` y `-Mascotas 10` (PT-11) con la app viva; para 10 hay que sembrar 10 instancias.
- [ ] Arreglar la clave de `cc` en pc (401 de LiteLLM) si se quieren tareas de agente en pc.
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben comandos para los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste) en `tools\medir.ps1`.
- [ ] Editar el modo/encargo: listas cerradas de lectura, `modelo: main` en `preparar` y `codigo`, `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada», propagar `node`/`cwd` y límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Declarar checks en `.joz-plane/config.json` si se quiere que `despliegue` corra.
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`).
- [ ] Trazabilidad de los CA pc-only.

## Próximo Paso
Que Jorge abra el `CompanionPets.exe` recién construido y pruebe arrastre y clic derecho (si siguen mudos, con la ventana receptiva el fallo pasa al JS/`iniciar_arrastre` y se puede aislar); en paralelo, tomar la decisión sobre Q-02 con la cifra real de 439,5 MB y dejar para después el rediseño de la zanahoria, el «ritmo activo» y la trazabilidad pc-only.

## Bloqueos
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Arrastre y clic derecho aún sin confirmar** con el build que quita el «ignorar cursor» (058); la causa original nunca llegó a medirse (dos sondas fallidas).
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
