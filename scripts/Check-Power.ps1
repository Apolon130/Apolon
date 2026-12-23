# Check-Power.ps1 - shows what happens when the power plan is switched. ASCII only on purpose.
# Safe: it remembers your active plan and ALWAYS switches back to it at the end.
#   powershell -ExecutionPolicy Bypass -File .\Check-Power.ps1
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-power-report.txt'
"Power plan check $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($line) { Write-Host $line; Add-Content -LiteralPath $report -Value $line -Encoding UTF8 }
function Get-Scheme {
    $t = (& powercfg.exe /getactivescheme) -join ' '
    if ($t -match '[0-9a-fA-F]{8}-([0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}') { return $Matches[0].ToLower() }
    return '?'
}

$highPerf = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'
$original = Get-Scheme
Emit "Active plan now: $original"
Emit ''
Emit '--- powercfg /list ---'
& powercfg.exe /list 2>&1 | ForEach-Object { Emit ("$_") }
Emit ''
Emit '--- powercfg /getactivescheme (raw) ---'
& powercfg.exe /getactivescheme 2>&1 | ForEach-Object { Emit ("$_") }
Emit ''
Emit "--- try: powercfg /setactive $highPerf ---"
try {
    $out = & powercfg.exe /setactive $highPerf 2>&1 | ForEach-Object { "$_" }
    Emit ('exit code: ' + $LASTEXITCODE)
    foreach ($l in $out) { Emit ('output: ' + $l) }
    foreach ($delay in 0, 1, 3) {
        Start-Sleep -Seconds $delay
        Emit ("active after {0} more s: {1}" -f $delay, (Get-Scheme))
    }
}
finally {
    & powercfg.exe /setactive $original 2>&1 | Out-Null
    Emit ('Restored. Active plan: ' + (Get-Scheme) + ' (should be ' + $original + ')')
}
Emit ''
Emit "Send me: $report"
