# CompanionPets

## Qué es
App de escritorio para Windows 11 que muestra un motor de mascotas: personajes definidos por packs declarativos (`manifest.json` + sprites PNG), varias instancias en pantalla, cada una con su personaje, posición, monitor, tamaño, ritmo y opacidad, con panel ⋮ por mascota y ajustes globales mínimos. Bugs Bunny es el pack de fábrica; el burro de Shrek es la prueba del contrato.

## Objetivo
Que añadir un personaje sea añadir una carpeta, sin recompilar y sin tocar el motor; con un consumo de RAM acotado por número de mascotas (Q-02), ventana transparente siempre encima y arrastrable, y sin usar la red.

## Stack
Tauri 2 (Rust con toolchain `msvc` como cascarón + interfaz HTML/CSS/TypeScript pintada por WebView2 de Windows 11). Node 22 y Vite solo para construir. Nada de backend, servidor, `localhost` ni internet. Electron, WPF/WinUI y Python/PySide6 descartados.

## Cómo se ejecuta y se prueba
Comandos REALES de pc (Windows 11, PowerShell), §13 del SDD (en hp no hay código aún):
```powershell
npm install
npm run tauri dev
npm run tauri build
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```
Ruta del código en pc (Q-06): `C:\Users\jorge\Documents\PJ\companion-pets\`.

## Estructura
- Este repo (hp): documentación en `.joz-plane/contexto/` — SDD principal `sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md`, 5 fichas en `sdd/features/`, decisiones, requerimiento desglosado, glosario y lectura del SDD.
- `.joz-plane/skills/`: tauri-escritorio, sprites-2d, config-json-seguro, probador-windows, empaquetar-windows.
- `CLAUDE.md` en la raíz: reglas de los agentes.
- Aún SIN crear: `src/` (frontend), `src-tauri/` (cascarón y `tauri.conf.json`), `packs/` (packs de fábrica), `tools/medir.ps1`.

## Decisiones
- Tauri y no Electron (RAM y tamaño); sprites PNG con fondo transparente, no SVG/CSS.
- La unidad de configuración es la instancia; el `config.json` vive en `%APPDATA%\CompanionPets\`.
- Una ventana por mascota (D19): ≤ 60 MB base, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, a confirmar con PT-11).
- Nombre `CompanionPets` (Q-01); arranque con `Run` de HKCU (Q-03); conservar campos desconocidos del JSON (Q-05); 70 % del alto útil como tope de tamaño (Q-09).
- La documentación se escribe en hp; el código se implementa y se prueba en pc. El SDD manda si algo choca.
- (por confirmar) brief visual en `.joz-plane/contexto/diseno/brief.md`; firma de §18 del SDD.
