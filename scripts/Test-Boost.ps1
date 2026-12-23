# Test-Boost.ps1 - self-checking test of rustos_boost on/off. ASCII only on purpose.
# What it touches (all restored at the end, even if something fails):
#   - priority of 2 dummy ping.exe processes that the script starts itself
#   - service WSearch (Windows Search): stopped, then started again if it was running
#   - active power plan: switched to High performance, then back
# It does NOT touch your browser or your games. Run as Administrator:
#   powershell -ExecutionPolicy Bypass -File .\Test-Boost.ps1
param([string]$Bin = '')

$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { Write-Host 'ERROR: run PowerShell as Administrator.' -ForegroundColor Red; exit 1 }

$candidates = @()
if (-not [string]::IsNullOrWhiteSpace($Bin)) { $candidates += $Bin }
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here) -and $MyInvocation.MyCommand.Path) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
if (-not [string]::IsNullOrWhiteSpace($here)) { $candidates += (Join-Path (Split-Path -Parent $here) 'target\release') }
$candidates += @('C:\src\rustos\target\release', (Join-Path (Get-Location).Path 'target\release'), (Get-Location).Path)
$Bin = ''
foreach ($c in $candidates) { if ($c -and (Test-Path -LiteralPath (Join-Path $c 'rustos_boost.exe'))) { $Bin = $c; break } }
if ([string]::IsNullOrWhiteSpace($Bin)) { Write-Host 'ERROR: rustos_boost.exe not found. Build first.' -ForegroundColor Red; exit 1 }
$boost = Join-Path $Bin 'rustos_boost.exe'

$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-boost-report.txt'
"Boost test $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($line) { Write-Host $line; Add-Content -LiteralPath $report -Value $line -Encoding UTF8 }

$cfgDir = Join-Path $env:LOCALAPPDATA 'RustOS'
$cfgPath = Join-Path $cfgDir 'boost.cfg'
$cfgBackup = Join-Path $cfgDir 'boost.cfg.testbackup'
$highPerf = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'

function Get-Scheme {
    $t = (& powercfg.exe /getactivescheme) -join ' '
    if ($t -match '[0-9a-fA-F]{8}-([0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}') { return $Matches[0].ToLower() }
    return ''
}
function Get-Prio($procs) {
    $r = @()
    foreach ($p in $procs) { try { $r += ([string](Get-Process -Id $p.Id -ErrorAction Stop).PriorityClass) } catch { $r += 'gone' } }
    return ($r -join ',')
}
function Get-WS { $s = Get-Service -Name WSearch -ErrorAction SilentlyContinue; if ($s) { return [string]$s.Status } else { return 'absent' } }
function Run-Boost([string[]]$a) {
    Emit ('> rustos_boost ' + ($a -join ' '))
    $lines = & $boost @a 2>&1 | ForEach-Object { "$_" }
    foreach ($l in $lines) { Emit ('   ' + $l) }
}
$results = @()
function Check($name, $ok, $detail) {
    $mark = 'FAIL'; if ($ok -eq $true) { $mark = 'PASS' } elseif ($ok -eq 'na') { $mark = 'N/A ' }
    Emit ('[{0}] {1} {2}' -f $mark, $name, $detail)
    $script:results += $mark
}

$dummies = @()
try {
    # Test config: only our dummy processes and WSearch. Existing user config is backed up.
    New-Item -ItemType Directory -Force -Path $cfgDir | Out-Null
    if (Test-Path -LiteralPath $cfgPath) { Copy-Item -LiteralPath $cfgPath -Destination $cfgBackup -Force }
    Set-Content -LiteralPath $cfgPath -Encoding UTF8 -Value @('social.throttle=ping.exe', 'social.protect=', 'social.close=', 'social.stop_services=WSearch', 'social.eco=true', 'social.power=true')

    for ($i = 0; $i -lt 2; $i++) {
        $dummies += Start-Process -FilePath 'ping.exe' -ArgumentList @('-t', '127.0.0.1') -WindowStyle Hidden -PassThru
    }
    Start-Sleep -Seconds 1
    # Dummies inherit the priority of this PowerShell (it may be Idle), so set Normal explicitly.
    foreach ($d in $dummies) { try { $d.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Normal } catch {} }

    $prioBefore = Get-Prio $dummies; $wsBefore = Get-WS; $schemeBefore = Get-Scheme
    Emit ("BEFORE: dummy priority=[{0}] WSearch={1} power={2}" -f $prioBefore, $wsBefore, $schemeBefore)

    Run-Boost @('on', '--mode', 'social', '--game', 'testgame.exe')
    Start-Sleep -Seconds 2
    $prioOn = Get-Prio $dummies; $wsOn = Get-WS; $schemeOn = Get-Scheme
    Emit ("AFTER ON: dummy priority=[{0}] WSearch={1} power={2}" -f $prioOn, $wsOn, $schemeOn)

    Run-Boost @('status')
    Run-Boost @('off')
    Start-Sleep -Seconds 3
    $prioOff = Get-Prio $dummies; $wsOff = Get-WS; $schemeOff = Get-Scheme
    Emit ("AFTER OFF: dummy priority=[{0}] WSearch={1} power={2}" -f $prioOff, $wsOff, $schemeOff)
    Run-Boost @('status')

    Emit ''
    Check 'ON: dummy processes got BelowNormal' (($prioOn -split ',' | Where-Object { $_ -ne 'BelowNormal' }).Count -eq 0) "($prioOn)"
    if ($wsBefore -eq 'Running') { Check 'ON: WSearch stopped' ($wsOn -eq 'Stopped') "($wsOn)" } else { Check 'ON: WSearch stopped' 'na' "(was $wsBefore before, nothing to stop)" }
    Check 'ON: High performance power plan active' ($schemeOn -eq $highPerf) "($schemeOn)"
    Check 'OFF: dummy priority restored' ($prioOff -eq $prioBefore) "($prioBefore -> $prioOff)"
    if ($wsBefore -eq 'Running') { Check 'OFF: WSearch running again' ($wsOff -eq 'Running') "($wsOff)" } else { Check 'OFF: WSearch running again' 'na' "(was $wsBefore)" }
    Check 'OFF: power plan restored' ($schemeOff -eq $schemeBefore) "($schemeBefore -> $schemeOff)"
}
finally {
    # Safety net: always undo and clean up.
    Emit ''
    Emit 'Cleanup: recover (safety net), stop dummies, restore config.'
    & $boost recover 2>&1 | ForEach-Object { Emit ('   ' + "$_") }
    foreach ($d in $dummies) { try { Stop-Process -Id $d.Id -Force -ErrorAction SilentlyContinue } catch {} }
    if (Test-Path -LiteralPath $cfgBackup) { Move-Item -LiteralPath $cfgBackup -Destination $cfgPath -Force } else { Remove-Item -LiteralPath $cfgPath -Force -ErrorAction SilentlyContinue }
    $final = Get-WS
    Emit ("Final state: WSearch={0} power={1}" -f $final, (Get-Scheme))
}

$fails = @($results | Where-Object { $_ -eq 'FAIL' }).Count
Emit ''
Emit ("RESULT: {0} checks, {1} failed" -f $results.Count, $fails)
Emit "Send me: $report"
