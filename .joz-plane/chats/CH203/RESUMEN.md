# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · el panel ya vive en su propia ventana pero a Jorge no le sale —o le sale con error—; pide logs de traza y buscar en internet; parpadeo del conejo sin confirmar; Rive escrito en el SDD, informe de arte hecho; falta `.riv`, runtime, arte)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación. Jorge quiere un conejo «como caricatura» (saca la zanahoria del bolsillo, mastica, cruza los brazos, parpadea), dirigible después por una IA.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas. Work mode: `ejecutar-sdd-v3`.
- **Cadena 021 terminada 6/6**; motor en `origin` dev; verde en hp; trazabilidad 65 CA, 0 sin cubrir.
- **App compilada y corriendo en pc:** `CompanionPets.exe` + MSI/NSIS. El cierre al arrancar con `0xc0000409` era de la sesión 0 de servicios, no de la app (044).
- **Arrastre funciona** y la zona transparente recibe clic. **Panel autoubicado** comprobado por Jorge (064). **Scroll a 5 cm resuelto** y comprobado (067).
- **El «brinco» del panel llevó a dos ventanas (075/076):** `panel-{id}` propia (transparente, sin decoración, siempre encima), comando `alternar_panel`, capability `"principal", "mascota-*", "panel-*"`; `aplicar_instancia`, `ajustar_alto_panel`, `cerrar_para_panel` y `aplicar_hit_test` ya no tocan la ventana del muñeco. `.exe` de las 01:06.
- **Jorge probó el de 01:06 (11:50):** el menú «se demora como 50 años en salir y… no sale sino su borde pintado, no sé si sale completo, está mal»; y «bugsbunny queda parpadeando su imagen, cada 5 segundos aproximado se desaparece».
- **077 (hp, 12:01) → 080 (.exe 12:03, 3.697.664 B):** panel reutilizado (`hide`, no `destroy`), se muestra tras medir, `.ventana-panel` con `align-items: flex-start`, `fill: "none"` en `animarFrames`, precarga de sprites. Nada de esto verificado por Jorge más allá de lo siguiente.
- **079 (hp, 15:15) → 080 (.exe 15:17, 3.698.176 B):** la ventana panel se crea visible y en el reuso hace `show()` antes del `eval` de `__abrirPanel` (un WebView2 oculto no ejecuta la página); `console.error("alternar_panel", …)` en `main.ts`.
- **Jorge, tras probar (~15:47):** «no estás funcionando lo que estás haciendo, el menú nunca sale, y cuando sale sale con error… colócale logs a todo para que mires la trazabilidad en tiempo de ejecución, busca en internet cómo trabajar con WebView2 y con los lenguajes que estamos trabajando, no has avanzado nada».
- **Último turno quedó sin respuesta** (`cc`/deepseek terminó sin texto, 2 intentos). Lo que alcanzó: lecturas de `ventana.rs`, `main.ts`, `comandos.rs`, `panel.ts`, `estilos.css` y búsquedas web sobre Tauri 2 + WebView2 con ventana oculta / `eval`.
- **Vuelta de Rive del SDD escrita (066):** RF-025 reescrito (permite el bucle del runtime y veta `requestAnimationFrame` a mano), RF-035 de estímulos por inputs, campo `rive` del manifest + PK-11, ficha 006 nueva. Todo «por implementar, no implementado».
- **Rive sigue sin moverse:** no hay `.riv` con huesos, ni runtime integrado, ni arte de Jorge. En sprite sheet quedan respiración, parpadeo y pose base.
- **Investigación de arte/Rive terminada (068):** informe en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` (5 secciones, en el índice). **No existe** `.riv` público de Bugs ni arte vectorial libre. Candidatos: EPS de UIDownload (uso personal, no comercial), bundle SVGPopStore de pago; 3D descartado. Rive importa `.fla`/XFL de Adobe Animate y conserva huesos. Runtime: `@rive-app/webgl2` 2.60.0 o `canvas-lite` ~707 KB de WASM (`canvas` 1 728 KB, `webgl2` 2 179 KB); WASM autohosteado y `wasm-unsafe-eval` en la CSP; WebView2 ya es Chromium. Inputs por **Data Binding**. «Gastar» = dinero, no tokens.
- **Acción `zanahoria` fuera del pack de fábrica** (060); el PNG `zanahoria.png` sigue en la carpeta sin uso.
- **RAM:** Jorge ve ~97 MB en Administrador de tareas; la medición del árbol (053/055, app viva, 1 instancia) dio **439,5 MB, tope 60 MB base, FALLA** (rc=1). El peso es del motor WebView2. **Q-02 (≤60 base · ≤40 por mascota · 10 ≤ 460) no se cumple ya con una mascota**; corregir el SDD con la cifra medida o bajar procesos de WebView2 queda a decisión de Jorge.
- **`tools\medir.ps1` lee con BOM UTF-8 (042)**; `contraste` rc=1 por **`estado solo-color: ritmo-activo`** (único ratio que falla). `medir-ui --solo panel` en demo quedó sin verificar en 075 y `tools\medir.ps1` no se revisó si lee el panel embebido (ya no lo está).
- **Sprites (049):** `base.png` 260×480, `parpadeo.png` 520×480, `zanahoria.png` 2080×480; recortados de un PNG de Bugs (con smoking y varita, bajado en 047) y uno de zanahoria. Jorge: «muy random».
- **Tareas hechas recientes:** 060 · 061 · 063 · 064 · 065 · 066 · 067 · 068 · 069 · 071 · 072 · 074 · 075 · 076 · 077 · 078 · 079 · 080. Fallidas: 070 y 073. **Canceladas:** 059 · 062 · 035/037/039/041 (no reanudar).
- **Skills:** Jorge pidió «si descargas skills que sepan hacer el trabajo, investiga y aplica»; ya activas `tauri-escritorio`, `interface-design`, `probador-windows`. Las 9 de `vercel-labs/agent-skills` se descartaron (React/Vercel). Se crearon en casa y activaron `animacion-por-frames` y `panel-en-ventana-propia`. Búsqueda en `anthropics/skills` sin resultado registrado.
- **Incidentes previos:** 048, 054, 057; 047 (`context_length_exceeded`); 049 `kind: shell`; 068 se pasó del techo de búsquedas.
- **Smart App Control Off en pc** (`VerifiedAndReputablePolicyState: 0`). Toolchain pc: Node 24.18.1, npm 11.16.0, Rust 1.100.1, VS Build Tools 2022 C++, WebView2 159; `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva. En hp el cascarón no compila (falta `llvm-rc`/WebKitGTK). Build en pc con 13 avisos de Rust, ninguno bloquea.
- **Agente en pc: 401 de LiteLLM** (`cc` / `deepseek/deepseek-v4.1-flash`); `kind: shell` sí funciona.
- **Valores firmados**: `CompanionPets` (Q-01) · RAM (Q-02, a corregir) · `Run` HKCU sin admin y reversible (Q-03) · Node 22 LTS/Rust msvc/VS Build Tools/WebView2 (Q-04) · conservar campos desconocidos (Q-05) · ruta pc (Q-06) · ≤4 px y ≤250 ms = clic (Q-07) · tope 70 % del alto útil (Q-09) · sí `nombre` por mascota, no «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor ni internet; Tauri = cascarón Rust + HTML/CSS/TS en WebView2; Node solo construye.
- **Repo `jorgehaq/CompanionPets` como `origin` de hp**, rama `dev`, `main` intacta. Consolidado 001 y `contexto/` al día. `CLAUDE.md` en hp y raíz.
- **Otros**: JOZ-PLANE en `http://100.98.40.113:5303/` (sin credenciales) · vista previa en 5304 **CAÍDA** (el proceso terminó, el log no dice por qué; se corre `npm run dev -- --port 5304 --host 0.0.0.0`) · `PROYECTO.md` propuesta sin consolidar · curso `012-WORKANA` ajeno.
- Sospechas (sin confirmar): que ~400 MB de WebView2 sean inevitables (10 mascotas ≈ 10 veces el árbol) · que el runtime de Rive cargue dentro del mismo WebView2 y no baje la RAM · que el fallo del parpadeo también alcance a otras animaciones con `fill` (`salto`) · que el «error» del menú sea un fallo del comando `alternar_panel` o de la carga de la página en `panel-{id}`.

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
- 2026-12-17 · **Ventana atómica (072):** `aplicar_rect` en `ventana.rs` mueve y redimensiona con una sola `SetWindowPos` (`windows 0.62`) en vez de `set_size`+`set_position`; no llama si el rect no cambió (074 corrigió los `&`). Insuficiente: el dibujo se ve un instante arriba.
- 2026-12-17 · **Panel en su propia ventana (075/076), a petición de Jorge:** el panel no debe alterar la salida del muñeco. `panel-{id}` aparte con `alternar_panel`; la ventana `mascota-{id}` nunca cambia de tamaño ni de posición al abrir/cerrar el menú.
- 2026-12-17 · **Panel reutilizado y sin estirar (plan 077):** `hide` en vez de `destroy`, `show()` tras medir en `ajustar_alto_panel`, gancho `__abrirPanel`, `.ventana-panel` con `align-items: flex-start`.
- 2026-12-17 · **Parpadeo sin pose fuera del sheet (plan 077):** `animarFrames` sin `fill: forwards` (`fill: "none"`), precarga de sprites al montar el motor.
- 2026-12-17 · **La ventana panel se muestra desde que se crea (plan 079):** `show()` en la rama nueva y antes del `eval` en la de reuso; el `show()` de `ajustar_alto_panel` queda solo para el ajuste fino. `alternar_panel` deja `console.error` en `main.ts`.
- 2026-12-17 · **Jorge pide trazas:** logs de trazabilidad en tiempo de ejecución (Rust y frontend) para ver por qué el menú no sale o sale con error, e investigar en internet cómo trabajar con WebView2 (Tauri 2 + Rust + TS).
- 2026-12-17 · Skills: se rechazan las 9 de `vercel-labs/agent-skills`; se crean en casa `animacion-por-frames` y `panel-en-ventana-propia` y se activan.

## Pendientes
- [ ] **Poner logs de trazabilidad en tiempo de ejecución** (Rust `eprintln!`/`log` y consola del WebView2 en `main.ts`: apertura de `panel-{id}`, `alternar_panel`, `ajustar_panel_alto`, `__abrirPanel`, errores de `invoke`, medición) y reproducir el clic derecho para localizar el fallo (petición de Jorge).
- [ ] **Terminar la investigación en internet de WebView2 con Tauri 2/Rust/TS** (ventana oculta → página sin ejecutar, `eval`, carga de `index.html`, foco y tamaño) y aplicar lo que salga.
- [ ] Confirmar con Jorge si el parpadeo del conejo («desaparece cada ~5 s») quedó resuelto en los `.exe` de 12:03/15:17 (`fill: "none"`, precarga).
- [ ] Revisar por qué el menú, cuando sale, «sale con error» (probable comando `alternar_panel` o página de `panel-{id}`).
- [ ] Si el menú sigue saliendo a medias, revisar `.ventana-panel .panel` (`height: auto`, sin `max-height`) y el `medir()` del host suelto en `main.ts`.
- [ ] Decidir con Jorge el orden de Rive: primero montar el runtime en pc con un `.riv` de muestra para confirmar que carga en WebView2 y medir su peso; o comprar/descargar el EPS de UIDownload para rigar en Rive.
- [ ] Vuelta de implementación de Rive: `.riv` con huesos + runtime (`@rive-app/webgl2` o `canvas-lite`) integrado en el WebView2 + estímulos por Data Binding (ficha 006).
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
Retomar el turno que quedó sin respuesta: añadir los **logs de traza** en Rust y en `main.ts` (con consola WebView2), terminar la búsqueda en internet sobre WebView2/Tauri 2 (ventana oculta, `eval`, carga de página), copiar a pc y compilar para reproducir el clic derecho con la traza delante. En paralelo, esperar el sí de Jorge al runtime de Rive con un `.riv` de muestra. Q-02 sigue esperando decisión.

## Bloqueos
- **El panel ⋮ no funciona según Jorge:** tras el `.exe` de las 15:17 «el menú nunca sale, y cuando sale sale con error»; los arreglos 075 → 079 no se han confirmado, hace falta traza en ejecución.
- **Rive no está listo:** el SDD ya lo contempla (066) e informe de arte/runtime hecho (068), pero falta un `.riv` con huesos, el arte y el runtime integrado; no hay `.riv` público ni arte vectorial libre.
- **Q-02 incumplido:** 439,5 MB con 1 instancia contra tope de 60 MB base / 460 MB con 10; corregir el SDD o bajar el peso es decisión de Jorge.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan.
