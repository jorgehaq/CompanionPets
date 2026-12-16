---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
timeout: 5400
origen: chat
cadena: 2
---

# 029: node-pc

Compila la app en pc y corre la medición. Toolchain ya instalado: Rust 1.100.1 `stable-x86_64-pc-windows-msvc` en `%USERPROFILE%\.cargo\bin` (añádelo al PATH de la sesión con `$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"`) y VS Build Tools 2022 C++ en `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`. Node 24.18.1 y WebView2 159 ya estaban. Repo en `C:\Users\jorge\Documents\PJ\companion-pets`, rama `dev`.

Pasos en PowerShell:
1. `Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'`; añade cargo al PATH; `cargo -V`; `npm install`.
2. `npm run tauri build`. Si falla a compilar (Rust o TS), corrige SOLO el error de compilación mínimo y vuelve a correrlo hasta exit 0. Archivos permitidos para editar: `src-tauri/**` y `src/**`, más `package.json` o `tauri.conf.json` solo si el error lo exige. No cambies diseño, dependencias ni versiones; si un arreglo exige tocar otro archivo, detente y repórtalo.
3. Con el `.exe` construido: `Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length` y `powershell -File .\tools\medir.ps1`.
4. Imprime en el log la salida literal de `npm run tauri build` (últimas 60 líneas), el tamaño del `.exe` y la salida de `medir.ps1`.

Puedes leer: los archivos de `src-tauri/` y `src/` que haya que arreglar, `package.json`, `tauri.conf.json`, `tools/medir.ps1` y, si el error lo exige, la skill de `.joz-plane/skills/` que aplique. PROHIBIDO leer el SDD u otros documentos de `.joz-plane/contexto/`, y crear archivos fuera de los que toques. Sin medición de navegador ni capturas en esta tarea.

Terminado cuando: `npm run tauri build` da exit 0, existe `src-tauri\target\release\CompanionPets.exe` (con su tamaño impreso) y en el log está la salida de `powershell -File .\tools\medir.ps1` (aunque reporte fallos, con su salida literal).
