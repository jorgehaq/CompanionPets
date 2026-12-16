---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 3
---

# 036: node-pc

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

$fix = @'
const fs = require('fs');
const p = 'src-tauri/src/comandos.rs';
let s = fs.readFileSync(p, 'utf8');
const n = (s.match(/state\.monitores\(app\)/g) || []).length;
s = s.split('state.monitores(app)').join('state.monitores(&app)');
fs.writeFileSync(p, s);
console.log('reemplazadas', n);
'@
Set-Content -Path "$env:TEMP\fix-monitores.cjs" -Value $fix -Encoding ASCII
node "$env:TEMP\fix-monitores.cjs"
Select-String -Path 'src-tauri\src\comandos.rs' -Pattern 'state\.monitores\('

npm run tauri build
"tauri build rc=$LASTEXITCODE"

$exe = '.\src-tauri\target\release\CompanionPets.exe'
if (Test-Path $exe) {
  Get-Item $exe | Select-Object Length, LastWriteTime
  "--- medir.ps1 ---"
  powershell -File .\tools\medir.ps1
  "medir.ps1 rc=$LASTEXITCODE"
} else {
  'NO EXE: CompanionPets.exe no existe'
}
```
