# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · el menú ya sale en el `.exe` de 15:56; Jorge reporta panel alejado del dibujo, la mascota se mueve al cambiar de tamaño, a 5 cm solo se ve una pata y a 20 cm no crece; plan de arreglo en marcha; pendiente el medidor automático de escritorio)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6**; motor en `origin` dev; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc:** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la sesión 0 de servicios, no de la app (044).
- **Arrastre funciona** y la zona transparente recibe clic. **Panel autoubicado** comprobado por Jorge (064). **Scroll a 5 cm resuelto** y comprobado (067).
- **Panel en ventana propia** (`panel-{id}`, 075/076): comando `alternar_panel`, capability `"principal", "mascota-*", "panel-*"`; `aplicar_instancia`, `ajustar_alto_panel`, `cerrar_para_panel`, `aplicar_hit_test` no tocan la ventana del muñeco.
- **081/082 cerraron el «menú no sale»:** `tauri-plugin-log` (stdout + archivo + consola WebView), `log_ui` reenvía todo `console.*`, trazas `[panel]` en cada comando y en `crear_o_mostrar_panel` (rama, tiempos, fallo), `alternar_panel`/`abrir_panel` pasados a `async fn` por el deadlock de Windows (`WebviewWindowBuilder` en comando síncrono). `.exe` **15:56, 3.839.488 B**; log en `%LOCALAPPDATA%\com.companionpets.app\logs\CompanionPets.log`. Aún no leído tras un clic.
- **Jorge, tras probar (~16:05): «mejoró un poco, ya sale el menú»** pero: (a) el panel **sale muy alejado del dibujo** y debería salir al lado; (b) al cambiar el tamaño la mascota **se mueve a otro sitio** y el menú también, cuando solo debería crecer/achicarse; (c) **de 10 a 5 cm se achica la ventana pero no el dibujo** (solo ve una pata); (d) **de 10 a 20 cm no crece, queda en 10**.
- **Diagnóstico de esos cuatro fallos (turno 16:08, aún sin aplicar):** `ubicacion_panel_ventana` coloca `y = pose_y` en vez de pegada al borde del dibujo; `aplicar_instancia` reposiciona `panel-{id}` en cada cambio de tamaño; la página `mascota-{id}` no tiene listener de resize (el sprite conserva los px del montaje); la ventana crece desde arriba-izquierda y desplaza el pie.
- **Investigación de pruebas automáticas:** Tauri no usa Playwright; camino oficial **WebdriverIO + `@wdio/tauri-service`** (o `tauri-driver`) en Windows, y modo navegador de solo-render. En la carpeta ya hay `scripts/medir-ui.mjs` (Playwright, solo demo) y `tools/medir.ps1`.
- **Creado el modo de ciclo `validar-y-arreglar-escritorio`** (medir → arreglar → verificar, 3 vueltas, `activar: si`): primero amplía el medidor con un caso por síntoma, luego arregla, luego verifica.
- **Skill `tauri-webview2-ventanas` creada y activada** en este chat y en el proyecto (deadlock de Windows, ventana oculta = página muerta, reusar con `hide()`, logs + `log_ui`, devtools, cómo comprobar).
- **Plan nuevo lanzado (exec hp + tarea pc detrás):** (1) panel pegado al dibujo (`y = pose_y + alto_dibujo` abajo, `pose_y - alto_panel` arriba); (2) quitar el reposicionamiento de `panel-{id}` en `aplicar_instancia`; (3) `onResized` en `main.ts` + `medidasSprite` con `clientHeight/innerHeight`; (4) conservar el pie al redimensionar con `y_final = pose.y + alto_previo_logico - alto`; (5) casos nuevos en `tools/medir.ps1` (`panel-cerca`, `tamano-sprite`); (6) no montar WebDriverIO aún, solo anotarlo.
- **Vuelta de Rive del SDD escrita (066):** RF-025 reescrito (permite el bucle del runtime y veta `requestAnimationFrame` a mano), RF-035 por inputs, campo `rive` del manifest + PK-11, ficha 006 nueva. Todo «por implementar, no implementado».
- **Investigación de arte/Rive terminada (068):** informe en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md`; **no existe** `.riv` público de Bugs ni arte vectorial libre; candidatos EPS de UIDownload (uso personal) o bundle SVGPopStore de pago; runtime `@rive-app/webgl2` 2.60.0 o `canvas-lite` ~707 KB de WASM; inputs por Data Binding. «Gastar» = dinero, no tokens.
- **Acción `zanahoria` fuera del pack de fábrica** (060); el PNG `zanahoria.png` sigue sin uso.
- **RAM:** Jorge ve ~97 MB en Administrador de tareas; medición del árbol (053/055, app viva, 1 instancia) **439,5 MB, tope 60 MB base, FALLA** (rc=1). Es el peso de WebView2; **Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple** ya con una mascota.
- **`tools\medir.ps1` lee con BOM UTF-8 (042)**; `contraste` rc=1 por `estado solo-color: ritmo-activo` (único ratio que falla). `medir-ui --solo panel` quedó sin verificar en 075.
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480, recortados de PNGs de internet; Jorge: «muy random».
- **Tareas hechas recientes:** 060 · 061 · 063–069 · 071–082 (**081 y 082 cerradas: logs + async + `.exe` 15:56**). Fallidas: 070 y 073. **Canceladas:** 059 · 062 · 035/037/039/041 (no reanudar).
- **Incidentes previos:** 048, 054, 057; 047 (`context_length_exceeded`); 049 `kind: shell`; 068 se pasó del techo de búsquedas.
- **Toolchain pc:** Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; Smart App Control Off; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva. En hp el cascarón no compila (falta `llvm-rc`/WebKitGTK). Build en pc con 13 avisos de Rust, ninguno bloquea.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa en 5304 **CAÍDA** (el proceso terminó; el log no dice por qué: `npm run dev -- --port 5304 --host 0.0.0.0`) · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno.
- Sospechas (sin confirmar): que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 y no baje la RAM · que el fallo del parpadeo también alcance a otras animaciones con `fill` (`salto`).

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
- 2026-12-17 · **Ventana atómica (072):** `aplicar_rect` con una sola `SetWindowPos` (`windows 0.62`); no llama si el rect no cambió (074). Insuficiente: el dibujo se ve un instante arriba.
- 2026-12-17 · **Panel en su propia ventana (075/076), a petición de Jorge:** el panel no debe alterar la salida del muñeco; la ventana `mascota-{id}` nunca cambia de tamaño ni de posición al abrir/cerrar el menú.
- 2026-12-17 · **Panel reutilizado, sin estirar (077):** `hide` en vez de `destroy`, `show()` tras medir, `.ventana-panel` con `align-items: flex-start`; `animarFrames` con `fill: "none"` y precarga de sprites.
- 2026-12-17 · **La ventana panel se muestra desde que se crea (079):** `show()` en la rama nueva y antes del `eval` de `__abrirPanel` en la de reuso.
- 2026-12-17 · **Jorge pide trazas:** logs de trazabilidad en tiempo de ejecución y aplicar la doc de WebView2/Tauri 2 (hecho en 081/082).
- 2026-12-17 · **Se crea y activa la skill `tauri-webview2-ventanas`** a petición de Jorge: deadlock de `WebviewWindowBuilder` en comando síncrono → `async`/`spawn_blocking`; ventana oculta no ejecuta página → `show()` al crear o antes del `eval`; `hide()`+`show()` en vez de `destroy`; `tauri-plugin-log` + `log_ui`; devtools; cómo comprobar. Se rechazan las 9 de `vercel-labs/agent-skills`; antes se crearon `animacion-por-frames` y `panel-en-ventana-propia`.
- 2026-12-17 · **Pruebas automáticas de escritorio:** no Playwright; el camino oficial es WebdriverIO + `@wdio/tauri-service` (o `tauri-driver`). Se crea el modo de ciclo `validar-y-arreglar-escritorio` (medir → arreglar → verificar, 3 vueltas) y se activa, a petición de Jorge para que no se repita probar a medias.
- 2026-12-17 · **Plan de arreglo lanzado:** panel pegado al dibujo; `panel-{id}` deja de seguir al muñeco al cambiar tamaño; `onResized` en `main.ts` con `clientHeight/innerHeight` para reescalar el sprite; conservar el pie con `y_final = pose.y + alto_previo_logico - alto`; casos `panel-cerca` y `tamano-sprite` en `tools/medir.ps1`; WebdriverIO no se monta aún.

## Pendientes
- [ ] **Ejecutar y probar el plan lanzado** (exec hp + tarea pc): panel pegado al dibujo, panel quieto al cambiar tamaño, sprite reescalado (5 y 20 cm), pie fijo al crecer/achicar; leer el log `CompanionPets.log` tras el clic derecho para confirmar la traza `[panel]`.
- [ ] **Ampliar `tools/medir.ps1`** con un caso automático por síntoma (`panel-cerca`, `tamano-sprite`) y, si no se puede medir, marcarlo «manual» y decir por qué.
- [ ] **Evaluar montar WebDriver (WebdriverIO + `@wdio/tauri-service` / `tauri-driver`)** para pruebas E2E automáticas en pc (ahora es anotación, no montaje).
- [ ] Confirmar con Jorge el parpadeo del conejo (`.exe` 15:56) y si el menú salía «con error» ya no es tal.
- [ ] Si el panel sale aún descolocado o a medias, revisar `.ventana-panel .panel` (`height: auto`, sin `max-height`) y el `medir()` del host suelto en `main.ts`.
- [ ] Decidir con Jorge el orden de Rive: montar el runtime en pc con un `.riv` de muestra para confirmar que carga en WebView2 y medir su peso; o comprar/descargar el EPS de UIDownload para rigar en Rive.
- [ ] Vuelta de implementación de Rive: `.riv` con huesos + runtime (`@rive-app/webgl2` o `canvas-lite`) + estímulos por Data Binding (ficha 006).
- [ ] Conseguir arte nuevo del conejo: sin smoking ni varita; apto para rig Rive (huesos) o poses puente.
- [ ] Revisar las candidatas de `anthropics/skills` (sin resultado registrado) e importar solo las que sirvan.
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
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`) y los avisos de Rust (~13: imports/variables/funciones muertas).
- [ ] Trazabilidad de los CA pc-only.
- [ ] Decidir si se borra `packs/bugs-bunny/sprites/zanahoria.png` (sin uso) y si se retoma antes de Rive la capa superpuesta `capaAccion` + `caja`.

## Próximo Paso
Esperar el resultado del plan lanzado (exec en hp y tarea pc con copia + `tauri build` + `medir.ps1 -Que panel-cerca`). En cuanto Jorge abra el `.exe` nuevo y haga clic derecho, leer `%LOCALAPPDATA%\com.companionpets.app\logs\CompanionPets.log` y confirmar con el medidor: panel a ≤8 px del dibujo, panel quieto al cambiar tamaño, sprite reescalado en 5 y 20 cm y pie fijo. En paralelo, preparar el montaje de WebDriver (WebdriverIO) si Jorge quiere pruebas automáticas continuas. El sí al runtime de Rive y la decisión de Q-02 siguen esperando.

## Bloqueos
- **El panel sale alejado del dibujo y se mueve al cambiar de tamaño, y el sprite no se reescala (5 → solo una pata, 20 → no crece) según Jorge:** plan de arreglo lanzado, aún sin confirmar en pc.
- **Rive no está listo:** el SDD ya lo contempla (066) e informe de arte/runtime hecho (068), pero falta un `.riv` con huesos, el arte y el runtime integrado; no hay `.riv` público ni arte vectorial libre.
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Pruebas automáticas de escritorio:** aún no hay WebDriver montado; el medidor actual es `tools/medir.ps1` (PowerShell) y `scripts/medir-ui.mjs` (Playwright, solo demo).
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
