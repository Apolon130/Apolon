# Publish-Release.ps1 - builds the installer and publishes it as a GitHub Release (online updates read it). ASCII only.
# Needs: Rust toolchain, GitHub CLI (gh) logged in once with:  gh auth login
# Example:
#   powershell -ExecutionPolicy Bypass -File .\scripts\Publish-Release.ps1 -Build 128 -Repo owner/repo -Notes "What is new"
# Result: release v128 with two files: Apolon-boost-Setup.exe and Apolon-boost-Setup.exe.sha256
param(
    [Parameter(Mandatory = $true)][int]$Build,
    [Parameter(Mandatory = $true)][string]$Repo,
    [string]$Notes = '',
    [switch]$SkipBuild,
    [switch]$DryRun    # only build and print what would be published
)

$ErrorActionPreference = 'Stop'
if ($Repo -notmatch '^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$') { throw 'Repo must look like owner/name' }
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
$main = Join-Path $root 'crates\rustos-center\src\main.rs'

# 1. Put the build number into the Center (the app compares it with the release tag).
$src = [System.IO.File]::ReadAllText($main)
$new = [regex]::Replace($src, 'const APP_BUILD: u32 = \d+;', "const APP_BUILD: u32 = $Build;")
if ($new -ne $src) { [System.IO.File]::WriteAllText($main, $new, (New-Object System.Text.UTF8Encoding($false))); Write-Host "APP_BUILD set to $Build" }

# 2. Build the single installer file.
if (-not $SkipBuild) { & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $here 'Build-Setup.ps1'); if ($LASTEXITCODE -ne 0) { throw 'Build-Setup.ps1 failed' } }
$dist = Join-Path $root 'dist'
$built = Join-Path $dist 'RustOS-Setup.exe'
if (-not (Test-Path -LiteralPath $built)) { throw "Not found: $built" }
$exe = Join-Path $dist 'Apolon-boost-Setup.exe'
Copy-Item -LiteralPath $built -Destination $exe -Force

# 3. SHA-256 next to it: the app checks the downloaded file against it.
$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLower()
$shaFile = $exe + '.sha256'
[System.IO.File]::WriteAllText($shaFile, "$hash  Apolon-boost-Setup.exe`n", (New-Object System.Text.UTF8Encoding($false)))
Write-Host "SHA256: $hash"

$tag = "v$Build"
if ($DryRun) { Write-Host "DryRun: would publish $tag to $Repo with $exe and $shaFile" -ForegroundColor Yellow; exit 0 }

# 4. Publish.
if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    Write-Host 'GitHub CLI (gh) not found. Install it (winget install GitHub.cli) or create the release by hand:' -ForegroundColor Yellow
    Write-Host "  tag: $tag, upload: $exe and $shaFile" -ForegroundColor Yellow
    exit 1
}
if (-not $Notes) { $Notes = "Apolon-boost build $Build" }
& gh release create $tag $exe $shaFile --repo $Repo --title "Apolon-boost $Build" --notes $Notes
if ($LASTEXITCODE -ne 0) { throw 'gh release create failed' }
Write-Host "Published $tag. In the app: Settings > Updates > Check." -ForegroundColor Green
