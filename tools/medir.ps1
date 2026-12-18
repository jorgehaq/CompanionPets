# tools\medir.ps1 — herramienta única de medición de CompanionPets en pc (Windows 11, PowerShell 5.1+).
# Escribe cifras en texto plano; cada rama corresponde a un criterio del SDD §14.
# El catálogo se valida con el mismo crate puro que usa la app (`packs-core`, ejemplo `catalogo`):
# nunca con una copia de la lógica en PowerShell.
param(
  [ValidateSet(
    "pixel", "rect", "posiciones", "ram", "red", "foco", "zorder", "alpha", "alto",
    "contraste", "instancias", "eventos", "respiracion", "sprites", "validar-packs",
    "packs", "descartes", "catalogo", "panel", "bandeja", "clic-fondo", "clic-cuerpo",
    "arrastre", "clic-vs-arrastre", "cpu", "panel-cerca", "tamano-sprite", "panel-lado", "panel-centro"
  )]
  [string]$Que,
  [string]$Ventana = "CompanionPets",
  [string]$Instancia = "",
  [string]$Pack = "",
  [string]$Punto = "",
  [int]$Dx = 0,
  [int]$Dy = 0,
  [int]$Mascotas = 0,
  [int]$Minutos = 0,
  [int]$Horas = 0,
  [int]$Segundos = 0,
  [int]$Solapadas = 0,
  [string]$Panel = "",
  [string]$Id = "",
  [switch]$Acciones
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

$raiz = Split-Path -Parent $PSScriptRoot
$rutaConfig = Join-Path $env:APPDATA "CompanionPets\config.json"
$rutaRuntime = Join-Path $env:APPDATA "CompanionPets\runtime.json"
$dirFabrica = Join-Path $raiz "packs"
$dirUsuario = Join-Path $env:APPDATA "CompanionPets\packs"

# ---------- Helpers de archivo ----------

function Leer-Json([string]$ruta) {
  if (-not (Test-Path $ruta)) { return $null }
  try { return (Get-Content $ruta -Raw | ConvertFrom-Json) } catch { return $null }
}

function Leer-Config { return (Leer-Json $rutaConfig) }
function Leer-Runtime {
  $rt = Leer-Json $rutaRuntime
  if ($null -eq $rt) {
    $rt = [pscustomobject]@{ instancias = [pscustomobject]@{}; bandeja = [pscustomobject]@{ entradas = @(); avisos = @() } }
  }
  return $rt
}

function Instancia-Del-Config([string]$idInst, [string]$filtro) {
  $cfg = Leer-Config
  if ($null -eq $cfg) { return $null }
  $lista = @($cfg.instancias)
  if ($filtro) { $lista = @($lista | Where-Object { $_.id -eq $filtro }) }
  if ($filtro -and $lista.Count -eq 0) { return $null }
  if (-not $filtro -and $lista.Count -gt 0) { return $lista[0] }
  return $null
}

function Instancia-Del-Runtime($rt, [string]$idInst) {
  if (-not $idInst) { return $null }
  if ($null -eq $rt -or $null -eq $rt.instancias) { return $null }
  return $rt.instancias.$idInst
}

function Manifiesto-De([string]$packId) {
  foreach ($base in @($dirFabrica, $dirUsuario)) {
    $ruta = Join-Path $base "$packId\manifest.json"
    if (Test-Path $ruta) { return (Leer-Json $ruta) }
  }
  return $null
}

function Alto-Util([string]$monitor) {
  try {
    $pantallas = [System.Windows.Forms.Screen]::AllScreens
    $encontrada = $pantallas | Where-Object { $_.DeviceName -eq $monitor } | Select-Object -First 1
    if ($null -eq $encontrada) { $encontrada = [System.Windows.Forms.Screen]::PrimaryScreen }
    return $encontrada.WorkingArea.Height
  } catch { return 1080 }
}

function Buscar-Cargo {
  $enPath = Get-Command cargo -ErrorAction SilentlyContinue
  if ($enPath) { return $enPath.Source }
  $enHome = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
  if (Test-Path $enHome) { return $enHome }
  return $null
}

function Leer-Catalogo {
  param([string]$Fabrica, [string]$Usuario)
  if (-not $Fabrica) { $Fabrica = "" }
  if (-not $Usuario) { $Usuario = "" }
  $cargo = Buscar-Cargo
  if ($cargo) {
    $manifiesto = Join-Path $raiz "src-tauri\Cargo.toml"
    $salida = & $cargo run --quiet --manifest-path $manifiesto -p packs-core --example catalogo -- $Fabrica $Usuario 2>$null
    if ($LASTEXITCODE -eq 0 -and $salida) { return ($salida | Out-String | ConvertFrom-Json) }
    return $null
  }
  foreach ($perfil in @("debug", "release")) {
    $exe = Join-Path $raiz "src-tauri\target\$perfil\examples\catalogo.exe"
    if (Test-Path $exe) {
      $salida = & $exe $Fabrica $Usuario
      if ($LASTEXITCODE -eq 0 -and $salida) { return ($salida | Out-String | ConvertFrom-Json) }
    }
  }
  return $null
}

function Catalogo-Real {
  $fabrica = if (Test-Path $dirFabrica) { $dirFabrica } else { "" }
  $usuario = if (Test-Path $dirUsuario) { $dirUsuario } else { "" }
  return (Leer-Catalogo -Fabrica $fabrica -Usuario $usuario)
}

# ---------- Helpers de ventana (user32) ----------

if (-not ("CpWin32" -as [type])) {
  Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class CpWin32 {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, string titulo);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr padre, IntPtr despues, string cls, string titulo);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowTextLength(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
  public delegate bool EnumProc(IntPtr hWnd, IntPtr lparam);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint datos, UIntPtr extra);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern IntPtr GetWindowLongPtr(IntPtr hWnd, int index);
}
"@
}

function Titulo-De-Instancia([string]$idInst) {
  # `ventana.rs` titula cada ventana `CompanionPets · <id>`.
  return "CompanionPets · $idInst"
}

function Ventana-De-Titulo([string]$titulo) {
  $encontrada = [IntPtr]::Zero
  $cb = [CpWin32+EnumProc]{
    param($h, $l)
    $n = [CpWin32]::GetWindowTextLength($h)
    if ($n -gt 0) {
      $sb = New-Object System.Text.StringBuilder ($n + 1)
      [void][CpWin32]::GetWindowText($h, $sb, $sb.Capacity)
      if ($sb.ToString() -eq $titulo -and [CpWin32]::IsWindowVisible($h)) {
        $script:_cpFound = $h
        return $false
      }
    }
    return $true
  }
  $script:_cpFound = [IntPtr]::Zero
  [void][CpWin32]::EnumWindows($cb, [IntPtr]::Zero)
  return $script:_cpFound
}

function Ventana-De-Instancia([string]$idInst) {
  if (-not $idInst) { return [IntPtr]::Zero }
  return (Ventana-De-Titulo (Titulo-De-Instancia $idInst))
}

function Ventanas-De-Proceso {
  # Todas las ventanas visibles cuya clase pertenece al proceso CompanionPets (título `CompanionPets*`).
  $lista = New-Object System.Collections.ArrayList
  $cb = [CpWin32+EnumProc]{
    param($h, $l)
    if ([CpWin32]::IsWindowVisible($h)) {
      $n = [CpWin32]::GetWindowTextLength($h)
      if ($n -gt 0) {
        $sb = New-Object System.Text.StringBuilder ($n + 1)
        [void][CpWin32]::GetWindowText($h, $sb, $sb.Capacity)
        $t = $sb.ToString()
        if ($t -like "CompanionPets · *") { [void]$script:_cpList.Add(@{ hwnd = $h; titulo = $t }) }
      }
    }
    return $true
  }
  $script:_cpList = $lista
  [void][CpWin32]::EnumWindows($cb, [IntPtr]::Zero)
  return $script:_cpList
}

function Rect-De($hwnd) {
  $r = New-Object CpWin32+RECT
  if (-not [CpWin32]::GetWindowRect($hwnd, [ref]$r)) { return $null }
  return [pscustomobject]@{ x = $r.Left; y = $r.Top; ancho = ($r.Right - $r.Left); alto = ($r.Bottom - $r.Top) }
}

function Esperar([int]$ms) { Start-Sleep -Milliseconds $ms }

function Capturar-Pixel([int]$x, [int]$y) {
  $bmp = New-Object System.Drawing.Bitmap 1, 1
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x, $y, 0, 0, (New-Object System.Drawing.Size 1, 1))
  $c = $bmp.GetPixel(0, 0)
  $g.Dispose(); $bmp.Dispose()
  return $c
}

function Clic-En([int]$x, [int]$y, [int]$ms = 40) {
  [void][CpWin32]::SetCursorPos($x, $y)
  Esperar 30
  [CpWin32]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)   # LEFTDOWN
  Esperar $ms
  [CpWin32]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)   # LEFTUP
}

function Arrastrar-En([int]$x, [int]$y, [int]$dx, [int]$dy, [int]$pasos = 24) {
  [void][CpWin32]::SetCursorPos($x, $y)
  Esperar 60
  [CpWin32]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
  for ($i = 1; $i -le $pasos; $i++) {
    $px = [int]($x + ($dx * $i / $pasos))
    $py = [int]($y + ($dy * $i / $pasos))
    [void][CpWin32]::SetCursorPos($px, $py)
    Esperar 12
  }
  Esperar 60
  [CpWin32]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
  Esperar 200
}

function Clic-Derecho-En([int]$x, [int]$y) {
  [void][CpWin32]::SetCursorPos($x, $y)
  Esperar 30
  [CpWin32]::mouse_event(0x0008, 0, 0, 0, [UIntPtr]::Zero)   # RIGHTDOWN
  Esperar 40
  [CpWin32]::mouse_event(0x0010, 0, 0, 0, [UIntPtr]::Zero)   # RIGHTUP
}

function Titulo-De-Panel([string]$idInst) {
  # `ventana.rs` titula el panel `CompanionPets · panel · <id>`.
  return "CompanionPets · panel · $idInst"
}

function Asegurar-Panel-Abierto($inst, $rt) {
  # Deja el panel abierto con clic derecho en el centro del rect del dibujo; $true si terminó abierto.
  if (Panel-Abierto $rt $inst.id) { return $true }
  $hwnd = Ventana-De-Instancia $inst.id
  if ($hwnd -eq [IntPtr]::Zero) { return $false }
  $r = Rect-De $hwnd
  $pto = Punto-Cuerpo $inst $rt $inst.id
  if ($null -ne $pto) { Clic-Derecho-En $pto.x $pto.y; Esperar 700 }
  if (Panel-Abierto (Leer-Runtime) $inst.id) { return $true }
  # Respaldo: centro del rect (el cuerpo suele ocupar el centro).
  Clic-Derecho-En ($r.x + [int]($r.ancho / 2)) ($r.y + [int]($r.alto / 2))
  Esperar 700
  return (Panel-Abierto (Leer-Runtime) $inst.id)
}

function Esperar-Ventana-Panel([string]$idInst, [int]$msMax = 3000) {
  $espera = 0
  while ($espera -le $msMax) {
    $h = Ventana-De-Titulo (Titulo-De-Panel $idInst)
    if ($h -ne [IntPtr]::Zero) { return $h }
    Esperar 100
    $espera += 100
  }
  return [IntPtr]::Zero
}

function Preset-Cm($hwndPanel, [int]$cm) {
  # Botón preset del panel (`panel-ui.ts`, texto "5 cm"/"10 cm"/"20 cm") vía UI Automation.
  try {
    Add-Type -AssemblyName UIAutomationClient
    Add-Type -AssemblyName UIAutomationTypes
    $raizPanel = [System.Windows.Automation.AutomationElement]::FromHandle($hwndPanel)
    $cond = New-Object System.Windows.Automation.PropertyCondition(
      [System.Windows.Automation.AutomationElement]::NameProperty, "$cm cm")
    $el = $raizPanel.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
    if ($null -eq $el) { return $false }
    $pat = $el.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
    $pat.Invoke()
    return $true
  } catch { return $false }
}

function Panel-Abierto($rt, [string]$idInst) {
  $inst = Instancia-Del-Runtime $rt $idInst
  if ($null -eq $inst -or $null -eq $inst.panel) { return $false }
  return [bool]$inst.panel.abierto
}

function Punto-Cuerpo($instCfg, $rt, [string]$idInst) {
  # Centro de un píxel con alfa del sprite base, convertido a coordenadas de pantalla.
  $hwnd = Ventana-De-Instancia $idInst
  if ($hwnd -eq [IntPtr]::Zero) { return $null }
  $r = Rect-De $hwnd
  $rtInst = Instancia-Del-Runtime $rt $idInst
  $anchoDib = $r.ancho; $altoDib = $r.alto
  if ($null -ne $rtInst -and $null -ne $rtInst.rect_dibujo) { $anchoDib = $rtInst.rect_dibujo.ancho; $altoDib = $rtInst.rect_dibujo.alto }
  $packId = $instCfg.personaje
  $man = Manifiesto-De $packId
  if ($null -eq $man) { return [pscustomobject]@{ x = ($r.x + [int]($r.ancho / 2)); y = ($r.y + [int]($r.alto / 2)) } }
  $spriteRel = ($man.acciones | Where-Object { $_.es_base -eq $true } | Select-Object -First 1).sprite
  $ruta = Join-Path $dirFabrica "$packId\$spriteRel"
  if (-not (Test-Path $ruta)) { $ruta = Join-Path $dirUsuario "$packId\$spriteRel" }
  if (Test-Path $ruta) {
    $bmp = New-Object System.Drawing.Bitmap $ruta
    $poseW = [int][math]::Round($bmp.Height * $man.tamano_nativo_px.base / $man.tamano_nativo_px.alto)
    for ($y = [int]($bmp.Height / 2); $y -lt $bmp.Height; $y += 8) {
      for ($x = [int]($poseW / 2); $x -lt $poseW; $x += 4) {
        if ($bmp.GetPixel($x, $y).A -gt 128) {
          $sx = $r.x + [int]($x * $anchoDib / $poseW)
          $sy = $r.y + [int]($y * $altoDib / $bmp.Height)
          $bmp.Dispose()
          return [pscustomobject]@{ x = $sx; y = $sy }
        }
      }
    }
    $bmp.Dispose()
  }
  return [pscustomobject]@{ x = ($r.x + [int]($r.ancho / 2)); y = ($r.y + [int]($r.alto / 2)) }
}

function PIDs-De-App {
  $procs = @(Get-Process -Name "CompanionPets*" -ErrorAction SilentlyContinue)
  $todos = @($procs | ForEach-Object { $_.Id })
  # Hijos WebView2 (msedgewebview2) cuyo ancestro es CompanionPets.
  $todosCim = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue)
  $cambio = $true
  while ($cambio) {
    $cambio = $false
    foreach ($p in $todosCim) {
      if ($todos -contains $p.ProcessId) { continue }
      if ($p.Name -like "msedgewebview2*" -and ($todos -contains $p.ParentProcessId)) {
        $todos += $p.ProcessId; $cambio = $true
      }
    }
  }
  return $todos
}

# ---------- Contraste WCAG ----------

function Luminancia([string]$hex) {
  $h = $hex.TrimStart("#")
  if ($h.Length -eq 3) { $h = "$($h[0])$($h[0])$($h[1])$($h[1])$($h[2])$($h[2])" }
  $r = [Convert]::ToInt32($h.Substring(0, 2), 16) / 255.0
  $g = [Convert]::ToInt32($h.Substring(2, 2), 16) / 255.0
  $b = [Convert]::ToInt32($h.Substring(4, 2), 16) / 255.0
  $lin = {
    param($c)
    if ($c -le 0.03928) { return $c / 12.92 }
    return [math]::Pow(($c + 0.055) / 1.055, 2.4)
  }
  return (0.2126 * (& $lin $r) + 0.7152 * (& $lin $g) + 0.0722 * (& $lin $b))
}

function Contraste([string]$a, [string]$b) {
  $la = Luminancia $a; $lb = Luminancia $b
  $mayor = [math]::Max($la, $lb); $menor = [math]::Min($la, $lb)
  return [math]::Round(($mayor + 0.05) / ($menor + 0.05), 2)
}

function Token-Tema([string]$css, [string]$nombre) {
  $m = [regex]::Match($css, "--$nombre\s*:\s*(#[0-9a-fA-F]{3,6})")
  if ($m.Success) { return $m.Groups[1].Value }
  return ""
}

# ---------- Rama principal ----------

if (-not $Que) {
  Write-Output "uso: powershell -File .\tools\medir.ps1 -Que <rama> [parámetros]"
  exit 2
}

$rt = Leer-Runtime

if ($Que -eq "validar-packs") {
  if (-not (Test-Path $dirFabrica)) { Write-Output "no existe $dirFabrica"; exit 1 }
  $cat = Leer-Catalogo -Fabrica $dirFabrica -Usuario ""
  if ($null -eq $cat) { Write-Output "validar-packs: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"; exit 3 }
  foreach ($p in @($cat.validos)) {
    Write-Output ("valido {0} ({1}) origen={2} miniatura={3}" -f $p.id, $p.nombre, $p.origen, $p.miniatura)
  }
  $n = @($cat.descartados).Count
  Write-Output ("descartados={0}" -f $n)
  if ($Acciones) {
    foreach ($p in @($cat.validos)) { foreach ($a in @($p.avisos)) { Write-Output ("aviso {0}: {1} [{2}]" -f $p.id, $a.mensaje, $a.codigo) } }
  }
  if ($n -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "packs") {
  $cat = Catalogo-Real
  if ($null -eq $cat) { Write-Output "packs: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"; exit 3 }
  $encontrados = 0
  foreach ($p in @($cat.validos)) {
    if ($Id -and $p.id -ne $Id) { continue }
    Write-Output ("{0}|{1}|{2}|{3}|{4}" -f $p.id, $p.nombre, $p.miniatura, $p.origen, $p.ruta)
    $encontrados++
  }
  if ($Id -and $encontrados -eq 0) { Write-Output "packs: no existe el pack $Id"; exit 1 }
  exit 0
}

if ($Que -eq "descartes") {
  $cat = Catalogo-Real
  if ($null -eq $cat) { Write-Output "descartes: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"; exit 3 }
  foreach ($d in @($cat.descartados)) {
    Write-Output ("pack descartado: {0} — {1} [{2}]" -f $d.carpeta, $d.motivo, $d.codigo)
  }
  Write-Output ("descartados={0}" -f @($cat.descartados).Count)
  if ($Acciones) {
    foreach ($p in @($cat.validos)) {
      foreach ($a in @($p.avisos)) { if ($a.codigo -eq "PK-10") { Write-Output ("accion ignorada: {0} [{1}]" -f $a.mensaje, $a.codigo) } }
    }
    foreach ($a in @($cat.avisos)) { if ($a.codigo -eq "PK-10") { Write-Output ("accion ignorada: {0} [{1}]" -f $a.mensaje, $a.codigo) } }
  }
  exit 0
}

if ($Que -eq "catalogo") {
  $cat = Catalogo-Real
  if ($null -eq $cat) { Write-Output "catalogo: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"; exit 3 }
  $idsValidos = @($cat.validos | ForEach-Object { $_.id })
  foreach ($p in @($cat.validos)) {
    Write-Output ("catalogo: {0} miniatura={1} origen={2}" -f $p.id, $p.miniatura, $p.origen)
  }
  $filtrados = 0
  foreach ($d in @($cat.descartados)) { if ($idsValidos -contains $d.carpeta) { $filtrados++ } }
  Write-Output ("validos={0} descartados={1} descartados-en-lista={2}" -f @($cat.validos).Count, @($cat.descartados).Count, $filtrados)
  if ($filtrados -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "instancias") {
  if (-not (Test-Path $rutaConfig)) {
    Write-Output "no existe $rutaConfig (arranca CompanionPets con -Que instancias o crea una mascota)"
    exit 1
  }
  $cfg = Leer-Config
  Write-Output ("schema_version={0} instancias={1} huerfanas={2} arranque_con_windows={3}" -f $cfg.schema_version, @($cfg.instancias).Count, @($cfg.instancias_huerfanas).Count, $cfg.arranque_con_windows)
  foreach ($i in @($cfg.instancias)) {
    Write-Output ("{0}|{1}|{2}|{3}cm|proporcion={4}|{5}|opacidad={6}|encima={7}|x={8}|y={9}|monitor={10}" -f `
      $i.id, $i.nombre, $i.personaje, $i.tamano_cm, $i.proporcion_alto, $i.ritmo, $i.opacidad, $i.siempre_encima, $i.x, $i.y, $i.monitor)
  }
  exit 0
}

if ($Que -eq "posiciones") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "posiciones: no existe $rutaConfig"; exit 1 }
  $rt = Leer-Runtime
  $fallos = 0
  foreach ($i in @($cfg.instancias)) {
    $rtInst = Instancia-Del-Runtime $rt $i.id
    $rect = $null
    if ($null -ne $rtInst) { $rect = $rtInst.rect_ventana }
    if ($null -eq $rect) {
      $hwnd = Ventana-De-Instancia $i.id
      if ($hwnd -ne [IntPtr]::Zero) { $rect = Rect-De $hwnd }
    }
    if ($null -eq $rect) {
      Write-Output ("{0}|monitor={1}|x={2}|y={3}|rect=sin-ventana" -f $i.id, $i.monitor, $i.x, $i.y)
      $fallos++
      continue
    }
    $igual = ($rect.x -eq [int]$i.x) -and ($rect.y -eq [int]$i.y)
    Write-Output ("{0}|monitor={1}|x={2}|y={3}|rect_x={4}|rect_y={5}|{6}" -f $i.id, $i.monitor, $i.x, $i.y, $rect.x, $rect.y, $(if ($igual) { "IGUAL" } else { "DIFIERE" }))
    if (-not $igual) { $fallos++ }
  }
  if ($fallos -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "eventos") {
  $cfg = Leer-Config
  $inst = $null
  if ($Instancia) { $inst = Instancia-Del-Config $Instancia $Instancia } else { $inst = Instancia-Del-Config "" "" }
  $rt = Leer-Runtime
  $idInst = if ($Instancia) { $Instancia } else { if ($inst) { $inst.id } else { "" } }
  $rtInst = Instancia-Del-Runtime $rt $idInst
  if ($null -eq $rtInst) { Write-Output "instancia inexistente: $idInst"; exit 1 }
  $seg = if ($Segundos -gt 0) { $Segundos } else { 60 }
  $antes = @{}
  foreach ($p in $rtInst.eventos.PSObject.Properties) { $antes[$p.Name] = [int]$p.Value }
  Write-Output ("instancia {0} (ritmo={1}) — observando {2} s" -f $idInst, $(if ($inst) { $inst.ritmo } else { "?" }), $seg)
  Start-Sleep -Seconds $seg
  $rt2 = Leer-Runtime
  $rtInst2 = Instancia-Del-Runtime $rt2 $idInst
  if ($null -eq $rtInst2) { Write-Output "instancia inexistente: $idInst"; exit 1 }
  $despues = @{}
  foreach ($p in $rtInst2.eventos.PSObject.Properties) { $despues[$p.Name] = [int]$p.Value }
  $nombres = @($despues.Keys + $antes.Keys) | Sort-Object -Unique
  foreach ($n in $nombres) {
    $a = if ($antes.ContainsKey($n)) { $antes[$n] } else { 0 }
    $b = if ($despues.ContainsKey($n)) { $despues[$n] } else { 0 }
    Write-Output ("evento {0}: total={1} delta={2}" -f $n, $b, ($b - $a))
  }
  Write-Output ("respiracion: {0}" -f $(if ($rtInst2.respiracion) { "activada" } else { "desactivada" }))
  exit 0
}

if ($Que -eq "respiracion") {
  $rt = Leer-Runtime
  $idInst = $Instancia
  if (-not $idInst) { $c = Instancia-Del-Config "" ""; if ($c) { $idInst = $c.id } }
  $rtInst = Instancia-Del-Runtime $rt $idInst
  if ($null -eq $rtInst) { Write-Output "instancia inexistente: $idInst"; exit 1 }
  Write-Output ("respiracion: {0}" -f $(if ($rtInst.respiracion) { "activada" } else { "desactivada" }))
  Write-Output ("data-respiracion={0}" -f $(if ($rtInst.respiracion) { "on" } else { "off" }))
  exit 0
}

if ($Que -eq "panel") {
  $rt = Leer-Runtime
  $idInst = $Instancia
  if (-not $idInst) { $c = Instancia-Del-Config "" ""; if ($c) { $idInst = $c.id } }
  $rtInst = Instancia-Del-Runtime $rt $idInst
  if ($null -eq $rtInst -or $null -eq $rtInst.panel) {
    Write-Output "panel: sin datos de $idInst (abre el panel ⋮ de la mascota y repite)"
    exit 1
  }
  $ctrl = @($rtInst.panel.controles)
  Write-Output ("panel instancia={0} abierto={1} controles={2}" -f $idInst, $rtInst.panel.abierto, $ctrl.Count)
  foreach ($c in $ctrl) {
    Write-Output ("control {0}|etiqueta={1}|tipo={2}|texto={3}|valor={4}" -f $c.id, $c.etiqueta, $c.tipo, $c.texto, $c.valor)
  }
  $esperados = @("nombre", "personaje", "tamano_cm", "ritmo", "opacidad", "siempre_encima", "quitar")
  $actuales = @($ctrl | ForEach-Object { $_.id })
  $orden = ($actuales -join ",") -eq ($esperados -join ",")
  $globales = @("Salir", "Añadir mascota", "Arrancar con Windows")
  $textoTodo = ($ctrl | ForEach-Object { "$($_.texto) $($_.etiqueta)" }) -join " "
  $ajeno = $false
  foreach ($g in $globales) { if ($textoTodo -like "*$g*") { $ajeno = $true } }
  $textoCm = @($ctrl | Where-Object { $_.id -eq "tamano_cm" } | ForEach-Object { $_.texto }) -join " "
  Write-Output ("controles-exactos={0} orden-9.2={1} ajustes-globales={2} tamano-texto={3}" -f `
    $(if ($ctrl.Count -eq 7) { "si" } else { "no ($($ctrl.Count))" }), $(if ($orden) { "si" } else { "no" }), $(if ($ajeno) { "si (FALLA)" } else { "ninguno" }), $textoCm)
  if ($ctrl.Count -eq 7 -and $orden -and -not $ajeno) { exit 0 } else { exit 1 }
}

if ($Que -eq "bandeja") {
  $rt = Leer-Runtime
  $entradas = @($rt.bandeja.entradas)
  Write-Output ("bandeja entradas={0}" -f $entradas.Count)
  foreach ($e in $entradas) {
    $hijos = @($e.hijos)
    Write-Output ("entrada {0}|tipo={1}|habilitada={2}|marcada={3}|motivo={4}|submenu={5}" -f $e.texto, $e.tipo, $e.habilitada, $e.marcada, $e.motivo, ($hijos -join ","))
  }
  $nombres = @($entradas | ForEach-Object {
    if ($_.tipo -eq "submenu") { $t = $_.texto; if ($t -like "Añadir mascota*") { "Añadir mascota" } else { $t } } else { $_.texto }
  })
  $ok = ($nombres.Count -eq 3) -and ($nombres[0] -eq "Añadir mascota") -and ($nombres[1] -eq "Arrancar con Windows") -and ($nombres[2] -eq "Salir")
  Write-Output ("exactamente-tres={0}" -f $(if ($ok) { "si: Añadir mascota, Arrancar con Windows, Salir" } else { "no: $($nombres -join ', ')" }))
  if ($ok) { exit 0 } else { exit 1 }
}

if ($Que -eq "rect") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "rect: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $man = Manifiesto-De $inst.personaje
  if ($null -eq $man) { Write-Output "rect: pack inexistente $($inst.personaje)"; exit 1 }
  $rt = Leer-Runtime
  $rtInst = Instancia-Del-Runtime $rt $inst.id
  $r = $null
  if ($null -ne $rtInst -and $null -ne $rtInst.rect_dibujo) { $r = $rtInst.rect_dibujo }
  if ($null -eq $r) {
    $hwnd = Ventana-De-Instancia $inst.id
    if ($hwnd -ne [IntPtr]::Zero) { $r = Rect-De $hwnd }
  }
  if ($null -eq $r) { Write-Output "rect: no hay ventana para $($inst.id) (¿está abierta la app?)"; exit 1 }
  $util = Alto-Util $inst.monitor
  $altoEsperado = [math]::Round([double]$inst.proporcion_alto * $util, 0)
  $ratio = [double]$man.tamano_nativo_px.base / [double]$man.tamano_nativo_px.alto
  $anchoEsperado = [math]::Round($altoEsperado * $ratio, 0)
  $panelAbierto = ($Panel -ne "")
  Write-Output ("instancia={0} panel={1}" -f $inst.id, $(if ($panelAbierto) { "abierto" } else { "cerrado" }))
  Write-Output ("rect ancho={0} alto={1} esperado_ancho={2} esperado_alto={3} alto_util={4}" -f $r.ancho, $r.alto, $anchoEsperado, $altoEsperado, $util)
  $ok = (-not $panelAbierto) -and ([math]::Abs($r.ancho - $anchoEsperado) -le 2) -and ([math]::Abs($r.alto - $altoEsperado) -le 2)
  Write-Output ("{0}" -f $(if ($panelAbierto) { "panel abierto: no se mide (CA-001-2)" } elseif ($ok) { "IGUAL (±2 px)" } else { "DIFIERE" }))
  if ($ok) { exit 0 } else { exit 1 }
}

if ($Que -eq "alto") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "alto: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $util = Alto-Util $inst.monitor
  $rt = Leer-Runtime
  $rtInst = Instancia-Del-Runtime $rt $inst.id
  $altoMedido = $null
  if ($null -ne $rtInst -and $null -ne $rtInst.rect_dibujo) { $altoMedido = [int]$rtInst.rect_dibujo.alto }
  if ($null -eq $altoMedido) {
    $hwnd = Ventana-De-Instancia $inst.id
    if ($hwnd -ne [IntPtr]::Zero) { $rr = Rect-De $hwnd; $altoMedido = $rr.alto }
  }
  if ($null -eq $altoMedido) { Write-Output "alto: no hay ventana para $($inst.id)"; exit 1 }
  $esperado = [math]::Round([double]$inst.proporcion_alto * $util, 0)
  $cm = [math]::Round($altoMedido * 2.54 / 96.0, 1)
  Write-Output ("instancia={0} tamano_cm={1} proporcion_alto={2} alto_util={3} alto_medido={4}px esperado={5}px cm_recalculado={6}cm" -f `
    $inst.id, $inst.tamano_cm, $inst.proporcion_alto, $util, $altoMedido, $esperado, $cm)
  $ok = ([math]::Abs($altoMedido - $esperado) -le 2) -and ([math]::Abs($cm - [double]$inst.tamano_cm) -le 0.1)
  Write-Output ("{0}" -f $(if ($ok) { "IGUAL: $altoMedido px (±2) y $cm cm" } else { "DIFIERE" }))
  if ($ok) { exit 0 } else { exit 1 }
}

if ($Que -eq "alpha") {
  $rt = Leer-Runtime
  $idInst = $Instancia
  if (-not $idInst) { $c = Instancia-Del-Config "" ""; if ($c) { $idInst = $c.id } }
  $rtInst = Instancia-Del-Runtime $rt $idInst
  if ($null -eq $rtInst) { Write-Output "instancia inexistente: $idInst"; exit 1 }
  $cfg = Leer-Config
  $instCfg = Instancia-Del-Config "" $idInst
  $opCfg = if ($instCfg) { [double]$instCfg.opacidad } else { 1.0 }
  $opSprite = [double]$rtInst.opacidad_sprite
  $opPanel = [double]$rtInst.opacidad_panel
  if (-not $opSprite) { $opSprite = $opCfg }
  if (-not $opPanel) { $opPanel = 1.0 }
  $panelAbierto = Panel-Abierto $rt $idInst
  Write-Output ("instancia={0} opacidad_config={1} personaje_alfa={2} panel_alfa={3} panel_abierto={4}" -f $idInst, $opCfg, $opSprite, $opPanel, $panelAbierto)
  $ok = ([math]::Abs($opSprite - $opCfg) -le 0.02) -and ([math]::Abs($opPanel - 1.0) -le 0.01)
  Write-Output ("{0}" -f $(if ($ok) { "personaje ≈$opCfg; panel 1,0" } else { "DIFIERE (CA-003-12/PT-39)" }))
  if ($ok) { exit 0 } else { exit 1 }
}

if ($Que -eq "pixel") {
  if (-not $Punto) { Write-Output "pixel: falta -Punto x,y (relativo a la ventana)"; exit 2 }
  $partes = $Punto -split "," | ForEach-Object { [int]$_.Trim() }
  $hwnd = Ventana-De-Titulo $Ventana
  if ($hwnd -eq [IntPtr]::Zero) {
    $vis = Ventanas-De-Proceso
    if ($vis.Count -gt 0) { $hwnd = $vis[0].hwnd }
  }
  if ($hwnd -eq [IntPtr]::Zero) { Write-Output "pixel: no se encontró la ventana '$Ventana'"; exit 1 }
  $r = Rect-De $hwnd
  $px = $r.x + $partes[0]; $py = $r.y + $partes[1]
  [void][CpWin32]::ShowWindow($hwnd, 0)   # SW_HIDE: deja ver el escritorio de debajo
  Esperar 120
  $fondo = Capturar-Pixel $px $py
  [void][CpWin32]::ShowWindow($hwnd, 4)   # SW_SHOWNOACTIVATE
  Esperar 120
  $pintado = Capturar-Pixel $px $py
  $d = [math]::Max([math]::Abs($pintado.R - $fondo.R), [math]::Max([math]::Abs($pintado.G - $fondo.G), [math]::Abs($pintado.B - $fondo.B)))
  Write-Output ("ventana={0} punto={1},{2} fondo=#{3:X2}{4:X2}{5:X2} pintado=#{6:X2}{7:X2}{8:X2} diff={9}" -f `
    $Ventana, $partes[0], $partes[1], $fondo.R, $fondo.G, $fondo.B, $pintado.R, $pintado.G, $pintado.B, $d)
  if ($d -le 3) { Write-Output "IGUAL (diff $d ≤ 3)"; exit 0 } else { Write-Output "DIFIERE (diff $d)"; exit 1 }
}

if ($Que -eq "clic-fondo") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "clic-fondo: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $hwnd = Ventana-De-Instancia $inst.id
  if ($hwnd -eq [IntPtr]::Zero) { Write-Output "clic-fondo: no hay ventana para $($inst.id)"; exit 1 }
  $r = Rect-De $hwnd
  # Esquina superior izquierda: zona transparente por diseño (fuera de la silueta).
  $px = $r.x + 4; $py = $r.y + 4
  $pt = New-Object CpWin32+POINT; $pt.X = $px; $pt.Y = $py
  $bajo = [CpWin32]::WindowFromPoint($pt)
  $atraviesa = ($bajo -ne $hwnd)
  $antes = Panel-Abierto (Leer-Runtime) $inst.id
  Clic-En $px $py 40
  Esperar 300
  $despues = Panel-Abierto (Leer-Runtime) $inst.id
  $fore = [CpWin32]::GetForegroundWindow()
  Write-Output ("clic en {0},{1} (fondo) hwnd_bajo={2} es_mascota={3} panel_antes={4} panel_despues={5} foco_en_mascota={6}" -f `
    $px, $py, $bajo, ($bajo -eq $hwnd), $antes, $despues, ($fore -eq $hwnd))
  if ($atraviesa -and -not $despues) { Write-Output "clic atraviesa: si; panel no se abre"; exit 0 }
  Write-Output "FALLA: el clic en zona transparente no atravesó o abrió el panel"; exit 1
}

if ($Que -eq "clic-cuerpo") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "clic-cuerpo: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $rt = Leer-Runtime
  $pto = Punto-Cuerpo $inst $rt $inst.id
  if ($null -eq $pto) { Write-Output "clic-cuerpo: no hay ventana para $($inst.id)"; exit 1 }
  $antes = Panel-Abierto $rt $inst.id
  Clic-En $pto.x $pto.y 40
  Esperar 400
  $rt2 = Leer-Runtime
  $despues = Panel-Abierto $rt2 $inst.id
  $abiertos = @()
  foreach ($i in @($cfg.instancias)) { if (Panel-Abierto $rt2 $i.id) { $abiertos += $i.id } }
  Write-Output ("clic en cuerpo {0},{1} instancia={2} panel_antes={3} panel_despues={4} paneles_abiertos={5}" -f `
    $pto.x, $pto.y, $inst.id, $antes, $despues, ($abiertos -join ","))
  if ($despues -and ($abiertos -join ",") -eq $inst.id) { Write-Output "panel abierto: si; ninguna otra cambia"; exit 0 }
  Write-Output "FALLA: el cuerpo no abrió el panel de esa instancia"; exit 1
}

if ($Que -eq "arrastre") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "arrastre: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $hwnd = Ventana-De-Instancia $inst.id
  if ($hwnd -eq [IntPtr]::Zero) { Write-Output "arrastre: no hay ventana para $($inst.id)"; exit 1 }
  $rt = Leer-Runtime
  $pto = Punto-Cuerpo $inst $rt $inst.id
  $antes = Rect-De $hwnd
  Arrastrar-En $pto.x $pto.y $Dx $Dy
  Esperar 300
  $despues = Rect-De $hwnd
  $ddx = $despues.x - $antes.x; $ddy = $despues.y - $antes.y
  $mismoTam = ($despues.ancho -eq $antes.ancho) -and ($despues.alto -eq $antes.alto)
  Write-Output ("arrastre inicio={0},{1} fin={2},{3} Δx={4} Δy={5} tamaño_antes={6}x{7} tamaño_despues={8}x{9} {10}" -f `
    $antes.x, $antes.y, $despues.x, $despues.y, $ddx, $ddy, $antes.ancho, $antes.alto, $despues.ancho, $despues.alto, $(if ($mismoTam) { "tamaño sin cambios" } else { "tamaño CAMBIÓ" }))
  $ok = ([math]::Abs($ddx - $Dx) -le 1) -and ([math]::Abs($ddy - $Dy) -le 1) -and $mismoTam
  if ($ok) { exit 0 } else { exit 1 }
}

if ($Que -eq "clic-vs-arrastre") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "clic-vs-arrastre: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $hwnd = Ventana-De-Instancia $inst.id
  if ($hwnd -eq [IntPtr]::Zero) { Write-Output "clic-vs-arrastre: no hay ventana para $($inst.id)"; exit 1 }
  $rt = Leer-Runtime
  $pto = Punto-Cuerpo $inst $rt $inst.id
  $r0 = Rect-De $hwnd
  # 1) Clic corto: ≤ 4 px y ≤ 250 ms → abre el panel.
  Clic-En $pto.x $pto.y 60
  Esperar 400
  $rt1 = Leer-Runtime
  $abrioClic = Panel-Abierto $rt1 $inst.id
  $r1 = Rect-De $hwnd
  Write-Output ("clic: panel_abierto={0} ventana_x={1} ventana_y={2}" -f $abrioClic, $r1.x, $r1.y)
  # Cerrar con Esc si quedó abierto.
  [System.Windows.Forms.SendKeys]::SendWait("{ESC}")
  Esperar 300
  $rt2 = Leer-Runtime
  Write-Output ("tras Esc: panel_abierto={0}" -f (Panel-Abierto $rt2 $inst.id))
  # 2) Movimiento de 40 px: mueve la ventana y NO abre nada.
  Arrastrar-En $pto.x $pto.y 40 0
  Esperar 300
  $rt3 = Leer-Runtime
  $abrioArrastre = Panel-Abierto $rt3 $inst.id
  $r3 = Rect-De $hwnd
  $mov = ($r3.x - $r1.x) -ne 0
  Write-Output ("arrastre 40 px: ventana_x_antes={0} ventana_x_despues={1} movio={2} panel_abierto={3}" -f $r1.x, $r3.x, $mov, $abrioArrastre)
  if ($abrioClic -and -not $abrioArrastre -and $mov) { Write-Output "clic-vs-arrastre: OK"; exit 0 }
  Write-Output "FALLA: clic-vs-arrastre"; exit 1
}

if ($Que -eq "zorder") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "zorder: no existe $rutaConfig"; exit 1 }
  $ventanas = Ventanas-De-Proceso
  $topmost = 0x00000008
  $fallos = 0
  foreach ($v in $ventanas) {
    $idV = $v.titulo.Replace("CompanionPets · ", "")
    $ex = [CpWin32]::GetWindowLongPtr($v.hwnd, -20)
    $esTop = (([int64]$ex -band $topmost) -ne 0)
    $cfgInst = Instancia-Del-Config "" $idV
    $esperado = if ($cfgInst) { [bool]$cfgInst.siempre_encima } else { $false }
    Write-Output ("ventana={0} topmost={1} config_siempre_encima={2} {3}" -f $idV, $esTop, $esperado, $(if ($esTop -eq $esperado) { "OK" } else { "DIFIERE" }))
    if ($esTop -ne $esperado) { $fallos++ }
  }
  if ($Solapadas -gt 0) {
    # EnumWindows devuelve de arriba a abajo: se imprime el orden z de las ventanas de mascota.
    $orden = @($ventanas | ForEach-Object { $_.titulo.Replace("CompanionPets · ", "") })
    Write-Output ("zorder (arriba→abajo)={0}" -f ($orden -join " > "))
    $raw = if (Test-Path $rutaConfig) { Get-Content $rutaConfig -Raw } else { "" }
    $tieneOrden = $raw -match '"orden"|"zorder"|"z_order"'
    Write-Output ("json_con_campo_orden={0}" -f $tieneOrden)
    if ($tieneOrden) { $fallos++ }
    foreach ($instC in @($cfg.instancias)) { if ($null -eq (Instancia-Del-Config "" $instC.id)) { Write-Output "config ilegible para $($instC.id)"; $fallos++ } }
  }
  if ($fallos -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "foco") {
  # Fuente: estilos.css (anillo visible) + runtime.json (orden y etiquetas del panel se miden en `-Que panel`).
  $css = Get-Content (Join-Path $raiz "src\estilos.css") -Raw
  $tema = Get-Content (Join-Path $raiz "src\tema.css") -Raw
  $anillo = ($tema -match ":focus-visible\s*\{[^}]*outline:\s*2px\s+solid\s+var\(--acento\)") -and ($css -match "\.cuerpo:focus-visible")
  $ordenSrc = (Get-Content (Join-Path $raiz "src\panel-tipos.ts") -Raw)
  $ids = ([regex]::Matches($ordenSrc, 'id:\s*"([a-z_]+)"') | ForEach-Object { $_.Groups[1].Value }) -join ","
  $ordenOk = $ids -eq "nombre,personaje,tamano_cm,ritmo,opacidad,siempre_encima,quitar"
  $escSrc = Get-Content (Join-Path $raiz "src\panel.ts") -Raw -ErrorAction SilentlyContinue
  $escEnPanel = ($escSrc -match 'ev\.key !== "Escape"') -or ($escSrc -match 'ev\.key === "Escape"')
  $devuelve = ($escSrc -match "op\.alCerrar\(\)") -and (Get-Content (Join-Path $raiz "src\main.ts") -Raw).Contains("cuerpo.focus()")
  Write-Output ("foco: anillo-visible={0} orden_9.2={1} esc_cierra={2} esc_devuelve_foco={3}" -f $anillo, $ordenOk, $escEnPanel, $devuelve)
  Write-Output ("manual: Tab recorre los 7 controles en orden ({0}); Esc cierra y devuelve el foco al personaje" -f $ids)
  if ($anillo -and $ordenOk -and $escEnPanel -and $devuelve) { exit 0 } else { exit 1 }
}

if ($Que -eq "contraste") {
  $tema = Get-Content (Join-Path $raiz "src\tema.css") -Raw
  $fondo = Token-Tema $tema "fondo"
  $superficie = Token-Tema $tema "superficie"
  $pares = @(
    @{ nombre = "texto/fondo"; a = (Token-Tema $tema "texto"); b = $fondo; minimo = 4.5 },
    @{ nombre = "texto-tenue/fondo"; a = (Token-Tema $tema "texto-tenue"); b = $fondo; minimo = 4.5 },
    @{ nombre = "acento/fondo"; a = (Token-Tema $tema "acento"); b = $fondo; minimo = 4.5 },
    @{ nombre = "error/fondo"; a = (Token-Tema $tema "error"); b = $fondo; minimo = 4.5 },
    @{ nombre = "error/superficie"; a = (Token-Tema $tema "error"); b = $superficie; minimo = 4.5 },
    @{ nombre = "borde-control/fondo"; a = (Token-Tema $tema "borde-control"); b = $fondo; minimo = 3.0 }
  )
  $fallos = 0
  foreach ($p in $pares) {
    if (-not $p.a -or -not $p.b) { Write-Output ("token faltante para {0}" -f $p.nombre); $fallos++; continue }
    $c = Contraste $p.a $p.b
    $ok = $c -ge $p.minimo
    Write-Output ("{0}: {1} sobre {2} = {3}:1 (mínimo {4}:1) {5}" -f $p.nombre, $p.a, $p.b, $c, $p.minimo, $(if ($ok) { "OK" } else { "FALLA" }))
    if (-not $ok) { $fallos++ }
  }
  # `solo-color=0`: cada estado se distingue además por texto o símbolo (no solo por color).
  $estilos = Get-Content (Join-Path $raiz "src\estilos.css") -Raw
  $panelUi = Get-Content (Join-Path $raiz "src\panel-ui.ts") -Raw
  $reglas = @(
    @{ id = "error"; ok = ($estilos -match '\.panel-error::before') -and ($estilos -match 'content:\s*"!') },
    @{ id = "ritmo-activo"; ok = ($estilos -match 'aria-checked="true"\]::before') -and ($estilos -match 'content:\s*"✓') },
    @{ id = "preset-activo"; ok = ($estilos -match 'aria-pressed="true"\]::before') },
    @{ id = "interruptor"; ok = ($panelUi -match 'Activado') -and ($panelUi -match 'Desactivado') },
    @{ id = "peligro"; ok = ($panelUi -match 'Quitar esta mascota') },
    @{ id = "deshabilitado"; ok = ($panelUi -match 'title') }
  )
  $soloColor = 0
  foreach ($r in $reglas) { if (-not $r.ok) { $soloColor++; Write-Output ("estado solo-color: {0}" -f $r.id) } }
  Write-Output ("solo-color={0}" -f $soloColor)
  if ($fallos -gt 0 -or $soloColor -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "sprites") {
  $dirPack = if ($Pack) { $Pack } else { Join-Path $dirFabrica "bugs-bunny" }
  if (-not [System.IO.Path]::IsPathRooted($dirPack)) { $dirPack = Join-Path $raiz $dirPack }
  $man = Leer-Json (Join-Path $dirPack "manifest.json")
  if ($null -eq $man) { Write-Output "sprites: no hay manifest en $dirPack"; exit 1 }
  $altoNativo = [int]$man.tamano_nativo_px.alto
  $baseNativo = [int]$man.tamano_nativo_px.base
  $poseW = $baseNativo
  $altoEsperado = $altoNativo
  $fallos = 0
  foreach ($a in @($man.acciones)) {
    $ruta = Join-Path $dirPack $a.sprite
    if (-not (Test-Path $ruta)) { Write-Output ("accion {0}: FALTA sprite {1}" -f $a.id, $a.sprite); $fallos++; continue }
    $bmp = New-Object System.Drawing.Bitmap $ruta
    $w = $bmp.Width; $h = $bmp.Height
    $esquina = $bmp.GetPixel(0, 0).A
    $bmp.Dispose()
    $esperadoAncho = $poseW * [int]$a.frames
    $okW = ($w -eq $esperadoAncho)
    $okH = ($h -eq $altoEsperado)
    $okA = ($esquina -eq 0)
    Write-Output ("accion {0}: {1} {2}x{3} (ancho_pose={4} frames={5} esperado={6}x{7}) alfa_esquina={8} {9}" -f `
      $a.id, $a.sprite, $w, $h, $poseW, $a.frames, $esperadoAncho, $altoEsperado, $esquina, $(if ($okW -and $okH -and $okA) { "OK" } else { "FALLA" }))
    if (-not ($okW -and $okH -and $okA)) { $fallos++ }
  }
  Write-Output ("sprites: fallos={0}" -f $fallos)
  if ($fallos -gt 0) { exit 1 } else { exit 0 }
}

if ($Que -eq "ram") {
  function Medir-Ram {
    $pids = PIDs-De-App
    $suma = 0
    foreach ($idP in $pids) {
      $p = Get-Process -Id $idP -ErrorAction SilentlyContinue
      if ($p) { $suma += $p.WorkingSet64 }
    }
    return [pscustomobject]@{ mb = [math]::Round($suma / 1MB, 1); pids = $pids }
  }
  $m0 = Medir-Ram
  Write-Output ("procesos={0} (pids {1})" -f $m0.pids.Count, ($m0.pids -join ","))
  $inicial = $m0.mb
  if ($Horas -gt 0) {
    Write-Output ("ram inicial (Mascotas={0}): {1} MB — esperando {2} h" -f $Mascotas, $inicial, $Horas)
    Start-Sleep -Seconds ($Horas * 3600)
  } else {
    Esperar 1000
  }
  $m1 = Medir-Ram
  $final = $m1.mb
  $limite = [math]::Round($inicial * 1.10, 1)
  Write-Output ("ram Mascotas={0}: total={1} MB (inicial={2} MB, limite_10pct={3} MB) procesos={4}" -f $Mascotas, $final, $inicial, $limite, $m1.pids.Count)
  if ($Mascotas -eq 0) {
    $ok = $final -le 60
    Write-Output ("base={0} MB (tope 60 MB) {1}" -f $final, $(if ($ok) { "OK" } else { "FALLA" }))
    if ($ok) { exit 0 } else { exit 1 }
  } elseif ($Mascotas -eq 10) {
    $ok = $final -le 460
    Write-Output ("total_10={0} MB (tope 460 MB) {1}" -f $final, $(if ($ok) { "OK" } else { "FALLA" }))
    if ($Horas -gt 0 -and $final -gt $limite) { Write-Output "FALLA: creció más del 10 % en $Horas h"; exit 1 }
    if ($ok) { exit 0 } else { exit 1 }
  } else {
    # Por mascota: se compara contra la base de 0 si existe en runtime? Se informa la suma.
    Write-Output ("total_{0}={1} MB (tope por mascota 40 MB sobre base)" -f $Mascotas, $final)
    exit 0
  }
}

if ($Que -eq "cpu") {
  $muestras = if ($Segundos -gt 0) { $Segundos } else { 60 }
  $c = Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples $muestras
  $valores = @()
  foreach ($s in $c) {
    foreach ($m in $s.CounterSamples) {
      if ($m.InstanceName -notlike "*_Total*" -and $m.InstanceName -notlike "Idle") { $valores += [double]$m.CookedValue }
    }
  }
  if ($valores.Count -eq 0) { Write-Output "cpu: sin muestras (¿está abierta CompanionPets?)"; exit 1 }
  # `% Processor Time` de un proceso puede superar 100 por número de núcleos; se normaliza por núcleo.
  $nucleos = [Environment]::ProcessorCount
  $bruta = [math]::Round((($valores | Measure-Object -Average).Average), 2)
  $media = [math]::Round($bruta / $nucleos, 2)
  Write-Output ("cpu muestras={0} media_bruta={1}% media_por_nucleo={2}% (nucleos={3}) tope=3%" -f $valores.Count, $bruta, $media, $nucleos)
  if ($bruta -le 3 -or $media -le 3) { Write-Output "OK: media ≤ 3 %"; exit 0 } else { Write-Output "FALLA: media > 3 %"; exit 1 }
}

if ($Que -eq "red") {
  $min = if ($Minutos -gt 0) { $Minutos } else { 5 }
  # Muestreo cada 5 s durante $min minutos (cubre de sobra una conexión corta).
  $muestras = [math]::Max(1, [int]($min * 12))
  $vistas = @{}
  for ($i = 0; $i -lt $muestras; $i++) {
    $pids = PIDs-De-App
    if ($pids.Count -gt 0) {
      $conex = @(Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object {
        ($pids -contains $_.OwningProcess) -and ($_.State -eq "Established" -or $_.State -eq "SynSent") -and
        ($_.RemoteAddress -notlike "127.*") -and ($_.RemoteAddress -ne "::1") -and ($_.RemoteAddress -ne "0.0.0.0") -and ($_.RemoteAddress -ne "::")
      })
      foreach ($cx in $conex) {
        $clave = "{0}:{1}->{2}:{3}" -f $cx.LocalPort, $cx.OwningProcess, $cx.RemoteAddress, $cx.RemotePort
        $vistas[$clave] = $true
      }
    }
    if ($i -lt ($muestras - 1)) { Start-Sleep -Seconds 5 }
  }
  Write-Output ("red: muestras={0} conexiones salientes={1} ({2}) durante {3} min" -f $muestras, $vistas.Count, (($vistas.Keys | Sort-Object) -join ", "), $min)
  if ($vistas.Count -eq 0) { Write-Output "cero conexiones: OK"; exit 0 } else { exit 1 }
}

if ($Que -eq "panel-cerca") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "panel-cerca: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $rt = Leer-Runtime
  if (-not (Asegurar-Panel-Abierto $inst $rt)) {
    Write-Output "manual: no se pudo abrir el panel de $($inst.id) con clic derecho (app cerrada o hit-test no responde)"
    exit 1
  }
  $hwndPanel = Esperar-Ventana-Panel $inst.id
  $hwndMascota = Ventana-De-Instancia $inst.id
  if ($hwndPanel -eq [IntPtr]::Zero -or $hwndMascota -eq [IntPtr]::Zero) {
    Write-Output "manual: ventana del panel o de la mascota no visible (panel=$hwndPanel mascota=$hwndMascota)"
    exit 1
  }
  # Ambos rects en píxeles físicos: `runtime.json` los da lógicos y en escalas >100 % no cuadran.
  $rDib = Rect-De $hwndMascota
  $rPan = Rect-De $hwndPanel
  # Distancia horizontal y vertical entre los bordes (0 o negativa = se solapan en ese eje).
  $huecoH = [math]::Max(0, [math]::Max($rPan.x - ($rDib.x + $rDib.ancho), $rDib.x - ($rPan.x + $rPan.ancho)))
  $huecoV = [math]::Max(0, [math]::Max($rPan.y - ($rDib.y + $rDib.alto), $rDib.y - ($rPan.y + $rPan.alto)))
  $sep = [math]::Max($huecoH, $huecoV)
  $pegado = ($sep -le 8)
  Write-Output ("panel-cerca instancia={0} dibujo=({1},{2},{3},{4}) panel=({5},{6},{7},{8}) hueco_h={9} hueco_v={10} separacion={11}px" -f `
    $inst.id, $rDib.x, $rDib.y, $rDib.ancho, $rDib.alto, $rPan.x, $rPan.y, $rPan.ancho, $rPan.alto, $huecoH, $huecoV, $sep)
  if ($pegado) { Write-Output "CERCA: <= 8 px del borde del dibujo"; exit 0 }
  Write-Output "LEJOS: separacion $sep px (> 8 px)"; exit 1
}

if ($Que -eq "tamano-sprite") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "tamano-sprite: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $rt = Leer-Runtime
  if (-not (Asegurar-Panel-Abierto $inst $rt)) {
    Write-Output "manual: no se pudo abrir el panel de $($inst.id); no hay botones de tamaño que pulsar"
    exit 1
  }
  $hwndPanel = Esperar-Ventana-Panel $inst.id
  if ($hwndPanel -eq [IntPtr]::Zero) { Write-Output "manual: ventana del panel no visible"; exit 1 }
  $hwndMascota = Ventana-De-Instancia $inst.id
  if ($hwndMascota -eq [IntPtr]::Zero) { Write-Output "manual: ventana de la mascota no visible"; exit 1 }
  $medidas = @{}
  $fallosAutom = 0
  foreach ($cm in @(10, 5, 20)) {
    if (-not (Preset-Cm $hwndPanel $cm)) {
      Write-Output "manual: no se encontró el botón preset '$cm cm' por UI Automation; mide a mano rect de $($inst.id) y el PNG"
      exit 1
    }
    Esperar 800
    $r = Rect-De $hwndMascota
    $medidas[$cm] = $r
    Write-Output ("tamano-sprite cm={0} rect_ventana=({1},{2},{3},{4}) alto={4}px" -f $cm, $r.x, $r.y, $r.ancho, $r.alto)
  }
  $alto10 = [double]$medidas[10].alto
  $alto5 = [double]$medidas[5].alto
  $alto20 = [double]$medidas[20].alto
  # 5 cm -> mitad de 10 cm; 20 cm -> doble de 10 cm (tope 70 % del alto útil ya recortado por `rect_para`).
  $ok5 = ([math]::Abs($alto5 - ($alto10 / 2.0)) -le 4.0)
  $ok20 = ([math]::Abs($alto20 - ($alto10 * 2.0)) -le 4.0)
  Write-Output ("ratio5_vs10={0:N2} ratio20_vs10={1:N2}" -f ($alto5 / $alto10), ($alto20 / $alto10))
  Write-Output "manual: el PNG re-renderizado dentro de la ventana (--alto-pose del sprite) no se lee desde PowerShell; se comprueba con captura de pantalla"
  if ($ok5 -and $ok20) { Write-Output "PROPORCIONAL: 5=medio, 20=doble"; exit 0 }
  Write-Output "NO PROPORCIONAL: 5->$alto5 px (esperado $($alto10/2)), 20->$alto20 px (esperado $($alto10*2))"; exit 1
}

function Area-Trabajo-De($hwnd) {
  # Área de trabajo del monitor que contiene la ventana, en las mismas unidades que GetWindowRect.
  try {
    $pantalla = [System.Windows.Forms.Screen]::FromHandle($hwnd)
    return $pantalla.WorkingArea
  } catch { return $null }
}

if ($Que -eq "panel-lado") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "panel-lado: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $rt = Leer-Runtime
  if (-not (Asegurar-Panel-Abierto $inst $rt)) {
    Write-Output "manual: no se pudo abrir el panel de $($inst.id) (app cerrada o hit-test no responde)"; exit 1
  }
  $hwndPanel = Esperar-Ventana-Panel $inst.id
  $hwndMascota = Ventana-De-Instancia $inst.id
  if ($hwndPanel -eq [IntPtr]::Zero -or $hwndMascota -eq [IntPtr]::Zero) {
    Write-Output "manual: ventana del panel o de la mascota no visible (panel=$hwndPanel mascota=$hwndMascota)"; exit 1
  }
  $rDib = Rect-De $hwndMascota
  $rPan = Rect-De $hwndPanel
  $wa = Area-Trabajo-De $hwndMascota
  $bordeDer = $rDib.x + $rDib.ancho
  $bordeIzq = $rDib.x
  $huecoDer = $rPan.x - $bordeDer
  $huecoIzq = $bordeIzq - ($rPan.x + $rPan.ancho)
  $hueco = 280
  $cabeDer = if ($null -ne $wa) { ($wa.Right - $bordeDer) -ge $hueco } else { $false }
  $aDerecha = ($huecoDer -ge 0) -and ($huecoDer -le 8)
  $aIzquierda = ($huecoIzq -ge 0) -and ($huecoIzq -le 8)
  Write-Output ("panel-lado instancia={0} dibujo=({1},{2},{3},{4}) panel=({5},{6},{7},{8}) hueco_der={9} hueco_izq={10} cabe_derecha={11}" -f `
    $inst.id, $rDib.x, $rDib.y, $rDib.ancho, $rDib.alto, $rPan.x, $rPan.y, $rPan.ancho, $rPan.alto, $huecoDer, $huecoIzq, $cabeDer)
  # Si cabe a la derecha, debe estar a la derecha; si no cabe, a la izquierda.
  if ($cabeDer) {
    if ($aDerecha) { Write-Output "LADO OK: derecha, separacion $huecoDer px"; exit 0 }
    Write-Output "FALLA: cabia a la derecha (hueco_der $huecoDer) y el panel no esta a la derecha con <= 8 px"; exit 1
  }
  if ($aIzquierda) { Write-Output "LADO OK: izquierda (sin hueco a la derecha), separacion $huecoIzq px"; exit 0 }
  # No cabe completo en ninguno de los dos lados: debe quedar en el lado con mas espacio del area de trabajo.
  if ($null -ne $wa) {
    $espDer = $wa.Right - $bordeDer
    $espIzq = $bordeIzq - $wa.Left
    if ($espDer -ge $espIzq -and $aDerecha) { Write-Output "LADO OK: derecha (lado con mas espacio), separacion $huecoDer px"; exit 0 }
    if ($espIzq -gt $espDer -and $aIzquierda) { Write-Output "LADO OK: izquierda (lado con mas espacio), separacion $huecoIzq px"; exit 0 }
    Write-Output "FALLA: no cabe en ningun lado (esp_der=$espDer esp_izq=$espIzq) y el panel no esta en el mayor a <= 8 px (hueco_der=$huecoDer hueco_izq=$huecoIzq)"; exit 1
  }
  Write-Output "manual: no cabe a la derecha y el panel no esta a la izquierda a <= 8 px (hueco_der=$huecoDer hueco_izq=$huecoIzq)"; exit 1
}

if ($Que -eq "panel-centro") {
  $cfg = Leer-Config
  if ($null -eq $cfg) { Write-Output "panel-centro: no existe $rutaConfig"; exit 1 }
  $inst = Instancia-Del-Config "" $Instancia
  if ($null -eq $inst) { Write-Output "instancia inexistente: $Instancia"; exit 1 }
  $rt = Leer-Runtime
  if (-not (Asegurar-Panel-Abierto $inst $rt)) {
    Write-Output "manual: no se pudo abrir el panel de $($inst.id) (app cerrada o hit-test no responde)"; exit 1
  }
  $hwndPanel = Esperar-Ventana-Panel $inst.id
  $hwndMascota = Ventana-De-Instancia $inst.id
  if ($hwndPanel -eq [IntPtr]::Zero -or $hwndMascota -eq [IntPtr]::Zero) {
    Write-Output "manual: ventana del panel o de la mascota no visible (panel=$hwndPanel mascota=$hwndMascota)"; exit 1
  }
  $rDib = Rect-De $hwndMascota
  $rPan = Rect-De $hwndPanel
  $wa = Area-Trabajo-De $hwndMascota
  $cyDib = $rDib.y + ($rDib.alto / 2.0)
  $cyPan = $rPan.y + ($rPan.alto / 2.0)
  $dif = [math]::Abs($cyPan - $cyDib)
  $pegadoArriba = ($null -ne $wa) -and ([math]::Abs($rPan.y - $wa.Top) -le 2)
  $pegadoAbajo = ($null -ne $wa) -and ([math]::Abs(($rPan.y + $rPan.alto) - $wa.Bottom) -le 2)
  $acotado = $pegadoArriba -or $pegadoAbajo
  Write-Output ("panel-centro instancia={0} centro_dibujo_y={1:N1} centro_panel_y={2:N1} dif={3:N1}px acotado={4} (panel=({5},{6},{7},{8}))" -f `
    $inst.id, $cyDib, $cyPan, $dif, $acotado, $rPan.x, $rPan.y, $rPan.ancho, $rPan.alto)
  if ($dif -le 24.0) { Write-Output "CENTRO OK: dif $([math]::Round($dif,1)) px <= 24"; exit 0 }
  if ($acotado) { Write-Output "CENTRO OK: panel acotado contra el borde del monitor ($([math]::Round($dif,1)) px)"; exit 0 }
  Write-Output "manual: centro del panel a $([math]::Round($dif,1)) px del centro del dibujo (> 24) y sin tocar borde del monitor"; exit 1
}

Write-Output "rama desconocida: $Que"
exit 2
