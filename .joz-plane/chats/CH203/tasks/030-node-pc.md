---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 3
---

# 030: node-pc

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
"cargo: $(cargo -V 2>&1)"
"rustc: $(rustc -V 2>&1)"

"=== npm install ==="
npm install
"npm install rc=$LASTEXITCODE"

"=== tauri build ==="
npm run tauri build
"tauri build rc=$LASTEXITCODE"

$exe = '.\src-tauri\target\release\CompanionPets.exe'
if (Test-Path $exe) {
  Get-Item $exe | Select-Object Length, LastWriteTime
  "=== medir.ps1 ==="
  powershell -File .\tools\medir.ps1
  "medir.ps1 rc=$LASTEXITCODE"
} else {
  'NO EXE: CompanionPets.exe no existe'
}
```
