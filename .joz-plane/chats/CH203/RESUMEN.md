# Resumen: Motor de mascotas de escritorio para Windows 11 (SDD en JOZ-PLANE)

## Objetivo
Documentar (sin escribir código) el SDD de una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) desde un panel ⋮, y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta el SDD y lo aprueba antes de que exista implementación.

## Estado Actual
- **Nombre de la app: `CompanionPets`** (Q-01 cerrada el 2026-12-14). Aplicado en decisiones, desglose, SDD 008 y ficha 004.
- **Las 10 incógnitas de §17 (Q-01…Q-10) están cerradas** (Jorge aprobó las 8 abiertas el 2026-12-14).
- Valores firmados: **Q-02** RAM base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (techo de diseño; lo corrige PT-11 en pc) · **Q-03** `Run` de HKCU, sin admin y reversible · **Q-04** Node 22 LTS · Rust `msvc` estable · VS Build Tools 2022 (C++) · WebView2 de Windows 11 · **Q-05** conservar campos desconocidos del `config.json` (PT-29) · **Q-06** ruta en pc `C:\Users\jorge\Documents\PJ\companion-pets` · **Q-07** ≤ 4 px y ≤ 250 ms = clic, tolerancia +4 px (PT-23) · **Q-09** tope = 70 % del alto útil · **Q-10** sí al campo `nombre` por mascota, no a «centrar».
- **Lo único que falta antes de código es la firma de §18** (seis puntos: la unidad es la instancia · nombre `CompanionPets` · personalidad de Bugs como contenido del pack · coste de multiventana D19 con Q-02 · tamaño en cm Q-09 · «hablar» fuera, D28). Se ofreció a Jorge firmarla.
- SDD principal **008** (§0–§19), **5 fichas** y **catálogo por `manifest.json`**. Cadena 008 del SDD **terminada (6/6)**; no hay una línea de código de la app.
- Aclarado a Jorge que **CompanionPets NO es una app web**: `.exe` local, sin servidor, sin `localhost`, sin internet; Tauri = cascarón Rust + interfaz HTML/CSS/TS pintada por WebView2; Node solo construye.
- **Consolidado 001 actualizado**: «Stack decidido» da Tauri por confirmado (Electron como descartada) y «Por confirmar» dice «Nada». El consolidado 003 ya daba Tauri por decidido.
- **Skills creadas en `.joz-plane/skills/`** (tauri-escritorio 42 líneas, sprites-2d 57, config-json-seguro 48, probador-windows 48, empaquetar-windows 52) y **`CLAUDE.md`** de 61 líneas en la raíz (tarea 017 completada).
- **Skill también creadas en el catálogo de JOZ-PLANE** con su mismo contenido y **activadas en el chat**: tauri-escritorio, sprites-2d, config-json-seguro, probador-windows, empaquetar-windows.
- **Tres skills más del catálogo evaluadas y activadas**: `implementar-ficha-sdd`, `interface-design`, `joz-house-style`. Descartadas (web/React/backend, no aplican): `pruebas-navegador`, `pruebas-e2e-curl-psql`, `backend-fastify-y-migraciones`, `react-performance`, `frontend-react-sudoku`, `pwa-offline`, `modern-web-guidance`, `web-design-guidelines`, `canales-y-gutters`, `generar-puzzles-sudoku`, `ui-colores-medidos` (se puede activar al definir tokens), `ponytail` (sin revisar).
- **Repo `jorgehaq/CompanionPets` agregado como `origin`** de la carpeta hp, rama `dev` subida; `main` sin tocar (tarea 016 completada).
- `contexto/` tiene `003-como-leer-el-sdd.md`, `glosario.md` y el consolidado **003 «El stack Tauri (Node y Rust)»**.
- **Work mode recomendado: `ejecutar-sdd-v3`** (SDD cerrado sin código; forma más austera: índice de ejecución, tareas por capas, verificación al cierre). Aún **no activado ni lanzado**; se propuso cambiar del modo «Documentar un requerimiento (SDD)» al lanzar el plan.
- Sospechas (sin confirmar): `sdd` parece duplicado/alias de `ejecutar-sdd-v3` (misma descripción y pasos) sin comparar plantillas; cómo se activa un work mode por chat no se vio en JOZ-PLANE.

## Decisiones Tomadas
- 2026-12-10 · Stack: Tauri (frontend web + cascarón Rust). Descartados Electron (~150 MB y RAM alta), .NET WPF/WinUI (animar sprites cuesta más código) y Python/PySide6 (empaquetado y transparencia problemáticos).
- 2026-12-10 · Dibujo del conejo: sprites PNG con fondo transparente animados por tiempos aleatorios, no SVG/CSS.
- 2026-12-10 · Orden de trabajo: primero el SDD, Jorge lo ajusta y aprueba, y solo después se implementa. El SDD se documenta en hp; implementación y pruebas en el nodo pc (Windows 11).
- 2026-12-10 · Higiene de código: separación por responsabilidades y archivos bajo ~400 líneas.
- 2026-12-10 · RNF obligatorios: tema oscuro con contraste WCAG AA (4,5:1 / 3:1), estructura por responsabilidades y RAM baja (objetivo de reposo por número de mascotas).
- 2026-12-10 · 5 fichas; «catálogo de personajes» es frontera propia (el contrato del pack).
- 2026-12-10 · Orden de implementación: 005 (contrato del pack) → 001 (ventana) → 002 (acciones) → 003 (configuración) → 004 (empaquetado y medición de RAM, que fija Q-02).
- 2026-12-10 · Un criterio de aceptación sin comando que lo mida no se da por aprobado: queda «manual» o «sin verificar», nunca en verde.
- 2026-12-10 · D17 cerrada con cifras firmes: parpadeo 3–7 s / párpado cerrado 120 ms; zanahoria 20–60 s / masticación 1–2 s.
- 2026-12-10 · Alcance = motor: N instancias, configuración y panel ⋮ **por mascota** más un ajuste global mínimo. Personalidad de Bugs Bunny = la aprobada. «Hablar por IA» queda como punto de extensión sin implementar.
- 2026-12-10 · Tamaño por mascota: al usuario en cm (5 / 10 / hasta 20) y guardado como proporción de la altura de pantalla con equivalencia en cm.
- 2026-12-14 · **Nombre de la app: `CompanionPets`** (Q-01; `%APPDATA%\CompanionPets\`, `CompanionPets.exe`).
- 2026-12-14 · El consolidado de lectura de SDD se actualiza cuando cambia la numeración del SDD principal.
- 2026-12-14 · Q-02: RAM base ≤ 60 MB · ≤ 40 MB por mascota · 10 mascotas en reposo ≤ 460 MB; techo de diseño corregible con PT-11 en pc.
- 2026-12-14 · Q-03: `Run` de HKCU, sin admin y reversible al apagarlo.
- 2026-12-14 · Q-04: Node 22 LTS · Rust estable `msvc` · VS Build Tools 2022 (C++) · WebView2 de Windows 11.
- 2026-12-14 · Q-05: conservar los campos desconocidos del `config.json` (PT-29 lo comprueba).
- 2026-12-14 · Q-06: ruta del proyecto en pc `C:\Users\jorge\Documents\PJ\companion-pets`.
- 2026-12-14 · Q-07: ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta (se ajusta con PT-23).
- 2026-12-14 · Q-09: tope proporcional al 70 % del alto útil (20 cm en 1080 px; ~14 cm en 768 px).
- 2026-12-14 · Q-10: sí al campo `nombre` por mascota (visible y editable en el ⋮); no a la acción «centrar».
- 2026-12-14 · Repo GitHub `jorgehaq/CompanionPets` como `origin` de la carpeta hp; `main` no se toca, trabaja en `dev`.
- 2026-12-14 · Skills del proyecto y `CLAUDE.md` en la carpeta hp: tauri-escritorio · sprites-2d · config-json-seguro · probador-windows · empaquetar-windows.
- 2026-12-15 · Las 5 skills también en el catálogo de JOZ-PLANE (mismo contenido) y activadas en el chat; sumadas `implementar-ficha-sdd`, `interface-design`, `joz-house-style`.
- 2026-12-15 · Work mode propuesto: `ejecutar-sdd-v3`; al lanzar el plan, las tareas de código/pruebas van con `node: pc` y `cwd: C:\Users\jorge\Documents\PJ\companion-pets`, hp solo para documentación.

## Pendientes
- [ ] **Firma de Jorge a §18** (los seis puntos) para cerrar la documentación y pasar a implementación.
- [ ] Jorge decide: ¿activar `ejecutar-sdd-v3` y lanzar ya el plan de implementación, o firmar §18 primero?
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe) antes de tocar la UI; se ofreció como tarea suelta al arrancar ficha 001.
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS» que se ofreció a Jorge.
- [ ] Decidir si se escriben los comandos de los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] El código se implementa y compila en **pc**, no en hp: hp solo tiene documentación y skills.

## Próximo Paso
Jorge firma §18 (los seis puntos) o da luz verde para lanzar el plan con `ejecutar-sdd-v3`; la implementación arranca por la ficha **005 catálogo de packs → 001 ventana → 002 animación → 003 configuración → 004 empaquetado**, en pc.

## Bloqueos
Ninguno.
