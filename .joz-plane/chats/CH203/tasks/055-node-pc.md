---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 180
origen: chat
---

# 055: node-pc

```powershell
$ErrorActionPreference = 'Continue'
$ok = $true
try {
  Add-Type -TypeDefinition @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class JozWin {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", EntryPoint="GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetCursorPos(out POINT p);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(POINT p);

  static List<string> _res;
  static uint _pid;

  static bool Cb(IntPtr h, IntPtr l) {
    uint p;
    GetWindowThreadProcessId(h, out p);
    if (p == _pid) {
      long ex = (long)GetWindowLongPtr(h, -20);
      RECT r;
      GetWindowRect(h, out r);
      StringBuilder sb = new StringBuilder(256);
      GetWindowText(h, sb, 256);
      _res.Add(string.Format("h=0x{0} vis={1} transpar={2} layered={3} rect={4},{5},{6},{7} w={8} h={9} t='{10}'",
        h.ToInt64().ToString("X"), IsWindowVisible(h), (ex & 0x20) != 0, (ex & 0x80000) != 0,
        r.L, r.T, r.R, r.B, r.R - r.L, r.B - r.T, sb.ToString()));
    }
    return true;
  }
  public static string[] Ventanas(uint pid) {
    _res = new List<string>();
    _pid = pid;
    EnumWindows(new EnumProc(Cb), IntPtr.Zero);
    return _res.ToArray();
  }
  public static string EnPunto(int x, int y) {
    POINT p;
    p.X = x;
    p.Y = y;
    IntPtr h = WindowFromPoint(p);
    uint wpid;
    GetWindowThreadProcessId(h, out wpid);
    return "hwnd=0x" + h.ToInt64().ToString("X") + " pid=" + wpid;
  }
  public static int[] Cursor() {
    POINT p;
    GetCursorPos(out p);
    return new int[] { p.X, p.Y };
  }
  public static void Mover(int x, int y) { SetCursorPos(x, y); }
}
"@
} catch {
  $ok = $false
  Write-Output ("Add-Type FAIL: " + $_.Exception.Message)
}

$p = @(Get-Process -Name 'CompanionPets' -ErrorAction SilentlyContinue)
if ($p.Count -eq 0) { Write-Output 'NO hay CompanionPets vivo'; exit 1 }
$procId = [uint32]$p[0].Id
Write-Output ("CompanionPets pid=" + $procId + " WorkingSetMB=" + [math]::Round($p[0].WorkingSet64 / 1MB, 1))

Write-Output '=== procesos CompanionPets y msedgewebview2 ==='
Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'CompanionPets|msedgewebview2' } | Select-Object ProcessId, ParentProcessId, Name, @{N='MB';E={[math]::Round($_.WorkingSetSize / 1MB, 1)}} | Sort-Object Name, ProcessId | Format-Table -AutoSize | Out-String | Write-Output

if ($ok) {
  Write-Output '=== ventanas del proceso ==='
  $lines = @([JozWin]::Ventanas($procId))
  $lines | ForEach-Object { Write-Output $_ }

  $vis = @($lines | Where-Object { $_ -match ' vis=True ' })
  $m = [regex]::Match($vis[0], 'rect=(-?\d+),(-?\d+),(-?\d+),(-?\d+)')
  if ($m.Success) {
    $L = [int]$m.Groups[1].Value
    $T = [int]$m.Groups[2].Value
    $R = [int]$m.Groups[3].Value
    $B = [int]$m.Groups[4].Value
    $cx = [int](($L + $R) / 2)
    $cy = [int](($T + $B) / 2)
    $ant = [JozWin]::Cursor()

    Write-Output ("=== cursor al centro (" + $cx + "," + $cy + ") ===")
    [JozWin]::Mover($cx, $cy)
    Start-Sleep -Milliseconds 400
    Write-Output ("en punto: " + [JozWin]::EnPunto($cx, $cy))
    [JozWin]::Ventanas($procId) | ForEach-Object { Write-Output $_ }

    Write-Output ("=== cursor 60 px mas abajo (" + $cx + "," + ($cy + 60) + ") ===")
    [JozWin]::Mover($cx, $cy + 60)
    Start-Sleep -Milliseconds 400
    Write-Output ("en punto: " + [JozWin]::EnPunto($cx, $cy + 60))
    [JozWin]::Ventanas($procId) | ForEach-Object { Write-Output $_ }

    [JozWin]::Mover($ant[0], $ant[1])
  } else {
    Write-Output 'no pude parsear rect'
  }
} else {
  Write-Output 'sin sondeo de ventanas/cursor: el C# no compilo (la tabla de procesos de arriba si salio)'
}
```
