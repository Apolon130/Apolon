#Requires -Version 5.1
param(
    [string]$PayloadRoot = '',
    [string]$LibraryDir = '',
    [string]$LibraryInstallerFile = '',
    [string]$LibraryInstallerArgs = '',
    [switch]$SetWinlogonShell
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Write-Host '=== RustWinShell NTLite Runner (PowerShell) ===' -ForegroundColor Cyan

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if ([string]::IsNullOrWhiteSpace($scriptDir)) {
    $scriptDir = (Get-Location).Path
}

$targetPs1 = Join-Path -Path $scriptDir -ChildPath 'Invoke-RustOS-NTLite-PostSetup.ps1'
if (-not (Test-Path -Path $targetPs1 -PathType Leaf)) {
    $targetPs1 = 'C:\RustOS\Scripts\Invoke-RustOS-NTLite-PostSetup.ps1'
}
if (-not (Test-Path -Path $targetPs1 -PathType Leaf)) {
    throw "Не знайдено Invoke-RustOS-NTLite-PostSetup.ps1."
}

$invokeParams = @{}
if (-not [string]::IsNullOrWhiteSpace($PayloadRoot)) {
    $invokeParams['PayloadRoot'] = $PayloadRoot
}
if (-not [string]::IsNullOrWhiteSpace($LibraryDir)) {
    $invokeParams['LibraryDir'] = $LibraryDir
}
if (-not [string]::IsNullOrWhiteSpace($LibraryInstallerFile)) {
    $invokeParams['LibraryInstallerFile'] = $LibraryInstallerFile
}
if (-not [string]::IsNullOrWhiteSpace($LibraryInstallerArgs)) {
    $invokeParams['LibraryInstallerArgs'] = $LibraryInstallerArgs
}
if ($SetWinlogonShell) {
    $invokeParams['SetWinlogonShell'] = $true
}

& $targetPs1 @invokeParams
