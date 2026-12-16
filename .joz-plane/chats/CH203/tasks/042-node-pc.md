---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 1800
origen: chat
cadena: 2
---

# 042: node-pc

```powershell
$ErrorActionPreference = 'Continue'
$raiz = 'C:\Users\jorge\Documents\PJ\companion-pets'
Set-Location $raiz
$medir = Join-Path $raiz 'tools\medir.ps1'

$errs = $null
[System.Management.Automation.Language.Parser]::ParseFile($medir, [ref]$null, [ref]$errs) | Out-Null
"parse errors: $($errs.Count)"

foreach ($rama in @('validar-packs', 'descartes', 'sprites', 'contraste')) {
  "=== -Que $rama ==="
  powershell -NoProfile -ExecutionPolicy Bypass -File $medir -Que $rama
  "$rama rc=$LASTEXITCODE"
}

$exe = Join-Path $raiz 'src-tauri\target\release\CompanionPets.exe'
if (Test-Path $exe) {
  "=== abro CompanionPets ==="
  Start-Process -FilePath $exe -PassThru | Out-Null
  Start-Sleep -Seconds 12
  "=== -Que instancias ==="
  powershell -NoProfile -ExecutionPolicy Bypass -File $medir -Que instancias
  "instancias rc=$LASTEXITCODE"
  "=== -Que ram (0 mascotas) ==="
  powershell -NoProfile -ExecutionPolicy Bypass -File $medir -Que ram
  "ram rc=$LASTEXITCODE"
  Stop-Process -Name 'CompanionPets' -Force -ErrorAction SilentlyContinue
  "app cerrada"
} else {
  "NO EXE: CompanionPets.exe no existe en $exe"
}
```
