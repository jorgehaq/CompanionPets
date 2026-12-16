---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
kind: shell
timeout: 600
origen: chat
cadena: 1
depends_on: 040
---

# 041: cwd-optfjozfactoryprodprojectsjz-ws018-pj121-ch203-bu

```bash
cd /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
node - <<'EOF'
const fs = require('fs');
let p = 'src-tauri/src/bandeja.rs';
let s = fs.readFileSync(p, 'utf8');
if (!s.includes('pub runtime: std::sync::Mutex<BandejaRuntime>')) {
  s = s.replace('pub runtime: BandejaRuntime,', 'pub runtime: std::sync::Mutex<BandejaRuntime>,');
  fs.writeFileSync(p, s);
}
p = 'src-tauri/src/comandos.rs';
s = fs.readFileSync(p, 'utf8');
const n = (s.match(/state\.monitores\(app\)/g) || []).length;
s = s.split('state.monitores(app)').join('state.monitores(&app)');
fs.writeFileSync(p, s);
console.log('comandos.rs reemplazadas:', n);
p = 'src-tauri/tauri.conf.json';
const j = JSON.parse(fs.readFileSync(p, 'utf8'));
if (!j.bundle.icon.includes('icons/icon.ico')) j.bundle.icon.push('icons/icon.ico');
fs.writeFileSync(p, JSON.stringify(j, null, 2) + '\n');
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
p = 'tools/medir.ps1';
s = fs.readFileSync(p, 'utf8');
if (!s.startsWith('\uFEFF')) fs.writeFileSync(p, '\uFEFF' + s, 'utf8');
console.log('hp parcheado');
EOF
grep -n 'pub runtime' src-tauri/src/bandeja.rs
grep -n 'state.monitores(' src-tauri/src/comandos.rs
grep -n '"icon"' src-tauri/tauri.conf.json
head -c 3 tools/medir.ps1 | od -An -tx1
ls -l src-tauri/icons/
npm run build
"build rc=$?"
npm run test:pure
"test:pure rc=$?"
```
