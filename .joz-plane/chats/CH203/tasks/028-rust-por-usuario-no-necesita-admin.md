---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 5400
origen: chat
cadena: 1
---

# 028: rust-por-usuario-no-necesita-admin

```powershell
$ErrorActionPreference = 'Stop'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

$id = [Security.Principal.WindowsIdentity]::GetCurrent()
$admin = (New-Object Security.Principal.WindowsPrincipal $id).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
"user=$(whoami) admin=$admin"
$winget = Get-Command winget -ErrorAction SilentlyContinue
"winget=$([bool]$winget)"

# 1) Rust por usuario (no necesita admin)
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) {
  $exe = Join-Path $env:TEMP 'rustup-init.exe'
  try {
    Invoke-WebRequest 'https://win.rustup.rs/x86_64' -OutFile $exe -UseBasicParsing
    & $exe -y --default-host x86_64-pc-windows-msvc --default-toolchain stable --profile default
  } catch { "rustup FAIL: $($_.Exception.Message)" }
}
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
if (Test-Path $cargo) { cargo -V; rustc -V; rustup show active-toolchain } else { 'cargo sigue FALTANDO' }

# 2) VS Build Tools 2022 (C++) — solo si hay admin
$vswhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
if ($admin) {
  $vc = ''
  if (Test-Path $vswhere) { $vc = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath }
  if (-not $vc) {
    $boot = Join-Path $env:TEMP 'vs_buildtools.exe'
    Invoke-WebRequest 'https://aka.ms/vs/17/release/vs_buildtools.exe' -OutFile $boot -UseBasicParsing
    Start-Process $boot -Wait -ArgumentList '--quiet','--wait','--norestart','--add','Microsoft.VisualStudio.Workload.VCTools','--includeRecommended'
    "instalador rc=$LASTEXITCODE"
    if (Test-Path $vswhere) { $vc = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath }
  }
  "vc=$vc"
} else {
  'SIN ADMIN: no instalo VS Build Tools desde aquí'
}
```
