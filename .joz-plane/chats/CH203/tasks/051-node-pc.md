---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
depends_on: 050
---

# 051: node-pc

```powershell
$ErrorActionPreference = 'Continue'
$raiz = 'C:\Users\jorge\Documents\PJ\companion-pets'
Set-Location $raiz
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

$hp = 'hp:/opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny'
$archivos = @(
  'src/instancia.ts',
  'src/main.ts',
  'src-tauri/src/ventana.rs',
  'src-tauri/src/comandos.rs',
  'src-tauri/src/main.rs',
  'packs/bugs-bunny/sprites/base.png',
  'packs/bugs-bunny/sprites/parpadeo.png',
  'packs/bugs-bunny/sprites/zanahoria.png'
)
foreach ($f in $archivos) {
  $destino = $f.Replace('/', '\')
  scp "$hp/$f" $destino
  "$f scp rc=$LASTEXITCODE"
}

Select-String -Path src-tauri\src\comandos.rs -Pattern 'soltar_arrastre' | Measure-Object | ForEach-Object { "soltar_arrastre en comandos.rs: $($_.Count)" }
Select-String -Path src-tauri\src\ventana.rs -Pattern 'offset_arrastre' | Measure-Object | ForEach-Object { "offset_arrastre en ventana.rs: $($_.Count)" }

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm run tauri build
"tauri build rc=$LASTEXITCODE"
Get-Item .\src-tauri\target\release\CompanionPets.exe -ErrorAction SilentlyContinue | Select-Object Length, LastWriteTime
Get-ChildItem .\src-tauri\target\release\packs\bugs-bunny\sprites -ErrorAction SilentlyContinue | Select-Object Name, Length
```
