# Update-Apolon.ps1 - downloads the latest Apolon-boost installer from GitHub Releases, checks SHA-256 and runs it. ASCII only.
# Run as a FILE:  powershell -ExecutionPolicy Bypass -File .\Update-Apolon.ps1
#   -Repo owner/name   (default Apolon130/Boost; the repo must be Public)
#   -NoRun             only download and verify, do not start the installer
param(
    [string]$Repo = 'Apolon130/Boost',
    [switch]$NoRun
)

# Keep the window open and save a log, so errors can be read (the window used to close at once).
$script:LogFile = Join-Path $env:TEMP 'apolon-update.log'
try { Start-Transcript -Path $script:LogFile -Force | Out-Null } catch { }
trap {
    Write-Host ''
    Write-Host ('ERROR: ' + $_.Exception.Message) -ForegroundColor Red
    Write-Host ('Log file: ' + $script:LogFile)
    try { Stop-Transcript | Out-Null } catch { }
    Read-Host 'Press Enter to close'
    exit 1
}
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$Asset = 'Apolon-boost-Setup.exe'

if ($Repo -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') { Write-Host "ERROR: bad repo name: $Repo" -ForegroundColor Red; Read-Host 'Press Enter to close'; exit 1 }

Write-Host "Checking https://github.com/$Repo/releases/latest ..."
try {
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'Apolon-boost-updater' }
} catch {
    Write-Host "ERROR: cannot read the release ($($_.Exception.Message)). Is the repo Public and does a release exist?" -ForegroundColor Red
    Read-Host 'Press Enter to close'
    exit 1
}
Write-Host "Latest release: $($rel.tag_name)"
if ($rel.body) { Write-Host "What is new:"; Write-Host $rel.body }

$exeAsset = $rel.assets | Where-Object { $_.name -eq $Asset } | Select-Object -First 1
$shaAsset = $rel.assets | Where-Object { $_.name -eq "$Asset.sha256" } | Select-Object -First 1
if (-not $exeAsset -or -not $shaAsset) { Write-Host "ERROR: release has no $Asset or $Asset.sha256" -ForegroundColor Red; Read-Host 'Press Enter to close'; exit 1 }

# Only accept downloads from this repo's releases.
$prefix = "https://github.com/$Repo/releases/download/"
foreach ($u in @($exeAsset.browser_download_url, $shaAsset.browser_download_url)) {
    if (-not $u.StartsWith($prefix)) { Write-Host "ERROR: unexpected download address: $u" -ForegroundColor Red; Read-Host 'Press Enter to close'; exit 1 }
}

$tag = ($rel.tag_name -replace '[^A-Za-z0-9._-]', '')
$dest = Join-Path $env:TEMP "Apolon-boost-Setup-$tag.exe"
Write-Host "Downloading to $dest ..."
Invoke-WebRequest -Uri $exeAsset.browser_download_url -OutFile $dest -UseBasicParsing
$shaText = (Invoke-WebRequest -Uri $shaAsset.browser_download_url -UseBasicParsing).Content
if ($shaText -is [byte[]]) { $shaText = [Text.Encoding]::ASCII.GetString($shaText) }
$m = [regex]::Match($shaText, '[0-9a-fA-F]{64}')
if (-not $m.Success) { Write-Host 'ERROR: the .sha256 file has no valid hash' -ForegroundColor Red; Remove-Item -LiteralPath $dest -Force; Read-Host 'Press Enter to close'; exit 1 }
$want = $m.Value.ToLower()
$got = (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLower()
if ($got -ne $want) {
    Write-Host "ERROR: SHA-256 mismatch. expected $want, got $got. File deleted." -ForegroundColor Red
    Remove-Item -LiteralPath $dest -Force
    Read-Host 'Press Enter to close'
    exit 1
}
Write-Host "SHA-256 OK: $got" -ForegroundColor Green

# Back up small settings files before the installer replaces program files.
$ud = Join-Path $env:LOCALAPPDATA 'RustOS'
if (Test-Path -LiteralPath $ud) {
    $bk = Join-Path $ud ('Backup\before-update-' + [DateTimeOffset]::UtcNow.ToUnixTimeSeconds())
    New-Item -ItemType Directory -Path $bk -Force | Out-Null
    Get-ChildItem -LiteralPath $ud -File | Where-Object { $_.Length -le 2MB } | Copy-Item -Destination $bk -Force
    Write-Host "Settings backup: $bk"
}

if ($NoRun) { Write-Host "Downloaded and verified: $dest"; Read-Host 'Press Enter to close'; exit 0 }
Write-Host 'Starting the installer (close the Center first if it is open) ...'
Start-Process -FilePath $dest

Write-Host ''
Write-Host 'Done. Log file: ' $script:LogFile
try { Stop-Transcript | Out-Null } catch { }
Read-Host 'Press Enter to close'
