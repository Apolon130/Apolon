# Check-Build.ps1 - ASCII only on purpose. Run from the repo root:
#   powershell -ExecutionPolicy Bypass -File scripts\Check-Build.ps1
$ErrorActionPreference = 'Continue'
Set-Location (Split-Path -Parent $PSScriptRoot)
$log = Join-Path (Get-Location).Path 'build-report.txt'
"RustOS build check $(Get-Date)" | Out-File $log -Encoding utf8
function Step($name, $cargoArgs) {
    Write-Host "=== $name ===" -ForegroundColor Cyan
    "=== $name ===" | Out-File $log -Append -Encoding utf8
    $out = & cargo @cargoArgs 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    $out | Out-File $log -Append -Encoding utf8
    $out | Select-Object -Last 15 | ForEach-Object { Write-Host $_ }
    "exit code: $code" | Out-File $log -Append -Encoding utf8
    Write-Host "exit code: $code"
    return $code
}
$c1 = Step 'cargo --version' @('--version')
$c2 = Step 'test rustos-init' @('test','-p','rustos-init')
$c3 = Step 'build release' @('build','--release','--bins')
Write-Host ''
Write-Host "Report saved: $log" -ForegroundColor Yellow
Write-Host 'Send me that file (build-report.txt).' -ForegroundColor Yellow
