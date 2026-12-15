---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
depends_on: 016
---

# 017: node-hp

Crear en la carpeta las cinco skills del proyecto CompanionPets y un CLAUDE.md que las enlace. Hoy no existe `.joz-plane/skills/` ni `CLAUDE.md`.

FUENTES (leer con grep/sed por tramos; el SDD pesa 110 KB, NO leerlo entero ni más de 2 veces el mismo archivo):
- `.joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md` — §6 requisitos, §7 RNF, §8 configuración, §11 catálogo/pack, §13 empaquetado (ya visto: comandos y rutas de pc), §17
- `.joz-plane/contexto/sdd/features/001…005` — la ficha que cada skill acompaña
- `.joz-plane/contexto/001-decisiones-del-proyecto.md` y `.joz-plane/contexto/002-requerimiento-desglosado.md`
- `.joz-plane/contexto/glosario.md`
Ejemplo de forma de SKILL.md (adáptala a este proyecto, no copies su contenido): `/opt/fjoz/factory/prod/projects/JZ-WS018-PJ043-CH078-recetario/.joz-plane/skills/web-design-guidelines/SKILL.md` (solo lectura).

ARCHIVOS A CREAR (lista cerrada, nada más):
1. `.joz-plane/skills/tauri-escritorio/SKILL.md` — cascarón Tauri en Windows: ventana transparente sin bordes, always-on-top, click-through (riesgo R-01), arrastre, `tauri.conf.json`, comandos Rust para leer/escribir disco; cuándo leer la ficha 001 y la 004.
2. `.joz-plane/skills/sprites-2d/SKILL.md` — validar y crear un pack: `packs/<slug>/manifest.json` (format_version, tamaño nativo, pivote en fracción), sprites PNG con fondo transparente, poses idle/parpadeo/zanahoria con las cifras de D17 (parpadeo 3–7 s / ojo cerrado 120 ms; zanahoria 20–60 s / masticación 1–2 s); el pack no guarda posición ni tamaño; si falta manifest o hay scripts se descarta con motivo. Cita la ficha 005 (§11 del SDD).
3. `.joz-plane/skills/config-json-seguro/SKILL.md` — `%APPDATA%\CompanionPets\config.json`: array `instancias` con `id` estable, escritura atómica (archivo temporal + rename), conservar campos desconocidos (Q-05), validación del esquema al leer, migración si no trae `instancias`. Cita la ficha 003.
4. `.joz-plane/skills/probador-windows/SKILL.md` — cómo se prueba en pc: `tools\medir.ps1`, medir RAM por proceso (`Get-Process -Name CompanionPets`), umbrales Q-02 (≤60 MB base, ≤40 MB por mascota, ≤460 MB con 10), hit-test y arrastre con Q-07 (≤4 px y ≤250 ms = clic, tolerancia +4 px), arranque con Windows por la clave Run de HKCU y su reversión. Cita la ficha 004 y §14.
5. `.joz-plane/skills/empaquetar-windows/SKILL.md` — `npm install`, `npm run tauri dev`, `npm run tauri build`; salida `src-tauri\target\release\CompanionPets.exe`; instalador msi/nsis; sin firma (SmartScreen/antivirus puede avisar, R-03); requisitos Q-04 (Node 22 LTS, Rust msvc, VS Build Tools 2022 C++, WebView2 de Windows 11); desinstalar conserva `%APPDATA%`. Cita §13 del SDD.
6. `CLAUDE.md` en la raíz (menos de 150 líneas): qué es CompanionPets (app Tauri de escritorio, NO web), dónde vive el SDD (`.joz-plane/contexto/sdd/008-…` y sus 5 fichas), comandos reales de §13, convenciones (comentarios cortos de una línea; archivos bajo ~400 líneas; tema oscuro en tokens con contraste medido, sin `filter: invert()`; añadir personaje = añadir carpeta, no recompilar; no guardar secretos ni copiar el .env al repo), y una lista de las cinco skills con una línea cada una: «antes de tocar X, lee `.joz-plane/skills/<slug>/SKILL.md`». Di que la documentación se escribe en hp y el código se compila y se prueba en pc y que el SDD manda si algo choca.

Cada SKILL.md abre con frontmatter `name:` y `description:` y tiene 20–60 líneas: comandos y convenciones operativas, y remite a la ficha en vez de repetirla. Nada de teoría.

PROHIBIDO: tocar el SDD, las fichas, el glosario o cualquier otro archivo; refactorizar; inventar comandos o cifras que no estén en el SDD.

Verificación: `for f in .joz-plane/skills/*/SKILL.md; do echo "$f $(wc -l < $f)"; done` y `wc -l CLAUDE.md`.
Terminado cuando: existen los 5 `SKILL.md` (cada uno entre 20 y 60 líneas) y `wc -l CLAUDE.md` da ≤ 150.

Informa en 5 líneas: archivos creados, la salida de la verificación y si algo quedó pendiente.
