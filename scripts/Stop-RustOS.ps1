# Stop-RustOS.ps1 - closes running RustOS processes and shows what is left. ASCII only.
$names = @('rustos_hotkey','rustos_center','rustos_boost','rustos_diag','rustos_games','rustos_clean','rustos_tweaks','rustos_startup','rustos_pagefile','rust_win_shell')
foreach ($n in $names) {
    $p = Get-Process -Name $n -ErrorAction SilentlyContinue
    foreach ($x in $p) {
        Write-Host ("Found: {0} pid={1} path={2}" -f $x.Name, $x.Id, $x.Path)
        try { $x.Kill(); $x.WaitForExit(5000) | Out-Null; Write-Host '  killed' } catch { Write-Host ('  FAILED: ' + $_.Exception.Message) -ForegroundColor Red }
    }
}
$left = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'rustos*' -or $_.Name -eq 'rust_win_shell' }
if ($left) { Write-Host 'Still running:' -ForegroundColor Red; $left | Format-Table Name, Id, Path -AutoSize } else { Write-Host 'No RustOS processes running. You can run Stage-RustOS.ps1 now.' -ForegroundColor Green }
