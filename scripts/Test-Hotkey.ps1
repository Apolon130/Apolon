# Test-Hotkey.ps1 - proves the global BOOST hotkey really works. ASCII only.
# It presses Ctrl+Alt+G itself (synthetic keys), then checks that BOOST turned on, presses again and
# checks that BOOST turned off. Default hotkey only (edit hotkey.cfg back to default or pass -Vk).
#   powershell -ExecutionPolicy Bypass -File .\Test-Hotkey.ps1 -Bin C:\RustOS
param([string]$Bin = 'C:\RustOS')

$ErrorActionPreference = 'Continue'
$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-hotkey-report.txt'
"Hotkey test $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($l) { Write-Host $l; Add-Content -LiteralPath $report -Value $l -Encoding UTF8 }
$script:fails = 0
function Check($n, $ok) { if ($ok) { Emit "[PASS] $n" } else { Emit "[FAIL] $n"; $script:fails++ } }

$hk = Join-Path $Bin 'rustos_hotkey.exe'
$bo = Join-Path $Bin 'rustos_boost.exe'
if (-not (Test-Path -LiteralPath $hk) -or -not (Test-Path -LiteralPath $bo)) {
    Write-Host "ERROR: rustos_hotkey.exe / rustos_boost.exe not found in $Bin" -ForegroundColor Red; exit 1
}
$userDir = Join-Path $env:LOCALAPPDATA 'RustOS'
$cfg = Join-Path $userDir 'hotkey.cfg'
if (Test-Path -LiteralPath $cfg) { Emit "NOTE: custom $cfg exists; the test assumes the default Ctrl+Alt+G. Rename it for the test if it fails." }
$state = Join-Path $userDir 'boost-state.txt'
function IsOn { if (-not (Test-Path -LiteralPath $state)) { return $false }; return [bool](Select-String -LiteralPath $state -Pattern '^\s*active=1' -Quiet) }

Add-Type -Namespace W -Name K -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, System.UIntPtr extra);'
function PressCtrlAltG {
    [W.K]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero)   # Ctrl down
    [W.K]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero)   # Alt down
    [W.K]::keybd_event(0x47, 0, 0, [UIntPtr]::Zero)   # G down
    Start-Sleep -Milliseconds 80
    [W.K]::keybd_event(0x47, 0, 2, [UIntPtr]::Zero)   # G up
    [W.K]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
    [W.K]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
}
function WaitFor($wantOn, $sec) {
    $end = (Get-Date).AddSeconds($sec)
    while ((Get-Date) -lt $end) { if ((IsOn) -eq $wantOn) { return $true }; Start-Sleep -Milliseconds 400 }
    return $false
}

# Start from a known state: BOOST off, hotkey process running.
& $bo recover | Out-Null
& $bo off | Out-Null
Check 'start: BOOST is off' (-not (IsOn))

$running = Get-Process -Name rustos_hotkey -ErrorAction SilentlyContinue
if (-not $running) { Start-Process -FilePath $hk -WindowStyle Hidden; Start-Sleep -Seconds 2 }
Check 'rustos_hotkey process is running' ([bool](Get-Process -Name rustos_hotkey -ErrorAction SilentlyContinue))

Emit 'pressing Ctrl+Alt+G (expect an info sound)...'
PressCtrlAltG
Check 'hotkey #1 turned BOOST ON (within 20 s)' (WaitFor $true 20)
Start-Sleep -Seconds 2

Emit 'pressing Ctrl+Alt+G again (expect a normal sound)...'
PressCtrlAltG
Check 'hotkey #2 turned BOOST OFF (within 20 s)' (WaitFor $false 20)

$log = Join-Path $userDir 'hotkey.log'
if (Test-Path -LiteralPath $log) { Emit '--- hotkey.log (last 8 lines) ---'; Get-Content -LiteralPath $log -Tail 8 | ForEach-Object { Emit $_ } }

# Safety: never leave BOOST on.
& $bo recover | Out-Null
& $bo off | Out-Null
Emit ''
if ($script:fails -eq 0) { Emit 'RESULT: hotkey works.' } else { Emit "RESULT: $($script:fails) check(s) FAILED. See hotkey.log above." }
Emit "Send me: $report"
