---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 1
---

# 040: node-pc

```powershell
$ErrorActionPreference = 'Continue'
$p = 'C:\Users\jorge\Documents\PJ\companion-pets\tools\medir.ps1'
$t = [System.IO.File]::ReadAllText($p, [System.Text.Encoding]::UTF8)
[System.IO.File]::WriteAllText($p, $t, (New-Object System.Text.UTF8Encoding($true)))
$b = [System.IO.File]::ReadAllBytes($p)
"primeros 3 bytes: {0:X2} {1:X2} {2:X2}" -f $b[0], $b[1], $b[2]

$errs = $null
[System.Management.Automation.Language.Parser]::ParseFile($p, [ref]$null, [ref]$errs) | Out-Null
"parse errors: $($errs.Count)"
if ($errs -and $errs.Count -gt 0) {
  $errs | Select-Object -First 5 | ForEach-Object { $_.Message }
  exit 0
}

Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1
"medir.ps1 rc=$LASTEXITCODE"
```
