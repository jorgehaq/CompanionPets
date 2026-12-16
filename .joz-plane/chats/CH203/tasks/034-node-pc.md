---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 2
---

# 034: node-pc

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

$fix = @'
const fs = require('fs');
// bandeja.rs: el runtime compartido se declara Mutex, como lo usan bandeja y comandos.
let p = 'src-tauri/src/bandeja.rs';
let s = fs.readFileSync(p, 'utf8');
if (!s.includes('pub runtime: std::sync::Mutex<BandejaRuntime>')) {
  s = s.replace('pub runtime: BandejaRuntime,', 'pub runtime: std::sync::Mutex<BandejaRuntime>,');
  fs.writeFileSync(p, s);
}
// comandos.rs: monitores() pide &AppHandle
p = 'src-tauri/src/comandos.rs';
s = fs.readFileSync(p, 'utf8');
s = s.replace('state.monitores(app)', 'state.monitores(&app)');
fs.writeFileSync(p, s);
// tauri.conf.json: icono .ico para el recurso de Windows
p = 'src-tauri/tauri.conf.json';
const j = JSON.parse(fs.readFileSync(p, 'utf8'));
if (!j.bundle.icon.includes('icons/icon.ico')) j.bundle.icon.push('icons/icon.ico');
fs.writeFileSync(p, JSON.stringify(j, null, 2) + '\n');
// icon.ico si no existe (el de 033 quedo generado)
if (!fs.existsSync('src-tauri/icons/icon.ico')) {
  const png = fs.readFileSync('src-tauri/icons/icon.png');
  const w = png.readUInt32BE(16), h = png.readUInt32BE(20);
  const hd = Buffer.alloc(22);
  hd.writeUInt16LE(0, 0); hd.writeUInt16LE(1, 2); hd.writeUInt16LE(1, 4);
  hd[6] = w >= 256 ? 0 : w; hd[7] = h >= 256 ? 0 : h;
  hd.writeUInt16LE(1, 10); hd.writeUInt16LE(32, 12);
  hd.writeUInt32LE(png.length, 14); hd.writeUInt32LE(22, 18);
  fs.writeFileSync('src-tauri/icons/icon.ico', Buffer.concat([hd, png]));
}
console.log('parche aplicado');
'@
Set-Content -Path "$env:TEMP\fix-companionpets.cjs" -Value $fix -Encoding ASCII
node "$env:TEMP\fix-companionpets.cjs"

git diff --stat
Select-String -Path 'src-tauri\tauri.conf.json' -Pattern 'icon'
Select-String -Path 'src-tauri\src\bandeja.rs' -Pattern 'pub runtime:'
Select-String -Path 'src-tauri\src\comandos.rs' -Pattern 'state.monitores'

npm run tauri build
"tauri build rc=$LASTEXITCODE"

$exe = '.\src-tauri\target\release\CompanionPets.exe'
if (Test-Path $exe) {
  Get-Item $exe | Select-Object Length, LastWriteTime
  powershell -File .\tools\medir.ps1
  "medir.ps1 rc=$LASTEXITCODE"
} else {
  'NO EXE: CompanionPets.exe no existe'
}
```
