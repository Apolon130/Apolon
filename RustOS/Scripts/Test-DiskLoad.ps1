# Test-DiskLoad.ps1 - automatic check that rustos_diag really sees disk load.
# ASCII only on purpose. Writes up to 3 GB of temporary data in %TEMP% for ~12 seconds, then deletes it.
# Needs ~5 GB free space. No keys to press (do NOT press F9/F10). Run as Administrator:
#   powershell -ExecutionPolicy Bypass -File .\Test-DiskLoad.ps1
param([string]$Bin = '')

$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$candidates = @()
if (-not [string]::IsNullOrWhiteSpace($Bin)) { $candidates += $Bin }
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here) -and $MyInvocation.MyCommand.Path) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
if (-not [string]::IsNullOrWhiteSpace($here)) { $candidates += (Join-Path (Split-Path -Parent $here) 'target\release') }
$candidates += @('C:\src\rustos\target\release', (Join-Path (Get-Location).Path 'target\release'), (Get-Location).Path)
$Bin = ''
foreach ($c in $candidates) { if ($c -and (Test-Path -LiteralPath (Join-Path $c 'rustos_diag.exe'))) { $Bin = $c; break } }
if ([string]::IsNullOrWhiteSpace($Bin)) { Write-Host 'ERROR: rustos_diag.exe not found. Build first.' -ForegroundColor Red; exit 1 }
$diag = Join-Path $Bin 'rustos_diag.exe'

$tempDir = Join-Path $env:TEMP 'rustos_diskload'
New-Item -ItemType Directory -Force -Path $tempDir | Out-Null
$drive = (Get-Item $tempDir).PSDrive
if ($drive.Free -lt 5GB) { Write-Host ("ERROR: only {0:N1} GB free on {1}: (need 5 GB)." -f ($drive.Free / 1GB), $drive.Name) -ForegroundColor Red; exit 1 }

$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-diskload-report.txt'
"Disk load test $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($line) { Write-Host $line; Add-Content -LiteralPath $report -Value $line -Encoding UTF8 }

Write-Host 'Recording 24 s. Disk load runs from second 4, a freeze mark is added in the middle. Do not press any keys.' -ForegroundColor Yellow

# 1. Start the recorder as a separate process.
$outFile = Join-Path $tempDir 'diag-out.txt'
$errFile = Join-Path $tempDir 'diag-err.txt'
$rec = Start-Process -FilePath $diag -ArgumentList @('record', '--no-frames', '--seconds', '24') -NoNewWindow -PassThru -RedirectStandardOutput $outFile -RedirectStandardError $errFile
Start-Sleep -Seconds 4

# 2. Create disk load right here (no background jobs).
$loadPath = Join-Path $tempDir 'load.bin'
$written = 0L
$marked = $false
$sw = [Diagnostics.Stopwatch]::StartNew()
try {
    $buf = New-Object byte[] (4MB)
    (New-Object Random).NextBytes($buf)
    $fs = New-Object System.IO.FileStream($loadPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None, 4096, [System.IO.FileOptions]::WriteThrough)
    try {
        while ($sw.Elapsed.TotalSeconds -lt 12) {
            if ($fs.Length -ge 3GB) { $fs.SetLength(0); $fs.Position = 0 }
            $fs.Write($buf, 0, $buf.Length)
            $fs.Flush($true)
            $written += $buf.Length
            if (-not $marked -and $sw.Elapsed.TotalSeconds -ge 6) {
                & $diag mark | Out-Null
                $marked = $true
            }
        }
    } finally { $fs.Dispose() }
} catch {
    Emit ('LOAD ERROR: ' + $_.Exception.Message)
}
Emit ('Load: wrote {0:N0} MB in {1:N1} s ({2:N0} MB/s)' -f ($written / 1MB), $sw.Elapsed.TotalSeconds, (($written / 1MB) / [Math]::Max($sw.Elapsed.TotalSeconds, 0.1)))

# 3. Wait for the recorder and print what it says.
$rec.WaitForExit(40000) | Out-Null
Emit ''
foreach ($f in @($outFile, $errFile)) {
    if (Test-Path -LiteralPath $f) { Get-Content -LiteralPath $f -Encoding UTF8 | ForEach-Object { Emit $_ } }
}
Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue

Emit ''
Emit "Done. Send me: $report"
