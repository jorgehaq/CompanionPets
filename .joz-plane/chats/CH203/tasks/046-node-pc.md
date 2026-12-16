---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
depends_on: 045
---

# 046: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

"=== traer los cambios de hp ==="
scp hp:"/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny/src/main.ts" src/main.ts
scp hp:"/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny/src/estilos.css" src/estilos.css
scp hp:"/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny/src-tauri/src/main.rs" src-tauri/src/main.rs
"scp rc=$LASTEXITCODE"

"=== cerrar CompanionPets si esta abierta ==="
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Select-String -Path src\main.ts -Pattern 'boton-panel' | Measure-Object | ForEach-Object { "boton-panel en main.ts: $($_.Count)" }
Select-String -Path src-tauri\src\main.rs -Pattern 'iniciar_sonda_hit_test' | ForEach-Object { $_.Line.Trim() }

npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime
```
