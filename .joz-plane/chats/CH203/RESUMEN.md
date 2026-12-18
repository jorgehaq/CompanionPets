# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · el menú ya sale y el arreglo del sprite, del panel y del pie está escrito en hp (086); falta compilarlo y medirlo en pc contra la app abierta; Jorge pregunta por los warnings de funciones muertas)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Motor en `origin` dev**; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc:** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la sesión 0 de servicios, no de la app (044).
- **Arrastre funciona** y la zona transparente recibe clic. **Panel autoubicado** comprobado por Jorge (064). **Scroll a 5 cm resuelto** y comprobado (067).
- **Panel en ventana propia** (`panel-{id}`, 075/076). **081/082 cerraron el «menú no sale»:** `tauri-plugin-log` (stdout + archivo + consola WebView), `log_ui` reenvía todo `console.*`, trazas `[panel]`, `alternar_panel`/`abrir_panel` en `async fn` por el deadlock de Windows. `.exe` 15:56 (3.839.488 B); log en `%LOCALAPPDATA%\com.companionpets.app\logs\CompanionPets.log`. `.exe` 17:07 (085) **no lleva los arreglos**.
- **Jorge, tras probar (~16:05): «mejoró un poco, ya sale el menú»**, pero: (a) el panel **sale muy alejado del dibujo** y debería salir al lado; (b) al cambiar el tamaño la mascota **se mueve a otro sitio** y el menú también; (c) **de 10 a 5 cm se achica la ventana pero no el dibujo** (solo ve una pata); (d) **de 10 a 20 cm no crece, queda en 10**. Jorge insistió (16:36): «la imagen no se reduce de tamaño cuando cambio su tamaño, valida eso».
- **Diagnóstico cerrado (16:08):** `ubicacion_panel_ventana` ponía `y = pose_y` (no pegado al dibujo); `aplicar_instancia` reposicionaba `panel-{id}` en cada cambio de tamaño; la página `mascota-{id}` no tiene listener de resize (el sprite conserva los px del montaje); la ventana crece desde arriba-izquierda y desplaza el pie.
- **Arreglo 086 en hp (17:39, 11 min):** `onResized` en `src/main.ts` con `medidasSprite` usando `documentElement.clientHeight || innerHeight` reescala el sprite; `ubicacion_panel_ventana` pega el panel al dibujo (`pose_y + alto_dibujo` abajo, `pose_y - alto_panel` arriba); `y_anclada_al_pie` conserva el pie al crecer/achicar; `tools/medir.ps1` con `panel-cerca` y `tamano-sprite` (pulsan presets por UI Automation y comparan rects; lo no medible queda «manual»). **AVISO:** 086 conservó el re-anclaje del panel en `aplicar_instancia` (L320-332) si el panel está abierto; si Jorge ve que el panel se mueve, se quita.
- **Medición:** en 085 `panel-cerca` y `tamano-sprite` quedaron «manual» (se esperó la ventana y no apareció). La app la abre Jorge y el medidor mide contra ella viva.
- **Pruebas E2E:** Tauri no usa Playwright; camino oficial **WebdriverIO + `@wdio/tauri-service`** (o `tauri-driver` en Windows), y modo navegador de solo-render. En la carpeta hay `scripts/medir-ui.mjs` (Playwright, solo demo) y `tools/medir.ps1`.
- **Creado y activado el modo de ciclo `validar-y-arreglar-escritorio`** (medir → arreglar → verificar, 3 vueltas, `activar: si`).
- **Skills activas:** `tauri-webview2-ventanas` (creada y activada ayer en este chat y el proyecto: deadlock de Windows, ventana oculta = página muerta, `hide`/`show`, logs + `log_ui`, devtools), además de `probador-windows`, `animacion-por-frames`, `panel-en-ventana-propia`, `sprites-2d`. Viajan en cada tarea.
- **Jorge (17:5x) pregunta por los warnings `never used`** en los logs de tareas como 087: `ancho_visible` (instancias.rs:55), `ids_unicos` (instancias.rs:293), `set_always_on_top` (ventana.rs:336), `consultar_hit_test` (ventana.rs:494). Respuesta dada: funciones huérfanas; en un binario Rust `pub` no las salva; hay dos casos distintos.
- **Rive:** vuelta del SDD escrita (066), informe de arte/runtime en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` (068); no existe `.riv` público de Bugs ni arte vectorial libre; runtime `@rive-app/webgl2` 2.60.0 o `canvas-lite` ~707 KB. «Gastar» = dinero, no tokens. Todo por implementar.
- **Acción `zanahoria` fuera del pack de fábrica** (060); el PNG sigue sin uso.
- **RAM:** Jorge ve ~97 MB; medición del árbol (053/055, 1 instancia) **439,5 MB, FALLA** el tope 60 MB base. **Q-02 no se cumple** ya con una mascota.
- **`tools\medir.ps1` lee con BOM UTF-8 (042)**; `contraste` rc=1 por `estado solo-color: ritmo-activo`.
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480, recortados de internet; Jorge: «muy random».
- **Tareas hechas recientes:** 060 · 061 · 063–069 · 071–082 · 083 (medir) · 086 (arreglar). Fallidas/no completadas: 070, 073, 085, 084 (cancelada por vigía a los 45 turnos). **Canceladas y no reanudar:** 059 · 062 · 035/037/039/041.
- **Incidentes previos:** 048, 054, 057; 047 (`context_length_exceeded`); 049 `kind: shell`; 068 se pasó del techo de búsquedas.
- **Toolchain pc:** Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; Smart App Control Off; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva. En hp el cascarón no compila (falta `llvm-rc`/WebKitGTK). Build en pc con 13 avisos de Rust, ninguno bloquea.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa en 5304 **CAÍDA** (`npm run dev -- --port 5304 --host 0.0.0.0`) · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno.
- Sospechas (sin confirmar): que el worker de pc (sesión 0) sea la razón de que el medidor no vea ni abra la app · que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 y no baje la RAM · que el fallo del parpadeo alcance a otras animaciones con `fill` (`salto`).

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
- 2026-12-16 · Correr la app de verdad en pc; Q-04 en pc con Node 24 LTS; Rust por rustup sin admin; worker de pc admin.
- 2026-12-16 · Builds en pc como tarea `kind: shell` mientras el agente dé 401; Smart App Control Off con build sin reiniciar.
- 2026-12-16 · Mismo parche en pc y hp; hp fuente de verdad; `icon.ico` generado del `icon.png`; `medir.ps1` con BOM UTF-8.
- 2026-12-16 · Jorge descarta el botón ⋮: panel con clic izquierdo corto o **clic derecho** sobre el conejo; con el panel abierto, clic derecho lo cierra.
- 2026-12-16 · Arrastre por el cascarón (`EstadoApp.arrastres` + sonda de 40 ms + `soltar_arrastre`), no por `startDragging`; respaldo rectangular en `Mascara::es_cuerpo`.
- 2026-12-16 · Sprites reales descargados de internet (uso personal, no se publica), encajados a las medidas del manifest.
- 2026-12-16 · Tareas 035, 037, 039 y 041 canceladas y no relanzadas.
- 2026-12-16 · **Se quita el modo «ignorar cursor»**: se acepta que la zona transparente reciba clic para poder agarrar el conejo.
- 2026-12-16 · **Rive como camino para los gestos con vida**: `.riv` con huesos y state machine dirigida por inputs desde TypeScript; sprite sheet queda para respiración/parpadeo; descartados ampliar poses y GIF.
- 2026-12-16 · **Panel:** autoubicación según hueco (derecha/izquierda, arriba/abajo); `PanelDto` con `lado`/`vertical`; sprite medido con ancho/alto del DIBUJO; CSS con `[data-panel-lado]` y `[data-panel-vertical]`. `capaAccion` cancelada con 059.
- 2026-12-16 · **Acción `zanahoria` fuera del pack de fábrica** (060); el gesto real va en Rive.
- 2026-12-16 · **Sin scroll en ningún tamaño (065):** alto de ventana con panel abierto = alto medido del panel + 16; `.panel` sin `overflow-y`.
- 2026-12-16 · **Vuelta de Rive del SDD escrita (066):** RF-025 permite el bucle del runtime de Rive y veta `requestAnimationFrame` a mano; RF-035 estímulos por inputs; campo `rive` opcional + PK-11; ficha 006 nueva.
- 2026-12-16 · **Jorge autoriza la vuelta de arte + runtime de Rive:** arte buscado en internet (uso personal, sin smoking ni varita), primero informe de investigación; el runtime no se monta hasta saber con qué arte se riga. «Gastar» = dinero, no tokens.
- 2026-12-16 · **El panel no debe brincar en ningún tamaño (069, 071):** panel medido con `visibility: hidden` y mostrado tras el resize; `abrir_panel` deja de redimensionar.
- 2026-12-17 · **Ventana atómica (072):** `aplicar_rect` con una sola `SetWindowPos`; no llama si el rect no cambió (074). Insuficiente: el dibujo se ve un instante arriba.
- 2026-12-17 · **Panel en su propia ventana (075/076), a petición de Jorge:** la ventana `mascota-{id}` nunca cambia de tamaño ni de posición al abrir/cerrar el menú.
- 2026-12-17 · **Panel reutilizado, sin estirar (077):** `hide` en vez de `destroy`, `show()` tras medir, `.ventana-panel` con `align-items: flex-start`; `animarFrames` con `fill: "none"` y precarga de sprites.
- 2026-12-17 · **La ventana panel se muestra desde que se crea (079):** `show()` en la rama nueva y antes del `eval` de `__abrirPanel` en la de reuso.
- 2026-12-17 · **Jorge pide trazas:** logs en tiempo de ejecución y aplicar la doc de WebView2/Tauri 2 (hecho en 081/082).
- 2026-12-17 · **Skill `tauri-webview2-ventanas` creada y activada** a petición de Jorge: deadlock de `WebviewWindowBuilder` en comando síncrono → `async`/`spawn_blocking`; ventana oculta no ejecuta página → `show()` al crear o antes del `eval`; `hide()`+`show()` en vez de `destroy`; `tauri-plugin-log` + `log_ui`; devtools. Se rechazan las 9 de `vercel-labs/agent-skills`.
- 2026-12-17 · **Pruebas automáticas de escritorio:** no Playwright; camino oficial WebdriverIO + `@wdio/tauri-service` (Windows `tauri-driver`); se crea y activa el modo de ciclo `validar-y-arreglar-escritorio` (medir → arreglar → verificar, 3 vueltas).
- 2026-12-17 · **Plan de arreglo (083/086):** panel pegado al dibujo (`pose_y + alto_dibujo` / `pose_y - alto_panel`); `panel-{id}` deja de reposicionarse en `aplicar_instancia`; `onResized` en `src/main.ts` con `clientHeight/innerHeight` reescala el sprite; pie conservado con `y_anclada_al_pie`; casos `panel-cerca` y `tamano-sprite` en `tools/medir.ps1`; WebdriverIO no se monta aún.

## Pendientes
- [ ] **Compilar en pc los cambios de 086** (copia + `tauri build`) y correr `medir.ps1 -Que panel-cerca` y `-Que tamano-sprite` **con el `.exe` abierto por Jorge** (clic derecho, panel visible), probando 10 → 5 y 10 → 20; leer el log `CompanionPets.log` tras el clic para confirmar la traza `[panel]`.
- [ ] Si con el arreglo se ve que el panel se mueve al cambiar el tamaño, quitar el re-anclaje que dejó 086 en `aplicar_instancia` (L320-332).
- [ ] **Responder/decidir sobre los warnings `never used`**: `ancho_visible` (instancias.rs:55), `ids_unicos` (instancias.rs:293), `set_always_on_top` (ventana.rs:336), `consultar_hit_test` (ventana.rs:494) — si son código muerto, borrarlas o quitarlas de `pub`.
- [ ] Ajustar el medidor de pc para separar «abrir la app» de «medir la app viva» (el worker no puede abrirla ni simular el clic; lo medible de los rects va, lo del PNG re-renderizado queda «manual» con motivo).
- [ ] **Evaluar montar WebDriver (WebdriverIO + `@wdio/tauri-service` / `tauri-driver`)** para pruebas E2E automáticas en pc (ahora es anotación, no montaje).
- [ ] Confirmar con Jorge el parpadeo del conejo (`.exe` 15:56 / 17:07).
- [ ] Si el panel sale aún descolocado, revisar `.ventana-panel .panel` (`height: auto`, sin `max-height`) y el `medir()` del host suelto en `main.ts`.
- [ ] Decidir con Jorge el orden de Rive: montar el runtime en pc con un `.riv` de muestra para confirmar que carga en WebView2 y medir su peso; o comprar/descargar el EPS de UIDownload para rigar en Rive.
- [ ] Vuelta de implementación de Rive: `.riv` con huesos + runtime (`@rive-app/webgl2` o `canvas-lite`) + estímulos por Data Binding (ficha 006).
- [ ] Conseguir arte nuevo del conejo: sin smoking ni varita; apto para rig Rive (huesos) o poses puente.
- [ ] Revisar las candidatas de `anthropics/skills` e importar solo las que sirvan.
- [ ] Decidir Q-02: corregir el SDD con la cifra medida (439,5 MB con 1 instancia) o intentar bajar procesos de WebView2 y remidir.
- [ ] Corregir el indicador «ritmo activo» del tema oscuro (`solo-color=1`, único fallo de `-Que contraste`).
- [ ] Medir `-Que ram -Mascotas 0` y `-Mascotas 10` (PT-11) con la app viva; para 10 hay que sembrar 10 instancias.
- [ ] Revisar `tools\medir.ps1` por si alguna rama lee el panel embebido en la ventana del muñeco (ya no lo está) y verificar `medir-ui --solo panel`.
- [ ] Arreglar la clave de `cc` en pc (401 de LiteLLM) si se quieren tareas de agente en pc.
- [ ] Revisar por qué cayó la vista previa 5304 (`npm run dev -- --port 5304 --host 0.0.0.0`).
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben comandos para los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste) en `tools\medir.ps1`.
- [ ] Editar el modo/encargo: listas cerradas de lectura, `modelo: main` en `preparar` y `codigo`, `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada», propagar `node`/`cwd` y límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Declarar checks en `.joz-plane/config.json` si se quiere que `despliegue` corra.
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`) y los avisos de Rust (imports/variables/funciones muertas).
- [ ] Trazabilidad de los CA pc-only.
- [ ] Decidir si se borra `packs/bugs-bunny/sprites/zanahoria.png` (sin uso) y si se retoma antes de Rive la capa superpuesta `capaAccion` + `caja`.

## Próximo Paso
En cuanto la tarea de pc que copia y compila los cambios de 086 termine, avisar a Jorge del `.exe` nuevo: que lo abra, haga clic derecho sobre el conejo, pruebe 10 → 5 y 10 → 20 y deje el panel visible; entonces correr `tools/medir.ps1 -Que panel-cerca` y `-Que tamano-sprite` contra la app viva y leer `%LOCALAPPDATA%\com.companionpets.app\logs\CompanionPets.log`. Si no puede medir desde el worker, pedir a Jorge la comprobación visual. En paralelo, cerrar la explicación de los warnings `never used`. El sí al runtime de Rive y la decisión de Q-02 siguen esperando.

## Bloqueos
- **Los cuatro fallos de Jorge (panel alejado, mascota y panel se mueven al cambiar tamaño, sprite no reescala en 5 y 20 cm) siguen sin confirmarse arreglados en pc:** el arreglo está en hp (086), pero el `.exe` de pc es el de las 17:07 sin arreglos, y el medidor en 085 dejó `panel-cerca` y `tamano-sprite` en «manual».
- **La medición automática depende de que la app esté abierta en la sesión de Jorge:** el worker de pc no puede abrir la app ni simular el clic derecho.
- **Rive no está listo:** el SDD ya lo contempla (066) e informe de arte/runtime hecho (068), pero falta un `.riv` con huesos, el arte y el runtime integrado; no hay `.riv` público ni arte vectorial libre.
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Pruebas automáticas de escritorio:** aún no hay WebDriver montado; el medidor actual es `tools/medir.ps1` (PowerShell) y `scripts/medir-ui.mjs` (Playwright, solo demo).
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
