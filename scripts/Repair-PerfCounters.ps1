<#
 Repair-PerfCounters.ps1 - відновлення лічильників продуктивності Windows (Memory, PhysicalDisk тощо).
 Запускати ВІД ІМЕНІ АДМІНІСТРАТОРА. Спершу показує план і чекає Enter.
 Що робить:
   1. Зберігає копію гілки реєстру Perflib на робочий стіл (reg export).
   2. Показує, чи не вимкнено лічильники ключем "Disable Performance Counters" і, якщо так, ставить 0.
   3. lodctr /R: перебудовує таблицю лічильників із резервної копії Windows.
   4. winmgmt /resyncperf: синхронізує WMI.
   5. Перевіряє: typeperf -q Memory.
 Відкат: двічі клацнути збережений .reg-файл (повертає гілку Perflib). Перезавантаження після ремонту бажане.
#>
$ErrorActionPreference = 'Continue'
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) { Write-Host "Потрібні права адміністратора: клацніть PowerShell правою кнопкою -> Запуск від імені адміністратора." -ForegroundColor Red; exit 1 }

$desk = [Environment]::GetFolderPath('Desktop')
$log = Join-Path $desk ("PerfRepair-{0}.txt" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
Start-Transcript -Path $log | Out-Null

Write-Host "=== ПЛАН ===" -ForegroundColor Cyan
Write-Host "1) копія гілки Perflib на робочий стіл; 2) перевірка/зняття Disable Performance Counters; 3) lodctr /R; 4) winmgmt /resyncperf; 5) перевірка."
Read-Host "Натисніть Enter, щоб почати (Ctrl+C: скасувати)"

$bak = Join-Path $desk ("Perflib-backup-{0}.reg" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
reg export "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib" $bak /y | Out-Null
Write-Host "Копія: $bak"

Write-Host "`n--- Чи вимкнені лічильники ---"
foreach ($svc in 'PerfOS', 'PerfDisk', 'PerfProc', 'PerfNet', 'Tcpip') {
  $k = "HKLM:\SYSTEM\CurrentControlSet\Services\$svc\Performance"
  $v = (Get-ItemProperty $k -ErrorAction SilentlyContinue).'Disable Performance Counters'
  if ($v -eq 1) {
    Write-Host "$svc : вимкнено (1) -> ставлю 0"
    Set-ItemProperty -Path $k -Name 'Disable Performance Counters' -Value 0
  } else { Write-Host "$svc : ок ($v)" }
}

Write-Host "`n--- lodctr /R ---"
& "$env:SystemRoot\System32\lodctr.exe" /R
Write-Host "`n--- winmgmt /resyncperf ---"
& "$env:SystemRoot\System32\wbem\winmgmt.exe" /resyncperf
Write-Host "`n--- Перевірка ---"
$r = & "$env:SystemRoot\System32\typeperf.exe" -q Memory 2>&1 | Select-Object -First 6
$r | ForEach-Object { Write-Host $_ }
if (($r -join ' ') -match 'not found|не знайд') {
  Write-Host "`nЛічильники все ще недоступні. Перезавантажте ПК і запустіть перевірку ще раз; якщо не допоможе, виконайте 'sfc /scannow' і 'DISM /Online /Cleanup-Image /RestoreHealth'." -ForegroundColor Yellow
} else {
  Write-Host "`nЛічильники відновлено. Перезавантажте ПК для повного ефекту." -ForegroundColor Green
}
Stop-Transcript | Out-Null
Write-Host "Журнал: $log"
