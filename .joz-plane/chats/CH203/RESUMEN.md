# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · app compila y corre; arrastre ya funciona; panel tapa/recorta al conejo; Rive decidido para los gestos)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6** (022 esqueleto · 023 packs/config/instancias/ventana · 024 interfaz/panel/empaquetado · 025 pruebas · 026 cierre). Motor en `origin` dev; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc (sesión 1):** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la **sesión 0 de servicios**, no de la app (044).
- **Arrastre ya funciona** (Jorge, 17:11): con el build 058 (ventana siempre receptiva, sin `set_ignore_cursor_events(true)`) el conejo se mueve. El precio: la zona transparente también recibe el clic.
- **Panel: Jorge medido con el build 058** — al abrirse tapa al conejo; al cerrarlo el conejo quedó solo como una pierna (desapareció ~70 %). Causa localizada en hp: `alto_ventana` pasa a `max(378, 522)` con panel abierto y el sprite (redimensionado con `window.innerHeight`) se re-escala a 522 y al cerrar queda recortado por `overflow: hidden`.
- **Acción `zanahoria`:** Jorge: "se quita el conejo y aparecen unas zanahorias cayendo… yo no pedí eso". Causa: `iniciarAccion` pinta la acción en `capaBase` y oculta las loop → la acción sustituye la pose base. Solución encargada (capa superpuesta + `caja` opcional en el manifest) iba en la **tarea 059, cancelada por Jorge** a las 17:34 (exec, 62 turnos, 1121 s).
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480 (8 frames de 200 ms, cada 20–60 s); recortados de un PNG de Bugs (con smoking y varita, bajado en 047) y uno de zanahoria. Jorge: "muy random".
- **Decisión tomada (Jorge, 17:xx): Rive** para los gestos con vida (`.riv` con huesos + state machine; inputs trigger/bool/número desde TypeScript para conectar IA). **Descartados** más poses en sprite sheet y GIF. Lo del sprite sheet queda para respiración/parpadeo; la zanahoria superpuesta era un puente.
- **RAM medida (053 y 055, app viva, 1 instancia):** `CompanionPets.exe` 28,8 MB + 7 hijos `msedgewebview2` ≈ 398 MB (119,6 · 38 · 67,3 · 68,7 · 12,4 · 71,4 · 19,4) → `medir.ps1 -Que ram`: **439,5 MB, base 439,5 MB (tope 60 MB) FALLA** (rc=1). El peso es del motor WebView2, no del conejo.
- **Consecuencia:** Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple ya con una mascota; corregir el SDD con la cifra medida (o intentar bajar procesos) queda a decisión de Jorge, sin responder.
- **`tools\medir.ps1` ya lee con BOM UTF-8 (042)**; `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (único ratio que falla).
- **Tareas canceladas** (16:03): 035, 037, 039, 041. Incidentes de script: 048, 054, 057 (typos míos); 047 (`context_length_exceeded`); 049 `kind: shell`; sondas de ventanas 054/055 sin leer `WS_EX_TRANSPARENT` (055: `EnumWindows` no listó ventanas del pid, «no pude parsear rect»).
- **Tareas completadas recientes:** 056 (hp, `ventana.rs` a `false`) · 057 fallida · 058 completada (pc, copió `ventana.rs` y recompiló; rc del build sin leer del log) · 059 cancelada.
- **Smart App Control Off en pc** (`VerifiedAndReputablePolicyState: 0`). Toolchain pc: Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona. Clave por revisar.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. 8 skills activas; `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa VIVA en `http://100.98.40.113:5304/` · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno · por qué 018/021 fue a hp.
- Sospechas (sin confirmar): que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 · que un `.riv` importe `.fla` de Adobe Animate · que `secuencia` mueva con `steps()` WAAPI como hoy.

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
- 2026-12-16 · **Se quita el modo «ignorar cursor»**: todas las llamadas `set_ignore_cursor_events` a `false` en `ventana.rs`; se acepta que la zona transparente también reciba clic a cambio de poder agarrar el conejo.
- 2026-12-16 · **Rive como camino para los gestos con vida**: `.riv` con huesos y state machine dirigida por inputs desde TypeScript (puente para la IA); sprite sheet queda para respiración/parpadeo; **descartado** ampliar poses y **descartado** GIF. Pendiente de ampliar ficha 002, ficha 005 y reescribir RF-025 (permitir el bucle de render del runtime Rive, seguir vetando `requestAnimationFrame` a mano).
- 2026-12-16 · Panel: debe abrir a un lado del conejo (no encima) y no recortarlo al cerrar; encargo de la 059 (capa `capaAccion` + `caja` opcional del manifest + `alto_ventana` = `alto_dibujo`) **cancelado por Jorge**, queda como plan a retomar.

## Pendientes
- [ ] Retomar el arreglo del panel (abrir a un lado, sin tapar ni recortar al cerrar; `alto_ventana` = `alto_dibujo`) con plan nuevo (la 059 quedó cancelada).
- [ ] Retomar la **capa superpuesta** para acciones (`capaAccion` + `caja` opcional en manifest, validación 0..1 en `packs-core`, fichas 002/005) y quitar la zanahoria que sustituye al conejo.
- [ ] Ampliar ficha 002, ficha 005 y RF-025 con la decisión de **Rive** (pendiente escrito en las memorias de 002 y 008).
- [ ] Vídeo/artes nuevos: conejo sin smoking ni varita; decidir arte apto para rig (Rive) o poses puente.
- [ ] Decidir Q-02: corregir el SDD con la cifra medida (439,5 MB con 1 instancia) o intentar bajar procesos de WebView2 y remedir.
- [ ] Corregir el indicador «ritmo activo» del tema oscuro (`solo-color=1`, único fallo de `-Que contraste`).
- [ ] Medir `-Que ram -Mascotas 0` y `-Mascotas 10` (PT-11) con la app viva; para 10 hay que sembrar 10 instancias.
- [ ] Confirmar el rc del `tauri build` de 058 en el log.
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
Retomar con un plan nuevo el arreglo del panel (a un lado, sin recortar) y la capa superpuesta de acciones; en paralelo, abrir la vuelta de SDD para Rive (ficha 002, 005 y RF-025) y decidir Q-02 con la cifra de 439,5 MB.

## Bloqueos
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Panel y acción `zanahoria` sin arreglar:** 059 cancelada; panel tapa al conejo y al cerrar lo recorta a una pierna; la acción sustituye la pose base en vez de superponerse.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
