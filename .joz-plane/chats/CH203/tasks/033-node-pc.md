---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
cadena: 1
---

# 033: node-pc

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

"=== generar icon.ico desde icon.png ==="
node -e "const fs=require('fs');const png=fs.readFileSync('src-tauri/icons/icon.png');const w=png.readUInt32BE(16),h=png.readUInt32BE(20);const hd=Buffer.alloc(22);hd.writeUInt16LE(0,0);hd.writeUInt16LE(1,2);hd.writeUInt16LE(1,4);hd[6]=w>=256?0:w;hd[7]=h>=256?0:h;hd.writeUInt16LE(1,10);hd.writeUInt16LE(32,12);hd.writeUInt32LE(png.length,14);hd.writeUInt32LE(22,18);fs.writeFileSync('src-tauri/icons/icon.ico',Buffer.concat([hd,png]));console.log('icon.ico',w+'x'+h,png.length,'bytes PNG')"
if (Test-Path 'src-tauri\icons\icon.ico') { (Get-Item 'src-tauri\icons\icon.ico').Length } else { 'icon.ico FALTA' }

"=== anadir icon.ico a tauri.conf.json ==="
node -e "const fs=require('fs');const p='src-tauri/tauri.conf.json';let s=fs.readFileSync(p,'utf8');if(!s.includes('icons/icon.ico')){s=s.replace('\"icons/icon.png\"','\"icons/icon.png\", \"icons/icon.ico\"');fs.writeFileSync(p,s);console.log('actualizado')}else{console.log('ya estaba')}"
(Get-Content 'src-tauri\tauri.conf.json' -Raw | Select-String -Pattern 'icon' -AllMatches).Line

"=== npm run tauri build ==="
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
