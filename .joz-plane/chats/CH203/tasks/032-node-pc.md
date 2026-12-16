---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 3600
origen: chat
---

# 032: node-pc

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

"=== estado Smart App Control ==="
$p = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy' -ErrorAction SilentlyContinue
$state = $p.VerifiedAndReputablePolicyState
"VerifiedAndReputablePolicyState=$state  SAC_EnforcementReason=$($p.SAC_EnforcementReason)  SAC_PreviousState=$($p.SAC_PreviousState)"
& "$env:SystemRoot\System32\CiTool.exe" --list-policies 2>&1 | Select-String -Pattern 'VerifiedAndReputable'

if ($state -ne 0) {
  "SAC NO esta apagado todavia (estado=$state). No compilo."
  "Si lo pusiste en Off en Seguridad de Windows y sigue en 1: reinicia pc y repite."
  exit 0
}

"=== SAC apagado: compilo ==="
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'
git status -sb
git log --oneline -3

"--- cargo/rustc ---"
cargo -V
rustc -V

"--- npm install ---"
npm install
"npm install rc=$LASTEXITCODE"

"--- tauri build ---"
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
  "--- ultimos eventos CodeIntegrity ---"
  Get-WinEvent -LogName 'Microsoft-Windows-CodeIntegrity/Operational' -MaxEvents 5 -ErrorAction SilentlyContinue |
    Select-Object TimeCreated, Id, Message | Format-List
}
```
