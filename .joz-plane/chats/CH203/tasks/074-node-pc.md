---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 1
---

# 074: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

$ruta = Join-Path (Get-Location) 'src-tauri\src\ventana.rs'
$t = [System.IO.File]::ReadAllText($ruta)
$n = ([regex]::Matches($t, [regex]::Escape('aplicar_rect(ventana,'))).Count
"llamadas a aplicar_rect sin & = $n"
if ($n -gt 0) {
  $t2 = $t.Replace('aplicar_rect(ventana,', 'aplicar_rect(&ventana,')
  [System.IO.File]::WriteAllText($ruta, $t2, (New-Object System.Text.UTF8Encoding($false)))
  "ventana.rs reescrito"
}
Select-String -Path $ruta -Pattern 'aplicar_rect\(' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim())" }

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length, LastWriteTime
```
