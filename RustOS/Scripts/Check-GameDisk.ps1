<#
 Check-GameDisk.ps1 - тільки читає, нічого не змінює.
 Запустіть, коли гра працює. Береться 30 секунд вимірів (працює і з не англійською Windows).
 Результат: файл DiskCheck-<час>.txt на робочому столі.
#>
param([int]$Seconds = 30)
$ErrorActionPreference = 'SilentlyContinue'
$out = Join-Path ([Environment]::GetFolderPath('Desktop')) ("DiskCheck-{0}.txt" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
Start-Transcript -Path $out | Out-Null

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PdhQ {
  [StructLayout(LayoutKind.Explicit)] public struct FMT { [FieldOffset(0)] public uint Status; [FieldOffset(8)] public double D; }
  [DllImport("pdh.dll", CharSet=CharSet.Unicode)] public static extern uint PdhOpenQuery(string src, IntPtr user, out IntPtr q);
  [DllImport("pdh.dll", CharSet=CharSet.Unicode)] public static extern uint PdhAddEnglishCounter(IntPtr q, string path, IntPtr user, out IntPtr c);
  [DllImport("pdh.dll", CharSet=CharSet.Unicode)] public static extern uint PdhAddCounter(IntPtr q, string path, IntPtr user, out IntPtr c);
  [DllImport("pdh.dll", CharSet=CharSet.Unicode)] public static extern uint PdhLookupPerfNameByIndex(string machine, uint idx, System.Text.StringBuilder buf, ref uint size);
  [DllImport("pdh.dll")] public static extern uint PdhCollectQueryData(IntPtr q);
  [DllImport("pdh.dll")] public static extern uint PdhGetFormattedCounterValue(IntPtr c, uint fmt, out uint type, out FMT v);
  [DllImport("pdh.dll")] public static extern uint PdhCloseQuery(IntPtr q);
}
'@

Write-Host "=== Диски ==="
Get-PhysicalDisk | Select-Object FriendlyName, MediaType, BusType, @{n='GB';e={[int]($_.Size/1GB)}}, HealthStatus | Format-Table -AutoSize | Out-String | Write-Host
Write-Host "=== Файл підкачки ==="
Get-CimInstance Win32_PageFileUsage | Select-Object Name, AllocatedBaseSize, CurrentUsage, PeakUsage | Format-Table -AutoSize | Out-String | Write-Host
Write-Host "=== Служби ==="
Get-Service WSearch, SysMain | Select-Object Name, Status | Format-Table -AutoSize | Out-String | Write-Host

# Назви лічильників беремо за номерами (вони однакові в усіх мовах), тож англійські назви в системі не потрібні.
function LocName([uint32]$idx) {
  $sb = New-Object System.Text.StringBuilder 256; $sz = [uint32]256
  if ([PdhQ]::PdhLookupPerfNameByIndex($null, $idx, $sb, [ref]$sz) -eq 0) { $sb.ToString() } else { $null }
}
# obj, інстанс, лічильник (номери), множник, одиниця
$defs = [ordered]@{
  'Читання, затримка'  = @(234, '(_Total)', 1402, 1000, 'мс')
  'Запис, затримка'    = @(234, '(_Total)', 1404, 1000, 'мс')
  'Черга диска'        = @(234, '(_Total)', 198, 1, '')
  'Диск зайнятий'      = @(234, '(_Total)', 200, 1, '%')
  'Читання сторінок/с' = @(4, '', 822, 1, '')
  'Вільна пам''ять'    = @(4, '', 1382, 1, 'МБ')
}
$q = [IntPtr]::Zero
[void][PdhQ]::PdhOpenQuery($null, [IntPtr]::Zero, [ref]$q)
$handles = @{}
Write-Host "=== Лічильники ==="
foreach ($k in $defs.Keys) {
  $d = $defs[$k]
  $obj = LocName $d[0]; $cnt = LocName $d[2]
  if (-not $obj -or -not $cnt) { Write-Host ("{0}: назву за номером не знайдено" -f $k); continue }
  $path = "\$obj$($d[1])\$cnt"
  $c = [IntPtr]::Zero
  $rc = [PdhQ]::PdhAddCounter($q, $path, [IntPtr]::Zero, [ref]$c)
  if ($rc -eq 0) { $handles[$k] = $c; Write-Host ("{0,-22} -> {1}" -f $k, $path) } else { Write-Host ("{0,-22} НЕ додано: {1} (код {2})" -f $k, $path, $rc) }
}
$perf = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\009' -ErrorAction SilentlyContinue).Counter
Write-Host ("Англійська таблиця назв лічильників: {0}" -f $(if ($perf) { "є ($($perf.Count) рядків)" } else { "ВІДСУТНЯ (ймовірно, пошкоджена; допоможе lodctr /R від адміністратора)" }))
$vals = @{}; foreach ($k in $handles.Keys) { $vals[$k] = New-Object System.Collections.Generic.List[double] }

# Лічильники вводу-виводу процесів: різниця накопичених байтів за період.
function Get-ProcIo { $h=@{}; Get-CimInstance Win32_Process | ForEach-Object { $h[[string]$_.ProcessId] = @($_.Name, [double]$_.ReadTransferCount + [double]$_.WriteTransferCount) }; $h }
$io0 = Get-ProcIo
$t0 = Get-Date

Write-Host "=== Вимірювання $Seconds с (грайте як зазвичай) ==="
[void][PdhQ]::PdhCollectQueryData($q)
for ($i = 0; $i -lt $Seconds; $i++) {
  Start-Sleep -Seconds 1
  [void][PdhQ]::PdhCollectQueryData($q)
  foreach ($k in $handles.Keys) {
    $type = 0; $v = New-Object PdhQ+FMT
    if ([PdhQ]::PdhGetFormattedCounterValue($handles[$k], 0x200, [ref]$type, [ref]$v) -eq 0 -and $v.Status -eq 0) {
      $vals[$k].Add($v.D * $defs[$k][3])
    }
  }
}
$io1 = Get-ProcIo
$secs = ((Get-Date) - $t0).TotalSeconds
[void][PdhQ]::PdhCloseQuery($q)

foreach ($k in $defs.Keys) {
  if (-not $vals.ContainsKey($k) -or $vals[$k].Count -eq 0) { Write-Host ("{0,-22} немає даних" -f $k); continue }
  $a = $vals[$k].ToArray() | Sort-Object
  $avg = ($a | Measure-Object -Average).Average
  $p95 = $a[[Math]::Min($a.Count - 1, [int]($a.Count * 0.95))]
  Write-Host ("{0,-22} середнє {1,9:N1}   p95 {2,9:N1}   макс {3,9:N1} {4}" -f $k, $avg, $p95, $a[-1], $defs[$k][4])
}

Write-Host ""
Write-Host "=== Хто читає/пише найбільше (за $([int]$secs) с) ==="
$rows = foreach ($id in $io1.Keys) {
  if ($io0.ContainsKey($id)) {
    $d = $io1[$id][1] - $io0[$id][1]
    if ($d -gt 0) { [pscustomobject]@{ Процес = $io1[$id][0]; 'МБ за період' = [math]::Round($d / 1MB, 1); 'МБ/с' = [math]::Round($d / 1MB / $secs, 2) } }
  }
}
$rows | Group-Object Процес | ForEach-Object { [pscustomobject]@{ Процес = $_.Name; 'МБ за період' = ($_.Group | Measure-Object 'МБ за період' -Sum).Sum; 'МБ/с' = [math]::Round(($_.Group | Measure-Object 'МБ/с' -Sum).Sum, 2) } } |
  Sort-Object 'МБ за період' -Descending | Select-Object -First 8 | Format-Table -AutoSize | Out-String | Write-Host

Write-Host "=== Підозрілі фонові програми ==="
Get-Process processgovernor, bitsumsessionagent, MsMpEng, SearchIndexer, steam, steamwebhelper, OneDrive, rustyfiles |
  Group-Object Name | ForEach-Object { "{0} x{1}" -f $_.Name, $_.Count } | Write-Host

Stop-Transcript | Out-Null
Write-Host "`nГотово. Файл: $out"
