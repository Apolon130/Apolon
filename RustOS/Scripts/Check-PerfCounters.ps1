# Check-PerfCounters.ps1 - READ ONLY. ASCII only on purpose.
# Finds out why the Windows performance counters (Memory, PhysicalDisk) are not available.
#   powershell -ExecutionPolicy Bypass -File Check-PerfCounters.ps1
# Writes RustOS-perf-report.txt to the Desktop. Changes nothing.
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-perf-report.txt'
"Perf counters check $(Get-Date)" | Out-File $report -Encoding utf8
function Log($t) { Write-Host $t; $t | Out-File $report -Append -Encoding utf8 }

Log ('OS: ' + (Get-CimInstance Win32_OperatingSystem).Caption + ' build ' + (Get-CimInstance Win32_OperatingSystem).BuildNumber)
Log ('UI culture: ' + (Get-UICulture).Name + ' | system locale: ' + (Get-WinSystemLocale).Name)

Log ''
Log '--- Services\Perf* "Disable Performance Counters" (1 = counters switched off) ---'
foreach ($svc in 'PerfOS', 'PerfDisk', 'PerfProc', 'PerfNet', 'Tcpip') {
    $k = "HKLM:\SYSTEM\CurrentControlSet\Services\$svc\Performance"
    if (Test-Path $k) {
        $p = Get-ItemProperty $k
        $dis = $p.'Disable Performance Counters'
        if ($null -eq $dis) { $dis = '(not set)' }
        Log ("{0}: Disable={1} Library={2} FirstCounter={3}" -f $svc, $dis, $p.Library, $p.'First Counter')
    } else {
        Log ("{0}: key missing" -f $svc)
    }
}

Log ''
Log '--- Perflib string tables ---'
$base = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib'
foreach ($lang in '009', 'CurrentLanguage') {
    $k = Join-Path $base $lang
    if (Test-Path $k) {
        $p = Get-ItemProperty $k
        $n = 0; if ($p.Counter) { $n = @($p.Counter).Count }
        Log ("{0}: Counter entries={1}" -f $lang, $n)
    } else {
        Log ("{0}: key missing" -f $lang)
    }
}
$pl = Get-ItemProperty $base
Log ('Last Counter=' + $pl.'Last Counter' + ' Last Help=' + $pl.'Last Help')

Log ''
Log '--- Counter sets visible to PowerShell (names are localized) ---'
try {
    $sets = Get-Counter -ListSet * -ErrorAction Stop | Select-Object -ExpandProperty CounterSetName
    Log ('count: ' + @($sets).Count)
    Log ($sets -join '; ')
} catch {
    Log ('Get-Counter -ListSet failed: ' + $_.Exception.Message)
}

Log ''
Log '--- typeperf test (English path; may fail on localized systems, that is useful too) ---'
foreach ($c in '\Memory\Available MBytes', '\PhysicalDisk(_Total)\Avg. Disk sec/Transfer', '\Processor(_Total)\% Processor Time') {
    Log ("> typeperf `"$c`" -sc 1")
    & typeperf.exe $c -sc 1 2>&1 | ForEach-Object { Log ("   " + $_) }
}

Log ''
Log "Done. Send me: $report"
