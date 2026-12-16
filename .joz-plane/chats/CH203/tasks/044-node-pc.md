---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 900
origen: chat
cadena: 3
---

# 044: node-pc

```powershell
$ErrorActionPreference = 'Continue'
$raiz = 'C:\Users\jorge\Documents\PJ\companion-pets'
$exe  = Join-Path $raiz 'src-tauri\target\release\CompanionPets.exe'
Set-Location $raiz

"=== sesion del worker ==="
whoami
"SessionId=$((Get-Process -Id $PID).SessionId)"
query session 2>&1 | Out-String

"=== exe y carpeta ==="
Get-Item $exe -ErrorAction SilentlyContinue | Select-Object Length, LastWriteTime
Get-ChildItem (Split-Path $exe) | Select-Object Name

"=== procesos CompanionPets antes ==="
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Select-Object Id, ProcessName, SessionId

"=== lanzar ==="
$out = Join-Path $env:TEMP 'cp-out.txt'
$err = Join-Path $env:TEMP 'cp-err.txt'
Remove-Item $out, $err -ErrorAction SilentlyContinue
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe) -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
Start-Sleep -Seconds 15
"pid=$($p.Id) hasADA hasExited=$($p.HasExited) exit=$($p.ExitCode) session=$($p.SessionId)"
"procesos ahora:"
Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue | Select-Object Id, ProcessName, SessionId

"=== stdout/stderr ==="
if (Test-Path $out) { Get-Content $out -ErrorAction SilentlyContinue }
if (Test-Path $err) { Get-Content $err -ErrorAction SilentlyContinue }

"=== carpetas de datos ==="
"APPDATA=$env:APPDATA"
$cfg = Join-Path $env:APPDATA 'CompanionPets'
"cfg existe: $(Test-Path $cfg)"
Get-ChildItem $cfg -ErrorAction SilentlyContinue | Select-Object Name, Length
"WebView2 data: $(Test-Path (Join-Path $env:LOCALAPPDATA 'com.companionpets.app'))"

"=== eventos Application (ultimos 5 min) ==="
Get-WinEvent -FilterHashtable @{LogName='Application'; StartTime=(Get-Date).AddMinutes(-5)} -ErrorAction SilentlyContinue |
  Where-Object { $_.Message -match 'CompanionPets|companion-pets|WebView2' } |
  Select-Object -First 8 TimeCreated, Id, LevelDisplayName, Message | Format-List

"=== si sigue viva, medir ==="
if (Get-Process -Name 'CompanionPets*' -ErrorAction SilentlyContinue) {
  $medir = Join-Path $raiz 'tools\medir.ps1'
  powershell -NoProfile -ExecutionPolicy Bypass -File $medir -Que instancias
  "instancias rc=$LASTEXITCODE"
  powershell -NoProfile -ExecutionPolicy Bypass -File $medir -Que ram
  "ram rc=$LASTEXITCODE"
  Stop-Process -Name 'CompanionPets' -Force -ErrorAction SilentlyContinue
}
```
