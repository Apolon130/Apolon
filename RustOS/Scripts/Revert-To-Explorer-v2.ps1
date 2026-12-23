#Requires -Version 5.1
param(
    [switch]$RestartShellProcesses,
    [switch]$CleanBoostFlag
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$winlogonPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
Set-ItemProperty -Path $winlogonPath -Name 'Shell' -Value 'explorer.exe'
Write-Host 'Winlogon\Shell = explorer.exe' -ForegroundColor Green

if ($CleanBoostFlag) {
    Remove-Item -Path 'C:\RustOS\game_boost_finished.flag' -Force -ErrorAction SilentlyContinue
}
if ($RestartShellProcesses) {
    Get-Process -Name 'rustos_init', 'rust_win_shell', 'rust_game_boost' -ErrorAction SilentlyContinue | Stop-Process -Force
    if (-not (Get-Process -Name explorer -ErrorAction SilentlyContinue)) {
        Start-Process -FilePath 'explorer.exe'
    }
}
Write-Host 'Готово. Зміна Shell діє з наступного входу в систему.' -ForegroundColor Cyan
