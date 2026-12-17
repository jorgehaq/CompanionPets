# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · panel autoubicado compilado en pc; vuelta de Rive escrita en el SDD; falta el `.riv` con huesos y el runtime)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6**; motor en `origin` dev; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc:** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la sesión 0 de servicios, no de la app (044).
- **Arrastre funciona** y la zona transparente recibe clic (Jorge, 17:11).
- **Panel autoubicado: comprobado por Jorge** con el `.exe` de 064 — «ya se acomoda el menu». Al mover el conejo hacia el borde, la ventana se recoloca sola.
- **Scroll en 5 cm:** Jorge reportó que con la mascota pequeña el panel sacaba barra de scroll sin necesitarla (en 20 cm no salía). **065** quitó `overflow-y`/`max-height` de `.panel`, añadió `ajustar_panel_alto` (hp, 22:00, checks rc=0) y el alto de ventana pasa a ser el alto **medido** del panel (`offsetHeight` + 16) en vez de la constante 522. **067 compiló en pc a las 22:09** (`CompanionPets.exe` 3.672.576 bytes). Falta la prueba visual de Jorge a 5 cm.
- **Vuelta de Rive del SDD escrita (066, 22:07, documentación):** RF-025 reescrito (permite el bucle del runtime de Rive y sigue vetando `requestAnimationFrame` a mano), **RF-035 nuevo** de estímulos por inputs (trigger, booleano, número) desde TypeScript, campo `rive` del manifest (`{"archivo": "bugs.riv", "state_machine": "principal"}`) + descarte **PK-11** en la ficha 005, reparto en la ficha 002 y **ficha 006 `006-animacion-con-rive.md`** nueva. Todo marcado «por implementar, no implementado».
- **Rive sigue sin moverse:** no hay `.riv` con huesos, no hay runtime integrado y Jorge no tiene arte. Queda en sprite sheet respiración, parpadeo y pose base; pasan a Rive sacar la zanahoria del bolsillo, masticar, cruzar los brazos y mirar.
- **Investigación de arte/Rive encargada (solo lectura, hp):** informe en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` (15 min o 20 búsquedas; 5 secciones: `.riv` público de Bugs, ≥3 imágenes candidatas con URL y licencia sin smoking ni varita, si Rive importa `.fla`, qué hace falta para el runtime en Tauri+WebView2, veredicto).
- **Acción `zanahoria` fuera del pack de fábrica** (060); el PNG `zanahoria.png` sigue en la carpeta sin uso. Queda respiración ±2 px y parpadeo.
- **RAM:** Jorge ve ~97 MB en Administrador de tareas; la medición del árbol (053/055, app viva, 1 instancia) dio `medir.ps1 -Que ram`: **439,5 MB, tope 60 MB base, FALLA** (rc=1). El peso es del motor WebView2, no del conejo.
- **Consecuencia:** Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple ya con una mascota; corregir el SDD con la cifra medida o bajar procesos de WebView2 queda a decisión de Jorge.
- **`tools\medir.ps1` ya lee con BOM UTF-8 (042)**; `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (único ratio que falla).
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480; recortados de un PNG de Bugs (con smoking y varita, bajado en 047) y uno de zanahoria. Jorge: «muy random».
- **Tareas completadas recientes:** 060 · 061 · 063 · 064 · **065** (hp, quitar scroll) · **066** (hp, vuelta de Rive) · **067** (pc, build 22:09). **Canceladas:** 059 · 062 (vigía; la 063 la continuó y terminó — no darle play ni reanudar 062) · 035/037/039/041.
- **Incidentes previos:** 048, 054, 057 (typos míos); 047 (`context_length_exceeded`); 049 `kind: shell`; sondas 054/055 sin leer `WS_EX_TRANSPARENT`.
- **Smart App Control Off en pc** (`VerifiedAndReputablePolicyState: 0`). Toolchain pc: Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. 8 skills activas; `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa en 5304 **CAÍDA** (log `.joz-plane/vista.log`) · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno · por qué 018/021 fue a hp.
- Sospechas (sin confirmar): que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 y no baje la RAM · que un `.riv` importe `.fla` de Adobe Animate (la investigación lo verificará).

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
- 2026-12-16 · **Se quita el modo «ignorar cursor»**: todas las llamadas `set_ignore_cursor_events` a `false` en `ventana.rs`; se acepta que la zona transparente también reciba clic para poder agarrar el conejo.
- 2026-12-16 · **Rive como camino para los gestos con vida**: `.riv` con huesos y state machine dirigida por inputs desde TypeScript; sprite sheet queda para respiración/parpadeo; **descartado** ampliar poses y **descartado** GIF.
- 2026-12-16 · **Panel:** autoubicación según hueco del monitor (derecha/izquierda, arriba/abajo); `PanelDto` con `lado`/`vertical`; sprite medido con ancho/alto del DIBUJO (no `window.innerHeight`); CSS anclado con `[data-panel-lado]` y `[data-panel-vertical]`. La `capaAccion` quedó cancelada con 059.
- 2026-12-16 · **Acción `zanahoria` fuera del pack de fábrica** (060); el gesto real va en Rive.
- 2026-12-16 · **Sin scroll en ningún tamaño (065):** el alto de ventana con el panel abierto sale del alto medido del panel (`ajustar_panel_alto` + `offsetHeight` + 16) en vez de `PANEL_ALTO` (522, ahora solo valor de partida); `.panel` sin `overflow-y`.
- 2026-12-16 · **Vuelta de Rive del SDD escrita (066):** RF-025 permite el bucle del runtime de Rive y veta `requestAnimationFrame` a mano; RF-035 estímulos por inputs; campo `rive` opcional + PK-11 en el manifest; ficha 006 nueva.
- 2026-12-16 · **Jorge autoriza la vuelta de arte + runtime de Rive:** el arte se busca en internet (Bugs con zanahoria, sin smoking ni varita, uso personal), no tiene `.riv`; primero informe de investigación, el runtime no se monta hasta saber con qué arte se riga.

## Pendientes
- [ ] Prueba visual de Jorge del scroll con el `.exe` de 22:09 (067): mascota en **5 cm**, el panel debe salir completo sin barra; y comprobar 10 y 20 cm.
- [ ] Recibir el informe `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` y decidir arte y camino de riga (público / arte propio / pagar).
- [ ] Vuelta de implementación de Rive: `.riv` con huesos + runtime integrado en el WebView2 (tras la investigación).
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
Esperar la prueba de Jorge a 5 cm con el `.exe` de 22:09 (067); en paralelo, leer el informe de arte/Rive y, con él, abrir la vuelta de implementación de Rive; Q-02 sigue esperando decisión con la cifra de 439,5 MB.

## Bloqueos
- **Rive no está listo:** el SDD ya lo contempla (066), pero falta un `.riv` con huesos y el runtime integrado; Jorge no tiene arte y su búsqueda está en investigación.
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
