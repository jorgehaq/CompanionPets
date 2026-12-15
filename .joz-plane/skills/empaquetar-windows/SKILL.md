---
name: empaquetar-windows
description: Compilar y empaquetar CompanionPets en pc (Tauri build, .exe, msi/nsis, packs junto al ejecutable). Léela antes de construir, empaquetar, instalar o tocar requisitos de pc.
---

# Empaquetar en Windows (pc)

Este SDD se escribe en hp; el binario se compila y se prueba en **pc** (Windows 11 x64). Las rutas de abajo son
de pc (§13 del SDD). Detalle y criterios: ficha 004.

## Requisitos en pc (Q-04, cerrados 2026-12-14)

Node 22 LTS · Rust estable con toolchain `msvc` · Visual Studio Build Tools 2022 (C++) · WebView2 el que trae
Windows 11. Se fija «última LTS/estable» al instalar en pc.

## Rutas

| Qué | Ruta en pc |
|---|---|
| Raíz del proyecto (Q-06) | `C:\Users\jorge\Documents\PJ\companion-pets\` |
| Frontend / cascarón | `<proyecto>\src\` · `<proyecto>\src-tauri\` |
| Config Tauri | `<proyecto>\src-tauri\tauri.conf.json` |
| Packs de fábrica | `<proyecto>\packs\` (y `packs\` junto al `.exe`) |
| Salida del build | `<proyecto>\src-tauri\target\release\CompanionPets.exe` |
| Instalador | `…\target\release\bundle\msi\` y `…\bundle\nsis\` |
| Datos de usuario | `%APPDATA%\CompanionPets\config.json` y `%APPDATA%\CompanionPets\packs\` |

## Comandos (PowerShell, desde la raíz del proyecto)

```powershell
npm install                                    # dependencias del frontend
npm run tauri dev                              # desarrollo con recarga en caliente
npm run tauri build                            # release → src-tauri\target\release\
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```

## Reglas del empaquetado

- El `.exe` pesa **5–10 MB** (RNF-TAMANO); el instalador (`.msi`/NSIS) puede ser mayor. WebView2 no se empaqueta:
  si falta, el instalador avisa y ofrece instalarlo.
- `packs\` viaja en el instalador junto al `.exe`, con `bugs-bunny\` de fábrica. Los packs de
  `%APPDATA%\CompanionPets\packs\` **no se tocan** al instalar ni actualizar (D20).
- Nombre: **CompanionPets** (D29/Q-01) → `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la clave `Run`.
- **Sin firma**: SmartScreen avisa la primera ejecución («Más información ▸ Ejecutar de todas formas») y el
  antivirus puede marcar el binario recién compilado (R-03). Documentarlo en el README; no prometer instalación
  silenciosa.
- Instalación por usuario, sin administrador. Desinstalar quita el programa y la entrada de arranque; conserva
  `config.json` y los packs de usuario en `%APPDATA%` y lo dice el README.
- Mover solo el `.exe` sin `packs\` deja solo los packs de usuario; el README lo documenta (PT-31).

Leer la ficha 004 y §13 del SDD antes de tocar el empaquetado.
