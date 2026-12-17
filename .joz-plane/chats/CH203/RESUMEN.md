# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · panel arreglado en hp con ventana atómica y compilado en pc; Rive escrito en el SDD, informe de arte hecho; falta la prueba de Jorge en todos los tamaños, el `.riv` y el runtime)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6**; motor en `origin` dev; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc:** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la sesión 0 de servicios, no de la app (044).
- **Arrastre funciona** y la zona transparente recibe clic.
- **Panel autoubicado comprobado por Jorge** (064): «ya se acomoda el menu».
- **Scroll en 5 cm resuelto y comprobado por Jorge** con el `.exe` de 22:09 (067): a 5 cm ya no sale la barra. 065 quitó `overflow-y`/`max-height` de `.panel` y el alto de ventana sale del **medido** (`offsetHeight` + 16). 10 cm sin comprobar.
- **Brinco al abrir el panel — SIGUE:** Jorge reportó (067) que con clic derecho sobre el conejo la imagen «se repinta una milésima, como que se mueve hacia arriba» y el menú sale «como brincando»; **no aceptable**. 069 lo intentó en hp (panel oculto, un solo resize) y 071 lo compiló en pc (`.exe` 23:37), pero Jorge: «sigue brincando… no me hables de 5 cm, los arreglos deben efectuarse en todos los tamaños».
- **Nuevo arreglo: ventana atómica.** 072 (hp, 00:17, 19 min) aplicó `aplicar_rect` en `src-tauri/src/ventana.rs` + `Cargo.toml`: una sola `SetWindowPos` (`windows 0.62`) sustituye `set_size`+`set_position` en `crear_ventana`, `aplicar_instancia`, `cerrar_para_panel` y `ajustar_alto_panel`, y no se llama si el rect ya es el mismo. Verde en hp (`build`, `test:pure`, `test -- packs` rc=0); `cargo check` completo no corre en hp (falta `llvm-rc`).
- **074 (pc, 00:19) recompiló:** faltaban dos `&` en las llamadas a `aplicar_rect` (fallo de la 073); corregidos y `tauri build rc=0` → **`.exe` de las 00:18** (3.673.088 bytes). **Falta la prueba de Jorge: clic derecho sobre el conejo en cualquier tamaño, sin brinco.**
- **Vuelta de Rive del SDD escrita (066):** RF-025 reescrito (permite el bucle del runtime de Rive y veta `requestAnimationFrame` a mano), RF-035 de estímulos por inputs desde TypeScript, campo `rive` del manifest (`{"archivo": "bugs.riv", "state_machine": "principal"}`) + descarte **PK-11** en la ficha 005, reparto en la ficha 002 y **ficha 006 `006-animacion-con-rive.md`** nueva. Todo «por implementar, no implementado».
- **Rive sigue sin moverse:** no hay `.riv` con huesos, no hay runtime integrado y Jorge no tiene arte. En sprite sheet quedan respiración, parpadeo y pose base; pasan a Rive sacar la zanahoria del bolsillo, masticar, cruzar los brazos y mirar.
- **Investigación de arte/Rive terminada (068):** informe en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` (147 líneas, 5 secciones; en el índice). **No existe** `.riv` público de Bugs ni arte vectorial libre. Candidatos: EPS de UIDownload (uso personal, no comercial), bundle SVGPopStore de pago, Vecteezy/Etsy dudosos; 3D descartado. Rive importa `.fla`/XFL de Adobe Animate y conserva huesos. Runtime: `@rive-app/webgl2` 2.60.0, o `canvas-lite` ~707 KB de WASM (`canvas` 1 728 KB, `webgl2` 2 179 KB); WASM autohosteado y `wasm-unsafe-eval` en la CSP de Tauri; WebView2 ya es Chromium. Inputs por **Data Binding** de la state machine en esa versión. 068 se pasó del techo (~35 búsquedas) y perdió un primer `Write` por typo.
- **Acción `zanahoria` fuera del pack de fábrica** (060); el PNG `zanahoria.png` sigue en la carpeta sin uso. Queda respiración ±2 px y parpadeo.
- **RAM:** Jorge ve ~97 MB en Administrador de tareas; la medición del árbol (053/055, app viva, 1 instancia) dio **439,5 MB, tope 60 MB base, FALLA** (rc=1). El peso es del motor WebView2. **Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple ya con una mascota**; corregir el SDD con la cifra medida o bajar procesos de WebView2 queda a decisión de Jorge.
- **`tools\medir.ps1` lee con BOM UTF-8 (042)**; `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (único ratio que falla).
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480; recortados de un PNG de Bugs (con smoking y varita, bajado en 047) y uno de zanahoria. Jorge: «muy random».
- **Tareas completadas recientes:** 060 · 061 · 063 · 064 · 065 · 066 · 067 · 068 · 069 · 071 · **072** · **074**. Fallidas: 070 (bloque PowerShell corrupto) y 073 (`&` faltante, corregido en 074). **Canceladas:** 059 · 062 (vigía; la 063 la continuó — no darle play ni reanudar 062) · 035/037/039/041.
- **Incidentes previos:** 048, 054, 057; 047 (`context_length_exceeded`); 049 `kind: shell`; sondas 054/055 sin leer `WS_EX_TRANSPARENT`.
- **Smart App Control Off en pc** (`VerifiedAndReputablePolicyState: 0`). Toolchain pc: Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. 8 skills activas; `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa en 5304 **CAÍDA** · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno.
- Sospechas (sin confirmar): que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 y no baje la RAM · que si el brinco persiste, venga del tramo de `main.ts` entre `aplicarPanel` y `ajustarPanelAlto` (el cascarón ya mueve la ventana en una sola llamada).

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
- 2026-12-16 · **Sin scroll en ningún tamaño (065):** alto de ventana con panel abierto = alto medido del panel (`ajustar_panel_alto` + `offsetHeight` + 16); `.panel` sin `overflow-y`.
- 2026-12-16 · **Vuelta de Rive del SDD escrita (066):** RF-025 permite el bucle del runtime de Rive y veta `requestAnimationFrame` a mano; RF-035 estímulos por inputs; campo `rive` opcional + PK-11; ficha 006 nueva.
- 2026-12-16 · **Jorge autoriza la vuelta de arte + runtime de Rive:** arte buscado en internet (uso personal, sin smoking ni varita), primero informe de investigación; el runtime no se monta hasta saber con qué arte se riga. «Gastar» = dinero, no tokens.
- 2026-12-16 · **El panel no debe brincar en ningún tamaño (069, 071):** panel medido con `visibility: hidden` y mostrado tras el resize; `abrir_panel` deja de redimensionar.
- 2026-12-17 · **Ventana atómica (072):** `aplicar_rect` en `ventana.rs` mueve y redimensiona con una sola `SetWindowPos` (`windows 0.62`) en vez de `set_size`+`set_position`; no llama si el rect no cambió (074 solo corrigió los `&`).

## Pendientes
- [ ] Probar el `.exe` de las 00:18: clic derecho sobre el conejo debe abrir el panel de una sola vez, sin salto, **en cualquier tamaño**; si sigue brincando, mirar `main.ts` entre `aplicarPanel` y `ajustarPanelAlto`.
- [ ] Decidir con Jorge el orden de Rive: TARS recomienda primero montar el runtime en pc con un `.riv` de muestra para confirmar que carga en WebView2 y medir su peso; o comprar/descargar el EPS de UIDownload para rigar en Rive.
- [ ] Vuelta de implementación de Rive: `.riv` con huesos + runtime (`@rive-app/webgl2` o `canvas-lite`) integrado en el WebView2 + estímulos por Data Binding (ficha 006).
- [ ] Conseguir arte nuevo del conejo: sin smoking ni varita; apto para rig Rive (huesos) o poses puente.
- [ ] Decidir Q-02: corregir el SDD con la cifra medida (439,5 MB con 1 instancia) o intentar bajar procesos de WebView2 y remidir.
- [ ] Corregir el indicador «ritmo activo» del tema oscuro (`solo-color=1`, único fallo de `-Que contraste`).
- [ ] Medir `-Que ram -Mascotas 0` y `-Mascotas 10` (PT-11) con la app viva; para 10 hay que sembrar 10 instancias.
- [ ] Arreglar la clave de `cc` en pc (401 de LiteLLM) si se quieren tareas de agente en pc.
- [ ] Revisar por qué cayó la vista previa 5304 (`npm run dev -- --port 5304 --host 0.0.0.0`).
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben comandos para los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste) en `tools\medir.ps1`.
- [ ] Editar el modo/encargo: listas cerradas de lectura, `modelo: main` en `preparar` y `codigo`, `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada», propagar `node`/`cwd` y límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Declarar checks en `.joz-plane/config.json` si se quiere que `despliegue` corra.
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`).
- [ ] Trazabilidad de los CA pc-only.
- [ ] Decidir si se borra `packs/bugs-bunny/sprites/zanahoria.png` (sin uso) y si se retoma antes de Rive la capa superpuesta `capaAccion` + `caja`.

## Próximo Paso
Que Jorge pruebe el `.exe` de las 00:18: clic derecho sobre el conejo, en cualquier tamaño, y el panel debe entrar sin brinco; si persiste, revisar el tramo `main.ts` `aplicarPanel` → `ajustarPanelAlto`. En paralelo, esperar su sí para montar el runtime de Rive en pc con un `.riv` de muestra antes de gastar en arte. Q-02 sigue esperando decisión.

## Bloqueos
- **Rive no está listo:** el SDD ya lo contempla (066) e informe de arte/runtime hecho (068), pero falta un `.riv` con huesos, el arte y el runtime integrado; no hay `.riv` público ni arte vectorial libre.
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
