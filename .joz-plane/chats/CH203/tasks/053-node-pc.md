---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 300
origen: chat
---

# 053: node-pc

```powershell
$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\jorge\Documents\PJ\companion-pets'

"=== procesos CompanionPets ==="
$p = Get-Process -Name 'CompanionPets' -ErrorAction SilentlyContinue
if (-not $p) { "NO hay CompanionPets vivo"; exit 1 }
$p | Select-Object Id, SessionId, @{N='MB';E={[math]::Round($_.WorkingSet64/1MB,1)}}, @{N='PrivMB';E={[math]::Round($_.PrivateMemorySize64/1MB,1)}} | Format-Table -AutoSize

"=== ram del proyecto ==="
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1 -Que ram
"ram rc=$LASTEXITCODE"

"=== instancias ==="
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\medir.ps1 -Que instancias
"instancias rc=$LASTEXITCODE"

"=== config.json ==="
Get-ChildItem (Join-Path $env:APPDATA 'CompanionPets') -ErrorAction SilentlyContinue | Select-Object Name, Length

"=== ventanas del proceso: estilo, rect, titulo ==="
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class W {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", EntryPoint="GetWindowLongPtr")] public static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
}
"@
$pids = @($p | ForEach-Object { $_.Id })
$cb = [W+EnumProc]{
  param($h, $l)
  $vpid = [uint32]0
  [W]::GetWindowThreadProcessId($h, [ref]$vpid) | Out-Null
  if ($pids -contains [int]$vpid) {
    $ex = [int64][W]::GetWindowLongPtr($h, -20)
    $r = New-Object W+RECT
    [W]::GetWindowRect($h, [ref]$r) | Out-Null
    $sb = New-Object System.Text.StringBuilder 256
    [W]::GetWindowText($h, $sb, 256) | Out-Null
    $trans = if ($ex -band 0x20) { 'SI' } else { 'no' }
    $lay   = if ($ex -band 0x80000) { 'SI' } else { 'no' }
    $vis   = [W]::IsWindowVisible($h)
    "pid=$vpid vis=$vis transparente=$trans layered=$lay rect=$($r.L),$($r.T),$($r.R),$($r.B) ancho=$($r.R-$r.L) alto=$($r.B-$r.T) titulo='$($sb.ToString())'"
  }
  return $true
}
[W]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
```
