---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 700
origen: chat
cadena: 1
---

# 052: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
$proc = $null
for ($i = 0; $i -lt 48; $i++) {
  $proc = Get-Process -Name 'CompanionPets' -ErrorAction SilentlyContinue
  if ($proc) { break }
  Start-Sleep -Seconds 10
}
if (-not $proc) { "CompanionPets no aparecio en 8 minutos"; exit 1 }
Start-Sleep -Seconds 6

"=== procesos ==="
Get-Process -Name 'CompanionPets' | Select-Object Id, SessionId, @{N='MB';E={[math]::Round($_.WorkingSet64/1MB,1)}} | Format-Table -AutoSize

"=== instancias ==="
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1 -Que instancias
"instancias rc=$LASTEXITCODE"

"=== ram ==="
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1 -Que ram
"ram rc=$LASTEXITCODE"

"=== config.json ==="
Get-ChildItem (Join-Path $env:APPDATA 'CompanionPets') -ErrorAction SilentlyContinue | Select-Object Name, Length
```
