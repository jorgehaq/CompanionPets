---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
---

# 082: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

$base = 'hp:/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny'
$files = @('src-tauri/Cargo.toml','src-tauri/src/main.rs','src-tauri/src/comandos.rs','src-tauri/src/ventana.rs','src/main.ts')
foreach ($f in $files) {
  $win = $f -replace '/', '\'
  scp "${base}/${f}" $win
  "${f} rc=$LASTEXITCODE"
}

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm run build
"build rc=$LASTEXITCODE"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime

$log = "$env:LOCALAPPDATA\com.companionpets.app\logs\CompanionPets.log"
if (Test-Path $log) { "log existe: $log"; Get-Content $log -Tail 20 } else { "log todavía no existe: $log" }
```
