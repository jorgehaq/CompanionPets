---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ"
kind: shell
origen: chat
---

# 027: node-pc

```powershell
$repo = 'C:\Users\jorge\Documents\PJ\companion-pets'
if (-not (Test-Path $repo)) {
  git clone -b dev git@github.com:jorgehaq/CompanionPets.git $repo
}
Set-Location $repo
git fetch origin dev
git status -sb
git log --oneline -5

"--- entorno pc ---"
node -v
npm -v
foreach ($c in 'git','cargo','rustc','cl','msbuild','pwsh','powershell') {
  $g = Get-Command $c -ErrorAction SilentlyContinue
  if ($g) { "$c OK -> $($g.Source)" } else { "$c FALTA" }
}
$vs = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vs) { & $vs -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath } else { 'vswhere FALTA' }
Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty pv
Get-ItemProperty 'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty pv

"--- archivos del repo ---"
Get-ChildItem -Name
```
