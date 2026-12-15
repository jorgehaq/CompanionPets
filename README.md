# CompanionPets

App de escritorio para Windows 11 que muestra un motor de mascotas: personajes definidos por
packs declarativos (`manifest.json` + sprites PNG), varias instancias en pantalla con su
personaje, posición, monitor, tamaño en cm, ritmo y opacidad. Bugs Bunny es el pack de fábrica.

Es una app **local**: Tauri 2 (cascarón Rust con toolchain `msvc` + interfaz HTML/CSS/TypeScript
pintada por WebView2). No hay servidor, ni `localhost`, ni red.

## Estado del repositorio (2026-12-15)

**Esqueleto del lote 1 escrito** (plan `021`). Ya existen `package.json`, `src/` (modo demo en
navegador y modo Tauri), `src-tauri/` (cascarón Rust con `config`, `ventana`, `comandos`,
`bandeja` y el crate puro `packs-core`), `packs/bugs-bunny/` con `manifest.json`,
`sprites/base.png` y `scripts/generar-sprites.mjs`, `scripts/test-packs.mjs` y
`tools/medir.ps1` (esqueleto: solo `instancias` lee `config.json`; el resto responde
«sin implementar en lote 1»). Los lotes 2 y 3 (`002-nucleo-packs-ventana.md`,
`003-interfaz-empaquetado.md`) completan validación PK-01…PK-10, motor de acciones, paneles,
bandeja y empaquetado.

En hp: `npm install`, `npm run build`, `npm run dev -- --port <p> --host 0.0.0.0` (vista demo en
navegador) y `npm run test -- packs` (cargo en `~/.cargo/bin`, sin Tauri). Tauri y
`tools\medir.ps1` son **pc-only**: en hp se escriben pero no se ejecutan.

## Dónde se trabaja

- Documentación (SDD, fichas, trazabilidad): en **hp**, esta carpeta.
- Código, compilación y pruebas: en **pc** (Windows 11 x64), en
  `C:\Users\jorge\Documents\PJ\companion-pets\` (Q-06). En hp no hay `cargo`; el binario es de
  Windows y no se compila ni se verifica allí.

## Requisitos en pc (Q-04)

- Node 22 LTS
- Rust estable con toolchain `msvc`
- Visual Studio Build Tools 2022 (C++)
- WebView2 (el que trae Windows 11)

## Cómo arrancar (PowerShell, desde la raíz del proyecto en pc)

```powershell
npm install                                    # dependencias del frontend
npm run tauri dev                              # desarrollo con recarga en caliente
npm run tauri build                            # release → src-tauri\target\release\
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
Get-Content "$env:APPDATA\CompanionPets\config.json"
Get-Process -Name CompanionPets | Select-Object WorkingSet64
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```

Comandos que no exigen ventana:

```powershell
npm run build                                  # typecheck + Vite
npm run test -- packs                          # batería del contrato de packs (packs-core)
powershell -File .\tools\medir.ps1 -Que <que>  # pixel, rect, clic-fondo, clic-cuerpo, arrastre, …
```

Vista previa en navegador (modo demo, datos desde `packs/bugs-bunny/manifest.json`):

```powershell
npm run dev -- --port 5173 --host 0.0.0.0
```

## Rutas en pc

| Qué | Ruta |
|---|---|
| Frontend | `<proyecto>\src\` |
| Cascarón Rust | `<proyecto>\src-tauri\` |
| Config Tauri | `<proyecto>\src-tauri\tauri.conf.json` |
| Packs de fábrica | `<proyecto>\packs\` (y `packs\` junto al `.exe`) |
| Salida del build | `<proyecto>\src-tauri\target\release\CompanionPets.exe` |
| Instalador | `…\target\release\bundle\msi\` y `…\bundle\nsis\` |
| Datos de usuario | `%APPDATA%\CompanionPets\config.json` y `%APPDATA%\CompanionPets\packs\` |
| Medición | `<proyecto>\tools\medir.ps1` |

## Instalación y SmartScreen

La app se distribuye **sin firma digital**. La primera vez que se ejecuta, Windows SmartScreen
muestra un aviso («Windows protegió tu PC»); para continuar hay que pulsar **«Más información»** y
luego **«Ejecutar de todas formas»**. El antivirus puede marcar el binario recién compilado; es
esperable en un build sin firma. No hay instalación silenciosa.

La instalación es por usuario, sin administrador. El instalador pone el `.exe` y `packs\` de
fábrica, y no toca `%APPDATA%\CompanionPets\packs\`. Al desinstalar se quita el programa y la
entrada de arranque, pero **se conservan** `config.json` y los packs de usuario en `%APPDATA%`.

## Arranque con Windows

Se activa desde el icono de la bandeja («Arrancar con Windows»): crea una entrada en
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con la ruta del `.exe`. Al desactivarlo, la
entrada se borra. No requiere administrador.

## Packs

Un personaje es una carpeta en `packs\<slug>\` (fábrica) o `%APPDATA%\CompanionPets\packs\<slug>\`
(usuario; gana si repite `id`), con `manifest.json` + sprites PNG dentro de `sprites/`. Añadir un
personaje no requiere recompilar. Un pack mal formado se descarta con su motivo (`PK-01`…`PK-10`)
sin tumbar la app. Contrato completo: `.joz-plane/contexto/sdd/features/005-catalogo-de-packs-de-personajes.md`.

## Documentación

- SDD principal: `.joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md`
- Fichas: `.joz-plane/contexto/sdd/features/001…005`
- Índice de ejecución: `.joz-plane/contexto/planes/000-indice-ejecucion.md`
- Trazabilidad: `.joz-plane/contexto/planes/trazabilidad-018.md`
- Reglas para agentes: `CLAUDE.md`
