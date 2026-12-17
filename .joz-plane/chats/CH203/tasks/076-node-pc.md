---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 1
---

# 076: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

$base = 'hp:/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny'
$files = @('src-tauri/src/ventana.rs','src-tauri/src/comandos.rs','src-tauri/src/main.rs','src-tauri/capabilities/default.json','src/main.ts','src/estilos.css')
foreach ($f in $files) {
  $win = $f -replace '/', '\'
  scp "${base}/${f}" $win
  "${f} rc=$LASTEXITCODE"
}

Select-String -Path src-tauri\src\main.rs,src-tauri\src\comandos.rs -Pattern 'alternar_panel' | ForEach-Object { $_.Line.Trim() }
Select-String -Path src-tauri\capabilities\default.json -Pattern 'panel-' | ForEach-Object { $_.Line.Trim() }

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime
```
