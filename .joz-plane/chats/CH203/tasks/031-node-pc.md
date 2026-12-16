---
node: pc
cwd: "C:\\Users\\jorge\\Documents\\PJ\\companion-pets"
kind: shell
timeout: 900
origen: chat
---

# 031: node-pc

```powershell
$ErrorActionPreference = 'Continue'
"=== host ==="
whoami; $env:COMPUTERNAME

"=== CI\Policy (VerifiedAndReputablePolicyState: 0 off, 1 enforcement, 2 evaluation) ==="
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy' -ErrorAction SilentlyContinue | Format-List

"=== CI\Protected ==="
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Protected' -ErrorAction SilentlyContinue | Format-List

"=== CiTool --list-policies ==="
& "$env:SystemRoot\System32\CiTool.exe" --list-policies 2>&1 | Out-String

"=== DeviceGuard (code integrity enforcement) ==="
Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard -ErrorAction SilentlyContinue |
  Select-Object SecurityServicesRunning, SecurityServicesConfigured, CodeIntegrityPolicyEnforcementStatus, UsermodeCodeIntegrityPolicyEnforcementStatus | Format-List

"=== eventos CodeIntegrity que mencionen el build de serde ==="
Get-WinEvent -LogName 'Microsoft-Windows-CodeIntegrity/Operational' -MaxEvents 80 -ErrorAction SilentlyContinue |
  Where-Object { $_.Message -match 'serde|build_script|4551|blocked|bloque|Smart App' } |
  Select-Object TimeCreated, Id, LevelDisplayName, Message | Format-List

"=== últimos 10 eventos CodeIntegrity ==="
Get-WinEvent -LogName 'Microsoft-Windows-CodeIntegrity/Operational' -MaxEvents 10 -ErrorAction SilentlyContinue |
  Format-Table TimeCreated, Id, LevelDisplayName -AutoSize | Out-String
```
