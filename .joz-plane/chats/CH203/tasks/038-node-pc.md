---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 1800
origen: chat
---

# 038: node-pc

```powershell
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

$fix = @'
const fs = require('fs');
const p = 'tools/medir.ps1';
let s = fs.readFileSync(p, 'utf8 kite8');
'@
Set-Content -Path "$env:TEMP\fix-medir.cjs" -Value $fix -Encoding ASCII
node "$env:TEMP\fix-medir.cjs"

"=== medir.ps1 ==="
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1
"medir.ps1 rc=$LASTEXITCODE"

"=== exe y bundles ==="
Get-ChildItem .\src-tauri\target\release\CompanionPets.exe,
             .\src-tauri\target\release\bundle\msi\*.msi,
             .\src-tauri\target\release\bundle\nsis\*.exe -ErrorAction SilentlyContinue |
  Select-Object Name, Length, LastWriteTime
```
