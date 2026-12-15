# tools\medir.ps1 — herramienta única de medición de CompanionPets en pc (Windows 11).
# Lote 1: esqueleto con TODAS las ramas declaradas; solo `instancias` lee algo real.
# Los lotes 2–3 completan la lógica de cada rama (pixel, rect, contraste, ram, ...).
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

function Sin-Implementar([string]$rama) {
  Write-Output "$rama: sin implementar en lote 1"
}

if (-not $Que) {
  Write-Output "uso: powershell -File .\tools\medir.ps1 -Que <rama> [parámetros]"
  exit 2
}

switch ($Que) {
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
