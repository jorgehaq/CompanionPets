# Resumen: Motor de mascotas de escritorio para Windows 11 (CompanionPets · SDD 008 firmado; cadena 021 cerrada; app compilada en pc)

## Objetivo
Documentar e implementar en pc una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) desde un panel ⋮, y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta y firma el SDD antes de que exista implementación.

## Estado Actual
- **SDD 008 completo (6/6), 5 fichas, catálogo por `manifest.json` y §18 firmada por Jorge el 2026-12-15.** Q-01…Q-10 cerradas; sin bloqueantes de decisión.
- **Work mode activado: `ejecutar-sdd-v3`.**
- **Cadena 021 terminada 6/6**, motor subido a `origin` dev: 021 índice + 3 lotes · 022 esqueleto Tauri/vite · 023 packs-core, config, instancias, ventana · 024 interfaz, panel ⋮, empaquetado · 025 pruebas · 026 cierre. Verde en hp: `npm run build`, `test -- packs` 21+4, `test:pure` 18, `medir-ui --solo todo`; trazabilidad 65 CA únicos, 0 sin cubrir (34 RF, 10 RNF).
- **App compilada en pc (tarea 036):** `tauri build rc=0`; `tsc + vite` verde. Quedaron `CompanionPets.exe` (3.658.752 bytes), `CompanionPets_0.1.0_x64_en-US.msi` (1,77 MiB) y `CompanionPets_0.1.0_x64-setup.exe` NSIS (1,28 MiB). 11 warnings Rust no bloquean. La tarea 036 terminó `failed` solo porque `tools\medir.ps1` devolvió rc=1, no por el build.
- **`tools\medir.ps1` falla por codificación:** línea 368 trae `â€”` (guion «—») leído como ANSI en PowerShell 5.1; da errores 401, 426 y 432. Se arregla con BOM UTF-8 sin tocar la lógica.
- **Smart App Control ya está Off en pc:** Jorge lo apagó en Seguridad de Windows → App & browser control → Smart App Control settings → Off; la tarea 032 leyó `VerifiedAndReputablePolicyState: 0` y la compilación arrancó **sin reiniciar pc**. Antes estaba en enforcement (`VerifiedAndReputablePolicyState: 1`, política `VerifiedAndReputableDesktop`; eventos 3033/3077/3118 sobre `build_script_build.exe` de `serde_core`). **Corrección:** apagarlo es reversible hoy según la FAQ oficial de Microsoft; se retira lo dicho antes de que exigía reinstalar Windows.
- **Parche aplicado en pc:** `bandeja.rs:25` con `Mutex<BandejaRuntime>`, `comandos.rs` con `state.monitores(&app)`, `icon.ico` generado desde `icon.png` y añadido a `bundle.icon` de `tauri.conf.json`. **En hp falta aplicar el mismo parche** (`bandeja.rs` sin `Mutex`, `comandos.rs` con `state.monitores(app)` sin `&`, `tauri.conf.json` sin `icons/icon.ico`; `icon.ico` no está); hp es fuente de verdad del repo y debe quedar alineado.
- **Tarea 029 (agente en pc) falló con 401 de LiteLLM local** (`cc` / `deepseek/deepseek-v4.1-flash`), 0 comandos ejecutados; afecta a tareas de agente en pc, no a `kind: shell` ni a hp. Revisar clave de `cc` en pc (`ai-doctor` / `claude-routes`); el chat no lee secretos.
- **Clon y toolchain en pc:** `C:\Users\jorge\Documents\PJ\companion-pets`, rama `dev`, commit `6807a95`; worker admin (`winget` disponible); Node 24.18.1, npm 11.16.0, git, PowerShell 5.1, WebView2 159.0.4402.55, Rust 1.100.1 (`stable-x86_64-pc-windows-msvc`, rustup por usuario) y VS Build Tools 2022 C++ (instalador rc=0). `pwsh` 7 no está; `.cargo\bin` no queda en PATH de sesión nueva (las tareas shell lo añaden).
- **Valores firmados**: `CompanionPets` (Q-01) · RAM base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, techo de diseño; lo corrige PT-11 en pc) · `Run` de HKCU, sin admin y reversible (Q-03) · Node 22 LTS, Rust `msvc` estable, VS Build Tools 2022 (C++), WebView2 (Q-04; en pc quedó Node 24 LTS por última LTS al instalar) · conservar campos desconocidos del `config.json` (Q-05, PT-29) · ruta en pc `C:\Users\jorge\Documents\PJ\companion-pets` (Q-06) · ≤ 4 px y ≤ 250 ms = clic, tolerancia +4 px (Q-07, PT-23) · tope = 70 % del alto útil (Q-09) · sí a `nombre` por mascota, no a «centrar» (Q-10).
- **CompanionPets NO es una app web**: `.exe` local, sin servidor, sin `localhost`, sin internet; Tauri = cascarón Rust + HTML/CSS/TS pintado por WebView2; Node solo construye.
- **Consolidado 001 actualizado** (Tauri confirmado; «Por confirmar» = «Nada»). `contexto/` tiene `003-como-leer-el-sdd.md`, `glosario.md`, consolidado 003 «El stack Tauri (Node y Rust)».
- **8 skills activas** en JOZ-PLANE y en este chat: tauri-escritorio, sprites-2d, config-json-seguro, probador-windows, empaquetar-windows, implementar-ficha-sdd, interface-design, joz-house-style. Las 5 de proyecto también en `.joz-plane/skills/` y `CLAUDE.md` (61 líneas) en la raíz.
- **Repo `jorgehaq/CompanionPets` como `origin`** de hp, rama `dev`; `main` sin tocar.
- **Correcciones acordadas para adelante (no aplicadas al modo):** lista cerrada de lectura en cada tarea; lotes autosuficientes (citan forma del manifest, PK-01…PK-10, cifras D17) en vez de remitir al SDD; `codigo`/`preparar` con `modelo: main`; el lote debe exigir `cargo check --manifest-path src-tauri/Cargo.toml` en su puerta.
- **Incidente de lectura (023):** no fue el agente — obedeció al lote y al encargo; la falta fue la tarea y el paso `preparar`; JOZ-PLANE no impone límite duro de `Read`. **Por qué se fue a hp en 018/021:** JOZ-PLANE no propagó `node: pc`/`cwd` a las tareas y no expandió el «por cada» de `codigo` al crear la cadena.
- **Contexto del modelo (023):** 14,8 M tok acumulados no es la ventana; JOZ-PLANE abre sesión nueva por tarea, usa miga de pan y fragmentos por partes, topes de 90 min y 12 M tokens nuevos. Dentro de una tarea no hay compactación propia (se apoya en la del CLI).
- El curso `012-WORKANA/Dec 15, 2.30 PM_.md` no es de este proyecto; PROYECTO.md guardado como propuesta, no está en ningún consolidado.
- **Vista previa de JOZ-PLANE**: lista y apagada (`npm run dev -- --port {puerto} --host 0.0.0.0`); el 👁 de TASKS la enciende.
- Acceso a JOZ-PLANE en tailnet: `http://100.98.40.113:5303/`; Jorge no encontró usuario/contraseña.
- Sospechas (sin confirmar): `sdd` parece duplicado/alias de `ejecutar-sdd-v3` · cómo elige JOZ-PLANE el nodo de una tarea · los bloques de pensamiento largos del agente son el patrón que el 👁 marca como atención, no atascado.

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
- 2026-12-15 · **§18 firmada**; work mode **`ejecutar-sdd-v3`** activado, todo en pc con `cwd: C:\Users\jorge\Documents\PJ\companion-pets`.
- 2026-12-15 · Tras 018 sin código, se lanzó otro plan solo con `codigo → pruebas → cierre`; `despliegue` omitido por no haber checks en `.joz-plane/config.json`.
- 2026-12-15 · Jorge frenó la cadena 021 para revisar prompts de 024–026 y luego ordenó soltarla.
- 2026-12-15 · Regla nueva: toda tarea lleva lista cerrada de lectura y prohíbe crear archivos no nombrados; los lotes que remitían al SDD se re-emiten autosuficientes.
- 2026-12-16 · Correr la app de verdad en pc (no es una prueba aparte): clon allí y toolchain en pc; hp solo compila typecheck y tests puros.
- 2026-12-16 · Q-04 en pc se resuelve con la última LTS al instalar → Node 24.18.1; Rust se instala por usuario con rustup (sin admin) y VS Build Tools 2022 solo si el worker es admin (si no, PowerShell elevada). El worker de pc sí es admin (`winget` disponible).
- 2026-12-16 · El build en pc se lanza como tarea `kind: shell` mientras el agente de pc dé 401 (no necesita modelo).
- 2026-12-16 · La vía para desbloquear `tauri build` en pc fue apagar Smart App Control; Jorge lo puso en Off, se midió estado `0` y compiló sin reiniciar. Queda retirada la advertencia de reinstalar Windows: la FAQ oficial dice que SAC se puede volver a encender sin instalación limpia.

## Pendientes
- [ ] Verificar que `tools\medir.ps1` ya está con BOM UTF-8 y corre rc=0 en pc; con el `.exe` ya compilado, correr `powershell -File .\tools\medir.ps1` y `medir.ps1 -Que ram -Mascotas 10` (PT-11) y sacar la cifra de Q-02; corregir el SDD si no cuadra.
- [ ] Confirmar que el parche del repo quedó también en hp (`bandeja.rs` con `Mutex`, `comandos.rs` con `&app`, `icon.ico` y `tauri.conf.json`) y que hp `npm run build` pasa.
- [ ] Arreglar la clave de `cc` en pc (401 de LiteLLM) si se quieren tareas de agente en pc (`ai-doctor` / `claude-routes`; secretos no se leen desde el chat).
- [ ] Escribir la dirección visual de la app (`.joz-plane/contexto/diseno/brief.md`, no existe).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS».
- [ ] Decidir si se escriben comandos para los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] Editar el modo/encargo: listas cerradas de lectura, `modelo: main` en `preparar` y `codigo`, `cargo check --manifest-path src-tauri/Cargo.toml` en la puerta.
- [ ] Proponer a JOZ-PLANE: expandir el «por cada» al llegar al paso, propagar `node`/`cwd` del plan a todas sus tareas, y un límite duro de lectura por tarea.
- [ ] Encontrar usuario/contraseña del acceso a JOZ-PLANE (`http://100.98.40.113:5303/`).
- [ ] Declarar checks en `.joz-plane/config.json` si se quiere que `despliegue` corra (hoy se omite).
- [ ] Revisar el aviso menor del `tauri.conf.json` (`com.companionpets.app` termina en `.app`).

## Próximo Paso
Confirmar el arreglo de `tools\medir.ps1` (BOM UTF-8) en pc y correr `medir.ps1` + `medir.ps1 -Que ram -Mascotas 10` con el `.exe` ya compilado; obtener la cifra de Q-02 (PT-11) y corregir el SDD si no cuadra. Después, el brief visual antes de tocar la UI.

## Bloqueos
- **Ninguno para compilar o medir en pc:** Smart App Control ya está Off, `tauri build` salió rc=0 y el `.exe` existe; solo falta corregir la codificación de `medi.ps1`.
- **Tareas de agente en pc fallan con 401 de LiteLLM (`cc`):** las tareas `kind: shell` sí funcionan; para el build y las mediciones no hace falta agente.
