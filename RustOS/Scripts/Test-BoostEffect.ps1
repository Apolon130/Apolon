# Test-BoostEffect.ps1 - measures whether BOOST makes a foreground program FASTER under CPU load. ASCII only.
# Method (no game needed): N background processes (one per logical core) burn CPU, a fixed amount of work
# is timed in a "foreground" process. Three conditions, 3 rounds each, median time:
#   A) no background load (best case)   B) load, BOOST off   C) load, BOOST on
# If BOOST works, C is clearly faster than B and close to A.
# Only CPU contention is tested (not GPU, disk, or a real game). Takes about 2-3 minutes.
#   powershell -ExecutionPolicy Bypass -File .\Test-BoostEffect.ps1 -Bin C:\RustOS
param([string]$Bin = 'C:\RustOS', [int]$Rounds = 3)

$ErrorActionPreference = 'Continue'
$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-boost-effect-report.txt'
"BOOST effect test $(Get-Date)" | Out-File $report -Encoding utf8
function Emit($l) { Write-Host $l; Add-Content -LiteralPath $report -Value $l -Encoding UTF8 }

$bo = Join-Path $Bin 'rustos_boost.exe'
if (-not (Test-Path -LiteralPath $bo)) { Write-Host "ERROR: $bo not found." -ForegroundColor Red; exit 1 }

$cores = [Environment]::ProcessorCount
$tmp = Join-Path $env:TEMP 'rustos-boost-effect'
New-Item -ItemType Directory -Path $tmp -Force | Out-Null
$ps = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
$bgExe = Join-Path $tmp 'ro_bg_load.exe'
$fgExe = Join-Path $tmp 'ro_fg_bench.exe'
Copy-Item -LiteralPath $ps -Destination $bgExe -Force
Copy-Item -LiteralPath $ps -Destination $fgExe -Force

# Fixed-work benchmark (single thread). Prints elapsed milliseconds to the file given.
$benchPs1 = Join-Path $tmp 'bench.ps1'
Set-Content -LiteralPath $benchPs1 -Encoding ASCII -Value @'
param([long]$Iter, [string]$Out)
$sw = [Diagnostics.Stopwatch]::StartNew()
$s = 0L
for ($i = 0; $i -lt $Iter; $i++) { $s += $i }
$sw.Stop()
Set-Content -LiteralPath $Out -Value ([int]$sw.ElapsedMilliseconds)
'@

function Median($a) { $s = @($a | Sort-Object); return $s[[int][math]::Floor(($s.Count - 1) / 2)] }

# Calibrate so that one run takes about 3 s on an idle machine.
$cal = [Diagnostics.Stopwatch]::StartNew(); $x = 0L; for ($i = 0; $i -lt 1000000; $i++) { $x += $i }; $cal.Stop()
$iter = [long]([math]::Max(1000000, 3000.0 / [math]::Max(1, $cal.ElapsedMilliseconds) * 1000000))
Emit "cores=$cores, iterations per run=$iter"

function RunBench {
    $out = Join-Path $tmp 'out.txt'
    Remove-Item -LiteralPath $out -Force -ErrorAction SilentlyContinue
    $p = Start-Process -FilePath $fgExe -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $benchPs1, '-Iter', $iter, '-Out', $out) -WindowStyle Hidden -PassThru
    $p.WaitForExit(120000) | Out-Null
    if (Test-Path -LiteralPath $out) { return [int](Get-Content -LiteralPath $out -Raw).Trim() }
    return $null
}
function StartLoad {
    $list = @()
    for ($i = 0; $i -lt $cores; $i++) {
        $list += Start-Process -FilePath $bgExe -ArgumentList @('-NoProfile', '-Command', 'while($true){}') -WindowStyle Hidden -PassThru
    }
    Start-Sleep -Seconds 2
    return $list
}
function StopLoad($list) { foreach ($p in $list) { try { $p.Kill() } catch {} } ; Start-Sleep -Milliseconds 500 }

$cfgDir = Join-Path $env:LOCALAPPDATA 'RustOS'
$cfgPath = Join-Path $cfgDir 'boost.cfg'
$cfgBackup = Join-Path $cfgDir 'boost.cfg.effectbackup'
New-Item -ItemType Directory -Path $cfgDir -Force | Out-Null
$A = @(); $B = @(); $C = @(); $D = @()
$load = @()
try {
    if (Test-Path -LiteralPath $cfgPath) { Copy-Item -LiteralPath $cfgPath -Destination $cfgBackup -Force }
    # Test config: throttle only our dummy load; do not touch services or the power plan.
    Set-Content -LiteralPath $cfgPath -Encoding UTF8 -Value @('social.throttle=ro_bg_load.exe', 'social.protect=', 'social.close=', 'social.stop_services=', 'social.eco=true', 'social.power=false')
    & $bo recover | Out-Null
    & $bo off | Out-Null

    Emit '--- A: no background load ---'
    for ($r = 1; $r -le $Rounds; $r++) { $t = RunBench; Emit "  round $r : $t ms"; if ($t) { $A += $t } }

    Emit '--- B: background load, BOOST OFF ---'
    $load = StartLoad
    for ($r = 1; $r -le $Rounds; $r++) { $t = RunBench; Emit "  round $r : $t ms"; if ($t) { $B += $t } }

    function RunBoostVariant($label, $eco, $store) {
        Set-Content -LiteralPath $cfgPath -Encoding UTF8 -Value @('social.throttle=ro_bg_load.exe', 'social.protect=', 'social.close=', 'social.stop_services=', "social.eco=$eco", 'social.power=false')
        & $bo off | Out-Null
        Emit "--- $label ---"
        $onOut = & $bo on --mode social --game ro_fg_bench.exe 2>&1
        Emit ('  boost: ' + (($onOut | Select-Object -Last 1) -as [string]))
        Start-Sleep -Seconds 2
        $res = @()
        for ($r = 1; $r -le $Rounds; $r++) { $t = RunBench; Emit "  round $r : $t ms"; if ($t) { $res += $t } }
        & $bo off | Out-Null
        return $res
    }
    $C = RunBoostVariant 'C: load, BOOST ON (priority only, eco=false)' 'false' $null
    $D = RunBoostVariant 'D: load, BOOST ON (priority + eco=true)' 'true' $null
}
finally {
    StopLoad $load
    & $bo recover | Out-Null
    & $bo off | Out-Null
    if (Test-Path -LiteralPath $cfgBackup) { Move-Item -LiteralPath $cfgBackup -Destination $cfgPath -Force } else { Remove-Item -LiteralPath $cfgPath -Force -ErrorAction SilentlyContinue }
    Get-Process -Name ro_bg_load, ro_fg_bench -ErrorAction SilentlyContinue | ForEach-Object { try { $_.Kill() } catch {} }
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

Emit ''
if ($A.Count -eq 0 -or $B.Count -eq 0 -or $C.Count -eq 0) { Emit 'RESULT: not enough measurements (a benchmark run failed). Send me this report.'; Emit "Send me: $report"; exit 1 }
$ma = Median $A; $mb = Median $B; $mc = Median $C
Emit "median A (idle machine)      : $ma ms"
Emit "median B (load, BOOST off)   : $mb ms"
Emit "median C (load, BOOST priority only): $mc ms"
$md = if ($D.Count) { Median $D } else { 0 }
Emit "median D (load, BOOST priority+eco) : $md ms"
$slow = if ($ma -gt 0) { [math]::Round(($mb - $ma) * 100.0 / $ma) } else { 0 }
$gain = if ($mb -gt 0) { [math]::Round(($mb - $mc) * 100.0 / $mb) } else { 0 }
Emit "load slowed the program by $slow %"
Emit "BOOST made it $gain % faster than without BOOST"
if ($slow -lt 15) {
    Emit 'RESULT: inconclusive. The background load barely slowed the program, so there was nothing for BOOST to fix on this machine.'
} elseif ($gain -ge 20) {
    Emit 'RESULT: BOOST WORKS. Under CPU contention the foreground program ran clearly faster with BOOST on.'
} elseif ($gain -ge 8) {
    Emit 'RESULT: BOOST helps a little under CPU contention.'
} else {
    Emit 'RESULT: no measurable effect under CPU contention. Possible reasons: another tool already manages priorities (for example Process Lasso), or the system has many idle cores.'
}
Emit 'Note: this proves the CPU-contention effect only. Real games also depend on GPU, disk and memory; use Diagnostics before/after for that.'
Emit "Send me: $report"
