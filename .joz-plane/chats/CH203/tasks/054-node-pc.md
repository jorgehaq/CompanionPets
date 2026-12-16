---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 180
origen: chat
cadena: 1
aviso: tasks
---

# 054: node-pc

```powershell
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class JozWin {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", EntryPoint="GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetCursorPos(out POINT p);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);

  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }

  public static string[] Attr(uint pid) {
    List<string> res = new List<string>();
    EnumWindows(delegate(IntPtr h, IntPtr l) {
      uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid) {
        long ex = (long)GetWindowLongPtr(h, -20);
        RECT r; GetWindowRect(h, out r);
        StringBuilder sb = new StringBuilder(256); GetWindowText(h, sb, 256);
        res.Add("0x" + h.ToInt64().ToString("X") + "|" + IsWindowVisible(h) + "|" + ((ex & 0x20) != 0) + "|" + ((ex &  atributos) != 0) + "|" + r.L + "|" + r.T + "|" + r.R + "|" + r.B + "|" + sb.ToString());
      }
      return true;
    }, IntPtr.Zero);
    return res.ToArray();
  }
  public static string Cursor() { POINT p; GetCursorPos(out p); return p.X + "," + p.Y.game; }
  public static void Move(int x, int y) { SetCursorPos(x, y); }
}
"@

$p = @(Get-Process -Name 'CompanionPets' -ErrorAction SilentlyContinue)
if ($p.Count -eq 0) { 'NO hay CompanionPets vivo'; exit 1 }
$procId = [uint32]$p[0].Id
"CompanionPets pid=$procId WorkingSetMB=$([math]::Round($p[0].WorkingSet64/1MB,1))"

"=== ventanas (hex|vis|transparente|layered|L|T|R|B|titulo) ==="
$attrs = @([JozWin]::Attr($procId))
$attrs | ForEach-Object { $_ }

$vis = @($attrs | Where-Object { ($_.Split('|')[1]) -eq 'True' })
if ($vis.Count -eq 0) { 'sin ventana visible; no se prueba el cursor'; exit 1 }
$f = $vis[0].Split('|')
$L = [int]$f[4]; $T = [int]$f[5]; $R = [int]$f[6]; $B = [int]$f[7]
$cx = [int](($L + $R) / 2); $cy = [int](($T + $B) / 2)
$ant = [JozWin]::Cursor()

"=== cursor al centro ($cx,$cy) 400 ms ==="
[JozWin]::Move($cx, $cy) | Out-Null
Start-Sleep -Milliseconds 400
[JozWin]::Attr($procId) | ForEach-Object { $_ }

"=== cursor 60 px mas abajo 400 ms ==="
[JozWin]::Move($cx, $cy + 60) | Out-Null
Start-Sleep -Milliseconds 400
[JozWin]::Attr($procId) | ForEach-Object { $_ }

"=== cursor de vuelta a $ant ==="
$xy = $ant.Split(',')
[JozWin]::Move([int]$xy[0], [int]$xy[1]) | Out-Null
Start-Sleep -Milliseconds 200

"=== procesos ==="
Get-Process -Name 'CompanionPets','msedgewebview2' -ErrorAction SilentlyContinue | Select-Object Id, Name, @{N='MB';E={[math]::Round($_.WorkingSet64/1MB,1)}} | Sort-Object Name | Format-Table -AutoSize
```
