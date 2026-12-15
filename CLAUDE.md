# CompanionPets — reglas para agentes

**Qué es:** app de **escritorio** para Windows 11 (Tauri 2: frontend web + cascarón Rust), no una app web.
Un **motor de mascotas**: catálogo de personajes por packs declarativos (`manifest.json` + sprites PNG),
N instancias en pantalla (cada una con su personaje, posición, monitor, tamaño en cm, ritmo y opacidad),
panel ⋮ por mascota y bandeja global. Bugs Bunny es el pack de fábrica; el burro de Shrek es la prueba del
contrato. Añadir un personaje = añadir una carpeta, **no** recompilar.

## Dónde vive la documentación

- SDD principal: `.joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md` (índice en §0).
- 5 fichas de feature: `.joz-plane/contexto/sdd/features/001…005`.
- Decisiones, glosario, requerimiento: `.joz-plane/contexto/001-decisiones-del-proyecto.md`,
  `002-requerimiento-desglosado.md`, `glosario.md`.
- **El SDD manda**: si algo en el código o en estas notas choca con el SDD y sus fichas, vale el SDD.

## Dónde se trabaja

- La **documentación** (SDD, fichas, skills) se escribe en **hp** (Linux), esta carpeta.
- El **código** se compila y se prueba en **pc** (Windows 11 x64), raíz
  `C:\Users\jorge\Documents\PJ\companion-pets\` (Q-06). Nada se da por «verde» sin correrlo en pc (§14).

## Comandos reales (§13 del SDD, PowerShell en pc)

```powershell
npm install                                    # dependencias del frontend
npm run tauri dev                              # desarrollo con recarga en caliente
npm run tauri build                            # release → src-tauri\target\release\
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
Get-Content "$env:APPDATA\CompanionPets\config.json"
Get-Process -Name CompanionPets | Select-Object WorkingSet64
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```

Rutas en pc: frontend `src\`, cascarón Rust `src-tauri\`, config `src-tauri\tauri.conf.json`, packs de fábrica
`packs\`, datos de usuario `%APPDATA%\CompanionPets\config.json` y `%APPDATA%\CompanionPets\packs\`,
herramienta de medición `tools\medir.ps1`.

## Convenciones

- Comentarios **cortos**: una línea, el porqué. La historia y los planes van en git y en `.joz-plane/contexto/`.
- Archivos de código **bajo ~400 líneas**; si crece, se parte por responsabilidad (RNF-ESTRUCTURA, PT-38).
  Lógica de negocio (validación del manifest, defaults, cm ↔ proporción) no vive en el HTML.
- **Tema oscuro** entero en tokens CSS (`--fondo #121212`, `--texto #E8E8E8`, `--acento #F5C542`, `--error #FF6B6B`…),
  contraste medido: ≥ 4,5:1 texto normal, ≥ 3:1 texto grande y controles (WCAG AA). Nada de `filter: invert()`
  ni interruptor de tema. Un estado nunca se distingue solo por color.
- **Añadir un personaje = añadir una carpeta** en `packs\<slug>\` (o `%APPDATA%\CompanionPets\packs\`), sin
  recompilar y sin tocar el motor: el pack declara acciones y personalidad; el motor no conoce nombres.
- **Secretos**: nunca en el repo ni en la documentación; el `.env` no se copia ni se commitea (solo `.env.example`).
  RNF-PRIVACIDAD: la app no usa red ni telemetría.
- Cifras firmadas: **RAM** Q-02 (base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB) · **clic vs. arrastre**
  Q-07 (≤ 4 px y ≤ 250 ms, tolerancia +4 px) · **tamaño** 5/10/20 cm con tope del 70 % del alto útil (Q-09) ·
  **D17** parpadeo 3–7 s / 120 ms y zanahoria 20–60 s / 1–2 s.

## Skills — lee la que toque antes de tocar el tema

- Antes de tocar ventanas, `tauri.conf.json` o comandos Rust, lee `.joz-plane/skills/tauri-escritorio/SKILL.md`.
- Antes de tocar packs, `manifest.json`, sprites o animación, lee `.joz-plane/skills/sprites-2d/SKILL.md`.
- Antes de tocar `config.json`, persistencia o validación del JSON, lee `.joz-plane/skills/config-json-seguro/SKILL.md`.
- Antes de correr o escribir pruebas en pc, lee `.joz-plane/skills/probador-windows/SKILL.md`.
- Antes de compilar, empaquetar o instalar en pc, lee `.joz-plane/skills/empaquetar-windows/SKILL.md`.
