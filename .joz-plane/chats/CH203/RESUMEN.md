# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · SDD 008 firmado y en implementación)

## Objetivo
Documentar y ahora implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) desde un panel ⋮, y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Las 10 incógnitas Q-01…Q-10 están cerradas. No hay bloqueantes de decisión.
- **Work mode activado: `ejecutar-sdd-v3`.** Plan en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets` (rama `dev`; si no está clonado, la primera tarea clona).
- **Plan 018 cerrado 3/3 en hp y sin código**: faltó el paso `codigo` y las tareas corrieron en **hp** pese a `node: pc`. Dejó: índice `.joz-plane/contexto/planes/000-indice-ejecucion.md`, lotes 001–003, `019-informe-pruebas.md`, **trazabilidad-018.md** (65/65 CA, 0 faltantes, todos en **deuda**) y README.
  - Comprobado: `ls src src-tauri packs tools package.json` → rc=2; `grep -c "CA-"` en trazabilidad → 121; `grep -c SmartScreen README.md` → 2; en hp `command -v cargo` no devuelve nada.
  - **Atribución del fallo (corregida a Jorge):** no falló el work mode ni los agentes. (1) **JOZ-PLANE** no expandió el «por cada» de `codigo`: se resuelve al crear la cadena y los lotes los iba a crear `preparar`, así que `codigo` quedó sin archivos y se omitió (lo delató «omitido: codigo, despliegue»). (2) **JOZ-PLANE** no propagó `node: pc`/`cwd`: las tres tareas salieron en hp. (3) **Mío:** la ley de coherencia del modo pide comprobar antes de encolar que existe lo que leen los pasos; aquí eran dos planes (preparar; luego `codigo` con los lotes en disco), no uno.
- **Plan 021 lanzado a las 17:50** con `codigo → pruebas → cierre`, node pc, cwd pc (no repite `preparar`; `despliegue` omitido por no haber checks en `.joz-plane/config.json`). JOZ-PLANE metió una tarea `preparar` que el bloque no pedía (pasos obligatorios del modo); esa **preparar quedó completed a las 18:05**. Queda por ver en el resultado si el nodo es pc.
- **Valores firmados**: nombre `CompanionPets` (Q-01) · RAM base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, techo de diseño; lo corrige PT-11 en pc) · `Run` de HKCU, sin admin y reversible (Q-03) · Node 22 LTS, Rust `msvc` estable, VS Build Tools 2022 (C++), WebView2 de Windows 11 (Q-04) · conservar campos desconocidos del `config.json` (Q-05, PT-29) · ruta en pc `C:\Users\jorge\Documents\PJ\companion-pets` (Q-06) · ≤ 4 px y ≤ 250 ms = clic, tolerancia +4 px (Q-07, PT-23) · tope = 70 % del alto útil (Q-09) · sí a `nombre` por mascota, no a «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor, sin `localhost`, sin internet; Tauri = cascarón Rust + HTML/CSS/TS pintado por WebView2; Node solo construye.
- **Consolidado 001 actualizado**: Tauri confirmado en «Stack decidido»; «Por confirmar» = «Nada». Consolidado 003 ya lo daba por decidido.
- **8 skills activas en el catálogo de JOZ-PLANE y en este chat**: tauri-escritorio, sprites-2d, config-json-seguro, probador-windows, empaquetar-windows, implementar-ficha-sdd, interface-design, joz-house-style. Las 5 de proyecto están también en `.joz-plane/skills/` (42–57 líneas) y `CLAUDE.md` de 61 líneas en la raíz (tarea 017).
- **Descartadas del catálogo** (web/React/backend, no aplican): `pruebas-navegador`, `pruebas-e2e-curl-psql`, `backend-fastify-y-migraciones`, `react-performance`, `frontend-react-sudoku`, `pwa-offline`, `modern-web-guidance`, `web-design-guidelines`, `canales-y-gutters`, `generar-puzzles-sudoku`, `ui-colores-medidos` (útil al definir tokens), `ponytail` (sin revisar).
- **Repo `jorgehaq/CompanionPets` como `origin`** de hp, rama `dev`; `main` sin tocar (tarea 016).
- `contexto/` tiene `003-como-leer-el-sdd.md`, `glosario.md` y el consolidado **003 «El stack Tauri (Node y Rust)»**.
- El curso `012-WORKANA/Dec 15, 2.30 PM_.md` no es de este proyecto: es una clase de Workana con método spec-driven genérico; coincide en lo grueso con lo que hacemos (spec → plan → tareas, contexto compacto, skills, verificación humana). Se guardó PROYECTO.md como propuesta; no está en ningún consolidado.
- **Vista previa de JOZ-PLANE sin configurar** (no hay `vista` en `.joz-plane/config.json` ni `package.json`).
- Sospechas (sin confirmar): `sdd` parece duplicado/alias de `ejecutar-sdd-v3` (misma descripción y pasos, sin comparar plantillas) · cómo elige JOZ-PLANE el nodo de una tarea (o por qué no propaga `node`) · el plan 021 tiene un typo en el cwd (`C:\-frontUsers\...`) en el campo del bloque plan, aunque las notas dicen la ruta correcta.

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

## Pendientes
- [ ] Confirmar que la cadena de implementación en pc ejecutó los 3 lotes (001–003), el maratón de pruebas y rehízo la trazabilidad con código real (la de 018 está toda en deuda).
- [ ] Medir Q-02 en pc con PT-11 y corregir la cifra si no cuadra.
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe) antes de tocar la UI (ficha 001).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben los comandos de los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] El código se implementa y compila en **pc**, no en hp: hp solo tiene documentación y skills. Revisar por qué JOZ-PLANE ejecutó tareas con `node: hp`.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada» al llegar al paso (no al crear la cadena) y propagar `node`/`cwd` del plan a todas sus tareas.

## Próximo Paso
Que la implementación en pc complete los lotes **001–003** (apoyados en **005 → 001 → 002 → 003 → 004**), mida RAM con PT-11 y reescriba la trazabilidad con código real; luego Jorge revisa el resultado y decide sobre el brief visual.

## Bloqueos
Ninguno. (Riesgo vigente: que JOZ-PLANE vuelva a mandar las tareas a hp pese a `node: pc`; hay que verificar en el resultado que corrió en pc.)
