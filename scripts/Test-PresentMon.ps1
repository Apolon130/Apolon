# Test-PresentMon.ps1 - checks that PresentMon can run on this PC. ASCII only. Run as Administrator.
#   powershell -ExecutionPolicy Bypass -File .\Test-PresentMon.ps1
param([string]$Tools = 'C:\RustOS\tools')

$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-presentmon-report.txt'
"PresentMon check $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($l) { Write-Host $l; Add-Content -LiteralPath $report -Value $l -Encoding UTF8 }

$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Emit ("Administrator: " + $admin)
Emit ("Folder: " + $Tools + " exists: " + (Test-Path -LiteralPath $Tools))
$files = @(Get-ChildItem -LiteralPath $Tools -Filter 'PresentMon*' -ErrorAction SilentlyContinue)
if ($files.Count -eq 0) { Emit 'NO PresentMon file in the folder. Run Install-PresentMon.ps1 or download the console exe manually.'; Emit "Send me: $report"; exit 1 }
foreach ($f in $files) { Emit ("Found: " + $f.Name + "  " + [math]::Round($f.Length / 1MB, 1) + " MB") }
$exe = ($files | Where-Object { $_.Extension -eq '.exe' } | Select-Object -First 1)
if (-not $exe) { Emit 'No .exe among the files (maybe an installer .msi or a zip was downloaded).'; Emit "Send me: $report"; exit 1 }
$exePath = $exe.FullName
Unblock-File -LiteralPath $exePath -ErrorAction SilentlyContinue

$tmp = Join-Path $env:TEMP 'rustos-pm-test'
New-Item -ItemType Directory -Path $tmp -Force | Out-Null
$styles = @(
    @('--output_file', (Join-Path $tmp 'v2.csv'), '--timed', '6', '--terminate_after_timed', '--stop_existing_session', '--no_console_stats'),
    @('-output_file', (Join-Path $tmp 'v1.csv'), '-timed', '6', '-terminate_after_timed', '-stop_existing_session')
)
$i = 0
foreach ($a in $styles) {
    $i++
    Emit ''
    Emit ("--- try $i : " + ($a -join ' '))
    $so = Join-Path $tmp "out$i.txt"; $se = Join-Path $tmp "err$i.txt"
    $p = Start-Process -FilePath $exePath -ArgumentList $a -NoNewWindow -PassThru -RedirectStandardOutput $so -RedirectStandardError $se
    if (-not $p.WaitForExit(30000)) { try { $p.Kill() } catch {}; Emit 'timeout (30 s), killed' } else { Emit ("exit code: " + $p.ExitCode) }
    foreach ($f in @($so, $se)) {
        if (Test-Path -LiteralPath $f) { $t = Get-Content -LiteralPath $f -TotalCount 8 -ErrorAction SilentlyContinue; if ($t) { Emit ("  [" + (Split-Path $f -Leaf) + "]"); $t | ForEach-Object { Emit ("    " + $_) } } }
    }
    $csv = $a[1]
    if (Test-Path -LiteralPath $csv) {
        $lines = @(Get-Content -LiteralPath $csv -ErrorAction SilentlyContinue)
        Emit ("csv lines: " + $lines.Count)
        if ($lines.Count -gt 0) { Emit ("csv header: " + $lines[0]) }
        if ($lines.Count -gt 1) { Emit 'RESULT: PresentMon WORKS with this style.'; break }
    } else { Emit 'csv not created' }
}
Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
Emit ''
Emit "Send me: $report"
