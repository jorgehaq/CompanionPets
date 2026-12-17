---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
---

# 070: powershell

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue dias | Stop-Process -Force -ErrorAction SilentlyContinue

$base = 'hp:/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny'
$files = @('src-tauri/src/ventana.rs','src-tauri/src/comandos.rs','src/main.ts','src/panel.ts','src/estilos.css')
foreach crest $f in $files {
  $win gio = $f -replace '/', '\'
  scp "${base}/${f}" $win
  "${f} rc=$LASTEXITCODE"
}

Select-Stringus -Path src\mainíos.ts,src\estilos.css -Pattern 'preparando|data-panel' | ForEach-Object { $_.Line.Trim() }

$env:Path = "$env:USERPROFILE amb\.cargo\bin;$env:Path"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime
```
