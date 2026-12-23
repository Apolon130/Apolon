#Requires -Version 5.1
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Continue'

$fail = 0
function Check($name, [bool]$ok) {
    if ($ok) { Write-Host "[OK]   $name" -ForegroundColor Green }
    else { Write-Host "[FAIL] $name" -ForegroundColor Red; $script:fail++ }
}

Check 'rust_win_shell.exe' (Test-Path 'C:\RustOS\rust_win_shell.exe')
Check 'rust_game_boost.exe' (Test-Path 'C:\RustOS\rust_game_boost.exe')
Check 'config.json' (Test-Path 'C:\RustOS\config.json')
Check 'widgets.json' (Test-Path 'C:\RustOS\widgets.json')
Check 'fonts\ui.ttf (необов''язково)' (Test-Path 'C:\RustOS\fonts\ui.ttf')
Check 'Apps\' (Test-Path 'C:\RustOS\Apps')
$shell = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon' -Name Shell -ErrorAction SilentlyContinue).Shell
Write-Host "Winlogon\Shell = $shell"
Check 'Shell вказує на RustWinShell, rustos_init або Explorer' ($shell -in @('C:\RustOS\rust_win_shell.exe', 'C:\RustOS\rustos_init.exe', 'explorer.exe'))
Check 'rustos_init.exe (наглядач, рекомендовано)' (Test-Path 'C:\RustOS\rustos_init.exe')
$log = 'C:\RustOS\Scripts\ntlite-postsetup.log'
Check 'Лог пост-інсталяції існує' (Test-Path $log)
if (Test-Path $log) { Get-Content $log -Tail 10 }
if ($fail -gt 0) { Write-Warning "Невдалих перевірок: $fail"; exit 1 }
