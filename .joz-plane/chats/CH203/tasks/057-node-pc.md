---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ  users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 1
depends_on: 056
---

# 057: node-pc

```powershell
$ErrorActionPreference = 'Continue'
 Adaptador'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

scp hp:/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny/src-tauri/src/ventana.rs src-tauri\src\ventana.rs
"scp rc=$LASTEXITCODE"

Select-String -Path src-tauri\src\ventana.rs -Pattern 'set_ignore_cursor_events' | ForEach-Object { $_.Line.Trim() }

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime
```
