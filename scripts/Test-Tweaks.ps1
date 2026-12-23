# Test-Tweaks.ps1 - checks that rustos_tweaks apply + revert restore the registry exactly. ASCII only.
# Default: only per-user (HKCU) groups safe,ui,input; no admin needed.
# -IncludeSystem also tests machine-wide (HKLM) tweaks; run as Administrator then.
#   powershell -ExecutionPolicy Bypass -File .\Test-Tweaks.ps1
#   powershell -ExecutionPolicy Bypass -File .\Test-Tweaks.ps1 -IncludeSystem
param([switch]$IncludeSystem, [string]$Bin = '')

$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$candidates = @()
if (-not [string]::IsNullOrWhiteSpace($Bin)) { $candidates += $Bin }
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here) -and $MyInvocation.MyCommand.Path) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
if (-not [string]::IsNullOrWhiteSpace($here)) { $candidates += (Join-Path (Split-Path -Parent $here) 'target\release') }
$candidates += @('C:\src\rustos\target\release', (Join-Path (Get-Location).Path 'target\release'), (Get-Location).Path)
$Bin = ''
foreach ($c in $candidates) { if ($c -and (Test-Path -LiteralPath (Join-Path $c 'rustos_tweaks.exe'))) { $Bin = $c; break } }
if ([string]::IsNullOrWhiteSpace($Bin)) { Write-Host 'ERROR: rustos_tweaks.exe not found. Build first (Check-Build.ps1).' -ForegroundColor Red; exit 1 }
$tw = Join-Path $Bin 'rustos_tweaks.exe'

$groups = 'safe,ui,input'
if ($IncludeSystem) {
    $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $isAdmin) { Write-Host 'ERROR: -IncludeSystem needs Administrator.' -ForegroundColor Red; exit 1 }
    $groups = 'safe,ui,input,system'
}

$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-tweaks-test-report.txt'
"Tweaks test $(Get-Date) groups=$groups" | Out-File $report -Encoding utf8
function Emit($line) { Write-Host $line; Add-Content -LiteralPath $report -Value $line -Encoding UTF8 }
$script:fails = 0
function Check($name, $ok) { if ($ok) { Emit "[PASS] $name" } else { Emit "[FAIL] $name"; $script:fails++ } }

# plan prints current values; that is our snapshot of the registry.
function Snap { (& $tw plan --groups $groups) -join "`n" }

$journal = Join-Path $env:LOCALAPPDATA 'RustOS\tweaks-journal.txt'
if (Test-Path -LiteralPath $journal) { Emit "NOTE: an earlier journal exists ($journal); reverting it first."; & $tw revert | Out-Null }

$before = Snap
Emit '--- before ---'; Emit $before

Emit '--- apply ---'
$applyOut = (& $tw apply --groups $groups) -join "`n"
Emit $applyOut
Check 'apply exit code 0' ($LASTEXITCODE -eq 0)

$during = Snap
Emit '--- after apply (current value must equal target) ---'; Emit $during
$pending = 0; $seen = 0
foreach ($ln in ($during -split "`n")) {
    if ($ln -match '^.*: ([^:]*?) -> (.*)$') { $seen++; if ($Matches[1].Trim() -ne $Matches[2].Trim()) { $pending++ } }
}
Check "after apply nothing pending ($seen tweaks, $pending still differ)" ($seen -gt 0 -and $pending -eq 0)

Emit '--- status ---'
Emit ((& $tw status) -join "`n")

Emit '--- revert ---'
Emit ((& $tw revert) -join "`n")
Check 'revert exit code 0' ($LASTEXITCODE -eq 0)

$after = Snap
Check 'registry after revert is IDENTICAL to before' ($before -eq $after)
if ($before -ne $after) { Emit '--- after revert ---'; Emit $after }

Emit ''
if ($script:fails -eq 0) { Emit 'RESULT: all checks passed.' } else { Emit "RESULT: $($script:fails) check(s) FAILED." }
Emit "Send me: $report"
