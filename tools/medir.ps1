# tools\medir.ps1 — herramienta única de medición de CompanionPets en pc (Windows 11).
# Lote 2: `validar-packs`, `packs`, `descartes`, `catalogo` e `instancias` reales. El resto de
# ramas se completan en el lote 3. El catálogo se valida con el mismo crate puro que usa la app
# (`packs-core`, vía el ejemplo `catalogo`), nunca con una copia de la lógica en PowerShell.
param(
  [ValidateSet(
    "pixel", "rect", "posiciones", "ram", "red", "foco", "zorder", "alpha", "alto",
    "contraste", "instancias", "eventos", "respiracion", "sprites", "validar-packs",
    "packs", "descartes", "catalogo", "panel", "bandeja", "clic-fondo", "clic-cuerpo",
    "arrastre", "clic-vs-arrastre", "cpu"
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
$raiz = Split-Path -Parent $PSScriptRoot
$rutaConfig = Join-Path $env:APPDATA "CompanionPets\config.json"
$dirFabrica = Join-Path $raiz "packs"
$dirUsuario = Join-Path $env:APPDATA "CompanionPets\packs"

function Sin-Implementar([string]$rama) {
  Write-Output "$rama: sin implementar en lote 2"
}

function Buscar-Cargo {
  $enPath = Get-Command cargo -ErrorAction SilentlyContinue
  if ($enPath) { return $enPath.Source }
  $enHome = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
  if (Test-Path $enHome) { return $enHome }
  return $null
}

# Corre el ejemplo `catalogo` de `packs-core` con las dos carpetas y devuelve el objeto JSON.
# Devuelve $null si no hay cargo ni ejemplo compilado (la rama imprime «sin verificar»).
function Leer-Catalogo {
  param([string]$Fabrica, [string]$Usuario)
  if (-not $Fabrica) { $Fabrica = "" }
  if (-not $Usuario) { $Usuario = "" }
  $cargo = Buscar-Cargo
  if ($cargo) {
    $manifiesto = Join-Path $raiz "src-tauri\Cargo.toml"
    $salida = & $cargo run --quiet --manifest-path $manifiesto -p packs-core --example catalogo -- $Fabrica $Usuario 2>$null
    if ($LASTEXITCODE -eq 0 -and $salida) {
      return ($salida | Out-String | ConvertFrom-Json)
    }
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

if (-not $Que) {
  Write-Output "uso: powershell -File .\tools\medir.ps1 -Que <rama> [parámetros]"
  exit 2
}

switch ($Que) {
  "validar-packs" {
    # CA-005-1: imprime los packs válidos de `packs\` y cuántos descartados hay en esa carpeta.
    if (-not (Test-Path $dirFabrica)) {
      Write-Output "no existe $dirFabrica"
      exit 1
    }
    $cat = Leer-Catalogo -Fabrica $dirFabrica -Usuario ""
    if ($null -eq $cat) {
      Write-Output "validar-packs: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"
      exit 3
    }
    foreach ($p in @($cat.validos)) {
      Write-Output ("valido {0} ({1}) origen={2} miniatura={3}" -f $p.id, $p.nombre, $p.origen, $p.miniatura)
    }
    $n = @($cat.descartados).Count
    Write-Output ("descartados={0}" -f $n)
    if ($Acciones) {
      foreach ($p in @($cat.validos)) {
        foreach ($a in @($p.avisos)) { Write-Output ("aviso {0}: {1} [{2}]" -f $p.id, $a.mensaje, $a.codigo) }
      }
    }
    if ($n -gt 0) { exit 1 } else { exit 0 }
  }
  "packs" {
    # CA-005-2/3/9 y PT-32/PT-34: catálogo de válidos, con `-Id` para filtrar una entrada.
    $cat = Catalogo-Real
    if ($null -eq $cat) {
      Write-Output "packs: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"
      exit 3
    }
    $encontrados = 0
    foreach ($p in @($cat.validos)) {
      if ($Id -and $p.id -ne $Id) { continue }
      Write-Output ("{0}|{1}|{2}|{3}|{4}" -f $p.id, $p.nombre, $p.miniatura, $p.origen, $p.ruta)
      $encontrados++
    }
    if ($Id -and $encontrados -eq 0) {
      Write-Output "packs: no existe el pack $Id"
      exit 1
    }
    exit 0
  }
  "descartes" {
    # CA-005-5/6/8 y PT-33: una línea por pack descartado con `<carpeta>`, motivo y código.
    $cat = Catalogo-Real
    if ($null -eq $cat) {
      Write-Output "descartes: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"
      exit 3
    }
    foreach ($d in @($cat.descartados)) {
      Write-Output ("pack descartado: {0} — {1} [{2}]" -f $d.carpeta, $d.motivo, $d.codigo)
    }
    Write-Output ("descartados={0}" -f @($cat.descartados).Count)
    if ($Acciones) {
      # CA-005-8: acciones ignoradas (PK-10) de packs válidos y avisos del catálogo.
      foreach ($p in @($cat.validos)) {
        foreach ($a in @($p.avisos)) {
          if ($a.codigo -eq "PK-10") { Write-Output ("accion ignorada: {0} [{1}]" -f $a.mensaje, $a.codigo) }
        }
      }
      foreach ($a in @($cat.avisos)) {
        if ($a.codigo -eq "PK-10") { Write-Output ("accion ignorada: {0} [{1}]" -f $a.mensaje, $a.codigo) }
      }
    }
    exit 0
  }
  "catalogo" {
    # CA-005-9 y PT-34: la lista de la bandeja/selector solo tiene válidos, con su miniatura.
    $cat = Catalogo-Real
    if ($null -eq $cat) {
      Write-Output "catalogo: sin verificar (no hay cargo ni target\debug\examples\catalogo.exe)"
      exit 3
    }
    $idsValidos = @($cat.validos | ForEach-Object { $_.id })
    foreach ($p in @($cat.validos)) {
      Write-Output ("catalogo: {0} miniatura={1} origen={2}" -f $p.id, $p.miniatura, $p.origen)
    }
    $filtrados = 0
    foreach ($d in @($cat.descartados)) {
      if ($idsValidos -contains $d.carpeta) { $filtrados++ }
    }
    Write-Output ("validos={0} descartados={1} descartados-en-lista={2}" -f @($cat.validos).Count, @($cat.descartados).Count, $filtrados)
    if ($filtrados -gt 0) { exit 1 } else { exit 0 }
  }
  "instancias" {
    if (-not (Test-Path $rutaConfig)) {
      Write-Output "no existe $rutaConfig (arranca CompanionPets con -Que instancias o crea una mascota)"
      exit 1
    }
    $cfg = Get-Content $rutaConfig -Raw | ConvertFrom-Json
    Write-Output ("schema_version={0} instancias={1} huerfanas={2}" -f $cfg.schema_version, @($cfg.instancias).Count, @($cfg.instancias_huerfanas).Count)
    foreach ($i in @($cfg.instancias)) {
      Write-Output ("{0}|{1}|{2}|{3}cm|proporcion={4}|{5}|opacidad={6}|encima={7}|x={8}|y={9}|monitor={10}" -f `
        $i.id, $i.nombre, $i.personaje, $i.tamano_cm, $i.proporcion_alto, $i.ritmo, $i.opacidad, $i.siempre_encima, $i.x, $i.y, $i.monitor)
    }
    exit 0
  }
  default {
    Sin-Implementar $Que
    exit 0
  }
}
